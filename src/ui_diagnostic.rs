//! Diagnostic guidé d'un deck : modèle, écrans, touches, puis bilan à envoyer sur GitHub.
use super::*;
use crate::devices::{fix, test_assistant::Session, DeckFix, DeviceModel, HidInfo, MODELS};
use crate::hardware_report::Diagnosis;
use egui::{Align, Layout};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Step {
    #[default]
    Model,
    Screens,
    Keys,
    Summary,
}
const STEPS: [Step; 4] = [Step::Model, Step::Screens, Step::Keys, Step::Summary];

#[derive(Default)]
pub(super) struct Diagnostic {
    pub step: Step,
    /// Appareils USB qui peuvent être le deck.
    pub usb: Vec<HidInfo>,
    device: Option<(u16, u16)>,
    /// Modèle choisi dans la liste ; vide : pas encore, ou absent de la liste.
    pub model: String,
    unlisted: bool,
    /// Marque et modèle d'un deck absent de la liste.
    custom: String,
    filter: String,
    problem: String,
    blank: bool,
    solved: Option<bool>,
}
fn by_id(id: &str) -> Option<&'static DeviceModel> {
    MODELS.iter().find(|model| model.id == id)
}
fn catalogued(usb: (u16, u16)) -> Option<&'static DeviceModel> {
    MODELS.iter().find(|model| (model.vid, model.pid) == usb)
}
fn usb_name(info: &HidInfo) -> String {
    let name = info
        .product
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .or(info.manufacturer.as_deref())
        .unwrap_or(tr("Appareil sans nom"));
    format!("{name} ({:04X}:{:04X})", info.vid, info.pid)
}
fn hid_devices() -> Vec<HidInfo> {
    let Ok(api) = hidapi::HidApi::new() else {
        return Vec::new();
    };
    let list: Vec<_> = api
        .device_list()
        .map(|d| HidInfo {
            vid: d.vendor_id(),
            pid: d.product_id(),
            usage_page: d.usage_page(),
            usage: d.usage(),
            interface: d.interface_number(),
            product: d.product_string().map(str::to_owned),
            manufacturer: d.manufacturer_string().map(str::to_owned),
            path: String::new(),
        })
        .collect();
    fix::candidates(&list)
}
/// Liste complète des modèles, avec recherche. `other` ajoute « absent de la liste ».
pub(super) fn model_combo(
    ui: &mut egui::Ui,
    id: &str,
    current: &str,
    filter: &mut String,
    other: bool,
) -> Option<Option<&'static DeviceModel>> {
    let mut chosen = None;
    egui::ComboBox::from_id_salt(id)
        .selected_text(current)
        .width(320.0)
        .height(320.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            theme::search_field(ui, filter, tr("Rechercher un modèle…"));
            let wanted = filter.trim().to_lowercase();
            let mut models: Vec<_> = MODELS
                .iter()
                .filter(|model| {
                    let name = model.name.to_lowercase();
                    wanted.split_whitespace().all(|word| name.contains(word))
                })
                .collect();
            models.sort_by_key(|model| (!model.is_d6(), model.name));
            if other
                && ui
                    .selectable_label(false, tr("Mon modèle n’est pas dans la liste"))
                    .clicked()
            {
                chosen = Some(None);
            }
            for model in models {
                if ui
                    .selectable_label(current == model.name, model.name)
                    .clicked()
                {
                    chosen = Some(Some(model));
                }
            }
            if chosen.is_some() {
                filter.clear();
                ui.memory_mut(|memory| memory.close_popup());
            }
        });
    chosen
}
fn note(ui: &mut egui::Ui, text: &str) {
    let p = theme::palette(ui.ctx());
    ui.add(egui::Label::new(RichText::new(text).color(p.text_secondary)).wrap());
}

