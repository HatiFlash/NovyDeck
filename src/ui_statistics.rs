//! Comptage anonyme des utilisateurs et des decks. L'installateur pose la question ; cette
//! fenêtre la pose à ceux qui ont reçu NovyDeck par une mise à jour, une seule fois.
use super::*;
use crate::devices::MODELS;
use std::sync::mpsc::{channel, Receiver, Sender};

/// Le temps qu'un deck soit reconnu, puis celui au-delà duquel on compte sans deck.
const SETTLED: Duration = Duration::from_secs(60);
const NO_DECK: Duration = Duration::from_secs(600);
const RETRY: Duration = Duration::from_secs(6 * 3600);

/// Envoi du mois. Le mois compté est noté dans les préférences.
pub(super) struct Counting {
    started: Instant,
    tried: Option<Instant>,
    tx: Sender<Option<String>>,
    rx: Receiver<Option<String>>,
}
impl Default for Counting {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            started: Instant::now(),
            tried: None,
            tx,
            rx,
        }
    }
}
/// Attente avant l'envoi, depuis l'ouverture ou depuis le dernier essai manqué.
fn wait(running: Duration, tried: Option<Duration>, deck: bool) -> Duration {
    match tried {
        Some(since) => RETRY.saturating_sub(since),
        None => if deck { SETTLED } else { NO_DECK }.saturating_sub(running),
    }
}
/// Nom du catalogue seulement : jamais un nom annoncé par le matériel ou écrit à la main.
fn deck_label(name: Option<&str>) -> &'static str {
    match name {
        None => "",
        Some(name) => MODELS
            .iter()
            .find(|model| model.name == name)
            .map_or("Autre modèle", |model| model.name),
    }
}
/// Tout ce qui part, au complet.
fn message(deck: &str) -> String {
    serde_json::json!({ "format": 1, "deck": deck }).to_string()
}
/// Mois en cours (UTC), « 2027-01 ».
fn month(days: u64) -> String {
    let (mut year, mut left) = (1970, days);
    let leap = |y: u64| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    while left >= 365 + u64::from(leap(year)) {
        left -= 365 + u64::from(leap(year));
        year += 1;
    }
    let mut month = 1;
    for days in [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
    ] {
        if left < days {
            break;
        }
        left -= days;
        month += 1;
    }
    format!("{year}-{month:02}")
}
fn this_month() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    month(now.map_or(0, |now| now.as_secs() / 86_400))
}

pub(super) fn label() -> &'static str {
    tr("Compter mon installation et mon deck")
}

/// Réponse donnée dans l'installateur.
fn installer_answer() -> Option<bool> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, name) = (wide("Software\\NovyDeck"), wide("Statistics"));
    let (mut value, mut size) = (0u32, size_of::<u32>() as u32);
    // SAFETY : noms terminés par zéro, tampon de la taille annoncée.
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut value).cast(),
            &mut size,
        )
    };
    (code == 0).then_some(value == 1)
}

/// Même réponse pour l'installateur, l'application et une réinstallation.
fn keep_answer(answer: bool) {
    use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD};
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, name) = (wide("Software\\NovyDeck"), wide("Statistics"));
    let value = u32::from(answer);
    // SAFETY : noms terminés par zéro, valeur de la taille annoncée.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_DWORD,
            (&raw const value).cast(),
            size_of::<u32>() as u32,
        );
    }
}

