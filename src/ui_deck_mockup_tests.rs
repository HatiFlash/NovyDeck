use super::*;
use crate::devices::{Control, DeviceModel, MODELS};
use egui::vec2;

fn plug(h: &mut Harness, model: &DeviceModel) {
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
}
fn model(id: &str) -> &'static DeviceModel {
    MODELS.iter().find(|m| m.id == id).unwrap()
}
/// Un modèle par disposition physique : assez pour couvrir chaque maquette.
fn one_per_layout() -> Vec<&'static DeviceModel> {
    let mut seen = Vec::new();
    MODELS
        .iter()
        .filter(|m| {
            let key = (m.layout, m.rows, m.cols, m.protocol);
            let new = !seen.contains(&key);
            seen.push(key);
            new
        })
        .collect()
}

/// Une disposition sur quatre à partir de `part` : les quatre tests avancent en parallèle.
fn layouts_are_drawn_and_clickable(part: usize) {
    for model in one_per_layout().into_iter().skip(part).step_by(4) {
        let mut h = Harness::new();
        plug(&mut h, model);
        assert_eq!(h.app.device_keys(), model.inputs(), "{}", model.id);
        assert_eq!(h.app.config.keys().len(), model.inputs().max(15));
        for size in [vec2(1280.0, 800.0), vec2(1060.0, 640.0)] {
            // La disposition est stable dès la deuxième image.
            h.frame(size, vec![]);
            h.frame(size, vec![]);
            assert_eq!(h.app.drop_targets.len(), model.inputs(), "{}", model.id);
            for (rect, index) in &h.app.drop_targets {
                assert!(
                    rect.is_positive()
                        && rect.left() >= 0.0
                        && rect.top() >= 0.0
                        && rect.right() <= size.x
                        && rect.bottom() <= size.y,
                    "{} : {} hors de la fenêtre ({rect:?})",
                    model.id,
                    model.badge(*index)
                );
            }
        }
    }
}
#[test]
fn every_layout_is_drawn_and_clickable_in_the_window_1() {
    layouts_are_drawn_and_clickable(0);
}
#[test]
fn every_layout_is_drawn_and_clickable_in_the_window_2() {
    layouts_are_drawn_and_clickable(1);
}
#[test]
fn every_layout_is_drawn_and_clickable_in_the_window_3() {
    layouts_are_drawn_and_clickable(2);
}
#[test]
fn every_layout_is_drawn_and_clickable_in_the_window_4() {
    layouts_are_drawn_and_clickable(3);
}
#[test]
fn akp153e_rev2_side_screens_are_ordinary_keys() {
    let mut h = Harness::new();
    plug(&mut h, model("akp153e_rev2"));
    let grid = h.app.grid();
    assert_eq!(
        (grid.keys, grid.rows, grid.cols, grid.inputs),
        (15, 3, 5, 18)
    );
    assert_eq!(h.app.config.keys().len(), 18);
    assert_eq!(h.app.key_badge(15), "S1");
    assert_eq!(h.app.key_badge(17), "S3");
    h.app.selected = 17;
    h.app.config.keys_mut()[17].label = "OBS".into();
    h.warm(vec2(760.0, 620.0));
    assert_eq!(h.app.selected, 17);
}
#[test]
fn a_knob_turn_runs_its_own_action() {
    let model = model("akp03");
    let mut h = Harness::new();
    plug(&mut h, model);
    h.app.gate.connected = true;
    h.app.gate.enabled = true;
    let right = model.control_index(Control::EncoderRight(0)).unwrap();
    h.app.config.keys_mut()[right].steps = vec![Step::PageNext];
    h.app.applied = h.app.config.clone();
    for _ in 0..2 {
        h.app
            .hold_events
            .send(Event::Key(right, Instant::now()))
            .unwrap();
        h.app
            .hold_events
            .send(Event::KeyRelease(right, Instant::now()))
            .unwrap();
        h.app.events();
        assert_eq!(h.app.last_key.map(|(index, _)| index), Some(right));
        assert!(!h.app.physical_down[right], "un cran ne reste jamais tenu");
    }
}
#[test]
fn a_deck_can_be_prepared_before_it_is_plugged_in() {
    let mut h = Harness::new();
    assert_eq!(h.app.device_keys(), 15);
    assert!(h.app.is_d6());
    h.app.preferences.preview_deck = "elgato_plus".into();
    h.app.show_preview_deck();
    let plus = model("elgato_plus");
    assert_eq!(h.app.device_keys(), plus.inputs());
    assert!(h.app.config.keys().len() >= plus.inputs());
    h.warm(vec2(1280.0, 800.0));
    assert_eq!(h.app.drop_targets.len(), plus.inputs());
    // Le deck branché l'emporte ; le choix revient quand il est retiré.
    let mini = model("elgato_mini");
    plug(&mut h, mini);
    assert_eq!(h.app.device_keys(), 6);
    h.app.gate.connected = true;
    h.app
        .hold_events
        .send(Event::Device(false, "Déconnecté".into()))
        .unwrap();
    h.app.events();
    assert_eq!(h.app.device_keys(), plus.inputs());
    // Un identifiant inconnu (fichier modifié à la main) revient au D6.
    h.app.preferences.preview_deck = "inconnu".into();
    h.app.show_preview_deck();
    assert_eq!(h.app.device_keys(), 15);
}
#[test]
fn the_mockup_follows_whichever_deck_is_plugged_in() {
    let mut h = Harness::new();
    for id in ["elgato_plus", "akp153e_rev2", "akp03", "elgato_neo"] {
        let model = model(id);
        plug(&mut h, model);
        h.app.gate.connected = true;
        h.warm(vec2(1280.0, 800.0));
        assert_eq!(h.app.shown_model().map(|m| m.layout), Some(model.layout));
        assert_eq!(h.app.drop_targets.len(), model.inputs(), "{id}");
        h.app
            .hold_events
            .send(Event::Device(false, "Déconnecté".into()))
            .unwrap();
        h.app.events();
        assert!(h.app.device_model.is_none(), "{id}");
    }
}
#[test]
fn page_navigation_uses_the_last_keys_of_the_deck() {
    let mut h = Harness::new();
    plug(&mut h, model("elgato_mini"));
    for key in h.app.config.keys_mut() {
        *key = Key::default();
    }
    h.app.create_page(false);
    let keys = h.app.config.keys();
    assert!(matches!(keys[4].steps[..], [Step::PagePrevious]));
    assert!(matches!(keys[5].steps[..], [Step::PageNext]));
    assert!(keys[13].steps.is_empty() && keys[14].steps.is_empty());
}
/// `NOVYDECK_UI_OUTPUT` : une image par maquette, pour les relire et les montrer.
#[test]
fn deck_mockup_captures() {
    let Some(out) = std::env::var_os("NOVYDECK_UI_OUTPUT").map(PathBuf::from) else {
        return;
    };
    let only = std::env::var("NOVYDECK_DECK").unwrap_or_default();
    std::fs::create_dir_all(&out).unwrap();
    for model in one_per_layout() {
        if !only.is_empty() && !only.split(',').any(|id| id == model.id) {
            continue;
        }
        let mut h = Harness::new();
        theme::apply(&h.ctx, true);
        let size = vec2(1280.0, 800.0);
        h.ctx.set_pixels_per_point(2.0);
        plug(&mut h, model);
        for (control, label, command) in [
            (Control::EncoderPress(0), "Muet", "mute"),
            (Control::EncoderLeft(0), "Volume -", "volume_down"),
            (Control::EncoderRight(0), "Volume +", "volume_up"),
            (Control::Button(0), "Lecture", "play_pause"),
        ] {
            if let Some(index) = model.control_index(control) {
                h.app.config.keys_mut()[index] = Key {
                    label: label.into(),
                    steps: vec![Step::Media {
                        command: command.into(),
                    }],
                    ..Key::default()
                };
            }
        }
        h.app.applied = h.app.config.clone();
        let output = h.warm(size);
        h.png(size, output, &out.join(format!("{}.png", model.id)));
    }
}
