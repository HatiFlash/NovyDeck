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
    h.app.selected = 2;
    h
}
fn output() -> Option<PathBuf> {
    let dir = std::env::var_os("NOVYDECK_UI_OUTPUT").map(PathBuf::from)?;
    std::fs::create_dir_all(&dir).unwrap();
    Some(dir)
}
fn shot(h: &mut Harness, dir: &std::path::Path, name: &str, lang: &str) {
    h.ctx.set_pixels_per_point(1.6);
    let out = settle(h, SIZE);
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
    h.app.applied = h.app.config.clone();
    h.app.selected = knob(Control::EncoderRight(0));
    shot(&mut h, &dir, "knobs", lang);
    let mut h = harness(lang);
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
    // Deck simulé : l'écran montre le test comme avec un vrai D6 branché.
    h.app
        .hold_events
        .send(Event::DeviceModel {
            name: model.name.into(),
            keys: model.keys,
            rows: model.rows,
            cols: model.cols,
            experimental: false,
        })
        .unwrap();
    h.app.events();
    h.app.gate.connected = true;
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
/// Images d'un clip : trois actions glissées sur des touches vides. Le pointeur est donné dans
/// le nom de chaque fichier, pour être dessiné au montage.
fn clip(lang: &str) {
    let Some(dir) = output() else { return };
    let dir = dir.join(format!("clip-{lang}"));
    std::fs::create_dir_all(&dir).unwrap();
    let size = vec2(1280.0, 800.0);
    let mut h = Harness::new();
    crate::i18n::set_language(lang);
    theme::apply(&h.ctx, true);
    let out = settle(&mut h, size);
    let mut from: Vec<_> = ["Piste précédente", "Lecture / pause", "Piste suivante"]
        .iter()
        .map(|name| text_position(&out.shapes, tr(name)).unwrap() + vec2(60.0, 0.0))
        .collect();
    from.iter_mut().for_each(|at| at.y = at.y.round());
    let (mut at, mut count) = (pos2(900.0, 620.0), 0);
    let mut save = |h: &Harness, out, at: egui::Pos2, down: bool| {
        let name = format!(
            "{count:03}-{}-{}-{}.png",
            at.x as i32, at.y as i32, down as u8
        );
        h.png(size, out, &dir.join(name));
        count += 1;
    };
    for (source, key) in from.into_iter().zip([6, 7, 8]) {
        let target = h
            .app
            .drop_targets
            .iter()
            .find(|(_, index)| *index == key)
            .unwrap()
            .0
            .center();
        let start = at;
        for (goal, origin, steps, down) in [(source, start, 6, false), (target, source, 10, true)] {
            for step in 1..=steps {
                let t = step as f32 / steps as f32;
                at = origin + (goal - origin) * (t * t * (3.0 - 2.0 * t));
                let out = h.frame(size, vec![Input::PointerMoved(at)]);
                save(&h, out, at, down);
            }
            let out = h.frame(size, vec![Input::PointerMoved(goal), button(goal, !down)]);
            save(&h, out, goal, !down);
        }
        for _ in 0..8 {
            let out = h.frame(size, vec![]);
            save(&h, out, at, false);
        }
    }
    let keys = h.app.config.keys();
    assert!((6..9).all(|key| matches!(keys[key].steps[..], [Step::Media { .. }])));
    crate::i18n::set_language("fr");
}
#[test]
fn readme_clip_fr() {
    clip("fr");
}
#[test]
fn readme_clip_en() {
    clip("en");
}