impl App {
    /// Au démarrage : la réponse la plus récente est celle du registre, que l'installateur et
    /// les réglages écrivent tous les deux. Un « non » n'est donc jamais ignoré.
    pub(super) fn read_statistics_answer(&mut self) {
        // Les tests ne touchent pas au registre de la machine.
        if cfg!(test) {
            return;
        }
        let answer = installer_answer();
        if answer.is_some() && answer != self.preferences.statistics {
            self.preferences.statistics = answer;
            self.save_preferences();
        }
    }
    pub(super) fn answer_statistics(&mut self, answer: bool) {
        self.preferences.statistics = Some(answer);
        self.save_preferences();
        if !cfg!(test) {
            keep_answer(answer);
        }
    }
    /// Une fois par mois, avec accord : « un utilisateur de plus » et le modèle du deck.
    pub(super) fn statistics_tick(&mut self, ctx: &egui::Context) {
        while let Ok(sent) = self.counting.rx.try_recv() {
            if let Some(month) = sent {
                self.preferences.statistics_month = month;
                self.save_preferences();
            }
        }
        if self.preferences.statistics != Some(true) || self.report_relay.is_empty() {
            return;
        }
        let month = this_month();
        if self.preferences.statistics_month == month {
            return;
        }
        let deck = self.device_model.as_ref().map(|grid| grid.name.as_str());
        let left = wait(
            self.counting.started.elapsed(),
            self.counting.tried.map(|at| at.elapsed()),
            deck.is_some(),
        );
        if !left.is_zero() {
            ctx.request_repaint_after(left);
            return;
        }
        let Some(address) = self
            .report_relay
            .strip_suffix("/report")
            .map(|base| format!("{base}/compte"))
        else {
            return;
        };
        self.counting.tried = Some(Instant::now());
        let (body, tx, ctx) = (
            message(deck_label(deck)),
            self.counting.tx.clone(),
            ctx.clone(),
        );
        std::thread::spawn(move || {
            let sent = crate::https_get::post_json_as(&address, &body, "NovyDeck")
                .is_ok_and(|(status, _)| status == 200);
            let _ = tx.send(sent.then_some(month));
            ctx.request_repaint();
        });
    }
    pub(super) fn statistics_window(&mut self, ctx: &egui::Context) {
        if self.preferences.statistics.is_some()
            || self.preferences.update_check.is_none()
            || !self.startup_prompts
            || self.whats_new
            || self.startup_offer.is_some()
            || self.welcome.is_open()
            || self.import.is_open()
            || self.show_hardware_test
        {
            return;
        }
        let key = egui::Id::new("statistics_choice");
        let mut count = ctx.data(|data| data.get_temp(key)).unwrap_or(true);
        let (mut open, mut done) = (true, false);
        let p = theme::palette(ctx);
        theme::fixed_window(tr("Combien êtes-vous à utiliser NovyDeck ?"))
            .icon(crate::iconset::Ico::Info)
            .id(egui::Id::new("statistics"))
            .open(&mut open)
            .default_width(460.0)
            .show(ctx, |ui| {
                dialog::intro(ui, tr("NovyDeck est gratuit et sans compte : nous ne savons donc pas combien de personnes l’utilisent, ni avec quels decks. Tu peux nous aider à le savoir."));
                ui.add_space(6.0);
                theme::card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let help = tr("Une fois par mois : « un utilisateur de plus » et le modèle de ton deck. Rien d’autre.");
                    dialog::switch(ui, &mut count, label(), help);
                });
                ui.add_space(6.0);
                dialog::hint(ui, tr("Ni nom, ni adresse e-mail, ni touches, ni profils, ni fichiers. Tu peux changer d’avis dans Réglages → Général."));
                dialog::footer(ui, |ui| {
                    done = ui.add(theme::primary(tr("Continuer"))).clicked();
                });
            });
        ctx.data_mut(|data| data.insert_temp(key, count));
        // Fermer sans répondre n'est pas un accord.
        if done || !open {
            self.answer_statistics(done && count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_catalogue_name_leaves_the_computer() {
        assert_eq!(message("FIFINE D6"), r#"{"deck":"FIFINE D6","format":1}"#);
        assert_eq!(deck_label(None), "");
        assert_eq!(deck_label(Some("PC de Camille")), "Autre modèle");
        // Le relais refuse les noms hors de ce format : aucun modèle ne doit y tomber.
        for model in MODELS {
            assert_eq!(deck_label(Some(model.name)), model.name);
            assert!(model.name.chars().count() <= 48, "{}", model.name);
            assert!(
                model
                    .name
                    .chars()
                    .all(|c| c.is_alphanumeric() || " .:+()/-".contains(c)),
                "{}",
                model.name
            );
        }
    }
    #[test]
    fn the_month_follows_the_calendar() {
        for (days, expected) in [
            (0, "1970-01"),
            (11_016, "2000-02"),
            (11_017, "2000-03"),
            (20_818, "2026-12"),
            (20_819, "2027-01"),
        ] {
            assert_eq!(month(days), expected);
        }
    }
    #[test]
    fn a_deck_is_awaited_and_a_failure_is_not_hammered() {
        let minutes = |n: u64| Duration::from_secs(n * 60);
        assert_eq!(wait(minutes(1), None, true), Duration::ZERO);
        assert_eq!(wait(minutes(1), None, false), minutes(9));
        assert_eq!(wait(minutes(500), Some(minutes(60)), true), minutes(300));
        assert_eq!(wait(minutes(500), Some(minutes(360)), true), Duration::ZERO);
    }
}
