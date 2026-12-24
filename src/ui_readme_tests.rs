//! Captures du README, en français et en anglais, avec la vraie interface rendue hors écran.
//! Ne produit rien sans `NOVYDECK_UI_OUTPUT`. Aucun deck, réseau ou logiciel tiers n'est utilisé.
use super::*;
use crate::ui::diagnostic_ui::Step as At;
use crate::ui::welcome_ui::Stage;

const SIZE: Vec2 = vec2(1600.0, 1000.0);

fn harness(lang: &str) -> Harness {
    let mut h = demo_harness();
    crate::i18n::set_language(lang); // Harness::new réinitialise la langue.
    h.app.preferences.language = lang.into();
    theme::apply(&h.ctx, true);
    dress(&mut h, lang);
    connect(&mut h, "fifine_d6");
    h.app.selected = 4;
    h
}
/// Deck garni des captures : les lignes « key|touche|réglage » d'un scénario de tournage
/// (`NOVYDECK_FILM`), avec les images de `NOVYDECK_FILM_FACES`. Sans eux, le profil de démonstration.
fn dress(h: &mut Harness, lang: &str) {
    let active = h.app.config.active;
    let names = if lang == "fr" {
        ["Bureau", "Jeu"]
    } else {
        ["Desktop", "Gaming"]
    };
    h.app.config.profiles[active].name = names[0].into();
    h.app.config.profiles[0].name = names[1].into();
    let var = |name| std::env::var(name).ok();
    let (Some(film), Some(faces)) = (var("NOVYDECK_FILM"), var("NOVYDECK_FILM_FACES")) else {
        return;
    };
    let film = std::fs::read_to_string(film).unwrap();
    for line in film.replace("@faces", &faces).lines() {
        let mut parts = line.trim().splitn(3, '|');
        if let (Some("key"), Some(index), Some(key)) = (parts.next(), parts.next(), parts.next()) {
            let key: Key = serde_json::from_str(key).unwrap();
            // Une touche vidée pour le clip reste garnie sur les captures.
            if !key.steps.is_empty() {
                h.app.config.keys_mut()[index.parse::<usize>().unwrap()] = key;
            }
        }
    }
}
/// Deck simulé : la fenêtre se présente comme avec un vrai deck branché.
pub(super) fn connect(h: &mut Harness, id: &str) {
    let model = crate::devices::MODELS.iter().find(|m| m.id == id).unwrap();
    h.app
        .hold_events
        .send(Event::DeviceModel {
            name: model.name.into(),
            keys: model.keys,
            rows: model.rows,
            cols: model.cols,
            experimental: !model.verified,
        })
        .unwrap();
    h.app.events();
    h.app.applied = h.app.config.clone();
    h.app.wanted = true;
    h.app.gate.enabled = true;
    synced(&mut h.app.gate);
}
/// Deck branché et à jour : l'en-tête affiche « Touches : actives ».
pub(super) fn synced(gate: &mut crate::control::InputGate) {
    gate.connected = true;
    let revision = gate.request_apply();
    gate.applied(revision);
}
fn output() -> Option<PathBuf> {
    let dir = std::env::var_os("NOVYDECK_UI_OUTPUT").map(PathBuf::from)?;
    std::fs::create_dir_all(&dir).unwrap();
    Some(dir)
}
fn shot(h: &mut Harness, dir: &std::path::Path, name: &str, lang: &str) {
    h.ctx.set_pixels_per_point(1.6);
    settle(h, SIZE);
    h.app.applied = h.app.config.clone();
    synced(&mut h.app.gate);
    let out = h.warm(SIZE);
    h.png(SIZE, out, &dir.join(format!("readme-{name}-{lang}.png")));
}
fn main_window(lang: &str) {
    let Some(dir) = output() else { return };
    let mut h = harness(lang);
    shot(&mut h, &dir, "main", lang);
    h.app.config.icon_style = crate::model::IconStyle::Ios;
    crate::base_icons::set_style(h.app.config.icon_style);
    shot(&mut h, &dir, "main-ios", lang);
    crate::base_icons::set_style(Default::default());
    // Un deck à molettes, préparé sans être branché.
    let mut h = harness(lang);
    let model = crate::devices::MODELS
        .iter()
        .find(|m| m.id == "akp03")
        .unwrap();
    h.app.choose_preview_deck(model);
    let knob = |control| model.control_index(control).unwrap();
    use crate::devices::Control;
    for (control, command) in [
        (Control::EncoderPress(0), "mute"),
        (Control::EncoderLeft(0), "volume_down"),
        (Control::EncoderRight(0), "volume_up"),
        (Control::EncoderPress(1), "play_pause"),
        (Control::EncoderLeft(1), "previous"),
        (Control::EncoderRight(1), "next"),
    ] {
        h.app.config.keys_mut()[knob(control)] = Key {
            steps: vec![Step::Media {
                command: command.into(),
            }],
            ..Key::default()
        };
    }
    connect(&mut h, model.id);
    h.app.selected = knob(Control::EncoderRight(0));
    shot(&mut h, &dir, "knobs", lang);
    let mut h = harness(lang);
    let demo = demo_harness();
    crate::i18n::set_language(lang);
    h.app.config.keys_mut()[0].steps = demo.app.config.keys()[0].steps.clone();
    h.app.show_workflow = true;
    h.app.selected = 0;
    h.warm(SIZE); // l'atelier oublie la sélection quand la touche ciblée change
    h.ctx
        .data_mut(|d| d.insert_temp(egui::Id::new("workshop_path"), vec![1_usize]));
    shot(&mut h, &dir, "workshop", lang);
    crate::i18n::set_language("fr");
}
fn windows(lang: &str) {
    let Some(dir) = output() else { return };
    let mut h = harness(lang);
    h.app.open_icon_gallery(None);
    h.app.animated_category = true;
    shot(&mut h, &dir, "icons", lang);
    let mut h = harness(lang);
    h.app.show_import(Ok(sample_import()));
    shot(&mut h, &dir, "import", lang);
    let mut h = harness(lang);
    let model = crate::devices::MODELS
        .iter()
        .find(|m| m.id == "fifine_d6")
        .unwrap();
    h.app.open_diagnostic();
    let mut test = crate::devices::test_assistant::Session::for_model(model);
    test.orientation = Some(true);
    h.app.hardware_test = Some(test);
    h.app.diagnostic.step = At::Keys;
    for (raw, index) in [("01", 1), ("02", 0)] {
        h.app
            .hold_events
            .send(Event::HardwareTestPress(raw.into(), index))
            .unwrap();
    }
    h.app
        .hold_events
        .send(Event::HardwareTestUnknown(vec![65, 7]))
        .unwrap();
    h.app.events();
    shot(&mut h, &dir, "check", lang);
    let mut h = harness(lang);
    h.app.open_welcome();
    h.app.welcome.stage = Some(Stage::Hello);
    shot(&mut h, &dir, "welcome", lang);
    h.app.start_tour();
    h.app.welcome.tour = Some(1);
    shot(&mut h, &dir, "tour", lang);
    let mut h = harness(lang);
    h.app.open_page(crate::ui::menus::Page::General);
    shot(&mut h, &dir, "settings", lang);
    // PC factice : Claude Desktop vient d'être branché, ChatGPT / Codex est installé.
    let mut h = harness(lang);
    super::ai_link_tests::install_applications(&mut h);
    let places = crate::ui::ai_link_ui::locations(&h.app.ai_links).unwrap();
    let exe = h.app.path.with_file_name("novydeck-mcp.exe");
    let client = crate::mcp_connect::Client::Desktop;
    crate::mcp_connect::configure(client, &places, &exe, false).unwrap();
    h.app.assistant.as_ref().unwrap().set_enabled(true);
    h.app.ai_links.outcome = Some((client, Ok(())));
    h.app.connect_window = true;
    shot(&mut h, &dir, "ai", lang);
    crate::i18n::set_language("fr");
}
/// Les maquettes de `readme-decks.webp`, garnies ; `scripts/media/readme-decks.py` les assemble.
/// À côté de chaque image, le rectangle de ses commandes, pour la cadrer.
#[test]
fn readme_decks() {
    let Some(dir) = output() else { return };
    let ids = std::env::var("NOVYDECK_DECK").unwrap_or_default();
    use crate::devices::Control;
    for id in ids.split(',').filter(|id| !id.is_empty()) {
        let model = crate::devices::MODELS.iter().find(|m| m.id == id).unwrap();
        let mut h = harness("fr");
        let faces = h.app.config.keys()[..15].to_vec();
        connect(&mut h, id);
        for index in 0..usize::from(model.keys) {
            h.app.config.keys_mut()[index] = faces[index % faces.len()].clone();
        }
        let commands = [
            "mute",
            "volume_down",
            "volume_up",
            "play_pause",
            "previous",
            "next",
        ];
        for knob in 0..8 {
            let first = knob % 2 * 3;
            let controls = [
                Control::EncoderPress(knob as u8),
                Control::EncoderLeft(knob as u8),
                Control::EncoderRight(knob as u8),
            ];
            for (control, command) in controls.into_iter().zip(&commands[first..]) {
                if let Some(index) = model.control_index(control) {
                    h.app.config.keys_mut()[index] = Key {
                        steps: vec![Step::Media {
                            command: (*command).into(),
                        }],
                        ..Key::default()
                    };
                }
            }
        }
        h.app.selected = 0;
        h.app.applied = h.app.config.clone();
        synced(&mut h.app.gate);
        h.ctx.set_pixels_per_point(1.6);
        let out = settle(&mut h, SIZE);
        h.png(SIZE, out, &dir.join(format!("deck-{id}.png")));
        let all =
            (h.app.drop_targets.iter()).fold(egui::Rect::NOTHING, |all, (r, _)| all.union(*r));
        let edges = [all.min.x, all.min.y, all.max.x, all.max.y];
        std::fs::write(
            dir.join(format!("deck-{id}.json")),
            serde_json::to_vec(&edges).unwrap(),
        )
        .unwrap();
    }
}
#[test]
fn readme_main_fr() {
    main_window("fr");
}
#[test]
fn readme_main_en() {
    main_window("en");
}
#[test]
fn readme_windows_fr() {
    windows("fr");
}
#[test]
fn readme_windows_en() {
    windows("en");
}
