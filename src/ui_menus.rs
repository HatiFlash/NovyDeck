//! Réglages (une seule fenêtre, navigation à gauche) et menu principal, partagés par toute l'application.
use super::*;
use crate::dialog;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    General,
    Deck,
    Startup,
    Shortcuts,
    Obs,
    Assistant,
    Help,
    About,
}
impl Page {
    const ALL: [Page; 8] = [
        Page::General,
        Page::Deck,
        Page::Startup,
        Page::Shortcuts,
        Page::Obs,
        Page::Assistant,
        Page::Help,
        Page::About,
    ];
    fn entry(self) -> (Ico, &'static str) {
        match self {
            Page::General => (Ico::Palette, tr("Général")),
            Page::Deck => (Ico::Device, tr("Mon deck")),
            Page::Startup => (Ico::Application, tr("Démarrage")),
            Page::Shortcuts => (Ico::Keyboard, tr("Raccourcis")),
            Page::Obs => (Ico::Broadcast, "OBS Studio"),
            Page::Assistant => (Ico::Robot, tr("Assistant IA")),
            Page::Help => (Ico::Diagnostic, tr("Aide et diagnostic")),
            Page::About => (Ico::Info, tr("À propos de NovyDeck")),
        }
    }
    /// Valeur de `settings_tab` ; l'assistant et « À propos » ont leur propre indicateur.
    fn tab(self) -> u8 {
        match self {
            Page::Deck => 1,
            Page::Help => 2,
            Page::Startup => 3,
            Page::Shortcuts => 4,
            Page::Obs => 5,
            _ => 0,
        }
    }
    fn window(self) -> egui::Id {
        match self {
            Page::Assistant => egui::Id::new("Assistant IA"),
            Page::About => egui::Id::new("À propos de NovyDeck"),
            _ => egui::Id::new("device_settings"),
        }
    }
}

impl App {
    fn settings_page(&self) -> Option<Page> {
        if self.show_about && !self.update_installing {
            Some(Page::About)
        } else if self.assistant_settings {
            Some(Page::Assistant)
        } else if self.settings {
            Page::ALL
                .into_iter()
                .find(|page| page.tab() == self.settings_tab)
        } else {
            None
        }
    }
    pub(super) fn open_page(&mut self, page: Page) {
        self.close_settings();
        match page {
            Page::About => self.show_about = true,
            Page::Assistant => self.assistant_settings = true,
            _ => {
                self.settings = true;
                self.settings_tab = page.tab();
            }
        }
    }
    fn close_settings(&mut self) {
        self.settings = false;
        self.show_about = false;
        self.assistant_settings = false;
        if self.trigger_recording {
            self.trigger_recording = false;
            self.refresh_hotkeys();
        }
    }

    /// Menu « Réglages » de la barre supérieure, regroupé par sujet.
    pub(super) fn main_menu(&mut self, ui: &mut egui::Ui) -> egui::Response {
        iconset::menu(ui, Ico::Settings, tr("Réglages"), |ui| {
            ui.set_min_width(270.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            let height = extras::menu_max_height(ui.ctx());
            egui::ScrollArea::vertical()
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| self.main_menu_items(ui));
        })
        .response
    }
    fn main_menu_items(&mut self, ui: &mut egui::Ui) {
        if dialog::menu_item(ui, Ico::Settings, tr("Tous les réglages…")) {
            self.open_page(Page::General);
        }
        let deck = trf("Réglages — {device}", &[("device", &self.device_name())]);
        if dialog::menu_item(ui, Ico::Device, &deck) {
            self.open_page(Page::Deck);
        }
        if self.show_workflow {
            // La barre de l'Atelier n'a pas la place pour ces deux boutons.
            if dialog::menu_item(ui, Ico::Robot, tr("Assistant IA…")) {
                self.open_page(Page::Assistant);
            }
            let (ico, text) = self.theme_switch();
            if dialog::menu_item(ui, ico, text) {
                self.switch_theme(ui.ctx());
            }
        }
        dialog::menu_title(ui, tr("Contenu"));
        if dialog::menu_item(ui, Ico::Picture, tr("Icônes et extensions…")) {
            self.reload_icons();
            self.show_assets = true;
        }
        if dialog::menu_item(ui, Ico::Variable, tr("Variables enregistrées…")) {
            self.show_saved_variables = true;
        }
        dialog::menu_title(ui, tr("Profils"));
        if dialog::menu_item(ui, Ico::Install, tr("Importer depuis un autre logiciel…")) {
            self.import_elgato();
        }
        if dialog::menu_item(ui, Ico::Profile, tr("Importer des profils…")) {
            self.import();
        }
        if dialog::menu_item(ui, Ico::Save, tr("Exporter les profils…")) {
            self.show_export = true;
        }
        dialog::menu_title(ui, tr("Aide"));
        if dialog::menu_item(ui, Ico::Diagnostic, tr("Diagnostic de mon deck…")) {
            self.open_diagnostic();
        }
        if dialog::menu_item(ui, Ico::Info, tr("À propos de NovyDeck")) {
            self.open_page(Page::About);
        }
        ui.separator();
        let link = if self.wanted {
            tr("Déconnecter le périphérique")
        } else {
            tr("Connecter le périphérique")
        };
        if dialog::menu_item(ui, Ico::Plug, link) {
            if self.wanted {
                self.wanted = false;
                let _ = self.device.send(Command::Disconnect);
                self.cleanup_device_disconnect();
            } else {
                self.connect();
            }
        }
        if dialog::menu_item(ui, Ico::CloseWindow, tr("Quitter NovyDeck")) {
            self.quitting = true;
        }
    }
    pub(super) fn theme_switch(&self) -> (Ico, &'static str) {
        if self.preferences.dark {
            (Ico::Sun, tr("Thème clair"))
        } else {
            (Ico::Moon, tr("Thème sombre"))
        }
    }
    pub(super) fn switch_theme(&mut self, ctx: &egui::Context) {
        self.preferences.dark = !self.preferences.dark;
        self.preferences.scheme = theme::current_scheme(self.preferences.dark).into();
        theme::apply(ctx, self.preferences.dark);
        self.save_preferences();
    }

