//! Diagnostic guidé d'un deck : modèle, écrans, touches, gestes, puis bilan à envoyer. Chaque
//! défaut constaté propose sa réparation, et chaque réponse complète le rapport.
use super::*;
use crate::devices::checkup::{
    knobs, Check, Checkup, Gesture, Outcome, Pattern, COLOURS, SCREENS, SIDES,
};
use crate::devices::{fix, test_assistant::Session, DeckFix, DeviceModel, HidInfo, MODELS};
use crate::hardware_report::Diagnosis;
use egui::{vec2, Align, Layout};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Step {
    #[default]
    Model,
    Screens,
    Keys,
    Gestures,
    Summary,
}
const STEPS: [Step; 5] = [
    Step::Model,
    Step::Screens,
    Step::Keys,
    Step::Gestures,
    Step::Summary,
];
/// Repos essayés après chaque image quand le deck les mélange, en millisecondes.
const PAUSES: [u8; 3] = [5, 15, 30];

/// Recherche du bon pilote, un modèle après l'autre.
pub(super) struct Finder {
    pub list: Vec<&'static DeviceModel>,
    pub at: usize,
    keys: u8,
    started: bool,
}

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
    pub checkup: Checkup,
    /// Contrôle affiché ; vide : le prochain qui n'est pas fait.
    pub focus: Option<Check>,
    /// Contrôle dont la mire ou l'écoute est déjà lancée.
    entered: Option<Check>,
    /// Taille d'image en cours de réglage.
    resizing: Option<u16>,
    /// Largeur et hauteur en cours de réglage pour la colonne d'écrans.
    resizing_sides: Option<(u16, u16)>,
    /// Geste reçu mais douteux : l'utilisateur confirme ou recommence.
    doubt: Option<Gesture>,
    /// Durée du débranchement, une fois le deck revenu.
    back: Option<u64>,
    /// Niveau envoyé au deck pendant le test des molettes, et quand.
    level: Option<(u8, Instant)>,
    pub finder: Option<Finder>,
    tried: Vec<String>,
    contact: String,
    /// Rapport relu avant l'envoi, figé à l'ouverture.
    preview: Option<String>,
    sending: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub sent: Option<Result<String, String>>,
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
/// Nom d'un contrôle à l'écran.
fn check_name(check: Check) -> &'static str {
    match check {
        Check::Link => tr("Connexion"),
        Check::Direction => tr("Sens des images"),
        Check::Size => tr("Taille des images"),
        Check::Colours => tr("Couleurs"),
        Check::Placement => tr("Place des images"),
        Check::Sides => tr("Écrans annexes"),
        Check::Brightness => tr("Luminosité"),
        Check::Motion => tr("Fluidité"),
        Check::Keys => tr("Touches et commandes"),
        Check::Knobs => tr("Molettes"),
        Check::Hold => tr("Appui long"),
        Check::Fast => tr("Appuis rapides"),
        Check::Together => tr("Deux touches à la fois"),
        Check::Stays => tr("Affichage stable"),
        Check::Replug => tr("Débranchement"),
    }
}
/// Étape où se fait un contrôle.
fn step_of(check: Check) -> Step {
    match check {
        Check::Link => Step::Model,
        Check::Keys => Step::Keys,
        check if SCREENS.contains(&check) => Step::Screens,
        _ => Step::Gestures,
    }
}
fn outcome_name(outcome: Option<Outcome>) -> &'static str {
    match outcome {
        Some(Outcome::Ok) => tr("Bon"),
        Some(Outcome::Fixed) => tr("Réparé"),
        Some(Outcome::Limit) => tr("Limite du deck"),
        Some(Outcome::Problem) => tr("Problème"),
        Some(Outcome::Skipped) => tr("Passé"),
        None => tr("À faire"),
    }
}
fn outcome_color(ui: &egui::Ui, outcome: Option<Outcome>) -> Color32 {
    let p = theme::palette(ui.ctx());
    match outcome {
        Some(Outcome::Ok | Outcome::Fixed) => p.success,
        Some(Outcome::Problem) => p.warning,
        Some(Outcome::Limit) => p.accent,
        _ => p.muted,
    }
}
/// Réponse proposée : un grand bouton sur toute la largeur.
fn answer(ui: &mut egui::Ui, text: &str, good: bool) -> bool {
    let size = vec2(ui.available_width(), 34.0);
    let button = if good {
        theme::primary(text.to_owned())
    } else {
        theme::secondary_button(text.to_owned())
    };
    ui.add_sized(size, button).clicked()
}
/// Une case du schéma : couleur de fond et texte.
type Cell = (Color32, String);
/// Schéma du deck, dans la même disposition que le vrai.
fn sketch(
    ui: &mut egui::Ui,
    grid: (Option<&'static DeviceModel>, usize, usize),
    width: f32,
    target: Option<usize>,
    cell: impl Fn(&egui::Ui, usize) -> Cell,
) {
    let (model, rows, cols) = grid;
    let mockup = model.map_or_else(
        || crate::deck_mockup::generic(rows, cols),
        crate::deck_mockup::of,
    );
    let p = theme::palette(ui.ctx());
    let scale = (width / mockup.size.x).min(210.0 / mockup.size.y);
    let (rect, _) = ui.allocate_exact_size(mockup.size * scale, egui::Sense::hover());
    ui.painter().rect_filled(rect, 10.0, p.raised);
    for (index, slot) in mockup.slots.iter().enumerate() {
        let r = egui::Rect::from_min_size(
            rect.min + slot.rect.min.to_vec2() * scale,
            slot.rect.size() * scale,
        );
        let (fill, text) = cell(ui, index);
        let round = if slot.kind.has_screen() {
            r.height() * 0.14
        } else {
            r.width().min(r.height()) * 0.5
        };
        ui.painter().rect_filled(r, round, fill);
        let aimed = target == Some(index);
        let line = if aimed {
            egui::Stroke::new(2.5_f32, p.accent_ring)
        } else {
            egui::Stroke::new(1.0_f32, p.border)
        };
        ui.painter()
            .rect_stroke(r, round, line, egui::StrokeKind::Outside);
        let ink = if fill.r() as u32 + fill.g() as u32 + fill.b() as u32 > 380 {
            Color32::BLACK
        } else {
            Color32::WHITE
        };
        let font = egui::FontId::proportional((r.width().min(r.height()) * 0.42).clamp(7.0, 18.0));
        ui.painter()
            .text(r.center(), egui::Align2::CENTER_CENTER, text, font, ink);
    }
}
fn seconds(ms: u64) -> String {
    format!("{:.1}", ms as f32 / 1000.0)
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
        if self.sleep.press(Instant::now()) {
            self.wake_display();
        }
        self.hardware_test_prior_enabled = self.gate.enabled;
        self.gate.enabled = false;
        self.cancel_app_holds();
        self.long_press.clear();
        let grid = self.grid();
        let orientation = self.hardware_test.as_ref().and_then(|t| t.orientation);
        self.hardware_test = Some(match grid.model {
            Some(model) => Session::for_model(model),
            None => Session::new(grid.keys, grid.cols),
        });
        if let Some(test) = &mut self.hardware_test {
            test.orientation = orientation;
        }
        let state = &mut self.diagnostic;
        state.solved = None;
        state.entered = None;
        state.checkup.lit.clear();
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
    fn now_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }
    fn set_check(&mut self, check: Check, outcome: Outcome, detail: impl Into<String>) {
        self.diagnostic.checkup.set(check, outcome, detail);
        self.diagnostic.focus = None;
        self.diagnostic.doubt = None;
        self.diagnostic.resizing = None;
        self.diagnostic.resizing_sides = None;
    }
    /// Refait un contrôle, à sa place dans le parcours.
    pub(super) fn redo_check(&mut self, check: Check) {
        let state = &mut self.diagnostic;
        state.checkup.forget(check);
        state.focus = Some(check);
        state.entered = None;
        state.doubt = None;
        state.resizing = None;
        state.resizing_sides = None;
        state.back = None;
        state.step = step_of(check);
        if check == Check::Keys && self.test_running() {
            self.start_hardware_test();
        }
    }
    /// Contrôles d'une étape qui ont un sens sur ce deck.
    fn checks_of(&self, step: Step) -> Vec<Check> {
        Check::all(self.shown_model())
            .into_iter()
            .filter(|&check| check != Check::Link && step_of(check) == step)
            .collect()
    }
    /// Contrôles jamais faits ni passés, dans l'ordre du parcours. Un deck qui ne s'ouvre pas, ou
    /// qui n'affiche rien, n'a pas à les faire : le rapport part avec ce qu'on sait déjà.
    pub(super) fn missing(&self) -> Vec<Check> {
        if !self.gate.connected && !self.diagnostic.checkup.waiting_replug {
            return Vec::new();
        }
        let blank = self.diagnostic.blank;
        STEPS
            .into_iter()
            .flat_map(|step| self.checks_of(step))
            .filter(|&check| self.diagnostic.checkup.get(check).is_none())
            .filter(|&check| !blank || step_of(check) != Step::Screens)
            .collect()
    }
    /// Va à une étape ; le test se lance tout seul la première fois.
    fn go_to(&mut self, step: Step) {
        self.diagnostic.step = step;
        self.diagnostic.focus = None;
        let tests = matches!(step, Step::Screens | Step::Keys | Step::Gestures);
        if tests && self.gate.connected && self.hardware_test.is_none() {
            self.start_hardware_test();
        }
    }
    /// L'utilisateur renonce à ce qui reste de l'étape : le rapport le dira.
    fn pass_step(&mut self) {
        let step = self.diagnostic.step;
        for check in self.missing() {
            if step_of(check) == step {
                self.diagnostic
                    .checkup
                    .set(check, Outcome::Skipped, "étape passée");
            }
        }
        self.diagnostic.checkup.waiting_replug = false;
        self.diagnostic.back = None;
        self.diagnostic.doubt = None;
        self.diagnostic.resizing = None;
        self.diagnostic.resizing_sides = None;
    }
    /// Contrôle à montrer dans cette étape ; lance sa mire ou son écoute la première fois.
    fn current_check(&mut self, among: &[Check]) -> Option<Check> {
        let state = &mut self.diagnostic;
        let check = state
            .focus
            .filter(|focus| among.contains(focus))
            .or_else(|| state.checkup.next(among))?;
        if state.entered != Some(check) {
            state.entered = Some(check);
            state.doubt = None;
            state.checkup.listen();
            state.level = None;
            let pattern = match check {
                Check::Size => Pattern::Frame,
                Check::Colours => Pattern::Colours,
                Check::Motion => Pattern::Motion,
                Check::Knobs => Pattern::Level(50),
                _ => Pattern::Numbers,
            };
            let _ = self.device.send(Command::TestPattern(pattern));
            if check == Check::Brightness {
                let _ = self.device.send(Command::TestBrightness);
            }
        }
        Some(check)
    }
    /// Résultat des touches, une fois toutes essayées.
    pub(super) fn note_keys(&mut self) {
        let Some(test) = self.hardware_test.as_ref().filter(|test| test.finished()) else {
            return;
        };
        let (wrong, silent) = (test.mismatches.len(), test.silent.len());
        let fix = self.deck_fix();
        let detail = format!(
            "{} essayées, {wrong} au mauvais endroit, {silent} sans réponse",
            test.keys
        );
        let outcome = if wrong + silent > 0 {
            Outcome::Problem
        } else if !fix.inputs.is_empty() || !fix.codes.is_empty() {
            Outcome::Fixed
        } else {
            Outcome::Ok
        };
        self.diagnostic.checkup.set(Check::Keys, outcome, detail);
    }
    /// Écrans tactiles à allumer un par un pour retrouver la place des images.
    fn lit_order(&self) -> Vec<usize> {
        let grid = self.grid();
        match grid.model {
            Some(model) => (0..model.displays())
                .filter(|&index| model.surface(index).is_none_or(|surface| surface.touch))
                .collect(),
            None => (0..grid.keys).collect(),
        }
    }
    /// Images à replacer : les touches répondent, mais les numéros étaient mélangés.
    pub(super) fn needs_lighting(&self) -> bool {
        self.diagnostic.checkup.get(Check::Placement) == Some(Outcome::Problem)
            && self.hardware_test.as_ref().is_some_and(Session::finished)
            && self.diagnostic.checkup.lit.len() < self.lit_order().len()
    }
    fn light_next(&mut self) {
        let next = self.diagnostic.checkup.lit.len();
        if let Some(&index) = self.lit_order().get(next) {
            let _ = self.device.send(Command::TestPattern(Pattern::Lit(index)));
        }
    }
    /// Appui reçu pendant le test : une touche demandée, ou la touche allumée.
    pub(super) fn diagnostic_press(&mut self, raw: &str, index: usize) {
        if self.diagnostic.step != Step::Keys {
            return;
        }
        if self.needs_lighting() {
            let order = self.lit_order();
            let lit = order[self.diagnostic.checkup.lit.len()];
            self.diagnostic.checkup.lit.push((lit, index));
            if self.diagnostic.checkup.lit.len() < order.len() {
                self.light_next();
                return;
            }
            let mut fix = self.deck_fix();
            if fix.learn_screens(&self.diagnostic.checkup.lit) {
                let detail = format!("images replacées : {:?}", fix.screens);
                self.save_deck_fix(fix);
                self.diagnostic
                    .checkup
                    .set(Check::Placement, Outcome::Fixed, detail);
            } else {
                let detail = format!("ordre incohérent : {:?}", self.diagnostic.checkup.lit);
                self.diagnostic
                    .checkup
                    .set(Check::Placement, Outcome::Problem, detail);
            }
            let _ = self.device.send(Command::TestPattern(Pattern::Numbers));
            return;
        }
        if let Some(test) = &mut self.hardware_test {
            test.press(raw, index);
        }
        self.after_manual_step();
    }
    /// Un appui, ou « elle ne répond pas », peut terminer le test des touches.
    fn after_manual_step(&mut self) {
        self.note_keys();
        if self.needs_lighting() && self.diagnostic.checkup.lit.is_empty() {
            self.light_next();
        }
    }
    /// Suite d'un branchement ou d'un débranchement.
    pub(super) fn diagnostic_linked(&mut self, connected: bool) {
        let now = self.now_ms();
        if let Some(ms) = self.diagnostic.checkup.linked(now, connected) {
            self.diagnostic.back = Some(ms);
        }
    }
    pub(super) fn diagnostic_input(
        &mut self,
        raw: Vec<u8>,
        events: Vec<crate::devices::InputEvent>,
    ) {
        let now = self.now_ms();
        self.diagnostic.checkup.receive(now, raw, events);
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
            findings.push(if self.keys_passed_before() {
                format!(
                    "Touches et commandes : {}",
                    state.checkup.detail(Check::Keys)
                )
            } else {
                format!(
                    "Touches et commandes : {} sur {} essayées, {} au mauvais endroit, {} sans réponse",
                    test.next,
                    test.keys,
                    test.mismatches.len(),
                    test.silent.len()
                )
            });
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
        findings.extend(state.tried.iter().cloned());
        Diagnosis {
            checks: {
                let mut lines = state.checkup.lines(self.shown_model());
                if let Some(link) = lines
                    .iter_mut()
                    .find(|line| line.0 == Check::Link.report_name() && !self.gate.connected)
                {
                    *link = (link.0.clone(), "PROBLÈME".into(), self.status.clone());
                }
                lines
            },
            identity: {
                let mut lines = state.checkup.identity.clone();
                if let Some(speed) = state.checkup.speed {
                    lines.push(format!(
                        "Débit mesuré : {:.0} images/s ; la plus lente en {} ms",
                        speed.per_second(),
                        speed.slowest
                    ));
                }
                lines
            },
            trace: state.checkup.trace_text(),
            contact: state.contact.trim().into(),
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
        if let Some(result) = self
            .diagnostic
            .sending
            .as_ref()
            .and_then(|sending| sending.try_recv().ok())
        {
            self.diagnostic.sending = None;
            self.diagnostic.sent = Some(result);
        }
        let mut open = true;
        let mut finish = false;
        theme::fixed_window(tr("Diagnostic de mon deck"))
            .icon(crate::iconset::Ico::Diagnostic)
            .open(&mut open)
            .default_width(740.0)
            .show(ctx, |ui| {
                ui.set_min_width(720.0);
                let p = theme::palette(ui.ctx());
                let missing = self.missing();
                let left = |step| {
                    missing
                        .iter()
                        .filter(|&&check| step_of(check) == step)
                        .count()
                };
                ui.horizontal(|ui| {
                    for (index, step) in STEPS.into_iter().enumerate() {
                        let name = match step {
                            Step::Model => tr("Modèle"),
                            Step::Screens => tr("Écrans"),
                            Step::Keys => tr("Touches"),
                            Step::Gestures => tr("Gestes"),
                            Step::Summary => tr("Bilan"),
                        };
                        let current = step == self.diagnostic.step;
                        let checks = self.checks_of(step).len();
                        let done = checks > 0 && self.hardware_test.is_some() && left(step) == 0;
                        let text = if done {
                            format!("✓ {name}")
                        } else {
                            format!("{}. {name}", index + 1)
                        };
                        let text = RichText::new(text).color(if current {
                            p.on_accent
                        } else if done {
                            p.success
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
                            self.go_to(step);
                        }
                    }
                });
                ui.add_space(10.0);
                let summary = self.diagnostic.step == Step::Summary;
                egui::ScrollArea::vertical()
                    .id_salt(("diagnostic", self.diagnostic.step as usize))
                    .max_height(if summary { 300.0 } else { 410.0 })
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width() - 12.0);
                        match self.diagnostic.step {
                            Step::Model => self.diagnostic_model(ui),
                            Step::Screens => self.diagnostic_screens(ui),
                            Step::Keys => self.diagnostic_keys(ui),
                            Step::Gestures => self.diagnostic_gestures(ui),
                            Step::Summary => self.diagnostic_summary(ui),
                        }
                    });
                if summary {
                    ui.separator();
                    let passed = self.diagnostic_passed();
                    if missing.is_empty() || self.diagnostic.sent.is_some() {
                        self.diagnostic_send(ui, passed);
                    } else {
                        self.diagnostic_missing(ui, &missing, passed);
                    }
                }
                crate::dialog::footer_row(ui, |ui| {
                    let at = STEPS
                        .iter()
                        .position(|step| *step == self.diagnostic.step)
                        .unwrap_or(0);
                    if at > 0 && ui.button(tr("Précédent")).clicked() {
                        self.go_to(STEPS[at - 1]);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(&next) = STEPS.get(at + 1) {
                            // Une étape inachevée ne se quitte pas par le bouton principal.
                            let rest = left(self.diagnostic.step);
                            if rest == 0 {
                                if ui.add(theme::primary(tr("Continuer"))).clicked() {
                                    self.go_to(next);
                                }
                            } else {
                                if ui
                                    .add(theme::ghost_button(tr("Passer cette étape")))
                                    .clicked()
                                {
                                    self.pass_step();
                                    self.go_to(next);
                                }
                                ui.label(
                                    RichText::new(trf(
                                        "{count} contrôle(s) à faire dans cette étape",
                                        &[("count", &rest)],
                                    ))
                                    .color(p.muted),
                                );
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
    /// Pastilles des contrôles d'une étape : état d'un coup d'œil, clic pour refaire.
    fn check_chips(&mut self, ui: &mut egui::Ui, among: &[Check], current: Option<Check>) {
        let mut redo = None;
        ui.horizontal_wrapped(|ui| {
            for &check in among {
                let outcome = self.diagnostic.checkup.get(check);
                let p = theme::palette(ui.ctx());
                let selected = current == Some(check);
                let color = if selected {
                    p.on_accent
                } else {
                    outcome_color(ui, outcome)
                };
                let button = egui::Button::new(RichText::new(check_name(check)).color(color))
                    .fill(if selected { p.accent } else { p.raised })
                    .corner_radius(12);
                if ui
                    .add(button)
                    .on_hover_text(outcome_name(outcome))
                    .clicked()
                    && !selected
                {
                    redo = Some(check);
                }
            }
        });
        if let Some(check) = redo {
            self.redo_check(check);
        }
    }
    fn sketch_grid(&self) -> (Option<&'static DeviceModel>, usize, usize) {
        let grid = self.grid();
        (grid.model, grid.keys.div_ceil(grid.cols.max(1)), grid.cols)
    }
    /// Lance la recherche du bon pilote pour l'appareil sélectionné.
    pub(super) fn start_finder(&mut self, keys: u8) {
        let Some(info) = self
            .diagnostic
            .usb
            .iter()
            .find(|info| Some((info.vid, info.pid)) == self.diagnostic.device)
        else {
            return;
        };
        self.diagnostic.finder = Some(Finder {
            list: fix::drivers(info, keys),
            at: 0,
            keys,
            started: false,
        });
        self.diagnostic.step = Step::Model;
        self.try_driver();
    }
    fn try_driver(&mut self) {
        let Some(finder) = &mut self.diagnostic.finder else {
            return;
        };
        finder.started = false;
        if let Some(model) = finder.list.get(finder.at) {
            self.diagnostic.model = model.id.into();
            self.use_chosen_model();
        }
    }
    /// Réponse à « vois-tu des numéros ? » pendant la recherche.
    pub(super) fn answer_finder(&mut self, seen: bool) {
        let Some(finder) = &mut self.diagnostic.finder else {
            return;
        };
        let name = finder.list.get(finder.at).map_or("", |model| model.name);
        self.diagnostic.tried.push(format!(
            "Pilote essayé : {name} — {}",
            if seen {
                "images visibles"
            } else {
                "rien de lisible"
            }
        ));
        if seen {
            self.diagnostic.finder = None;
            self.diagnostic.blank = false;
            self.diagnostic.checkup.forget(Check::Direction);
            self.diagnostic.step = Step::Screens;
        } else {
            finder.at += 1;
            self.try_driver();
        }
    }
    fn diagnostic_finder(&mut self, ui: &mut egui::Ui) {
        let Some(finder) = &self.diagnostic.finder else {
            return;
        };
        let (at, total, keys) = (finder.at, finder.list.len(), finder.keys);
        let model = finder.list.get(at).copied();
        let ready = model.is_some_and(|model| {
            self.gate.connected
                && self
                    .device_model
                    .as_ref()
                    .and_then(|grid| grid.model)
                    .map(|m| m.id)
                    == Some(model.id)
        });
        if ready && !finder.started {
            if let Some(finder) = &mut self.diagnostic.finder {
                finder.started = true;
            }
            self.start_hardware_test();
        }
        ui.label(RichText::new(tr("Trouver mon modèle")).size(18.0).strong());
        note(
            ui,
            tr("NovyDeck essaie ses pilotes un par un sur l’appareil sélectionné. Regarde ton deck et réponds."),
        );
        let mut chosen = keys;
        ui.horizontal(|ui| {
            ui.label(tr("Combien de touches a ton deck ?"));
            let mut counts: Vec<u8> = MODELS.iter().map(|model| model.keys).collect();
            counts.sort_unstable();
            counts.dedup();
            let name = |count: u8| {
                if count == 0 {
                    tr("Je ne sais pas").to_owned()
                } else {
                    count.to_string()
                }
            };
            egui::ComboBox::from_id_salt("diagnostic_keys")
                .selected_text(name(keys))
                .show_ui(ui, |ui| {
                    for count in std::iter::once(0).chain(counts) {
                        ui.selectable_value(&mut chosen, count, name(count));
                    }
                });
        });
        ui.add_space(8.0);
        if chosen != keys {
            self.start_finder(chosen);
            return;
        }
        let Some(model) = model else {
            note(
                ui,
                tr("Aucun pilote connu n’affiche d’image sur ce deck. Va au bilan et envoie le rapport : il contient ce qu’il faut pour l’ajouter."),
            );
            if ui.add(theme::primary(tr("Voir le bilan"))).clicked() {
                self.diagnostic.finder = None;
                self.diagnostic.blank = true;
                self.diagnostic.step = Step::Summary;
            }
            return;
        };
        ui.add(
            egui::ProgressBar::new((at + 1) as f32 / total.max(1) as f32).text(trf(
                "Essai {n} sur {total} : {model}",
                &[("n", &(at + 1)), ("total", &total), ("model", &model.name)],
            )),
        );
        ui.add_space(8.0);
        let mut seen = None;
        if ready {
            ui.label(
                RichText::new(tr("Vois-tu des numéros sur les touches du deck ?"))
                    .size(16.0)
                    .strong(),
            );
            if answer(ui, tr("Oui, même de travers"), true) {
                seen = Some(true);
            }
        } else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(&self.status);
            });
        }
        if answer(ui, tr("Non, essayer le suivant"), false) {
            seen = Some(false);
        }
        if ui.button(tr("Arrêter la recherche")).clicked() {
            self.diagnostic.finder = None;
        }
        if let Some(seen) = seen {
            self.answer_finder(seen);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
    fn diagnostic_model(&mut self, ui: &mut egui::Ui) {
        if self.diagnostic.finder.is_some() {
            self.diagnostic_finder(ui);
            return;
        }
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
        let findable = self.diagnostic.usb.iter().any(|info| {
            Some((info.vid, info.pid)) == self.diagnostic.device
                && !fix::drivers(info, 0).is_empty()
        });
        if findable {
            ui.horizontal(|ui| {
                if ui.button(tr("Trouver mon modèle tout seul")).clicked() {
                    self.start_finder(0);
                }
                ui.label(
                    RichText::new(tr("si rien ne s’affiche ou si tu ne sais pas")).color(p.muted),
                );
            });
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
            tr("Le test est arrêté. Il affiche une mire sur le deck et met tes actions en pause ; tout est rétabli à la fin."),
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
    /// Mise en page d'un contrôle : ce qu'on doit voir à gauche, la question à droite.
    fn check_page(
        &mut self,
        ui: &mut egui::Ui,
        question: &str,
        cell: impl Fn(&egui::Ui, usize) -> Cell,
        answers: impl FnOnce(&mut Self, &mut egui::Ui),
    ) {
        let grid = self.sketch_grid();
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(330.0);
                ui.label(RichText::new(tr("Ce que tu dois voir")).small());
                sketch(ui, grid, 320.0, None, cell);
            });
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(question).size(16.0).strong()).wrap());
                ui.add_space(4.0);
                answers(self, ui);
            });
        });
    }
    fn number_cell(&self) -> impl Fn(&egui::Ui, usize) -> Cell {
        let model = self.grid().model;
        move |ui, index| {
            let p = theme::palette(ui.ctx());
            let screen = model.is_none_or(|model| index < model.displays());
            let badge = model.map_or_else(|| (index + 1).to_string(), |model| model.badge(index));
            if screen {
                (
                    Color32::from_rgb(20, 56, 90),
                    badge.trim_start_matches('0').into(),
                )
            } else {
                (p.surface, String::new())
            }
        }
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
        if self.diagnostic.blank && self.diagnostic.focus.is_none() {
            self.check_chips(ui, &self.checks_of(Step::Screens), None);
            ui.add_space(8.0);
            note(
                ui,
                tr("Le modèle choisi ne correspond sans doute pas au tien. NovyDeck peut essayer ses autres pilotes, un par un."),
            );
            if ui.add(theme::primary(tr("Trouver mon modèle"))).clicked() {
                self.start_finder(0);
            }
            return;
        }
        let among = self.checks_of(Step::Screens);
        let current = self.current_check(&among);
        self.check_chips(ui, &among, current);
        let Some(check) = current else {
            ui.add_space(8.0);
            note(
                ui,
                tr("Écrans vérifiés. Clique sur un contrôle pour le refaire, ou continue."),
            );
            return;
        };
        match check {
            Check::Direction => self.check_direction(ui),
            Check::Size => self.check_size(ui),
            Check::Colours => self.check_colours(ui),
            Check::Placement => {
                let cell = self.number_cell();
                self.check_page(
                    ui,
                    tr("Les numéros sont-ils rangés comme sur ce schéma ?"),
                    cell,
                    |app, ui| {
                        if answer(ui, tr("Oui, au même endroit"), true) {
                            app.set_check(Check::Placement, Outcome::Ok, "");
                        }
                        if answer(ui, tr("Non, ils sont mélangés"), false) {
                            app.set_check(Check::Placement, Outcome::Problem, "images mélangées");
                            app.notice = tr("NovyDeck remettra les images à leur place après le test des touches.").into();
                        }
                    },
                );
            }
            Check::Sides => self.check_sides(ui),
            Check::Brightness => {
                let cell = self.number_cell();
                self.check_page(
                    ui,
                    tr("La lumière des écrans a-t-elle baissé puis remonté ?"),
                    cell,
                    |app, ui| {
                        if answer(ui, tr("Oui"), true) {
                            app.set_check(Check::Brightness, Outcome::Ok, "");
                        }
                        if answer(ui, tr("Non, rien n’a changé"), false) {
                            app.set_check(Check::Brightness, Outcome::Problem, "aucun effet");
                        }
                        if answer(ui, tr("Revoir"), false) {
                            let _ = app.device.send(Command::TestBrightness);
                        }
                    },
                );
            }
            _ => self.check_motion(ui),
        }
        ui.add_space(6.0);
        if ui
            .add(theme::ghost_button(tr("Passer ce contrôle")))
            .clicked()
        {
            self.set_check(check, Outcome::Skipped, "");
        }
    }
    fn check_direction(&mut self, ui: &mut egui::Ui) {
        let cell = self.number_cell();
        let mut seen = None;
        self.check_page(
            ui,
            tr("Comment vois-tu les numéros sur le deck ?"),
            cell,
            |_, ui| {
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
                    if answer(ui, text, value == Some((0, false))) {
                        seen = Some(value);
                    }
                }
            },
        );
        match seen {
            Some(Some((turned, mirrored))) => self.see_direction(turned, mirrored),
            Some(None) => {
                self.diagnostic.blank = true;
                if let Some(test) = &mut self.hardware_test {
                    test.orientation = Some(false);
                }
                self.set_check(Check::Direction, Outcome::Problem, "rien de lisible");
            }
            None => {}
        }
    }
    /// Réponse sur le sens des images : corrige, puis redemande tant que ce n'est pas droit.
    pub(super) fn see_direction(&mut self, turned: u16, mirrored: bool) {
        self.diagnostic.blank = false;
        let upright = turned == 0 && !mirrored;
        if let Some(test) = &mut self.hardware_test {
            test.orientation = upright.then_some(true);
        }
        if upright {
            self.set_check(Check::Direction, Outcome::Ok, "");
            return;
        }
        let mut fix = self.deck_fix();
        fix.learn_view(turned, mirrored);
        let detail = format!(
            "images tournées de {}°{}",
            fix.turned,
            if fix.mirrored { ", en miroir" } else { "" }
        );
        self.save_deck_fix(fix);
        self.set_check(Check::Direction, Outcome::Fixed, detail);
        self.diagnostic.focus = Some(Check::Direction);
        self.notice = tr("Images corrigées : regarde de nouveau ton deck.").into();
    }
    fn check_size(&mut self, ui: &mut egui::Ui) {
        let frame = |_: &egui::Ui, _| (Color32::from_rgb(16, 32, 60), "○".to_owned());
        let model = self.grid().model;
        let adjustable = model.filter(|model| crate::deck::can_resize(model));
        self.check_page(
            ui,
            tr("Chaque touche montre un cadre jaune et un cercle. Le cadre est-il entier ?"),
            frame,
            |app, ui| {
                if let (Some(size), Some(model)) = (app.diagnostic.resizing, adjustable) {
                    note(
                        ui,
                        tr("Règle la taille jusqu’à voir le cadre entier, au ras des bords."),
                    );
                    let mut wanted = size;
                    let slider = ui.add(
                        egui::Slider::new(&mut wanted, fix::SIZES)
                            .suffix(" px")
                            .show_value(true),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("− 5").clicked() {
                            wanted = wanted.saturating_sub(5).max(*fix::SIZES.start());
                        }
                        if ui.button("+ 5").clicked() {
                            wanted = (wanted + 5).min(*fix::SIZES.end());
                        }
                    });
                    app.diagnostic.resizing = Some(wanted);
                    // Une seule série d'images par réglage, une fois la souris relâchée.
                    let mut fix = app.deck_fix();
                    let stored = if wanted == model.image.width {
                        0
                    } else {
                        wanted
                    };
                    if !slider.dragged() && fix.size != stored {
                        fix.size = stored;
                        app.save_deck_fix(fix);
                    }
                    if answer(ui, tr("C’est bon maintenant"), true) {
                        let detail = format!("{} px au lieu de {}", wanted, model.image.width);
                        let outcome = if stored == 0 {
                            Outcome::Ok
                        } else {
                            Outcome::Fixed
                        };
                        app.set_check(Check::Size, outcome, detail);
                    } else if answer(ui, tr("Aucune taille ne convient"), false) {
                        let mut fix = app.deck_fix();
                        fix.size = 0;
                        app.save_deck_fix(fix);
                        app.set_check(Check::Size, Outcome::Problem, "aucune taille ne convient");
                    }
                    return;
                }
                if answer(ui, tr("Oui, entier et bien rond"), true) {
                    app.set_check(Check::Size, Outcome::Ok, "");
                }
                for (text, detail) in [
                    (tr("Il est coupé"), "image coupée"),
                    (tr("Il y a du noir autour"), "image trop petite"),
                ] {
                    if answer(ui, text, false) {
                        match adjustable {
                            Some(model) => {
                                let size = app.deck_fix().size;
                                app.diagnostic.resizing =
                                    Some(if size == 0 { model.image.width } else { size });
                            }
                            None => app.set_check(Check::Size, Outcome::Problem, detail),
                        }
                    }
                }
                if answer(ui, tr("L’image est déformée"), false) {
                    app.set_check(Check::Size, Outcome::Problem, "image déformée");
                }
            },
        );
    }
    /// Écrans annexes : souvent de simples afficheurs, où l'on pose des widgets et des images.
    fn check_sides(&mut self, ui: &mut egui::Ui) {
        let Some(model) = self.grid().model else {
            return;
        };
        let badges: Vec<_> = (0..model.displays())
            .filter(|&index| model.surface(index).is_some())
            .map(|index| model.badge(index))
            .collect();
        let numbers = self.number_cell();
        let cell = move |ui: &egui::Ui, index: usize| {
            if model.surface(index).is_some() {
                let zone = index - model.keys as usize;
                let [r, g, b] = SIDES[zone % SIDES.len()];
                (Color32::from_rgb(r, g, b), model.badge(index))
            } else {
                (numbers(ui, index).0.gamma_multiply(0.45), String::new())
            }
        };
        let column = crate::deck::can_resize_sides(model);
        let shown = badges.join(", ");
        let question = if column {
            trf(
                "Vois-tu {screens} dans la colonne de droite, sans noir entre eux ?",
                &[("screens", &shown)],
            )
        } else {
            trf(
                "Vois-tu {screens} sur les écrans annexes de ton deck ?",
                &[("screens", &shown)],
            )
        };
        self.check_page(ui, &question, cell, |app, ui| {
            if model.surfaces().iter().all(|surface| !surface.touch) {
                note(
                    ui,
                    tr("Rien à toucher ici : ces écrans affichent seulement."),
                );
            }
            if let (Some(size), true) = (app.diagnostic.resizing_sides, column) {
                app.resize_sides(ui, model, size);
                return;
            }
            if answer(ui, tr("Oui, tous et bien lisibles"), true) {
                app.set_check(Check::Sides, Outcome::Ok, shown);
            }
            if column && answer(ui, tr("Il y a du noir entre les images"), false) {
                app.diagnostic.resizing_sides = Some(match app.deck_fix().side {
                    (0, 0) => fix::SIDE_FULL,
                    side => side,
                });
            }
            for (text, detail) in [
                (tr("Rien ne s’affiche dessus"), "rien ne s'affiche"),
                (
                    tr("Ils sont coupés, tournés ou mal placés"),
                    "images mal cadrées",
                ),
                (
                    tr("Mon deck n’a pas ces écrans"),
                    "écrans absents de ce deck",
                ),
            ] {
                if answer(ui, text, false) {
                    app.set_check(Check::Sides, Outcome::Problem, detail);
                }
            }
        });
    }
    /// Hauteur puis largeur des images de la colonne, jusqu'à ce que les couleurs se touchent.
    fn resize_sides(&mut self, ui: &mut egui::Ui, model: &DeviceModel, size: (u16, u16)) {
        note(
            ui,
            tr("Règle la hauteur, puis la largeur, jusqu’à ce que les trois couleurs se touchent sans être coupées."),
        );
        let (mut width, mut height) = size;
        let mut dragged = false;
        for (value, name) in [(&mut height, tr("Hauteur")), (&mut width, tr("Largeur"))] {
            ui.horizontal(|ui| {
                dragged |= ui
                    .add(
                        egui::Slider::new(value, fix::SIZES)
                            .suffix(" px")
                            .text(name),
                    )
                    .dragged();
            });
        }
        let wanted = (width, height);
        self.diagnostic.resizing_sides = Some(wanted);
        let usual = model
            .image_spec(model.keys as usize)
            .map_or((0, 0), |spec| (spec.width, spec.height));
        let stored = if wanted == usual { (0, 0) } else { wanted };
        // Une seule série d'images par réglage, une fois la souris relâchée.
        let mut fix = self.deck_fix();
        if !dragged && fix.side != stored {
            fix.side = stored;
            self.save_deck_fix(fix);
        }
        if answer(ui, tr("C’est bon maintenant"), true) {
            let detail = format!("{width} × {height} px au lieu de {} × {}", usual.0, usual.1);
            let outcome = if stored == (0, 0) {
                Outcome::Ok
            } else {
                Outcome::Fixed
            };
            self.set_check(Check::Sides, outcome, detail);
        } else if answer(ui, tr("Aucune taille ne convient"), false) {
            let mut fix = self.deck_fix();
            fix.side = (0, 0);
            self.save_deck_fix(fix);
            self.set_check(
                Check::Sides,
                Outcome::Problem,
                "du noir entre les images, aucune taille ne convient",
            );
        }
    }
    fn check_colours(&mut self, ui: &mut egui::Ui) {
        let model = self.grid().model;
        let cell = move |ui: &egui::Ui, index: usize| {
            if model.is_none_or(|model| index < model.displays()) {
                let [r, g, b] = COLOURS[index % COLOURS.len()];
                (Color32::from_rgb(r, g, b), String::new())
            } else {
                (theme::palette(ui.ctx()).surface, String::new())
            }
        };
        self.check_page(
            ui,
            tr("Les couleurs du deck sont-elles les mêmes que sur ce schéma ?"),
            cell,
            |app, ui| {
                if answer(ui, tr("Oui, les mêmes"), true) {
                    app.set_check(Check::Colours, Outcome::Ok, "");
                }
                if answer(ui, tr("Le rouge et le bleu sont échangés"), false) {
                    let mut fix = app.deck_fix();
                    fix.swap_red_blue = !fix.swap_red_blue;
                    app.save_deck_fix(fix);
                    app.set_check(Check::Colours, Outcome::Fixed, "rouge et bleu échangés");
                    app.diagnostic.focus = Some(Check::Colours);
                    app.notice = tr("Couleurs corrigées : regarde de nouveau ton deck.").into();
                }
                if answer(ui, tr("D’autres couleurs sont fausses"), false) {
                    app.set_check(Check::Colours, Outcome::Problem, "couleurs fausses");
                }
            },
        );
    }
    fn check_motion(&mut self, ui: &mut egui::Ui) {
        let speed = self.diagnostic.checkup.speed;
        let measured =
            speed.map_or_else(String::new, |s| format!("{:.0} images/s", s.per_second()));
        let cell = |_: &egui::Ui, _| (Color32::from_rgb(12, 18, 30), "→".to_owned());
        self.check_page(
            ui,
            tr("Une barre bleue défile sur les touches pendant deux secondes. Comment est-elle ?"),
            cell,
            |app, ui| {
                if let Some(speed) = speed {
                    note(
                        ui,
                        &trf(
                            "Mesuré : {speed} images par seconde",
                            &[("speed", &format!("{:.0}", speed.per_second()))],
                        ),
                    );
                }
                if answer(ui, tr("Fluide"), true) {
                    app.set_check(Check::Motion, Outcome::Ok, measured.clone());
                }
                if answer(ui, tr("Lente ou saccadée"), false) {
                    app.set_check(Check::Motion, Outcome::Limit, format!("lent ; {measured}"));
                }
                if answer(ui, tr("Des images sont mélangées ou cassées"), false) {
                    let mut fix = app.deck_fix();
                    match PAUSES.into_iter().find(|&pause| pause > fix.pause) {
                        Some(pause) => {
                            fix.pause = pause;
                            app.save_deck_fix(fix);
                            let detail = format!("{pause} ms de repos entre les images");
                            app.set_check(Check::Motion, Outcome::Fixed, detail);
                            app.diagnostic.focus = Some(Check::Motion);
                            app.diagnostic.entered = None;
                            app.notice =
                                tr("Envois ralentis : regarde de nouveau ton deck.").into();
                        }
                        None => {
                            app.set_check(
                                Check::Motion,
                                Outcome::Problem,
                                "images cassées même au ralenti",
                            );
                        }
                    }
                }
                if answer(ui, tr("Revoir"), false) {
                    app.diagnostic.entered = None;
                }
            },
        );
    }
    fn diagnostic_gestures(&mut self, ui: &mut egui::Ui) {
        let among = self.checks_of(Step::Gestures);
        let replugging = self.diagnostic.checkup.waiting_replug || self.diagnostic.back.is_some();
        if !replugging && !self.diagnostic_start(ui) {
            return;
        }
        let current = self.current_check(&among);
        self.check_chips(ui, &among, current);
        let Some(check) = current else {
            ui.add_space(8.0);
            note(
                ui,
                tr("Gestes vérifiés. Clique sur un contrôle pour le refaire, ou continue."),
            );
            return;
        };
        ui.add_space(10.0);
        match check {
            Check::Stays => self.check_stays(ui),
            Check::Replug => self.check_replug(ui),
            Check::Knobs => self.check_knobs(ui),
            _ => self.check_gesture(ui, check),
        }
        ui.add_space(6.0);
        if ui
            .add(theme::ghost_button(tr("Passer ce contrôle")))
            .clicked()
        {
            self.diagnostic.checkup.waiting_replug = false;
            self.diagnostic.back = None;
            self.set_check(check, Outcome::Skipped, "");
        }
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }
    /// Le deck annonce ses relâchements par lui-même, d'origine ou par correction.
    fn reads_releases(&self) -> bool {
        self.shown_model().is_none_or(|model| !model.press_only()) || self.deck_fix().releases
    }
    /// Juge le geste écouté ; un résultat douteux attend la confirmation de l'utilisateur.
    pub(super) fn judge_gesture(&mut self, check: Check, now: u64) {
        if self.diagnostic.doubt.is_some() {
            return;
        }
        let checkup = &self.diagnostic.checkup;
        let gesture = match check {
            Check::Hold => checkup.hold(now, !self.reads_releases()),
            Check::Fast => checkup.fast(now),
            _ => checkup.together(now),
        };
        match gesture {
            Gesture::Waiting => {}
            Gesture::Held(ms) if ms >= 1000 => {
                let detail = format!("relâchement reçu après {ms} ms");
                self.set_check(check, Outcome::Ok, detail);
            }
            Gesture::HiddenRelease(ms) => {
                let mut fix = self.deck_fix();
                fix.releases = true;
                self.save_deck_fix(fix);
                let detail = format!("ce deck annonce ses relâchements ({ms} ms)");
                self.set_check(check, Outcome::Fixed, detail);
                self.notice = tr("L’appui long marche maintenant sur ton deck.").into();
            }
            Gesture::NoRelease => {
                self.set_check(check, Outcome::Limit, "aucun relâchement reçu");
            }
            Gesture::Presses(5, gap) => {
                let detail = format!("5 appuis reçus, {gap} ms au plus court");
                self.set_check(check, Outcome::Ok, detail);
            }
            Gesture::Two(together) => {
                let detail = if together {
                    "tenues ensemble"
                } else {
                    "l'une après l'autre"
                };
                self.set_check(check, Outcome::Ok, detail);
            }
            doubt => self.diagnostic.doubt = Some(doubt),
        }
    }
    fn check_gesture(&mut self, ui: &mut egui::Ui, check: Check) {
        let now = self.now_ms();
        self.judge_gesture(check, now);
        let (order, hint) = match check {
            Check::Hold => (
                tr("Garde une touche appuyée pendant 2 secondes, puis relâche-la."),
                tr("NovyDeck mesure le temps entre l’appui et le relâchement."),
            ),
            Check::Fast => (
                tr("Appuie 5 fois très vite sur la même touche."),
                tr("NovyDeck compte les appuis perdus ou en double."),
            ),
            _ => (
                tr("Appuie sur deux touches en même temps."),
                tr("Certains decks n’en voient qu’une à la fois : ce n’est pas une panne."),
            ),
        };
        ui.label(RichText::new(order).size(18.0).strong());
        note(ui, hint);
        ui.add_space(8.0);
        let Some(doubt) = self.diagnostic.doubt else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(if self.diagnostic.checkup.heard_nothing() {
                    tr("J’attends ton appui…")
                } else {
                    tr("Reçu, je mesure…")
                });
            });
            return;
        };
        let (question, outcome, detail) = match doubt {
            Gesture::Held(ms) => (
                trf(
                    "Relâchement reçu après {seconds} s. As-tu bien gardé la touche 2 secondes ?",
                    &[("seconds", &seconds(ms))],
                ),
                Outcome::Limit,
                format!("relâchement annoncé trop tôt, après {ms} ms"),
            ),
            Gesture::Presses(count, gap) => (
                trf(
                    "{count} appui(s) reçu(s) au lieu de 5. As-tu bien appuyé 5 fois ?",
                    &[("count", &count)],
                ),
                Outcome::Problem,
                format!("{count} appuis reçus sur 5, {gap} ms au plus court"),
            ),
            _ => (
                tr("Une seule touche reçue. As-tu bien appuyé sur les deux ?").to_owned(),
                Outcome::Limit,
                "une seule touche reçue à la fois".to_owned(),
            ),
        };
        ui.add(egui::Label::new(question).wrap());
        ui.horizontal(|ui| {
            if ui.add(theme::primary(tr("Je recommence"))).clicked() {
                self.diagnostic.doubt = None;
                self.diagnostic.checkup.listen();
            }
            if ui.button(tr("Oui, c’est ce que j’ai fait")).clicked() {
                self.set_check(check, outcome, detail);
            }
        });
    }
    /// Molettes : les crans sont comptés en direct et une jauge les suit, ici et sur le deck.
    fn check_knobs(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        let Some(model) = self.grid().model else {
            return;
        };
        let all = knobs(model);
        let checkup = &self.diagnostic.checkup;
        let turns: Vec<_> = all.iter().map(|&knob| checkup.turns(knob)).collect();
        let level = checkup.level(&all);
        let shown = self.diagnostic.level.map_or(50, |(level, _)| level);
        // Une image toutes les 40 ms au plus : le deck suit la main sans prendre de retard.
        if level != shown
            && self
                .diagnostic
                .level
                .is_none_or(|(_, at)| at.elapsed() >= Duration::from_millis(40))
        {
            self.diagnostic.level = Some((level, Instant::now()));
            let _ = self
                .device
                .send(Command::TestPattern(Pattern::Level(level)));
        }
        ui.label(
            RichText::new(tr("Tourne chaque molette à gauche, puis à droite."))
                .size(18.0)
                .strong(),
        );
        note(
            ui,
            if model.displays() > 0 {
                tr("La jauge doit suivre ta main tout de suite, ici et sur les écrans du deck.")
            } else {
                tr("La jauge doit suivre ta main tout de suite.")
            },
        );
        ui.add_space(6.0);
        ui.add(
            egui::ProgressBar::new(f32::from(level) / 100.0)
                .fill(p.accent)
                .text(format!("{level} %")),
        );
        ui.add_space(6.0);
        for (&(n, ..), &(left, right)) in all.iter().zip(&turns) {
            ui.horizontal(|ui| {
                let done = left > 0 && right > 0;
                let name = trf("Molette {n}", &[("n", &(n + 1))]);
                ui.label(RichText::new(name).strong().color(p.ink));
                ui.label(
                    RichText::new(trf(
                        "{left} cran(s) à gauche · {right} à droite",
                        &[("left", &left), ("right", &right)],
                    ))
                    .color(if done { p.success } else { p.text_secondary }),
                );
            });
        }
        ui.add_space(6.0);
        let detail = all
            .iter()
            .zip(&turns)
            .map(|(&(n, ..), &(left, right))| format!("M{} : {left} ← {right} →", n + 1))
            .chain(
                self.diagnostic
                    .checkup
                    .quickest()
                    .map(|ms| format!("{ms} ms entre deux crans au plus court")),
            )
            .collect::<Vec<_>>()
            .join(" ; ");
        let complete = turns.iter().all(|&(left, right)| left > 0 && right > 0);
        if complete && answer(ui, tr("Oui, tout suit bien"), true) {
            self.set_check(Check::Knobs, Outcome::Ok, detail.clone());
        }
        let turned = turns.iter().any(|&(left, right)| left + right > 0);
        if turned && answer(ui, tr("Le sens est inversé"), false) {
            let mut fix = self.deck_fix();
            for &(_, left, right) in &all {
                fix.learn(&[(left, right), (right, left)]);
            }
            self.save_deck_fix(fix);
            self.set_check(Check::Knobs, Outcome::Fixed, "sens inversé, corrigé");
            self.diagnostic.focus = Some(Check::Knobs);
            self.diagnostic.entered = None;
            self.notice = tr("Sens corrigé : tourne encore tes molettes pour vérifier.").into();
        }
        if turned && answer(ui, tr("Des crans se perdent ou arrivent en retard"), false) {
            let detail = format!("crans perdus ou en retard ; {detail}");
            self.set_check(Check::Knobs, Outcome::Problem, detail);
        }
        if turned
            && model.displays() > 0
            && answer(ui, tr("Rien ne bouge sur les écrans du deck"), false)
        {
            let detail = format!("les écrans ne suivent pas ; {detail}");
            self.set_check(Check::Knobs, Outcome::Problem, detail);
        }
        if !complete && answer(ui, tr("Une molette ne réagit pas"), false) {
            let detail = format!("molette sans réponse ; {detail}");
            self.set_check(Check::Knobs, Outcome::Problem, detail);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
    fn check_stays(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new(tr(
                "Depuis le début du test, les numéros sont-ils restés affichés ?",
            ))
            .size(18.0)
            .strong(),
        );
        ui.add_space(4.0);
        for (text, outcome, detail) in [
            (tr("Oui, tout le temps"), Outcome::Ok, ""),
            (
                tr("Le logo de la marque est revenu"),
                Outcome::Problem,
                "le logo du fabricant revient",
            ),
            (
                tr("Des écrans se sont éteints"),
                Outcome::Problem,
                "des écrans s'éteignent",
            ),
        ] {
            if answer(ui, text, outcome == Outcome::Ok) {
                self.set_check(Check::Stays, outcome, detail);
            }
        }
    }
    fn check_replug(&mut self, ui: &mut egui::Ui) {
        let title = |ui: &mut egui::Ui, text: &str| {
            ui.label(RichText::new(text).size(18.0).strong());
        };
        if let Some(ms) = self.diagnostic.back {
            title(
                ui,
                &trf(
                    "Deck retrouvé en {seconds} s. Tes touches habituelles sont-elles revenues ?",
                    &[("seconds", &seconds(ms))],
                ),
            );
            ui.add_space(4.0);
            let detail = format!("retrouvé en {ms} ms");
            let mut done = None;
            if answer(ui, tr("Oui"), true) {
                done = Some((Outcome::Ok, detail.clone()));
            }
            if answer(ui, tr("Non"), false) {
                done = Some((Outcome::Problem, format!("{detail}, mais touches absentes")));
            }
            if let Some((outcome, detail)) = done {
                self.diagnostic.back = None;
                self.set_check(Check::Replug, outcome, detail);
            }
        } else if self.diagnostic.checkup.is_gone() {
            title(ui, tr("Débranché. Rebranche ton deck maintenant."));
            ui.spinner();
        } else if self.diagnostic.checkup.waiting_replug {
            title(ui, tr("Débranche le câble USB de ton deck."));
            ui.spinner();
        } else {
            title(
                ui,
                tr("Dernier contrôle : débrancher et rebrancher le deck."),
            );
            note(
                ui,
                tr("NovyDeck arrête le test, remet tes touches habituelles, puis vérifie qu’il retrouve ton deck."),
            );
            if ui.add(theme::primary(tr("Je suis prêt"))).clicked() {
                self.stop_hardware_test();
                self.diagnostic.checkup.start_replug();
            }
        }
    }
    fn diagnostic_keys(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        let running = self.diagnostic_start(ui);
        if running && self.diagnostic.entered != Some(Check::Keys) {
            self.diagnostic.entered = Some(Check::Keys);
            if self.needs_lighting() {
                self.light_next();
            } else {
                let _ = self.device.send(Command::TestPattern(Pattern::Numbers));
            }
        }
        if running && self.needs_lighting() {
            self.diagnostic_lighting(ui);
            return;
        }
        let target = self.hardware_test.as_ref().and_then(Session::expected);
        let expected = target.map(|index| self.input_name(index));
        let grid = self.sketch_grid();
        let badges = self.number_cell();
        let Some(test) = &mut self.hardware_test else {
            return;
        };
        let state = test.states();
        let cell = |ui: &egui::Ui, index: usize| {
            let p = theme::palette(ui.ctx());
            let (fill, text) = badges(ui, index);
            match state.get(index).copied().flatten() {
                Some(true) => (p.success, text),
                Some(false) => (p.warning, text),
                None => (fill, text),
            }
        };
        ui.add(
            egui::ProgressBar::new(test.next as f32 / test.keys.max(1) as f32).text(trf(
                "{done} sur {total}",
                &[("done", &test.next), ("total", &test.keys)],
            )),
        );
        let (mut manual, mut learned) = (false, None);
        ui.add_space(6.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(360.0);
                sketch(ui, grid, 350.0, target.filter(|_| running), cell);
            });
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                let Some(name) = expected.filter(|_| running) else {
                    return;
                };
                ui.label(
                    RichText::new(trf("À toi : {input}", &[("input", &name)]))
                        .size(18.0)
                        .strong(),
                );
                note(
                    ui,
                    tr("Fie-toi à la place sur le schéma, pas au numéro affiché."),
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
            });
        });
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
    /// Images mélangées : le deck allume un écran à la fois, l'utilisateur le touche.
    fn diagnostic_lighting(&mut self, ui: &mut egui::Ui) {
        let (done, total) = (self.diagnostic.checkup.lit.len(), self.lit_order().len());
        ui.add(
            egui::ProgressBar::new(done as f32 / total.max(1) as f32).text(trf(
                "{done} sur {total}",
                &[("done", &done), ("total", &total)],
            )),
        );
        ui.add_space(10.0);
        ui.label(
            RichText::new(tr("Appuie sur la touche allumée en vert."))
                .size(18.0)
                .strong(),
        );
        note(
            ui,
            tr("Les touches répondent. NovyDeck cherche maintenant où s’affiche chaque image, pour les remettre à leur place."),
        );
        if ui.button(tr("Aucune touche n’est allumée")).clicked() {
            self.set_check(
                Check::Placement,
                Outcome::Skipped,
                "images mélangées, non replacées",
            );
            let _ = self.device.send(Command::TestPattern(Pattern::Numbers));
        }
    }
    /// Envoie le rapport au relais, qui crée la demande GitHub sans compte.
    fn send_report(&mut self, ctx: &egui::Context) {
        let diagnosis = self.diagnosis();
        let report = self.collect_report(Some(&diagnosis));
        let relay = self.report_relay.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.diagnostic.sending = Some(rx);
        self.diagnostic.sent = None;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(report.send(&relay).map_err(|e| e.to_string()));
            ctx.request_repaint();
        });
    }
    /// Bouton d'envoi, suivi de son résultat.
    fn diagnostic_send(&mut self, ui: &mut egui::Ui, passed: bool) {
        let p = theme::palette(ui.ctx());
        let mut by_hand = self.report_relay.is_empty();
        if let Some(Ok(url)) = &self.diagnostic.sent {
            ui.label(
                RichText::new(tr(
                    "Rapport envoyé. Merci, tu aides tous ceux qui ont ce deck !",
                ))
                .strong()
                .color(p.success),
            );
            ui.hyperlink_to(tr("Suivre la demande sur GitHub"), url);
            return;
        }
        if !by_hand {
            note(
                ui,
                tr("Un clic suffit, sans compte GitHub. Le rapport sera public sur la page GitHub de NovyDeck ; ton nom, celui du PC, les e-mails et les numéros de série sont masqués."),
            );
            if self.diagnostic.sending.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Envoi du rapport…"));
                });
            } else if ui.add(theme::primary(tr("Envoyer le rapport"))).clicked() {
                self.diagnostic.solved = Some(self.diagnostic.solved.unwrap_or(passed));
                self.stop_hardware_test();
                self.send_report(ui.ctx());
            }
            if let Some(Err(error)) = &self.diagnostic.sent {
                ui.colored_label(
                    p.warning,
                    trf("Envoi impossible : {error}", &[("error", error)]),
                );
                by_hand = true;
            }
        } else {
            note(
                ui,
                tr("NovyDeck prépare une demande GitHub déjà remplie : modèle, appareil détecté, résultat du test et corrections. Tu la relis avant de l’envoyer avec ton compte ; rien ne part tout seul."),
            );
        }
        if by_hand
            && ui
                .add(theme::primary(tr("Préparer la demande GitHub")))
                .clicked()
        {
            self.diagnostic.solved = Some(self.diagnostic.solved.unwrap_or(passed));
            self.stop_hardware_test();
            self.open_hardware_report();
        }
    }
    /// Contrôles oubliés : on les propose avant l'envoi, sans l'interdire.
    fn diagnostic_missing(&mut self, ui: &mut egui::Ui, missing: &[Check], passed: bool) {
        let p = theme::palette(ui.ctx());
        ui.label(
            RichText::new(trf(
                "Il manque {count} contrôle(s) : ton rapport sera plus utile avec eux.",
                &[("count", &missing.len())],
            ))
            .strong()
            .color(p.warning),
        );
        let names: Vec<_> = missing.iter().map(|&check| check_name(check)).collect();
        note(ui, &names.join(" · "));
        ui.horizontal(|ui| {
            if ui
                .add(theme::primary(tr("Faire les contrôles manquants")))
                .clicked()
            {
                self.go_to(step_of(missing[0]));
                self.diagnostic.entered = None;
                if !self.test_running() {
                    self.start_hardware_test();
                }
            }
            if ui
                .add(theme::ghost_button(tr("Envoyer sans eux")))
                .clicked()
            {
                for &check in missing {
                    self.diagnostic
                        .checkup
                        .set(check, Outcome::Skipped, "passé avant l'envoi");
                }
                self.diagnostic.solved = Some(self.diagnostic.solved.unwrap_or(passed));
            }
        });
    }
    /// Tableau des contrôles : résultat, détail et reprise.
    fn diagnostic_results(&mut self, ui: &mut egui::Ui) {
        let mut redo = None;
        egui::Grid::new("diagnostic_results")
            .num_columns(2)
            .spacing(vec2(18.0, 4.0))
            .show(ui, |ui| {
                for (n, check) in Check::all(self.shown_model()).into_iter().enumerate() {
                    let outcome = self.diagnostic.checkup.get(check);
                    ui.horizontal(|ui| {
                        ui.set_min_width(330.0);
                        ui.allocate_ui_with_layout(
                            vec2(150.0, 20.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_min_width(150.0);
                                ui.label(check_name(check));
                            },
                        );
                        let color = outcome_color(ui, outcome);
                        ui.label(RichText::new(outcome_name(outcome)).strong().color(color));
                        if check != Check::Link {
                            let text = if outcome.is_none() {
                                tr("Faire")
                            } else {
                                tr("Refaire")
                            };
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button(text).clicked() {
                                    redo = Some(check);
                                }
                            });
                        }
                    });
                    if n % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        if let Some(check) = redo {
            self.redo_check(check);
        }
    }
    /// Touches déjà validées : refaire un autre contrôle relance le compteur, pas ce résultat.
    fn keys_passed_before(&self) -> bool {
        self.hardware_test
            .as_ref()
            .is_some_and(|test| !test.finished() && test.orientation != Some(false))
            && matches!(
                self.diagnostic.checkup.get(Check::Keys),
                Some(Outcome::Ok | Outcome::Fixed)
            )
    }
    pub(super) fn diagnostic_passed(&self) -> bool {
        (self.hardware_test.as_ref().is_some_and(Session::passed) || self.keys_passed_before())
            && !self.diagnostic.blank
            && self.diagnostic.checkup.count(Outcome::Problem) == 0
            && self.gate.connected
    }
    fn diagnostic_summary(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui.ctx());
        let passed = self.diagnostic_passed();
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
        self.diagnostic_results(ui);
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
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
        ui.horizontal(|ui| {
            ui.label(tr(
                "Ton pseudo pour te répondre (facultatif, visible par tous)",
            ));
            ui.add(
                egui::TextEdit::singleline(&mut self.diagnostic.contact)
                    .char_limit(60)
                    .desired_width(180.0),
            );
        });
        ui.add_space(6.0);
        let shown = self.diagnostic.preview.is_some();
        let text = if shown {
            tr("Masquer le rapport")
        } else {
            tr("Voir ce qui sera envoyé")
        };
        if ui.add(theme::ghost_button(text)).clicked() {
            let diagnosis = self.diagnosis();
            self.diagnostic.preview = (!shown).then(|| self.collect_report(Some(&diagnosis)).text);
        }
        if let Some(text) = &mut self.diagnostic.preview {
            ui.add(
                egui::TextEdit::multiline(text)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .interactive(false),
            );
        }
    }
}
