//! Bandeau du bas : réglage de la touche choisie.
use super::*;

const SIZE: Vec2 = vec2(1400.0, 900.0);

fn devices() -> crate::audio::Snapshot {
    let endpoint = |id: &str, name: &str| crate::audio::Endpoint {
        id: id.into(),
        name: name.into(),
        input: false,
    };
    crate::audio::Snapshot {
        output: "a".into(),
        devices: vec![
            endpoint("a", "Casque (SteelSeries Arctis Nova Pro Wireless)"),
            endpoint("b", "Enceintes (Realtek High Definition Audio)"),
            endpoint("c", "Écouteurs (USB Audio Device)"),
        ],
        confirmed: true,
        ..Default::default()
    }
}
fn audio_key(third: bool) -> Key {
    let mut key = catalog::library_action(13, "Bureau");
    if let Step::AudioSwitch {
        first,
        second,
        third: last,
        third_label,
        ..
    } = &mut key.steps[0]
    {
        *first = "a".into();
        *second = "b".into();
        if third {
            *last = "c".into();
            *third_label = "Écouteurs".into();
        }
    }
    key
}
fn harness(key: Key, tab: u8) -> Harness {
    let mut h = demo_harness();
    h.app.audio = devices();
    h.app.selected = 6;
    h.app.config.keys_mut()[6] = key;
    h.app.edited();
    h.ctx
        .data_mut(|d| d.insert_persisted(egui::Id::new("inspector_tab"), tab));
    h
}

/// Captures du bandeau ; rien n'est produit sans `NOVYDECK_UI_OUTPUT`.
#[test]
fn panel_captures() {
    let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT").map(PathBuf::from) else {
        return;
    };
    let steps = Key {
        label: "Mode jeu".into(),
        steps: vec![
            Step::Launch {
                program: "C:\\Jeux\\Steam\\steam.exe".into(),
                args: vec![],
                focus_if_running: true,
                hide_console: false,
            },
            Step::Delay { ms: 500 },
            Step::Media {
                command: "mute".into(),
            },
            Step::Hotkey {
                keys: "CTRL+SHIFT+A".into(),
            },
        ],
        ..Key::default()
    };
    let mut two_states = catalog::action(4, "Bureau");
    two_states.state_display = Some(Default::default());
    let onoff = Key {
        steps: vec![Step::Toggle {
            a: vec![Step::Hotkey { keys: "F9".into() }],
            b: vec![],
        }],
        ..Key::default()
    };
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
    let mut plugin = crate::plugins::parse(
        &folder,
        &std::fs::read(folder.join("manifest.json")).unwrap(),
    )
    .unwrap();
    plugin.name = "NovyDeck Weather".into();
    plugin.actions[0].name = "Météo du moment".into();
    plugin.actions[0].inspector = Some("inspector.html".into());
    let weather = Key {
        plugin: Some(crate::model::PluginBinding {
            plugin: plugin.uuid.clone(),
            action: plugin.actions[0].uuid.clone(),
            settings: serde_json::json!({}),
            state: 0,
        }),
        ..Key::default()
    };
    for (name, key, tab) in [
        ("plugin", weather.clone(), 0),
        ("plugin-apparence", weather.clone(), 1),
        ("audio2", audio_key(false), 0),
        ("audio3", audio_key(true), 0),
        ("audio-apparence", audio_key(true), 1),
        ("etapes", steps.clone(), 0),
        ("apparence", steps.clone(), 1),
        ("avance", steps.clone(), 2),
        ("etats", two_states, 1),
        ("vide", Key::default(), 0),
        ("onoff", onoff, 0),
    ] {
        let mut h = harness(key, tab);
        if name.starts_with("plugin") {
            let mut manager = crate::plugin_runtime::Manager::new(vec![plugin.clone()]);
            manager.sync(&h.app.config);
            h.app.plugins = Some(manager);
        }
        let out = settle(&mut h, SIZE);
        h.png(SIZE, out, &dir.join(format!("panneau-{name}.png")));
    }
    for (name, key, tab) in [
        ("plugin-petit", weather, 0),
        ("audio3-petit", audio_key(true), 0),
        ("etapes-petit", steps.clone(), 0),
        ("apparence-petit", steps, 1),
    ] {
        let mut h = harness(key, tab);
        let size = vec2(1060.0, 720.0);
        let out = settle(&mut h, size);
        h.png(size, out, &dir.join(format!("panneau-{name}.png")));
    }
}

/// Rectangle du fond d'un bouton dessiné sous un texte.
fn text_height(out: &egui::FullOutput, label: &str) -> Option<f32> {
    out.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.job.text == label && s.clip_rect.contains(t.pos) => {
            Some(t.galley.rect.height())
        }
        _ => None,
    })
}

/// Un clic enfonce le bouton puis le fait rebondir ; un menu pousse depuis le clic. Rien ne bouge
/// quand les animations sont coupées, et tout revient à sa taille exacte.
#[test]
fn clicks_and_menus_react_and_come_back_to_rest() {
    for animated in [true, false] {
        let mut h = harness(audio_key(false), 0);
        h.app.preferences.reduce_motion = !animated;
        let rest = settle(&mut h, SIZE);
        let size = text_height(&rest, "Ajouter").unwrap();
        let at = text_position(&rest.shapes, "Ajouter").unwrap() + vec2(6.0, 6.0);
        let mut frames = vec![
            h.frame(SIZE, vec![Input::PointerMoved(at), button(at, true)]),
            h.frame(SIZE, vec![]),
            h.frame(SIZE, vec![]),
        ];
        let sunk = text_height(&frames[2], "Ajouter").unwrap();
        assert_eq!(sunk < size * 0.98, animated, "{sunk} / {size}");
        // Le menu s'ouvre au relâchement et grandit jusqu'à sa taille exacte.
        frames.push(h.frame(SIZE, vec![button(at, false)]));
        let mut heights = vec![];
        for _ in 0..12 {
            let frame = h.frame(SIZE, vec![]);
            heights.extend(text_height(&frame, "Raccourci clavier"));
            frames.push(frame);
        }
        let last = *heights.last().expect("menu ouvert");
        assert_eq!(heights[0] < last * 0.995, animated, "{heights:?}");
        assert_eq!(text_height(frames.last().unwrap(), "Ajouter"), Some(size));
        if let (true, Some(dir)) = (animated, std::env::var_os("NOVYDECK_UI_OUTPUT")) {
            for (n, frame) in frames.into_iter().enumerate().take(9) {
                let file = PathBuf::from(&dir).join(format!("clic-{n}.png"));
                h.png(SIZE, frame, &file);
            }
        }
    }
}

/// Dans « Ajouter », chaque action a sa propre icône.
#[test]
fn add_menu_actions_have_their_own_icons() {
    let icons: std::collections::HashSet<_> = (0..6)
        .map(|kind| iconset::for_step(&catalog::action(kind, "Bureau").steps[0]).name())
        .collect();
    assert_eq!(icons.len(), 6, "{icons:?}");
}