impl App {
    pub(super) fn open_diagnostic(&mut self) {
        self.show_hardware_test = true;
        self.diagnostic = Diagnostic::default();
        self.refresh_diagnostic_devices(if cfg!(test) {
            Vec::new()
        } else {
            hid_devices()
        });
        if let Some(model) = self.device_model.as_ref().and_then(|grid| grid.model) {
            self.diagnostic.model = model.id.into();
        } else if let Some(fix) = self
            .preferences
            .deck_fixes
            .iter()
            .find(|fix| Some((fix.vid, fix.pid)) == self.diagnostic.device)
        {
            self.diagnostic.model = fix.model.clone();
        }
    }
    pub(super) fn refresh_diagnostic_devices(&mut self, usb: Vec<HidInfo>) {
        self.diagnostic.device = self
            .device_usb
            .filter(|_| self.device_model.is_some())
            .or_else(|| usb.first().map(|info| (info.vid, info.pid)));
        self.diagnostic.usb = usb;
    }
    /// Correction actuelle du deck examiné.
    pub(super) fn deck_fix(&self) -> DeckFix {
        let Some((vid, pid)) = self.diagnostic.device else {
            return DeckFix::default();
        };
        self.preferences
            .deck_fixes
            .iter()
            .find(|fix| (fix.vid, fix.pid) == (vid, pid))
            .cloned()
            .unwrap_or(DeckFix {
                vid,
                pid,
                ..DeckFix::default()
            })
    }
    /// Enregistre la correction et l'applique tout de suite au deck.
    pub(super) fn save_deck_fix(&mut self, fix: DeckFix) {
        let fixes = &mut self.preferences.deck_fixes;
        fixes.retain(|known| (known.vid, known.pid) != (fix.vid, fix.pid));
        if !fix.is_empty() {
            fixes.push(fix);
        }
        self.save_preferences();
        self.send_deck_fixes();
    }
    pub(super) fn send_deck_fixes(&self) {
        let fixes = self.preferences.deck_fixes.clone();
        let _ = self.device.send(Command::Fixes(fixes));
    }
    /// Pilote le deck examiné comme le modèle choisi.
    pub(super) fn use_chosen_model(&mut self) {
        let Some(usb) = self.diagnostic.device else {
            return;
        };
        let automatic = catalogued(usb).is_some_and(|model| model.id == self.diagnostic.model);
        let fix = DeckFix {
            vid: usb.0,
            pid: usb.1,
            model: if automatic {
                String::new()
            } else {
                self.diagnostic.model.clone()
            },
            ..DeckFix::default()
        };
        self.stop_hardware_test();
        self.hardware_test = None;
        self.save_deck_fix(fix);
        self.connect();
    }
    fn start_hardware_test(&mut self) {
        self.close_folder_overlay();
        self.engine.stop();
        self.hardware_test_prior_enabled = self.gate.enabled;
        self.gate.enabled = false;
        self.cancel_app_holds();
        self.long_press.clear();
        let grid = self.grid();
        self.hardware_test = Some(match grid.model {
            Some(model) => Session::for_model(model),
            None => Session::new(grid.keys, grid.cols),
        });
        self.diagnostic.blank = false;
        self.diagnostic.solved = None;
        self.cancel_boot();
        if self.device.send(Command::TestStart).is_err() {
            self.fail(tr("Service HID arrêté").into());
            if let Some(test) = &mut self.hardware_test {
                test.active = false;
            }
        }
    }
    fn stop_hardware_test(&mut self) {
        if let Some(test) = self.hardware_test.as_mut().filter(|test| test.active) {
            test.active = false;
            self.gate.enabled = self.hardware_test_prior_enabled;
            let _ = self.device.send(Command::TestStop);
        }
    }
    pub(super) fn close_diagnostic(&mut self) {
        self.stop_hardware_test();
        self.show_hardware_test = false;
    }
    fn test_running(&self) -> bool {
        self.hardware_test.as_ref().is_some_and(|test| test.active)
    }
    /// Un appui manuel (passer, associer) peut terminer le test.
    fn after_manual_step(&mut self) {
        if self.hardware_test.as_ref().is_some_and(Session::finished) {
            let _ = self.device.send(Command::TestBrightness);
        }
    }
    pub(super) fn diagnosis(&self) -> Diagnosis {
        let state = &self.diagnostic;
        let fix = self.deck_fix();
        let none = || "aucun".to_string();
        let mut findings = Vec::new();
        let badge = |index: usize| {
            self.shown_model()
                .map_or_else(|| (index + 1).to_string(), |model| model.badge(index))
        };
        if state.blank {
            findings.push("Écrans : rien ne s'affiche".into());
        }
        if let Some(test) = &self.hardware_test {
            if test.orientation == Some(true) {
                findings.push("Écrans : images à l'endroit".into());
            }
            findings.push(format!(
                "Touches et commandes : {} sur {} essayées, {} au mauvais endroit, {} sans réponse",
                test.next,
                test.keys,
                test.mismatches.len(),
                test.silent.len()
            ));
            if !test.silent.is_empty() {
                let list: Vec<_> = test.silent.iter().map(|&index| badge(index)).collect();
                findings.push(format!("Sans réponse : {}", list.join(", ")));
            }
            for (expected, got) in test.mismatches.iter().take(20) {
                findings.push(format!("{} répond comme {}", badge(*expected), badge(*got)));
            }
        } else {
            findings.push("Test des touches non fait".into());
        }
        Diagnosis {
            chosen: by_id(&state.model)
                .map(|model| model.name.to_string())
                .or_else(|| {
                    Some(state.custom.trim().to_string()).filter(|custom| !custom.is_empty())
                })
                .unwrap_or_else(none),
            detected: state
                .device
                .and_then(catalogued)
                .map_or_else(none, |model| model.name.into()),
            usb: state
                .usb
                .iter()
                .find(|info| Some((info.vid, info.pid)) == state.device)
                .map(usb_name)
                .or_else(|| {
                    state
                        .device
                        .map(|(vid, pid)| format!("{vid:04X}:{pid:04X}"))
                })
                .unwrap_or_else(none),
            solved: state.solved == Some(true),
            problem: state.problem.clone(),
            findings,
            fix: if fix.is_empty() {
                "aucune".into()
            } else {
                serde_json::to_string(&fix).unwrap_or_default()
            },
            test: self
                .hardware_test
                .as_ref()
                .map_or_else(|| "Test non lancé.\n".into(), Session::result),
        }
    }
    pub(super) fn diagnostic_window(&mut self, ctx: &egui::Context) {
        if !self.show_hardware_test || self.hardware_report.is_some() {
            return;
        }
        let mut open = true;
        let mut finish = false;
        theme::fixed_window(tr("Diagnostic de mon deck"))
            .open(&mut open)
            .default_width(640.0)
            .show(ctx, |ui| {
                ui.set_min_width(620.0);
                let p = theme::palette(ui.ctx());
                ui.horizontal(|ui| {
                    for (index, step) in STEPS.into_iter().enumerate() {
                        let name = match step {
                            Step::Model => tr("Modèle"),
                            Step::Screens => tr("Écrans"),
                            Step::Keys => tr("Touches"),
                            Step::Summary => tr("Bilan"),
                        };
                        let current = step == self.diagnostic.step;
                        let text =
                            RichText::new(format!("{}. {name}", index + 1)).color(if current {
                                p.on_accent
                            } else {
                                p.text_secondary
                            });
                        if ui
                            .add(
                                egui::Button::new(text)
                                    .fill(if current { p.accent } else { p.raised })
                                    .corner_radius(14),
                            )
                            .clicked()
                        {
                            self.diagnostic.step = step;
                        }
                    }
                });
                ui.add_space(10.0);
                egui::ScrollArea::vertical()
                    .max_height(400.0)
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width() - 12.0);
                        match self.diagnostic.step {
                            Step::Model => self.diagnostic_model(ui),
                            Step::Screens => self.diagnostic_screens(ui),
                            Step::Keys => self.diagnostic_keys(ui),
                            Step::Summary => self.diagnostic_summary(ui),
                        }
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let at = STEPS
                        .iter()
                        .position(|step| *step == self.diagnostic.step)
                        .unwrap_or(0);
                    if at > 0 && ui.button(tr("Précédent")).clicked() {
                        self.diagnostic.step = STEPS[at - 1];
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(next) = STEPS.get(at + 1) {
                            if ui.add(theme::primary(tr("Continuer"))).clicked() {
                                self.diagnostic.step = *next;
                            }
                        } else if ui.button(tr("Terminer")).clicked() {
                            finish = true;
                        }
                    });
                });
            });
        if finish || !open {
            self.close_diagnostic();
        }
    }
    fn diagnostic_model(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        theme::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let detected = self.diagnostic.device.and_then(catalogued);
            ui.label(
                RichText::new(match detected {
                    Some(model) => trf("Détecté : {model}", &[("model", &model.name)]),
                    None => tr("Aucun deck reconnu automatiquement").into(),
                })
                .strong()
                .color(p.ink),
            );
            let color = if self.gate.connected {
                GREEN
            } else {
                theme::WARNING
            };
            theme::status_badge(ui, &self.status, color);
            note(
                ui,
                tr("Ferme d’abord Elgato Stream Deck, Stream Dock et FIFINE Control Deck, y compris leur icône près de l’horloge."),
            );
        });
        ui.add_space(8.0);
        ui.label(RichText::new(tr("Quel est ton deck ?")).strong());
        let current = by_id(&self.diagnostic.model).map_or_else(
            || {
                if self.diagnostic.unlisted {
                    tr("Mon modèle n’est pas dans la liste")
                } else {
                    tr("Choisir un modèle…")
                }
            },
            |model| model.name,
        );
        if let Some(model) = model_combo(
            ui,
            "diagnostic_model",
            current,
            &mut self.diagnostic.filter,
            true,
        ) {
            self.diagnostic.unlisted = model.is_none();
            self.diagnostic.model = model.map(|model| model.id.into()).unwrap_or_default();
        }
        if self.diagnostic.unlisted {
            ui.add(
                egui::TextEdit::singleline(&mut self.diagnostic.custom)
                    .hint_text(tr("Marque et modèle exact"))
                    .desired_width(320.0),
            );
            note(
                ui,
                tr("Tu peux aussi choisir le modèle le plus proche dans la liste : beaucoup de marques vendent le même deck sous un autre nom."),
            );
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Appareil USB")).strong());
            if ui.button(tr("Actualiser")).clicked() {
                self.refresh_diagnostic_devices(hid_devices());
            }
        });
        if self.diagnostic.usb.is_empty() {
            note(
                ui,
                tr("Aucun appareil USB ne ressemble à un deck. Essaie un autre câble (certains ne font que charger), branche-le directement sur le PC, puis actualise."),
            );
        }
        for info in self.diagnostic.usb.clone().iter().take(12) {
            let usb = (info.vid, info.pid);
            ui.radio_value(&mut self.diagnostic.device, Some(usb), usb_name(info));
        }
        ui.add_space(8.0);
        let opened = self
            .device_model
            .as_ref()
            .and_then(|grid| grid.model)
            .filter(|_| self.device_usb == self.diagnostic.device);
        let chosen = by_id(&self.diagnostic.model);
        if let Some(chosen) = chosen.filter(|chosen| opened.is_none_or(|open| open.id != chosen.id))
        {
            note(
                ui,
                tr("NovyDeck enverra les commandes de ce modèle à l’appareil sélectionné : vérifie que c’est bien ton deck."),
            );
            let ready = self.diagnostic.device.is_some();
            let text = trf("Essayer comme {model}", &[("model", &chosen.name)]);
            if ui.add_enabled(ready, theme::primary(text)).clicked() {
                self.use_chosen_model();
            }
        }
        if !self.deck_fix().is_empty()
            && ui
                .button(tr("Effacer les corrections de ce deck"))
                .clicked()
        {
            let (vid, pid) = self.diagnostic.device.unwrap_or_default();
            self.save_deck_fix(DeckFix {
                vid,
                pid,
                ..DeckFix::default()
            });
            self.connect();
        }
    }
    /// Lance le test s'il ne l'est pas ; renvoie vrai quand il est en cours.
    fn diagnostic_start(&mut self, ui: &mut egui::Ui) -> bool {
        if !self.gate.connected {
            note(
                ui,
                tr("NovyDeck n’arrive pas à ouvrir le deck. Choisis ton modèle à l’étape 1, ou va au bilan pour envoyer le problème."),
            );
            return false;
        }
        if self.test_running() {
            return true;
        }
        note(
            ui,
            tr("Le test affiche un numéro sur chaque touche et met tes actions en pause. Tout est rétabli à la fin."),
        );
        let text = if self.hardware_test.is_some() {
            tr("Refaire le test")
        } else {
            tr("Lancer le test")
        };
        if ui.add(theme::primary(text)).clicked() {
            self.start_hardware_test();
        }
        false
    }
    fn diagnostic_screens(&mut self, ui: &mut egui::Ui) {
        if self.shown_model().is_some_and(|m| m.displays() == 0) {
            note(
                ui,
                tr("Ce deck n’a pas d’écran : passe à l’étape suivante."),
            );
            return;
        }
        if !self.diagnostic_start(ui) {
            return;
        }
        ui.label(
            RichText::new(tr("Comment vois-tu les numéros sur le deck ?"))
                .size(16.0)
                .strong(),
        );
        let mut seen = None;
        for (text, value) in [
            (tr("À l’endroit"), Some((0, false))),
            (tr("Tournés d’un quart de tour à droite"), Some((90, false))),
            (tr("À l’envers"), Some((180, false))),
            (
                tr("Tournés d’un quart de tour à gauche"),
                Some((270, false)),
            ),
            (tr("En miroir"), Some((0, true))),
            (tr("Rien ne s’affiche, ou l’image est cassée"), None),
        ] {
            let upright = self
                .hardware_test
                .as_ref()
                .is_some_and(|test| test.orientation == Some(true));
            let selected = match value {
                Some((0, false)) => upright,
                None => self.diagnostic.blank,
                _ => false,
            };
            if ui.radio(selected, text).clicked() {
                seen = Some(value);
            }
        }
        match seen {
            Some(Some((turned, mirrored))) => {
                self.diagnostic.blank = false;
                let upright = turned == 0 && !mirrored;
                if let Some(test) = &mut self.hardware_test {
                    test.orientation = upright.then_some(true);
                }
                if !upright {
                    let mut fix = self.deck_fix();
                    fix.learn_view(turned, mirrored);
                    self.save_deck_fix(fix);
                    self.notice = tr("Images corrigées : regarde de nouveau ton deck.").into();
                }
            }
            Some(None) => {
                self.diagnostic.blank = true;
                if let Some(test) = &mut self.hardware_test {
                    test.orientation = Some(false);
                }
            }
            None => {}
        }
        if self.diagnostic.blank {
            note(
                ui,
                tr("Le modèle choisi ne correspond sans doute pas au tien. Reviens à l’étape 1 pour en essayer un proche, ou continue : le bilan le signalera."),
            );
        }
    }
    fn diagnostic_keys(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        let running = self.diagnostic_start(ui);
        let expected = self
            .hardware_test
            .as_ref()
            .and_then(Session::expected)
            .map(|index| self.input_name(index));
        let Some(test) = &mut self.hardware_test else {
            return;
        };
        ui.add(
            egui::ProgressBar::new(test.next as f32 / test.keys.max(1) as f32).text(trf(
                "{done} sur {total}",
                &[("done", &test.next), ("total", &test.keys)],
            )),
        );
        let (mut manual, mut learned) = (false, None);
        if let Some(name) = expected.filter(|_| running) {
            ui.add_space(6.0);
            ui.label(
                RichText::new(trf("À toi : {input}", &[("input", &name)]))
                    .size(18.0)
                    .strong(),
            );
            if test.unknown.is_some() {
                note(
                    ui,
                    tr("Le deck a envoyé un code que NovyDeck ne connaît pas."),
                );
                ui.horizontal(|ui| {
                    let text = trf("C’était bien {input}", &[("input", &name)]);
                    if ui.add(theme::primary(text)).clicked() {
                        learned = test.accept_unknown();
                        manual = true;
                    }
                    if ui.button(tr("Non, ignorer")).clicked() {
                        test.unknown = None;
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui.button(tr("Elle ne répond pas")).clicked() {
                    test.skip();
                    manual = true;
                }
            });
        }
        if !test.mismatches.is_empty() {
            ui.colored_label(
                p.warning,
                trf(
                    "{count} touche(s) ont répondu à la place d’une autre.",
                    &[("count", &test.mismatches.len())],
                ),
            );
        }
        if !test.silent.is_empty() {
            ui.colored_label(
                p.warning,
                trf(
                    "{count} touche(s) sans réponse.",
                    &[("count", &test.silent.len())],
                ),
            );
        }
        let swaps = test.swaps();
        if test.finished() && test.passed() {
            ui.colored_label(
                p.success,
                tr("Toutes les touches répondent au bon endroit."),
            );
        }
        if let Some((raw, index)) = learned {
            let mut fix = self.deck_fix();
            fix.codes.retain(|(known, _)| *known != raw);
            fix.codes.push((raw, index));
            self.save_deck_fix(fix);
        }
        if manual {
            self.after_manual_step();
        }
        if let Some(swaps) = swaps {
            note(
                ui,
                tr("Les touches sont mélangées, et NovyDeck sait les remettre dans l’ordre."),
            );
            if ui
                .add(theme::primary(tr("Corriger, puis revérifier")))
                .clicked()
            {
                self.stop_hardware_test();
                let mut fix = self.deck_fix();
                fix.learn(&swaps);
                self.save_deck_fix(fix);
                self.start_hardware_test();
            }
        }
        if running && ui.button(tr("Arrêter le test")).clicked() {
            self.stop_hardware_test();
        }
    }
    fn diagnostic_summary(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        let passed = self.hardware_test.as_ref().is_some_and(Session::passed)
            && !self.diagnostic.blank
            && self.gate.connected;
        let corrected = !self.deck_fix().is_empty();
        theme::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (text, color) = match (passed, corrected) {
                (true, true) => (tr("Ton deck marche avec les corrections trouvées."), p.success),
                (true, false) => (tr("Ton deck répond correctement."), p.success),
                (false, _) if self.hardware_test.is_none() => {
                    (tr("Le test des touches n’a pas encore été fait."), p.warning)
                }
                _ => (tr("Il reste un problème."), p.warning),
            };
            ui.label(RichText::new(text).strong().color(color));
            if corrected {
                note(
                    ui,
                    tr("Les corrections sont enregistrées sur ce PC. Les envoyer permet de les ajouter à NovyDeck pour tout le monde."),
                );
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(tr("Et de ton côté ?")).strong());
        ui.horizontal(|ui| {
            let solved = self.diagnostic.solved.unwrap_or(passed);
            if ui.radio(solved, tr("C’est réglé")).clicked() {
                self.diagnostic.solved = Some(true);
            }
            if ui.radio(!solved, tr("Ce n’est pas réglé")).clicked() {
                self.diagnostic.solved = Some(false);
            }
        });
        ui.label(tr("Décris ce que tu vois (facultatif)"));
        ui.add(
            egui::TextEdit::multiline(&mut self.diagnostic.problem)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(6.0);
        note(
            ui,
            tr("NovyDeck prépare une demande GitHub déjà remplie : modèle, appareil détecté, résultat du test et corrections. Tu la relis avant de l’envoyer avec ton compte ; rien ne part tout seul."),
        );
        if ui
            .add(theme::primary(tr("Préparer la demande GitHub")))
            .clicked()
        {
            self.diagnostic.solved = Some(self.diagnostic.solved.unwrap_or(passed));
            self.stop_hardware_test();
            self.open_hardware_report();
        }
        ui.collapsing(tr("Détails techniques"), |ui| {
            let diagnosis = self.diagnosis();
            let text = format!("{}\n{}", diagnosis.findings.join("\n"), diagnosis.test);
            if ui.button(tr("Copier")).clicked() {
                ui.ctx().copy_text(text.clone());
            }
            ui.monospace(text);
        });
    }
}
