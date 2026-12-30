//! Comptage anonyme des utilisateurs et des decks. L'installateur pose la question ; cette
//! fenêtre la pose à ceux qui ont reçu NovyDeck par une mise à jour, une seule fois.
use super::*;

pub(super) fn label() -> &'static str {
    tr("Compter mon installation et mon deck")
}

/// Réponse donnée dans l'installateur.
pub(super) fn installer_answer() -> Option<bool> {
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

impl App {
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
        // Les tests ne lisent pas le registre de la machine.
        if let Some(answer) = installer_answer().filter(|_| !cfg!(test)) {
            self.preferences.statistics = Some(answer);
            self.save_preferences();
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
            self.preferences.statistics = Some(done && count);
            self.save_preferences();
        }
    }
}
