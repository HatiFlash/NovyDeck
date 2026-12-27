//! Premier lancement : langue, deck, import des anciens profils, puis visite de l'interface.
//! Tout peut être passé, et relancé depuis Réglages → Général.
use super::*;
use egui::{pos2, vec2, Align, Layout, Order, Rect, Sense};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stage {
    Hello,
    Deck,
    Import,
    Ready,
}
const STAGES: [Stage; 4] = [Stage::Hello, Stage::Deck, Stage::Import, Stage::Ready];

#[derive(Default)]
pub(super) struct Welcome {
    pub stage: Option<Stage>,
    /// Étape de la visite en cours.
    pub tour: Option<usize>,
    sources: Vec<crate::elgato::Installed>,
    filter: String,
}
impl Welcome {
    pub fn is_open(&self) -> bool {
        self.stage.is_some() || self.tour.is_some()
    }
}

/// Zone de l'interface montrée par une étape de la visite.
#[derive(Clone, Copy)]
enum Zone {
    /// Panneau egui, retrouvé par son identifiant.
    Panel(&'static str),
    /// Le deck, au centre.
    Deck,
    /// Élément signalé par `mark`.
    Mark(&'static str),
}
/// Retient l'emplacement d'un élément pour la visite.
pub(super) fn mark(ui: &egui::Ui, name: &'static str, rect: Rect) {
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::new(("tour", name)), rect));
}
fn zone_rect(ctx: &egui::Context, zone: Zone) -> Option<Rect> {
    let rect = match zone {
        Zone::Panel(id) => egui::containers::panel::PanelState::load(ctx, egui::Id::new(id))?.rect,
        Zone::Deck => ctx.data(|data| data.get_temp(egui::Id::new(("tour", "deck"))))?,
        Zone::Mark(name) => ctx.data(|data| data.get_temp(egui::Id::new(("tour", name))))?,
    };
    let rect = rect.intersect(ctx.screen_rect());
    (rect.width() > 8.0 && rect.height() > 8.0).then_some(rect)
}
fn tour() -> [(Zone, &'static str, &'static str); 9] {
    [
        (
            Zone::Deck,
            tr("Ton deck"),
            tr("Voici ton deck, avec ses touches, ses molettes et ses écrans. Clique sur un emplacement pour le régler, ou fais glisser une touche sur une autre pour les échanger."),
        ),
        (
            Zone::Panel("action_catalog"),
            tr("Les actions"),
            tr("Fais glisser une action sur une touche : raccourci, application, son, OBS, texte… L’onglet Modèles contient des touches prêtes à l’emploi."),
        ),
        (
            Zone::Panel("key_inspector"),
            tr("Régler la touche"),
            tr("Action : ce que fait la touche, avec autant d’étapes que tu veux, et une autre action pour l’appui long. Apparence : icône animée, image, couleur et titre."),
        ),
        (
            Zone::Mark("workshop"),
            tr("L’Atelier de blocs"),
            tr("Pour aller plus loin : assemble des blocs avec des conditions, des répétitions et des variables, sans écrire de code."),
        ),
        (
            Zone::Panel("navigation"),
            tr("Profils et pages"),
            tr("Un profil par usage, plusieurs pages et des dossiers. Un profil peut s’ouvrir tout seul avec une application, depuis le menu ••• des profils."),
        ),
        (
            Zone::Mark("plugins"),
            tr("Plugins"),
            tr("Météo, minuteur, Home Assistant et d’autres : le magasin est dans l’onglet Plugins. Les nouvelles actions apparaissent ici après l’installation."),
        ),
        (
            Zone::Mark("pause"),
            tr("Activer les touches"),
            tr("Quand tes touches sont prêtes, active-les ici. En pause, elles s’affichent mais ne lancent rien. Ctrl + Alt + F12 arrête tout, à tout moment."),
        ),
        (
            Zone::Mark("device"),
            tr("L’état du deck"),
            tr("Branché, en attente ou déconnecté. S’il est mal reconnu ou si une touche ne répond pas, lance Réglages → Diagnostic de mon deck."),
        ),
        (
            Zone::Mark("settings"),
            tr("Réglages"),
            tr("Thème, langue, luminosité, démarrage avec Windows, assistant IA, import de profils et sauvegardes. Tu peux y relancer cette visite."),
        ),
    ]
}

