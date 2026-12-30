//! Menus et fenêtres de réglages : captures de chaque écran avec la vraie interface.
use super::*;

const SIZE: Vec2 = vec2(1366.0, 768.0);

pub(super) fn all_texts(shapes: &[egui::epaint::ClippedShape], text: &str) -> Vec<egui::Pos2> {
    fn walk(s: &egui::Shape, text: &str, clip: Rect, out: &mut Vec<egui::Pos2>) {
        match s {
            egui::Shape::Text(t) if t.galley.job.text == text => {
                let at = t.pos + t.galley.size() * 0.5;
                if clip.contains(at) {
                    out.push(at);
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, clip, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for s in shapes {
        walk(&s.shape, text, s.clip_rect, &mut out);
    }
    out
}

/// Ouvre un écran par son nom ; faux si le bouton attendu est absent.
fn open(h: &mut Harness, screen: &str) -> bool {
    let app = &mut h.app;
    match screen {
        "general" => app.settings = true,
        "deck" | "aide" => {
            app.settings = true;
            app.settings_tab = if screen == "deck" { 1 } else { 2 };
        }
        "windows" => app.show_desktop_settings = true,
        "demarrage" => {
            app.settings = true;
            app.settings_tab = 3;
        }
        "obs" => {
            app.settings = true;
            app.settings_tab = 5;
        }
        "export" => app.show_export = true,
        "connecter-ia" => app.connect_window = true,
        "ia-locale" => {
            app.assistant_settings = true;
            app.assistant_tab = 0;
        }
        "ia-connectee" => {
            app.assistant_settings = true;
            app.assistant_tab = 1;
        }
        "a-propos" => app.show_about = true,
        "variables" => app.show_saved_variables = true,
        "applications" => {
            let active = app.config.active;
            app.config.profiles[active].apps = vec!["obs64.exe".into(), "discord.exe".into()];
            app.show_apps = true;
        }
        "pages" => app.page_manager = true,
        "supprimer-page" => app.delete_page = Some("demo-page-2".into()),
        "profil" => app.rename = true,
        "enregistrer-touche" => {
            app.bind_name = "Mon raccourci".into();
            app.save_bind = true;
        }
        "statistiques" => {
            app.startup_prompts = true;
            app.startup_checked = true;
            app.preferences.update_check = Some(false);
        }
        "maj-auto" => {
            app.startup_prompts = true;
            app.startup_checked = true;
        }
        "rapport" => app.show_device_report = true,
        "menu-reglages" | "menu-profil" | "menu-page" | "menu-touche" | "menu-inspecteur"
        | "menu-essayer" | "menu-ajouter" => {
            let out = h.warm(SIZE);
            let dots = all_texts(&out.shapes, "•••");
            let at = match screen {
                "menu-reglages" => text_position(&out.shapes, "Réglages"),
                "menu-essayer" => text_position(&out.shapes, "Essayer"),
                "menu-ajouter" => text_position(&out.shapes, "Ajouter"),
                "menu-profil" => dots
                    .iter()
                    .copied()
                    .filter(|p| p.x < 220.0)
                    .min_by(|a, b| a.y.total_cmp(&b.y)),
                "menu-page" => dots
                    .iter()
                    .copied()
                    .filter(|p| p.x < 220.0)
                    .max_by(|a, b| a.y.total_cmp(&b.y)),
                "menu-inspecteur" => dots
                    .iter()
                    .copied()
                    .filter(|p| p.x > 220.0 && p.y > 300.0)
                    .max_by(|a, b| a.y.total_cmp(&b.y)),
                _ => h.app.drop_targets.first().map(|(r, _)| r.center()),
            };
            let Some(at) = at else { return false };
            if screen == "menu-touche" {
                for pressed in [true, false] {
                    h.frame(
                        SIZE,
                        vec![
                            Input::PointerMoved(at),
                            Input::PointerButton {
                                pos: at,
                                button: PointerButton::Secondary,
                                pressed,
                                modifiers: Modifiers::NONE,
                            },
                        ],
                    );
                }
            } else {
                h.click(SIZE, at);
            }
        }
        _ => unreachable!("{screen}"),
    }
    true
}

fn escape(h: &mut Harness) {
    h.frame(
        SIZE,
        vec![Input::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    h.warm(SIZE);
}

/// Tous les réglages sont dans la même fenêtre : la navigation passe d'une page à l'autre.
#[test]
fn settings_navigation_reaches_every_page_and_escape_closes() {
    let mut h = Harness::new();
    h.app.settings = true;
    for (label, expected) in [
        ("Mon deck", "Luminosité"),
        ("Démarrage", "Lancer NovyDeck au démarrage de Windows"),
        ("Raccourcis", "Déclencheurs automatiques"),
        ("OBS Studio", "Tester la connexion"),
        ("Assistant IA", "Utiliser une IA locale"),
        ("Aide et diagnostic", "Démarrer le diagnostic (90 s max)"),
        ("À propos de NovyDeck", "Vérifier les mises à jour"),
        ("Général", "Taille de l'interface"),
    ] {
        let shown = h.warm(SIZE);
        let entry = text_position(&shown.shapes, label).unwrap_or_else(|| panic!("{label}"));
        h.click(SIZE, entry);
        let page = h.warm(SIZE);
        assert!(
            text_position(&page.shapes, expected).is_some(),
            "{label} : {expected}"
        );
        let open = [h.app.settings, h.app.assistant_settings, h.app.show_about];
        assert_eq!(open.iter().filter(|open| **open).count(), 1, "{label}");
    }
    escape(&mut h);
    assert!(!h.app.settings, "Échap ferme les réglages");
}

/// Échap ferme d'abord la fenêtre du dessus ; un clic à côté n'agit pas sur l'interface derrière.
#[test]
fn escape_closes_only_the_top_dialog_and_the_backdrop_blocks_clicks() {
    let mut h = demo_harness();
    h.app.page_manager = true;
    h.warm(SIZE);
    h.app.delete_page = Some("demo-page-2".into());
    h.warm(SIZE);
    let profile = h.app.config.active;
    h.click(SIZE, pos2(60.0, 146.0));
    h.warm(SIZE);
    assert_eq!(h.app.config.active, profile, "clic derrière la fenêtre");
    escape(&mut h);
    assert!(h.app.delete_page.is_none() && h.app.page_manager);
    escape(&mut h);
    assert!(!h.app.page_manager);
}

/// La suppression demande une confirmation, et « Annuler » garde la page.
#[test]
fn deleting_a_page_can_be_cancelled() {
    let mut h = demo_harness();
    let pages = h.app.config.profiles[h.app.config.active].pages.len();
    for (button, left) in [("Annuler", pages), ("Supprimer la page", pages - 1)] {
        h.app.delete_page = Some("demo-page-2".into());
        let shown = h.warm(SIZE);
        let at = all_texts(&shown.shapes, button)
            .into_iter()
            .find(|at| at.y > 300.0)
            .expect(button);
        h.click(SIZE, at);
        h.warm(SIZE);
        assert!(h.app.delete_page.is_none());
        let active = h.app.config.active;
        assert_eq!(h.app.config.profiles[active].pages.len(), left, "{button}");
    }
}

/// Le menu principal tient en entier sur un écran de portable, « Quitter » en dernier.
#[test]
fn main_menu_fits_and_ends_with_quit() {
    let mut h = Harness::new();
    let shown = h.warm(SIZE);
    h.click(SIZE, text_position(&shown.shapes, "Réglages").unwrap());
    let menu = h.warm(SIZE);
    let quit = text_position(&menu.shapes, "Quitter NovyDeck").expect("Quitter visible");
    for text in ["Tous les réglages…", "Exporter les profils…"] {
        let at = text_position(&menu.shapes, text).unwrap_or_else(|| panic!("{text}"));
        assert!(at.y < quit.y, "{text}");
    }
    h.click(
        SIZE,
        text_position(&menu.shapes, "Exporter les profils…").unwrap(),
    );
    let dialog = h.warm(SIZE);
    assert!(h.app.show_export && h.app.export_without_secrets);
    h.click(SIZE, text_position(&dialog.shapes, "Annuler").unwrap());
    assert!(!h.app.show_export);
}

/// Le profil de démonstration prévient qu'il peut être réinitialisé.
#[test]
fn demo_profile_entry_warns_before_a_reset() {
    let mut h = demo_harness();
    h.app.preferences.sidebar_open = true;
    let shown = h.warm(SIZE);
    let more = all_texts(&shown.shapes, "•••")
        .into_iter()
        .min_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y)))
        .unwrap();
    h.click(SIZE, more);
    let menu = h.warm(SIZE);
    let at = text_position(&menu.shapes, "Profil de démonstration (15 touches)").unwrap();
    h.frame(SIZE, vec![Input::PointerMoved(at)]);
    let warning = (0..90).any(|_| {
        let out = h.frame(SIZE, vec![]);
        text_position(
            &out.shapes,
            "Ajoute ou réinitialise « NovyDeck Demo / README ». Tes autres profils ne sont pas modifiés.",
        )
        .is_some()
    });
    assert!(warning);
}

fn captures(screens: &[&str], dark: bool) {
    let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT").map(PathBuf::from) else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    for screen in screens {
        let mut h = demo_harness();
        crate::i18n::set_language("fr");
        h.app.preferences.dark = dark;
        theme::apply(&h.ctx, dark);
        h.app.selected = 0;
        h.ctx.set_pixels_per_point(1.5);
        settle(&mut h, SIZE);
        if !open(&mut h, screen) {
            eprintln!("MENU ABSENT {screen}");
            continue;
        }
        let out = h.warm(SIZE);
        let theme = if dark { "sombre" } else { "clair" };
        h.png(SIZE, out, &dir.join(format!("menus-{screen}-{theme}.png")));
    }
}
#[test]
fn menus_captures_a() {
    captures(&["general", "deck", "aide", "windows", "a-propos"], true);
}
#[test]
fn menus_captures_b() {
    captures(
        &[
            "ia-locale",
            "ia-connectee",
            "variables",
            "applications",
            "pages",
        ],
        true,
    );
}
#[test]
fn menus_captures_c() {
    captures(
        &[
            "menu-reglages",
            "menu-profil",
            "menu-page",
            "menu-touche",
            "menu-inspecteur",
            "menu-essayer",
            "menu-ajouter",
        ],
        true,
    );
}
#[test]
fn menus_captures_d() {
    captures(
        &[
            "supprimer-page",
            "profil",
            "enregistrer-touche",
            "maj-auto",
            "rapport",
        ],
        true,
    );
}
#[test]
fn menus_captures_e() {
    captures(
        &["general", "windows", "menu-reglages", "statistiques"],
        false,
    );
}
#[test]
fn menus_captures_f() {
    captures(
        &["demarrage", "obs", "export", "connecter-ia", "statistiques"],
        true,
    );
}

/// Changer de page ne fait jamais disparaître la fenêtre, même le temps d'une image.
#[test]
fn settings_window_never_blinks_between_pages() {
    let mut h = Harness::new();
    h.app.settings = true;
    h.warm(SIZE);
    for label in [
        "Assistant IA",
        "Général",
        "À propos de NovyDeck",
        "Mon deck",
        "Assistant IA",
        "À propos de NovyDeck",
    ] {
        let shown = h.warm(SIZE);
        let at = text_position(&shown.shapes, label).unwrap() + vec2(4.0, 4.0);
        for step in 0..8 {
            let events = match step {
                0 => vec![Input::PointerMoved(at), button(at, true)],
                1 => vec![button(at, false)],
                _ => vec![],
            };
            let frame = h.frame(SIZE, events);
            assert!(
                text_position(&frame.shapes, "Raccourcis").is_some(),
                "{label} : fenêtre absente à l'image {step}"
            );
        }
    }
}