    /// Réglages, assistant IA et « À propos » : même fenêtre, même navigation.
    pub(super) fn settings_window(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.show_desktop_settings) {
            self.open_page(Page::Shortcuts);
        }
        let page = self.settings_page();
        let visible = egui::Id::new("settings_visibility");
        let appear = motion::progress(ctx, visible, page.is_some(), 0.22, self.animations());
        let Some(page) = page else { return };
        let screen = ctx.screen_rect().size();
        let size = Vec2::new((screen.x - 72.0).min(820.0), (screen.y - 72.0).min(620.0));
        let measuring = self
            .flicker
            .as_ref()
            .is_some_and(|session| session.active());
        let mut open = true;
        let mut target = None;
        let window = theme::fixed_window(tr("Réglages"))
            .id(page.window())
            .open(&mut open)
            .fixed_size(size)
            // Le diagnostic du clignotement demande de survoler l'interface derrière.
            .backdrop(!measuring)
            .show(ctx, |ui| {
                if appear < 1.0 {
                    ui.set_opacity(appear);
                }
                let height = ui.available_height();
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    let column = egui::Layout::top_down(egui::Align::LEFT);
                    ui.allocate_ui_with_layout(Vec2::new(188.0, height), column, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        for entry in Page::ALL {
                            let (ico, label) = entry.entry();
                            if dialog::nav(ui, entry == page, ico, label) {
                                target = Some(entry);
                            }
                        }
                    });
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(Vec2::new(width, height), column, |ui| {
                        let index = Page::ALL.iter().position(|entry| *entry == page);
                        let slide = motion::begin_slide(
                            ui,
                            "settings_tabs",
                            index.unwrap_or(0) as i32,
                            self.animations(),
                        );
                        motion::fade(ui, "settings_tab", page.tab(), 0.0, self.animations());
                        egui::ScrollArea::vertical()
                            .id_salt(("settings_page", page.tab(), page.window()))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_max_width(ui.available_width() - 10.0);
                                self.settings_content(ui, page);
                            });
                        motion::end_slide(ui, slide);
                    });
                });
            });
        if let (Some(window), true) = (window, appear < 1.0) {
            let scale = 0.96 + 0.04 * appear;
            let center = window.response.rect.center();
            ctx.transform_layer_shapes(
                window.response.layer_id,
                egui::emath::TSTransform {
                    scaling: scale,
                    translation: center.to_vec2() * (1.0 - scale),
                },
            );
        }
        if !open {
            self.close_settings();
        } else if let Some(page) = target {
            self.open_page(page);
        }
    }
    fn settings_content(&mut self, ui: &mut egui::Ui, page: Page) {
        match page {
            Page::General => self.general_page(ui),
            Page::Deck => self.deck_page(ui),
            Page::Startup => self.startup_page(ui),
            Page::Shortcuts => self.shortcuts_page(ui),
            Page::Obs => self.obs_page(ui),
            Page::Assistant => self.assistant_page(ui),
            Page::Help => self.help_page(ui),
            Page::About => self.about_page(ui),
        }
    }

    fn general_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = theme::palette(&ctx);
        dialog::group(ui, Ico::Palette, tr("Apparence"), |ui| {
            let mut theme_changed = self.theme_tiles(ui);
            dialog::row(ui, tr("Accent"), "", |ui| {
                for (id, label, color) in theme::ACCENTS.iter().rev() {
                    let chosen = self.preferences.accent == *id
                        || (self.preferences.accent.is_empty() && *id == "bleu");
                    let (r, response) =
                        ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::click());
                    ui.painter().circle_filled(r.center(), 10.0, *color);
                    if chosen || response.has_focus() {
                        let width = if response.has_focus() { 3.0_f32 } else { 2.0 };
                        ui.painter().circle_stroke(
                            r.center(),
                            12.5,
                            egui::Stroke::new(width, p.ink),
                        );
                    }
                    if response
                        .on_hover_text(theme::display_color_name(label))
                        .clicked()
                    {
                        self.preferences.accent = (*id).into();
                        theme_changed = true;
                    }
                }
            });
            if theme_changed {
                theme::set_theme(&self.preferences.scheme, &self.preferences.accent);
                theme::apply(&ctx, self.preferences.dark);
                self.save_preferences();
            }
            dialog::row(ui, tr("Taille de l'interface"), "", |ui| {
                let scale = &mut self.preferences.ui_scale;
                let before = *scale;
                egui::ComboBox::from_id_salt("ui_scale")
                    .selected_text(format!("{scale} %"))
                    .show_ui(ui, |ui| {
                        for value in crate::catalog::UI_SCALES {
                            ui.selectable_value(scale, value, format!("{value} %"));
                        }
                    });
                if *scale != before {
                    ctx.set_zoom_factor(f32::from(*scale) / 100.0);
                    self.save_preferences();
                }
            });
            dialog::row(ui, tr("Couleur du deck affiché"), "", |ui| {
                self.deck_color_choice(ui)
            });
            dialog::row(ui, tr("Style d'icônes"), "", |ui| {
                use crate::model::IconStyle;
                let previous = self.config.icon_style;
                egui::ComboBox::from_id_salt("base_icon_style")
                    .selected_text(if previous == IconStyle::Ios {
                        tr("iOS")
                    } else {
                        tr("Monochrome")
                    })
                    .show_ui(ui, |ui| {
                        let style = &mut self.config.icon_style;
                        ui.selectable_value(style, IconStyle::Monochrome, tr("Monochrome"));
                        ui.selectable_value(style, IconStyle::Ios, tr("iOS"));
                    });
                crate::base_icons::set_style(self.config.icon_style);
                if previous != self.config.icon_style {
                    self.reload_icons();
                    self.edited();
                }
            });
        });
        let mut guide = None;
        dialog::group(ui, Ico::Settings, tr("Application"), |ui| {
            dialog::row(ui, tr("Langue"), "", |ui| self.language_choice(ui));
            dialog::row(ui, tr("Assistant IA"), "", |ui| {
                let help = tr(
                    "IA locale sur ce PC et IA connectée (Claude, ChatGPT…) se règlent au même endroit.",
                );
                if ui.button(tr("Configurer…")).on_hover_text(help).clicked() {
                    self.assistant_tab = 0;
                    self.open_page(Page::Assistant);
                }
                let status = self.ai_status_label();
                ui.label(RichText::new(status).size(12.0).color(p.text_secondary));
            });
            let mut check = self.preferences.update_check.unwrap_or(false);
            let label = tr("Vérifier les mises à jour au démarrage");
            if dialog::switch(ui, &mut check, label, "").changed() {
                self.preferences.update_check = Some(check);
                self.save_preferences();
            }
        });
        dialog::group(ui, Ico::Actions, tr("Animations"), |ui| {
            let prefs = &mut self.preferences;
            let mut changed = dialog::switch(
                ui,
                &mut prefs.interface_animations,
                tr("Animations de l'interface"),
                "",
            )
            .changed();
            changed |= dialog::switch(
                ui,
                &mut prefs.reduce_motion,
                tr("Réduire les animations"),
                tr("Affiche directement l'état final, sans images intermédiaires."),
            )
            .changed();
            changed |= dialog::switch(
                ui,
                &mut prefs.boot_animation,
                tr("Animation de démarrage"),
                "",
            )
            .changed();
            changed |= dialog::switch(
                ui,
                &mut prefs.plugin_ok_animation,
                tr("Signal OK"),
                tr("Confirmation visuelle des plugins (signal OK)"),
            )
            .changed();
            if changed {
                self.save_preferences();
            }
        });
        dialog::group(ui, Ico::Template, tr("Découvrir NovyDeck"), |ui| {
            ui.horizontal(|ui| {
                if ui.button(tr("Assistant de démarrage")).clicked() {
                    guide = Some(false);
                }
                if ui.button(tr("Visiter l’interface")).clicked() {
                    guide = Some(true);
                }
            });
        });
        match guide {
            Some(true) => self.start_tour(),
            Some(false) => self.open_welcome(),
            None => {}
        }
    }
    /// Un aperçu par thème : on choisit ce qu'on voit, pas un nom dans une liste.
    fn theme_tiles(&mut self, ui: &mut egui::Ui) -> bool {
        let p = theme::palette(ui.ctx());
        let current = theme::SCHEMES
            .iter()
            .find(|scheme| scheme.0 == self.preferences.scheme)
            .or_else(|| {
                theme::SCHEMES
                    .iter()
                    .find(|scheme| scheme.2 == self.preferences.dark)
            })
            .map_or("", |scheme| scheme.0);
        let mut changed = false;
        ui.horizontal(|ui| {
            let count = theme::SCHEMES.len() as f32;
            let gap = ui.spacing().item_spacing.x;
            let width = (ui.available_width() - gap * (count - 1.0)) / count;
            for (id, label, dark) in theme::SCHEMES {
                let label = theme::display_color_name(label);
                let look = theme::palette_for(id, theme::accent());
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(width, 64.0), egui::Sense::click());
                let chosen = id == current;
                let painter = ui.painter();
                painter.rect_filled(rect, 8.0, look.canvas);
                let at = |x: f32, y: f32, w: f32, h: f32| {
                    egui::Rect::from_min_size(rect.min + Vec2::new(x, y), Vec2::new(w, h))
                };
                painter.rect_filled(at(8.0, 8.0, 22.0, 28.0), 4.0, look.raised);
                painter.rect_filled(at(36.0, 8.0, width - 44.0, 28.0), 4.0, look.surface);
                painter.rect_filled(at(42.0, 14.0, 30.0, 6.0), 3.0, look.accent);
                painter.rect_filled(at(42.0, 25.0, 46.0, 4.0), 2.0, look.border_strong);
                painter.text(
                    rect.center_bottom() - Vec2::new(0.0, 7.0),
                    egui::Align2::CENTER_BOTTOM,
                    label,
                    egui::FontId::proportional(12.0),
                    look.ink,
                );
                let (stroke, color) = if response.has_focus() {
                    (3.0_f32, p.ink)
                } else if chosen {
                    (2.0_f32, p.accent)
                } else if response.hovered() {
                    (1.5_f32, p.text_tertiary)
                } else {
                    (1.0_f32, p.border)
                };
                painter.rect_stroke(
                    rect,
                    8.0,
                    egui::Stroke::new(stroke, color),
                    egui::StrokeKind::Inside,
                );
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::SelectableLabel,
                        true,
                        chosen,
                        label,
                    )
                });
                let mode = if dark {
                    tr(" (sombre)")
                } else {
                    tr(" (clair)")
                };
                if response.on_hover_text(format!("{label}{mode}")).clicked() {
                    self.preferences.scheme = id.into();
                    self.preferences.dark = dark;
                    changed = true;
                }
            }
        });
        changed
    }
    fn deck_color_choice(&mut self, ui: &mut egui::Ui) {
        let name_of = |name| match name {
            "Noir actuel" => tr("Noir actuel"),
            "Graphite" => tr("Graphite"),
            "Blanc" => tr("Blanc"),
            "Argent" => tr("Argent"),
            "Bleu nuit" => tr("Bleu nuit"),
            "Rouge" => tr("Rouge"),
            "Vert" => tr("Vert"),
            "Rose" => tr("Rose"),
            _ => tr("Couleur libre"),
        };
        let current = crate::deck_chassis::COLORS
            .iter()
            .find(|(_, color)| *color == self.preferences.deck_color)
            .map_or(tr("Couleur libre"), |(name, _)| name_of(name));
        egui::ComboBox::from_id_salt("deck_color")
            .selected_text(current)
            .show_ui(ui, |ui| {
                for (name, color) in crate::deck_chassis::COLORS {
                    if ui
                        .selectable_label(self.preferences.deck_color == color, name_of(name))
                        .clicked()
                    {
                        self.preferences.deck_color = color;
                        self.save_preferences();
                    }
                }
            });
        let mut rgb = self.preferences.deck_color.unwrap_or([65, 85, 120]);
        if ui
            .color_edit_button_srgb(&mut rgb)
            .on_hover_text(tr("Couleur libre"))
            .changed()
        {
            self.preferences.deck_color = Some(rgb);
            self.save_preferences();
        }
    }
    fn language_choice(&mut self, ui: &mut egui::Ui) {
        let current = crate::i18n::languages()
            .into_iter()
            .find(|(code, _)| *code == self.preferences.language)
            .map_or(tr("Langue de Windows"), |(_, name)| name);
        let mut changed = false;
        egui::ComboBox::from_id_salt("settings_language")
            .selected_text(current)
            .show_ui(ui, |ui| {
                let language = &mut self.preferences.language;
                changed |= ui
                    .selectable_value(language, String::new(), tr("Langue de Windows"))
                    .changed();
                for (code, name) in crate::i18n::languages() {
                    changed |= ui
                        .selectable_value(language, code.to_owned(), name)
                        .changed();
                }
            });
        if changed {
            crate::i18n::set_language(crate::i18n::resolve(&self.preferences.language));
            self.save_preferences();
        }
        if ui
            .link(format!("{} ↗", tr("Aider à traduire NovyDeck")))
            .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(
                "https://github.com/HatiFlash/NovyDeck/blob/main/docs/TRANSLATING.md",
            ));
        }
    }

    fn deck_page(&mut self, ui: &mut egui::Ui) {
        let slider = |ui: &mut egui::Ui, title: &str, help: &str, slider: egui::Slider| -> bool {
            let mut changed = false;
            dialog::row(ui, title, help, |ui| {
                let layout = egui::Layout::left_to_right(egui::Align::Center);
                ui.allocate_ui_with_layout(Vec2::new(270.0, 32.0), layout, |ui| {
                    ui.spacing_mut().slider_width = 180.0;
                    changed = ui.add(slider).changed();
                });
            });
            changed
        };
        let mut diagnose = false;
        dialog::group(ui, Ico::Device, tr("Mon deck"), |ui| {
            self.preview_deck_picker(ui);
            let help = tr("Mon deck est mal reconnu, ou une touche ne répond pas");
            dialog::row(ui, help, "", |ui| {
                diagnose = ui.button(tr("Lancer le diagnostic…")).clicked();
            });
        });
        let mut edited = false;
        dialog::group(ui, Ico::Brightness, tr("Affichage"), |ui| {
            let config = &mut self.config;
            edited |= slider(
                ui,
                tr("Luminosité"),
                "",
                egui::Slider::new(&mut config.brightness, 0..=100).suffix(" %"),
            );
            edited |= slider(
                ui,
                tr("Veille après"),
                tr("0 = jamais"),
                egui::Slider::new(&mut config.sleep_after_min, 0..=240).suffix(" min"),
            );
            edited |= slider(
                ui,
                tr("Luminosité en veille"),
                "",
                egui::Slider::new(&mut config.sleep_brightness, 0..=100).suffix(" %"),
            );
            edited |= dialog::switch(
                ui,
                &mut config.d6_animations,
                tr("Animations GIF et vidéo sur les touches"),
                "",
            )
            .changed();
            edited |= slider(
                ui,
                tr("Images/s max"),
                "",
                egui::Slider::new(&mut config.animation_fps, 1..=60),
            );
        });
        let mut auto_profile = false;
        dialog::group(ui, Ico::Actions, tr("Touches"), |ui| {
            edited |= slider(
                ui,
                tr("Appui long"),
                tr("Durée avant de lancer l’action longue."),
                egui::Slider::new(&mut self.config.long_press_ms, 250..=2000).suffix(" ms"),
            );
            auto_profile = dialog::switch(
                ui,
                &mut self.config.auto_profile,
                tr("Changer de profil selon l'application"),
                tr("Les applications se choisissent dans le menu ••• des profils."),
            )
            .changed();
            edited |= auto_profile;
        });
        if self.is_d6() {
            egui::CollapsingHeader::new(tr("Compatibilité avancée")).show(ui, |ui| {
                let flip = tr("Inverser les lignes des appuis");
                edited |= dialog::switch(ui, &mut self.config.flip_input_rows, flip, "").changed();
                dialog::row(ui, "Images", "", |ui| {
                    for (size, label) in [(112, "112 px"), (126, "126 px")] {
                        edited |= ui
                            .selectable_value(&mut self.config.image_size, size, label)
                            .changed();
                    }
                });
                dialog::hint(
                    ui,
                    tr("Ton D6 a été validé en 126 px, sans inversion des appuis."),
                );
            });
        }
        if edited {
            self.edited();
        }
        if auto_profile {
            self.update_auto_profile();
        }
        if diagnose {
            self.close_settings();
            self.open_diagnostic();
        }
    }

    fn startup_page(&mut self, ui: &mut egui::Ui) {
        let mut startup = None;
        let mut changed = false;
        dialog::group(ui, Ico::Application, tr("Au démarrage de Windows"), |ui| {
            let mut enabled = self.preferences.start_with_windows;
            let label = tr("Lancer NovyDeck au démarrage de Windows");
            if dialog::switch(ui, &mut enabled, label, "").changed() {
                startup = Some(enabled);
            }
            let mut minimized = self.preferences.start_minimized;
            ui.add_enabled_ui(self.preferences.start_with_windows, |ui| {
                let label = tr("Démarrer réduit près de l’horloge, sans afficher la fenêtre");
                if dialog::switch(ui, &mut minimized, label, "").changed() {
                    self.preferences.start_minimized = minimized;
                    startup = Some(true);
                }
            });
        });
        dialog::group(ui, Ico::Window, tr("En arrière-plan"), |ui| {
            let label = tr("Fermer la fenêtre garde NovyDeck près de l’horloge");
            changed = dialog::switch(ui, &mut self.preferences.close_to_tray, label, "").changed();
            dialog::row(ui, tr("Cacher la fenêtre tout de suite"), "", |ui| {
                let hide = egui::Button::new(tr("Masquer maintenant"));
                if ui.add_enabled(self.tray_ready, hide).clicked() {
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Visible(false));
                }
            });
        });
        if let Some(enable) = startup {
            match crate::desktop::startup(enable, self.preferences.start_minimized) {
                Ok(()) => {
                    self.preferences.start_with_windows = enable;
                    changed = true;
                    self.log(tr("Démarrage Windows mis à jour.").into());
                }
                Err(e) => self.fail(e.to_string()),
            }
        }
        if changed {
            self.desktop_changed();
        }
    }
    fn desktop_changed(&mut self) {
        self.save();
        if self.save_preferences() {
            self.refresh_hotkeys();
        }
    }

    fn shortcuts_page(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        let key = self.selected;
        let number = format!("{:02}", key + 1);
        let name = self.config.profiles[self.config.active].name.clone();
        let page = self.config.page.clone();
        let mut changed = false;
        let title = trf("Raccourci global · touche {key}", &[("key", &number)]);
        dialog::group(ui, Ico::Keyboard, &title, |ui| {
            dialog::hint(ui, tr("Actif sur la page actuellement ouverte. Les raccourcis restent disponibles sans périphérique branché."));
            let triggers = &self.preferences.triggers;
            let index = triggers.iter().position(|t| {
                t.kind == "hotkey" && t.profile == name && t.page == page && t.key == key
            });
            let mut text = index.map(|i| triggers[i].keys.clone()).unwrap_or_default();
            if self.trigger_recording {
                ui.horizontal(|ui| {
                    ui.colored_label(p.accent_hover, tr("Appuie sur la combinaison souhaitée…"));
                    if ui.button(tr("Annuler")).clicked() {
                        self.trigger_recording = false;
                        self.refresh_hotkeys();
                    }
                });
                return;
            }
            let mut edited = false;
            ui.horizontal(|ui| {
                let edit = egui::TextEdit::singleline(&mut text)
                    .hint_text(dialog::example(ui, "CTRL+ALT+F9"))
                    .desired_width(230.0);
                edited = dialog::field(ui, edit).changed();
                if ui.add(theme::primary(tr("Enregistrer…"))).clicked() {
                    self.trigger_recording = true;
                    self.engine.stop();
                    self.refresh_hotkeys();
                }
            });
            if let (false, Err(e)) = (text.is_empty(), crate::desktop::chord(&text)) {
                ui.colored_label(p.danger, e.to_string());
            }
            dialog::hint(ui, tr("Exemple : CTRL+ALT+F9. Vide le champ pour désactiver. Windows signale les combinaisons déjà utilisées dans le journal."));
            if edited {
                let triggers = &mut self.preferences.triggers;
                match index {
                    Some(i) if text.is_empty() => {
                        triggers.remove(i);
                    }
                    Some(i) => triggers[i].keys = text,
                    None if !text.is_empty() && triggers.len() < 256 => {
                        triggers.push(crate::desktop::Trigger::hotkey(
                            name.clone(),
                            page.clone(),
                            key,
                            text,
                        ));
                    }
                    None => {}
                }
                changed = true;
            }
        });
        dialog::group(ui, Ico::Delay, tr("Déclencheurs automatiques"), |ui| {
            dialog::hint(ui, tr("Surveillance toutes les secondes, sans action au démarrage. La pause globale bloque également ces déclencheurs."));
            changed |= self.trigger_editor(ui, &name, &page);
            changed |= self.trigger_list(ui);
        });
        if changed {
            self.desktop_changed();
        }
    }
    fn trigger_editor(&mut self, ui: &mut egui::Ui, name: &str, page: &str) -> bool {
        let label = |kind: &str| match kind {
            "app_open" => tr("Ouverture d’application"),
            "app_close" => tr("Fermeture d’application"),
            "clock" => tr("Heure fixe"),
            "timer" => tr("Minuteur"),
            "audio_connect" => tr("Branchement audio"),
            "plugin_state" => tr("Quand un état de plugin change"),
            _ => tr("Débranchement audio"),
        };
        dialog::row(ui, tr("Quand"), "", |ui| {
            egui::ComboBox::from_id_salt("automatic_trigger_kind")
                .selected_text(label(&self.trigger_kind))
                .width(240.0)
                .show_ui(ui, |ui| {
                    for kind in [
                        "app_open",
                        "app_close",
                        "clock",
                        "timer",
                        "audio_connect",
                        "audio_disconnect",
                        "plugin_state",
                    ] {
                        ui.selectable_value(&mut self.trigger_kind, kind.into(), label(kind));
                    }
                });
        });
        let value = |ui: &mut egui::Ui, title: &str, value: &mut String| {
            dialog::row(ui, title, "", |ui| {
                dialog::field(ui, egui::TextEdit::singleline(value).desired_width(218.0));
            });
        };
        match self.trigger_kind.as_str() {
            "timer" => dialog::row(ui, tr("Toutes les (minutes)"), "", |ui| {
                ui.add(egui::DragValue::new(&mut self.trigger_minutes).range(1..=1440));
            }),
            "clock" => {
                value(ui, tr("Heure HH:MM"), &mut self.trigger_value);
                dialog::row(ui, tr("Jours (aucun = tous) :"), "", |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let days = [
                        tr("Dim"),
                        tr("Lun"),
                        tr("Mar"),
                        tr("Mer"),
                        tr("Jeu"),
                        tr("Ven"),
                        tr("Sam"),
                    ];
                    // De droite à gauche : la semaine se lit de lundi à dimanche.
                    for day in [0u8, 6, 5, 4, 3, 2, 1] {
                        let chosen = self.trigger_days.contains(&day);
                        if ui.selectable_label(chosen, days[day as usize]).clicked() {
                            if chosen {
                                self.trigger_days.retain(|&other| other != day);
                            } else {
                                self.trigger_days.push(day);
                            }
                        }
                    }
                });
            }
            "plugin_state" => dialog::hint(
                ui,
                tr("S’abonne aux états de plugins utilisés dans les blocs « Si… sinon » de la touche."),
            ),
            kind => {
                let audio = kind.starts_with("audio_");
                let title = if audio { tr("Nom contient") } else { tr("Nom .exe") };
                value(ui, title, &mut self.trigger_value);
                if audio {
                    let label = tr("Périphérique d’entrée (microphone)");
                    dialog::switch(ui, &mut self.trigger_input, label, "");
                }
            }
        }
        let number = format!("{:02}", self.selected + 1);
        let add = trf(
            "Ajouter → touche {key} (profil et page actuels)",
            &[("key", &number)],
        );
        if !ui.add(theme::primary(add)).clicked() {
            return false;
        }
        let plugin = self.trigger_kind == "plugin_state";
        let trigger = crate::desktop::Trigger {
            profile: name.into(),
            page: page.into(),
            key: self.selected,
            keys: String::new(),
            kind: self.trigger_kind.clone(),
            value: if plugin {
                String::new()
            } else {
                self.trigger_value.clone()
            },
            days: if plugin {
                Vec::new()
            } else {
                self.trigger_days.clone()
            },
            minutes: if plugin { 0 } else { self.trigger_minutes },
            input: !plugin && self.trigger_input,
            legacy_ha: None,
        };
        if let Err(e) = trigger.validate() {
            self.fail(trf("Déclencheur : {e}", &[("e", &e)]));
        } else if self.preferences.triggers.len() >= 256 {
            self.fail(tr("256 déclencheurs maximum").into());
        } else {
            self.preferences.triggers.push(trigger);
            return true;
        }
        false
    }
    fn trigger_list(&mut self, ui: &mut egui::Ui) -> bool {
        let mut remove = None;
        for (i, trigger) in self.preferences.triggers.iter().enumerate() {
            if trigger.kind == "hotkey" {
                continue;
            }
            let page = if trigger.page.is_empty() {
                tr("Accueil")
            } else {
                &trigger.page
            };
            let target = trf(
                "{profile} / {page} / touche {key}",
                &[
                    ("profile", &trigger.profile),
                    ("page", &page),
                    ("key", &format!("{:02}", trigger.key + 1)),
                ],
            );
            dialog::row(ui, &trigger.description(), &target, |ui| {
                if ui
                    .add(iconset::button(ui.ctx(), Ico::Delete, tr("Supprimer")))
                    .clicked()
                {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            self.preferences.triggers.remove(i);
        }
        remove.is_some()
    }

    fn obs_page(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        dialog::group(
            ui,
            Ico::Broadcast,
            tr("OBS Studio (WebSocket local)"),
            |ui| {
                dialog::hint(ui, tr("Dans OBS : Outils → Paramètres du serveur WebSocket. Recopie ici le port et le mot de passe."));
                let obs = &mut self.config.obs;
                dialog::row(ui, tr("Adresse"), "", |ui| {
                    let edit = egui::TextEdit::singleline(&mut obs.host).desired_width(218.0);
                    changed |= dialog::field(ui, edit).changed();
                });
                dialog::row(ui, "Port", "", |ui| {
                    changed |= ui
                        .add(egui::DragValue::new(&mut obs.port).range(1..=65535))
                        .changed();
                });
                dialog::row(ui, tr("Mot de passe OBS"), "", |ui| {
                    let edit = egui::TextEdit::singleline(&mut obs.password)
                        .password(true)
                        .desired_width(218.0);
                    changed |= dialog::field(ui, edit).changed();
                });
                let status = crate::obs_monitor::snapshot().status;
                dialog::row(ui, &status, "", |ui| {
                    if ui.add(theme::primary(tr("Tester la connexion"))).clicked() {
                        crate::obs_monitor::update(&self.config.obs, true);
                    }
                });
            },
        );
        if changed {
            self.desktop_changed();
        }
    }

    fn help_page(&mut self, ui: &mut egui::Ui) {
        let mut diagnose = false;
        dialog::group(ui, Ico::Device, tr("Mon deck"), |ui| {
            dialog::row(
                ui,
                tr("Mon deck est mal reconnu, ou une touche ne répond pas"),
                tr("Vérifie le modèle, les écrans et les touches, pas à pas."),
                |ui| {
                    diagnose = ui
                        .add(theme::primary(tr("Lancer le diagnostic…")))
                        .clicked()
                },
            );
            dialog::row(
                ui,
                tr("Rapport périphérique"),
                tr("Détail technique de la dernière connexion du deck."),
                |ui| {
                    if ui.button(tr("Ouvrir")).clicked() {
                        self.show_device_report = true;
                    }
                },
            );
        });
        dialog::group(ui, Ico::Keyboard, tr("Diagnostic des touches"), |ui| {
            if dialog::switch(
                ui,
                &mut self.gate.inspect,
                tr("Sélectionner les touches sans exécuter d’action"),
                tr("Le mode actif est indiqué dans la barre supérieure."),
            )
            .changed()
            {
                self.pause_keys();
            }
        });
        dialog::group(
            ui,
            Ico::Diagnostic,
            tr("Diagnostic du clignotement"),
            |ui| {
                dialog::hint(ui, tr("Capture locale sans réseau, limitée à 90 s et 6 Mo. Survole l'aperçu puis les réglages avant d'arrêter."));
                let running = self
                    .flicker
                    .as_ref()
                    .is_some_and(|session| session.active());
                let text = if running {
                    tr("Arrêter le diagnostic")
                } else {
                    tr("Démarrer le diagnostic (90 s max)")
                };
                if ui.button(text).clicked() {
                    if let (true, Some(session)) = (running, &self.flicker) {
                        session.stop();
                    } else {
                        match crate::flicker_diagnostic::Session::start(&self.path) {
                            Ok(session) => {
                                self.flicker_path = Some(session.path.clone());
                                self.flicker = Some(session);
                            }
                            Err(e) => self
                                .fail(trf("Diagnostic indisponible : {error}", &[("error", &e)])),
                        }
                    }
                }
                if let Some(session) = &self.flicker {
                    let state = if session.active() {
                        tr("En cours")
                    } else {
                        tr("Arrêté")
                    };
                    ui.label(trf(
                        "{state} · pertes : {losses}",
                        &[("state", &state), ("losses", &session.dropped())],
                    ));
                }
                if let Some(path) = &self.flicker_path {
                    let display = path.to_string_lossy().into_owned();
                    dialog::hint(ui, &trf("Fichier : {display}", &[("display", &display)]));
                    if ui.button(tr("Copier le chemin du diagnostic")).clicked() {
                        ui.ctx().copy_text(display);
                    }
                }
            },
        );
        if diagnose {
            self.close_settings();
            self.open_diagnostic();
        }
    }

    fn about_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = theme::palette(&ctx);
        theme::card_frame(p)
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let logo = theme::logo_texture(&ctx);
                    ui.add(egui::Image::new((logo.id(), Vec2::splat(56.0))));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new("NovyDeck").font(theme::strong(20.0)));
                        ui.label(format!("Version : {}", env!("CARGO_PKG_VERSION")));
                        dialog::hint(
                            ui,
                            &format!("Compilation : {} ({})", about::HASH, about::DATE),
                        );
                    });
                });
            });
        ui.add_space(4.0);
        let legacy_audio = {
            let mut config = self.config.clone();
            let mut binds = self.preferences.library.binds.clone();
            config.migrate_focus_audio()
                + binds
                    .iter_mut()
                    .map(|bind| crate::model::migrate_focus_audio_key(&mut bind.key))
                    .sum::<usize>()
        };
        if legacy_audio > 0 {
            dialog::group(ui, Ico::Warning, tr("À vérifier"), |ui| {
                ui.colored_label(
                    p.warning,
                    trf(
                        "{legacy_audio} action(s) utilisent l’ancien module FocusAudio.exe.",
                        &[("legacy_audio", &legacy_audio)],
                    ),
                );
                if ui.button(tr("Convertir en blocs natifs « Volume d’une application »")).on_hover_text(tr("Sauvegarde config.json et preferences.json à côté avant la conversion. Titres, icônes et couleurs restent inchangés.")).clicked() {
                    self.migrate_focus_audio_now();
                }
            });
        }
        dialog::group(ui, Ico::Install, tr("Mises à jour"), |ui| {
            let ready = self.update_rx.is_none() && self.update_confirm.is_none();
            let check = egui::Button::new(tr("Vérifier les mises à jour"));
            if ui.add_enabled(ready, check).clicked() {
                self.start_update_check(&ctx, false);
            }
            update_ui::status(ui, self);
            if self.update_result.as_ref().is_some_and(Result::is_err)
                && ui.add(theme::ghost_button(tr("Réessayer"))).clicked()
            {
                self.start_update_check(&ctx, false);
            }
            if let Some(Ok(crate::app_update::Status::New(latest))) = &self.update_result {
                ui.label(trf(
                    "Nouvelle version {version} disponible",
                    &[("version", &latest.version)],
                ));
                if ui.add(theme::primary(tr("Voir la mise à jour"))).clicked() {
                    self.startup_offer = Some(latest.clone());
                    self.show_about = false;
                }
            }
        });
        dialog::group(ui, Ico::Info, tr("Aide"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Ouvrir la page GitHub")).clicked() {
                    ctx.open_url(egui::OpenUrl::new_tab(
                        "https://github.com/HatiFlash/NovyDeck",
                    ));
                }
                about::hardware_report_button(ui, self);
                if ui.button(tr("Copier ces informations")).clicked() {
                    ctx.copy_text(about::information());
                }
            });
        });
        dialog::hint(
            ui,
            tr("Icônes d'interface : IconPark (ByteDance), licence Apache 2.0."),
        );
        egui::CollapsingHeader::new(tr("Licence IconPark (Apache 2.0)")).show(ui, |ui| {
            ui.label(RichText::new(iconset::LICENSE).monospace().size(11.0));
        });
    }

    fn assistant_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, (ico, label)) in [
                (Ico::Brain, tr("IA locale (sur ce PC)")),
                (Ico::Connection, tr("IA connectée (Claude, ChatGPT…)")),
            ]
            .into_iter()
            .enumerate()
            {
                if iconset::tab(ui, self.assistant_tab == i as u8, ico, label).clicked() {
                    self.assistant_tab = i as u8;
                }
            }
        });
        ui.add_space(4.0);
        motion::fade(
            ui,
            "assistant_tab",
            self.assistant_tab,
            0.15,
            self.animations(),
        );
        if self.assistant_tab == 0 {
            let p = theme::palette(ui.ctx());
            let title = tr("IA locale de l'assistant (facultative)");
            dialog::group(ui, Ico::Brain, title, |ui| self.local_ai_settings(ui, &p));
        } else {
            self.connected_ai_page(ui);
        }
    }
    fn connected_ai_page(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        let mut enabled = self.assistant.as_ref().is_some_and(|s| s.enabled());
        let title = tr("Prépare tes macros avec ton IA connectée.");
        dialog::group(ui, Ico::Connection, title, |ui| {
            let label = if enabled {
                tr("IA connectée activée")
            } else {
                tr("IA connectée désactivée")
            };
            let help = tr("Ton assistant peut lire les profils et proposer des actions. Les changements et les exécutions réelles attendent toujours ta validation ici.");
            if dialog::switch(ui, &mut enabled, label, help).changed() {
                self.set_connected_ai(enabled);
            }
            if self.assistant.is_none() {
                ui.colored_label(p.danger, tr("Le connecteur local n’a pas pu démarrer."));
            }
        });
        self.ai_clients(ui);
        dialog::group(
            ui,
            Ico::Edit,
            tr("Décris l’automatisation souhaitée"),
            |ui| {
                let edit = egui::TextEdit::multiline(&mut self.assistant_request)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text(dialog::example(ui, tr("Ex. : basculer entre mon casque et mes enceintes, avec une icône pour chaque état.")));
                dialog::field(ui, edit);
                let target = trf(
                    "Destination : {profile} · touche {key}",
                    &[
                        ("profile", &self.config.profiles[self.config.active].name),
                        ("key", &format!("{:02}", self.selected + 1)),
                    ],
                );
                dialog::hint(ui, &target);
                dialog::footer(ui, |ui| {
                    let ready = !self.assistant_request.trim().is_empty();
                    let copy = egui::Button::new(tr("Copier la demande pour mon IA"));
                    if ui.add_enabled(ready, copy).clicked() {
                        ui.ctx().copy_text(self.automation_prompt());
                        self.log(
                            tr("Demande copiée. Colle-la dans ton IA connectée au MCP NovyDeck.")
                                .into(),
                        );
                    }
                });
                dialog::hint(ui, tr("Ton IA doit être connectée au MCP. Elle proposera les blocs ici ; tu pourras les valider puis les modifier dans l’Atelier. Aucun modèle local ni appel d’IA n’est lancé par ce champ."));
            },
        );
        egui::CollapsingHeader::new(tr("ChatGPT web / clients HTTP")).show(ui, |ui| {
            dialog::hint(ui, tr("1. Ouvre la documentation du tunnel. 2. Copie le chemin du connecteur stdio à fournir au tunnel. 3. Dans ChatGPT : Plugins, Ajouter un serveur MCP, puis Tunnel. Disponibilité à vérifier selon ton compte. Le port HTTP reste local."));
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Ouvrir la page du tunnel")).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://developers.openai.com/api/docs/guides/secure-mcp-tunnels",
                    ));
                }
                if ui.button(tr("Copier la commande stdio")).clicked() {
                    let exe = self.path.with_file_name("novydeck-mcp.exe");
                    ui.ctx().copy_text(exe.to_string_lossy().into_owned());
                }
            });
            dialog::hint(ui, tr("Le mode HTTP reste local au PC. Un tunnel ou un proxy compatible est nécessaire pour un service IA distant."));
            ui.horizontal_wrapped(|ui| {
                let running = self.http_child.is_some();
                let text = if running { tr("Arrêter HTTP") } else { tr("Démarrer HTTP") };
                if ui.add_enabled(enabled, egui::Button::new(text)).clicked() {
                    if running {
                        self.stop_http();
                    } else {
                        self.start_http();
                    }
                }
                if !running {
                    return;
                }
                if ui.button(tr("Copier l’adresse")).clicked() {
                    ui.ctx().copy_text("http://127.0.0.1:9846/mcp".into());
                }
                if ui.button(tr("Copier la clé HTTP")).clicked() {
                    match std::fs::read_to_string(self.path.with_file_name("mcp-http-token.txt")) {
                        Ok(token) => {
                            ui.ctx().copy_text(token.trim().into());
                            self.log(tr("Clé HTTP copiée. Utilise-la uniquement dans ton client MCP.").into());
                        }
                        Err(_) => self.fail(tr("La clé n’est pas encore prête. Réessaie dans un instant.").into()),
                    }
                }
            });
            if ui.button(tr("Copier la configuration MCP")).clicked() {
                let exe = self.path.with_file_name("novydeck-mcp.exe");
                let config = serde_json::json!({"mcpServers":{"novydeck":{"command":exe.to_string_lossy(),"args":[]}}});
                ui.ctx()
                    .copy_text(serde_json::to_string_pretty(&config).unwrap());
                self.log(tr("Configuration MCP copiée.").into());
            }
            dialog::hint(ui, tr("Le guide MCP fourni avec l’application détaille la connexion à ChatGPT et aux autres clients."));
        });
    }
    pub(super) fn set_connected_ai(&mut self, enabled: bool) {
        if let Some(server) = &self.assistant {
            server.set_enabled(enabled);
        }
        if !enabled {
            self.stop_http();
            self.proposals.reject_all();
            self.assistant_cache.clear();
            self.workshop_chat.awaiting = None;
        }
        self.preferences.allow_connected_ai = enabled;
        self.save_preferences();
        self.log(
            if enabled {
                tr("Connecteur MCP activé.")
            } else {
                tr("Connecteur MCP désactivé.")
            }
            .into(),
        );
    }

    /// Le choix « sans secrets » se fait au moment d'exporter, pas dans un menu.
    pub(super) fn export_window(&mut self, ctx: &egui::Context) {
        if !self.show_export {
            return;
        }
        let (mut open, mut export) = (true, false);
        theme::fixed_window(tr("Exporter les profils"))
            .open(&mut open)
            .default_width(440.0)
            .show(ctx, |ui| {
                dialog::intro(
                    ui,
                    tr("Enregistre tous tes profils dans un fichier, pour les garder ou les reprendre sur un autre PC."),
                );
                dialog::switch(
                    ui,
                    &mut self.export_without_secrets,
                    tr("Exporter sans secrets"),
                    tr("Retire le mot de passe OBS et les réglages des plugins du fichier exporté."),
                );
                dialog::footer(ui, |ui| {
                    export = ui.add(theme::primary(tr("Choisir où l’enregistrer…"))).clicked();
                    if ui.button(tr("Annuler")).clicked() {
                        self.show_export = false;
                    }
                });
            });
        if export {
            self.export();
        }
        self.show_export &= open && !export;
    }
}