fn point(ui: &mut egui::Ui, ico: Ico, title: &str, text: &str) {
    let p = theme::palette(ui.ctx());
    theme::card(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            if let Some(image) = iconset::image(ui.ctx(), ico, 24.0) {
                ui.add(image);
            }
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong().color(p.ink));
                ui.add(egui::Label::new(RichText::new(text).color(p.text_secondary)).wrap());
            });
        });
    });
    ui.add_space(4.0);
}

impl App {
    pub(super) fn open_welcome(&mut self) {
        self.settings = false;
        self.welcome = Welcome {
            stage: Some(Stage::Hello),
            sources: if cfg!(test) {
                Vec::new()
            } else {
                crate::elgato::installed()
            },
            ..Welcome::default()
        };
    }
    /// Au démarrage : la présentation s'ouvre tant qu'elle n'a pas été terminée ou passée.
    pub(super) fn resume_welcome(&mut self) {
        if self.preferences.welcome_pending {
            self.open_welcome();
        }
    }
    fn end_welcome(&mut self) {
        self.welcome = Welcome::default();
        if self.preferences.welcome_pending {
            self.preferences.welcome_pending = false;
            self.save_preferences();
        }
    }
    pub(super) fn start_tour(&mut self) {
        self.settings = false;
        self.show_workflow = false;
        plugin_market_ui::close();
        self.welcome = Welcome {
            tour: Some(0),
            ..Welcome::default()
        };
    }
    /// Une fenêtre ouverte depuis l'assistant passe avant lui, puis il revient.
    fn welcome_waits(&self) -> bool {
        self.show_hardware_test
            || self.hardware_report.is_some()
            || self.import.is_open()
            || self.connect_window
            || plugin_market_ui::is_open()
    }
    pub(super) fn welcome_window(&mut self, ctx: &egui::Context) {
        if self.welcome_waits() {
            return;
        }
        if self.welcome.tour.is_some() {
            self.tour_step(ctx);
            return;
        }
        let Some(stage) = self.welcome.stage else {
            return;
        };
        let p = theme::palette(ctx);
        let mut open = true;
        let at = STAGES.iter().position(|s| *s == stage).unwrap_or(0);
        let (mut next, mut back, mut tour, mut end) = (false, false, false, false);
        theme::fixed_window(tr("Bienvenue dans NovyDeck"))
            .icon(crate::iconset::Ico::Actions)
            .id(egui::Id::new("welcome"))
            .open(&mut open)
            .default_width(600.0)
            .show(ctx, |ui| {
                ui.set_min_width(580.0);
                egui::ScrollArea::vertical()
                    .max_height(430.0)
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width() - 12.0);
                        match stage {
                            Stage::Hello => self.welcome_hello(ui),
                            Stage::Deck => self.welcome_deck(ui),
                            Stage::Import => self.welcome_import(ui),
                            Stage::Ready => {
                                welcome_ready(ui);
                                self.welcome_ai(ui);
                            }
                        }
                    });
                crate::dialog::footer_row(ui, |ui| {
                    if at > 0 && ui.button(tr("Précédent")).clicked() {
                        back = true;
                    }
                    // Avancement : un point par étape.
                    ui.add_space(6.0);
                    for index in 0..STAGES.len() {
                        let (dot, _) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
                        let color = if index == at {
                            p.accent
                        } else {
                            p.border_strong
                        };
                        ui.painter().circle_filled(dot.center(), 4.0, color);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if stage == Stage::Ready {
                            tour = ui.add(theme::primary(tr("Visiter l’interface"))).clicked();
                            end = ui.button(tr("Commencer sans la visite")).clicked();
                        } else {
                            next = ui.add(theme::primary(tr("Continuer"))).clicked();
                            end = ui.button(tr("Tout passer")).clicked();
                        }
                    });
                });
            });
        if tour {
            self.start_tour();
        } else if end || !open {
            self.end_welcome();
        } else if next {
            self.welcome.stage = STAGES.get(at + 1).copied();
        } else if back {
            self.welcome.stage = Some(STAGES[at - 1]);
        }
    }
    fn welcome_hello(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        ui.vertical_centered(|ui| {
            ui.add(
                egui::Image::new(&theme::logo_texture(ui.ctx()))
                    .fit_to_exact_size(vec2(72.0, 72.0)),
            );
            ui.label(
                RichText::new(tr("Ton deck, tes touches, sans compte ni abonnement."))
                    .font(theme::strong(18.0))
                    .color(p.ink),
            );
            ui.label(
                RichText::new(tr("Trois petites étapes, et tu peux en passer."))
                    .color(p.text_secondary),
            );
        });
        ui.add_space(10.0);
        point(
            ui,
            Ico::Device,
            tr("Ton deck"),
            tr("NovyDeck le reconnaît tout seul et affiche sa vraie disposition."),
        );
        point(
            ui,
            Ico::Install,
            tr("Tes anciens profils"),
            tr("Reprends ceux d’Elgato Stream Deck, FIFINE Control Deck ou Stream Dock."),
        );
        point(
            ui,
            Ico::Info,
            tr("Une visite rapide"),
            tr("Neuf arrêts pour savoir où tout se trouve."),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(tr("Langue"));
            let current = crate::i18n::current();
            for (code, name) in crate::i18n::languages() {
                if ui.selectable_label(code == current, name).clicked() {
                    self.preferences.language = code.into();
                    crate::i18n::set_language(code);
                    self.save_preferences();
                }
            }
        });
    }
    /// Claude, ChatGPT ou Cursor est installé : le brancher tient en un clic.
    fn welcome_ai(&mut self, ui: &mut egui::Ui) {
        let Some(client) = self.ai_ready_to_link() else {
            return;
        };
        let text = trf(
            "{name} est sur ce PC : il peut lire tes profils et te proposer des touches. Rien ne change sans ton accord.",
            &[("name", &client.name())],
        );
        point(ui, Ico::Connection, tr("Ton IA peut t’aider"), &text);
        if ui.button(tr("Brancher mon IA")).clicked() {
            self.connect_window = true;
        }
    }
    fn welcome_deck(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        theme::section_title(ui, tr("Ton deck"));
        ui.add_space(4.0);
        if let Some(grid) = self.device_model.as_ref().filter(|_| self.gate.connected) {
            let parts = trf(
                "{keys} touches, {inputs} emplacements à régler en tout.",
                &[("keys", &grid.keys), ("inputs", &grid.inputs)],
            );
            theme::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(trf("{deck} est reconnu", &[("deck", &grid.name)]))
                        .font(theme::strong(17.0))
                        .color(p.success),
                );
                ui.label(RichText::new(parts).color(p.text_secondary));
                if grid.experimental {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr("Ce modèle est encore expérimental : s’il réagit mal, le diagnostic t’aide à le corriger et à le signaler."))
                                .color(p.text_secondary),
                        )
                        .wrap(),
                    );
                }
            });
        } else {
            theme::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        RichText::new(tr("Branche ton deck en USB, NovyDeck le cherche…"))
                            .strong()
                            .color(p.ink),
                    );
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(tr("Ferme d’abord Elgato Stream Deck, Stream Dock et FIFINE Control Deck, y compris leur icône près de l’horloge."))
                            .color(p.text_secondary),
                    )
                    .wrap(),
                );
                ui.add(egui::Label::new(RichText::new(&self.status).small().color(p.muted)).wrap());
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new(tr(
                    "Pas encore branché ? Choisis-le pour préparer tes touches.",
                ))
                .strong(),
            );
            let current = self
                .preview_grid
                .as_ref()
                .map_or(crate::devices::MODELS[0].name, |grid| grid.name.as_str())
                .to_owned();
            let chosen = diagnostic_ui::model_combo(
                ui,
                "welcome_deck",
                &current,
                &mut self.welcome.filter,
                false,
            );
            if let Some(model) = chosen.flatten() {
                self.choose_preview_deck(model);
            }
        }
        ui.add_space(8.0);
        if ui
            .button(tr("Mon deck est mal reconnu, ou une touche ne répond pas"))
            .clicked()
        {
            self.open_diagnostic();
        }
    }
    fn welcome_import(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        theme::section_title(ui, tr("Tes anciens profils"));
        ui.add_space(4.0);
        let found = !self.welcome.sources.is_empty();
        ui.add(
            egui::Label::new(
                RichText::new(if found {
                    tr("NovyDeck a trouvé un logiciel de deck sur ce PC. Il peut reprendre tes touches, pages, dossiers et icônes, sans rien y changer.")
                } else {
                    tr("Aucun logiciel de deck avec des profils n’a été trouvé sur ce PC. Si tu as exporté un profil ailleurs, tu peux le choisir ici.")
                })
                .color(p.text_secondary),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        let (mut chosen, mut file) = (None, false);
        ui.add_enabled_ui(!self.dialog_pending, |ui| {
            chosen = import_ui::source_cards(ui, &self.welcome.sources);
            file = ui.button(tr("Choisir un fichier exporté…")).clicked();
        });
        if self.dialog_pending {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr("Lecture des profils…"));
            });
        }
        if let Some(source) = chosen {
            self.import_installed(&source);
        } else if file {
            self.import_profile_file();
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(tr(
                "Avant d’importer, un aperçu te dit ce qui est repris et ce qui manquera.",
            ))
            .small()
            .color(p.muted),
        );
    }
    fn tour_step(&mut self, ctx: &egui::Context) {
        let steps = tour();
        let index = self.welcome.tour.unwrap_or(0).min(steps.len() - 1);
        let (zone, title, text) = steps[index];
        let p = theme::palette(ctx);
        let screen = ctx.screen_rect();
        let target = zone_rect(ctx, zone);
        let shade = egui::Area::new(egui::Id::new("tour_shade"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                // Le voile retient les clics : la visite ne modifie jamais une touche.
                ui.allocate_rect(screen, Sense::click_and_drag());
                let painter = ui.painter();
                let dark = Color32::from_black_alpha(165);
                let Some(hole) = target.map(|rect| rect.expand(4.0).intersect(screen)) else {
                    painter.rect_filled(screen, 0.0, dark);
                    return;
                };
                for part in [
                    Rect::from_min_max(screen.min, pos2(screen.max.x, hole.min.y)),
                    Rect::from_min_max(pos2(screen.min.x, hole.max.y), screen.max),
                    Rect::from_min_max(
                        pos2(screen.min.x, hole.min.y),
                        pos2(hole.min.x, hole.max.y),
                    ),
                    Rect::from_min_max(
                        pos2(hole.max.x, hole.min.y),
                        pos2(screen.max.x, hole.max.y),
                    ),
                ] {
                    painter.rect_filled(part, 0.0, dark);
                }
                painter.rect_stroke(
                    hole,
                    10.0,
                    egui::Stroke::new(2.0_f32, p.accent),
                    egui::StrokeKind::Inside,
                );
            });
        let size = vec2(360.0, 210.0);
        let at = card_position(screen, target, size);
        let (mut next, mut back, mut end) = (false, false, false);
        let card = egui::Area::new(egui::Id::new("tour_card"))
            .order(Order::Foreground)
            .fixed_pos(at)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.overlay)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_strong))
                    .corner_radius(14)
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_width(size.x - 32.0);
                        ui.label(
                            RichText::new(trf(
                                "{step} sur {total}",
                                &[("step", &(index + 1)), ("total", &steps.len())],
                            ))
                            .small()
                            .color(p.text_tertiary),
                        );
                        ui.label(RichText::new(title).font(theme::strong(18.0)).color(p.ink));
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(RichText::new(text).color(p.text_secondary)).wrap(),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let last = index + 1 == steps.len();
                            if !last && ui.button(tr("Quitter la visite")).clicked() {
                                end = true;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let text = if last {
                                    tr("C'est parti")
                                } else {
                                    tr("Suivant")
                                };
                                next = ui.add(theme::primary(text)).clicked();
                                back = index > 0 && ui.button(tr("Précédent")).clicked();
                            });
                        });
                    });
            });
        ctx.move_to_top(shade.response.layer_id);
        ctx.move_to_top(card.response.layer_id);
        ctx.input(|input| {
            next |= input.key_pressed(egui::Key::ArrowRight) || input.key_pressed(egui::Key::Enter);
            back |= input.key_pressed(egui::Key::ArrowLeft);
            end |= input.key_pressed(egui::Key::Escape);
        });
        if end || next && index + 1 == steps.len() {
            self.end_welcome();
        } else if next {
            self.welcome.tour = Some(index + 1);
        } else if back && index > 0 {
            self.welcome.tour = Some(index - 1);
        }
    }
}
fn welcome_ready(ui: &mut egui::Ui) {
    let p = theme::palette(ui.ctx());
    theme::section_title(ui, tr("Tout est prêt"));
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(tr(
                "La visite montre chaque partie de la fenêtre, une par une. Rien ne sera modifié.",
            ))
            .color(p.text_secondary),
        )
        .wrap(),
    );
    ui.add_space(8.0);
    point(
        ui,
        Ico::Keyboard,
        tr("Pour commencer"),
        tr("Fais glisser une action de la bibliothèque sur une touche, puis active les touches en haut."),
    );
    point(
        ui,
        Ico::Settings,
        tr("Pour y revenir"),
        tr("L’assistant et la visite sont dans Réglages → Général."),
    );
}
/// À côté de la zone montrée, du côté où il y a le plus de place ; sinon au centre.
fn card_position(screen: Rect, target: Option<Rect>, size: Vec2) -> egui::Pos2 {
    let gap = 16.0;
    let Some(target) = target else {
        return screen.center() - size / 2.0;
    };
    let center = target.center() - size / 2.0;
    let sides = [
        (
            screen.max.x - target.max.x,
            size.x,
            pos2(target.max.x + gap, center.y),
        ),
        (
            target.min.x - screen.min.x,
            size.x,
            pos2(target.min.x - gap - size.x, center.y),
        ),
        (
            screen.max.y - target.max.y,
            size.y,
            pos2(center.x, target.max.y + gap),
        ),
        (
            target.min.y - screen.min.y,
            size.y,
            pos2(center.x, target.min.y - gap - size.y),
        ),
    ];
    let at = sides
        .into_iter()
        .filter(|(room, need, _)| *room >= need + 2.0 * gap)
        .max_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1)))
        .map_or(center, |(_, _, at)| at);
    let free = screen.shrink(gap);
    pos2(
        at.x.clamp(free.min.x, (free.max.x - size.x).max(free.min.x)),
        at.y.clamp(free.min.y, (free.max.y - size.y).max(free.min.y)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_card_stays_on_screen_beside_its_target() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 640.0));
        let size = vec2(360.0, 210.0);
        for target in [
            Rect::from_min_max(pos2(0.0, 50.0), pos2(200.0, 600.0)),
            Rect::from_min_max(pos2(700.0, 50.0), pos2(1000.0, 600.0)),
            Rect::from_min_max(pos2(800.0, 5.0), pos2(860.0, 40.0)),
            Rect::from_min_max(pos2(200.0, 400.0), pos2(700.0, 640.0)),
        ] {
            let card = Rect::from_min_size(card_position(screen, Some(target), size), size);
            assert!(screen.contains_rect(card), "{target:?}");
            assert!(!card.intersects(target), "{target:?}");
        }
        // Une zone qui prend tout l'écran : la carte se pose au milieu.
        let card = Rect::from_min_size(card_position(screen, Some(screen), size), size);
        assert!(screen.contains_rect(card));
    }
}
