use super::*;
use crate::model::Step;

fn key(step: Step) -> Key {
    Key {
        steps: vec![step],
        ..Key::default()
    }
}

#[test]
fn action_mapping_and_catalog_assets_exist() {
    let cases = [
        (
            Step::Media {
                command: "play_pause".into(),
            },
            "media/play-pause",
        ),
        (
            Step::Media {
                command: "next".into(),
            },
            "media/next",
        ),
        (
            Step::Media {
                command: "previous".into(),
            },
            "media/previous",
        ),
        (
            Step::Media {
                command: "mute".into(),
            },
            "media/sound",
        ),
        (
            Step::ObsRecord {
                mode: "toggle".into(),
            },
            "media/obs-rec",
        ),
        (
            Step::ObsStream {
                mode: "toggle".into(),
            },
            "media/obs-live",
        ),
        (
            Step::ObsVirtualCam {
                mode: "toggle".into(),
            },
            "media/obs-vcam",
        ),
        (
            Step::ObsReplay {
                mode: "toggle".into(),
            },
            "media/obs-replay",
        ),
        (
            Step::ObsMute {
                input: "mic".into(),
                mode: "toggle".into(),
            },
            "media/mic",
        ),
        (
            Step::ObsSourceVisibility {
                scene: "a".into(),
                source: "b".into(),
                mode: "toggle".into(),
            },
            "media/obs-source",
        ),
        (
            Step::Notify {
                title: "t".into(),
                message: "m".into(),
            },
            "comms/bell",
        ),
        (Step::Folder { id: "f".into() }, "system/folder"),
        (
            Step::Launch {
                program: "a".into(),
                args: vec![],
                focus_if_running: false,
                hide_console: false,
            },
            "system/launch",
        ),
        (
            Step::Url {
                url: "https://example.org".into(),
            },
            "system/browser",
        ),
        (
            Step::Clipboard {
                op: "copy".into(),
                value: "x".into(),
                name: String::new(),
            },
            "system/clipboard",
        ),
        (Step::D6Sleep, "system/sleep"),
        (
            Step::D6Brightness {
                mode: "up".into(),
                value: 10,
            },
            "system/brightness",
        ),
        (
            Step::D6Brightness {
                mode: "down".into(),
                value: 10,
            },
            "system/brightness",
        ),
    ];
    for (step, expected) in cases {
        let icon = animated_default(&key(step)).expect(expected);
        assert_eq!(icon.icon, expected);
        for file in [
            Some(icon.rest),
            Some(icon.press),
            icon.on_rest,
            icon.on_press,
        ]
        .into_iter()
        .flatten()
        {
            assert!(icon.path(file).is_some(), "{expected}/{file}");
        }
    }
}

#[test]
fn user_selection_and_static_fallback() {
    let mut k = key(Step::Media {
        command: "mute".into(),
    });
    assert_eq!(animated_default(&k).unwrap().icon, "media/sound");
    k.image = "chosen.png".into();
    assert!(animated_default(&k).is_none());
    k.image.clear();
    k.display_kind = Some(7);
    assert!(animated_default(&k).is_none());
    assert_eq!(
        animated_default(&key(Step::Hotkey {
            keys: "CTRL+ALT+K".into()
        }))
        .unwrap()
        .icon,
        "system/keyboard"
    );
    assert_eq!(
        for_key(&key(Step::Hotkey {
            keys: "CTRL+ALT+K".into()
        })),
        Some(Ico::Keyboard)
    );
}

#[test]
fn catalog_shortcuts_have_their_own_picture() {
    let mut seen = std::collections::HashMap::new();
    for preset in crate::catalog::presets() {
        let [Step::Hotkey { keys }] = preset.key.steps.as_slice() else {
            continue;
        };
        let face = animated_default(&preset.key).unwrap();
        assert_ne!(face.icon, "system/keyboard", "{keys} : icône générique");
        for file in [face.rest, face.press] {
            assert!(face.path(file).is_some(), "{keys} : {}/{file}", face.icon);
        }
        seen.entry((face.icon, face.rest))
            .or_insert_with(std::collections::HashSet::new)
            .insert(keys.clone());
    }
    seen.retain(|_, keys| keys.len() > 1);
    // Seules paires voulues : presse-papiers, suivant, précédent et actualiser (onglet ou page).
    assert_eq!(seen.len(), 4, "{seen:?}");
}

#[test]
fn legacy_config_roundtrip_and_motion_fallback() {
    let legacy = serde_json::to_value(key(Step::Media {
        command: "play_pause".into(),
    }))
    .unwrap();
    assert!(legacy.get("runtime_animated_on").is_none());
    let mut loaded: Key = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(serde_json::to_value(&loaded).unwrap(), legacy);
    let icon = animated_default(&loaded).unwrap();
    assert_eq!(icon.rest(false), "rest-lecture.png");
    assert_eq!(icon.rest(true), "rest-pause.png");
    assert_eq!(icon.transition(false, true), Some("to-pause.gif"));
    assert_eq!(icon.transition(true, true), Some("to-play.gif"));
    assert_eq!(icon.transition(false, false), None); // reduce_motion / d6_animations=false
    loaded.runtime_animated_on = true;
    assert_eq!(serde_json::to_value(&loaded).unwrap(), legacy);
}

/// Tout ce que l'utilisateur peut poser sur une touche a une icône animée, dans les deux styles.
#[test]
fn every_action_and_preset_is_animated_by_default() {
    let blocks = (0..crate::automation::NAMES.len())
        .filter(|kind| *kind != 12)
        .flat_map(|kind| {
            [
                crate::catalog::action(kind, "Bureau"),
                key(crate::automation::step(kind)),
            ]
        });
    let presets = crate::catalog::presets()
        .into_iter()
        .map(|preset| preset.key);
    let defaults = crate::model::Config::default().profiles.remove(0).keys;
    let several = Key {
        steps: vec![Step::Delay { ms: 1 }, Step::CloseWindow],
        ..Key::default()
    };
    for key in blocks.chain(presets).chain(defaults).chain([several]) {
        // La jauge de l'application active est déjà animée par le volume, et un widget
        // affiche sa valeur en direct à la place d'une icône.
        if key.steps.is_empty() || progressive_app_face(&key) || crate::widgets::of(&key).is_some()
        {
            continue;
        }
        let name = key.label.as_str();
        let face = animated_default(&key).unwrap_or_else(|| panic!("{name} : icône fixe"));
        for (rest, press) in [
            (Some(face.rest), Some(face.press)),
            (face.on_rest, face.on_press),
        ] {
            for file in [rest, press].into_iter().flatten() {
                for style in ["animated-icons", "animated-icons-ios"] {
                    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("res")
                        .join(style)
                        .join(face.icon)
                        .join(file);
                    assert!(path.is_file(), "{name} : {}", path.display());
                }
            }
        }
    }
}

#[test]
fn volume_icons_follow_the_direction_and_conditions_their_state() {
    let volume = |input: bool, action: &str| {
        key(serde_json::from_value(serde_json::json!({
            "type": "device_volume", "input": input, "action": action
        }))
        .unwrap())
    };
    let mut up = volume(false, "up");
    assert_eq!(animated_default(&up).unwrap().press, "monter.gif");
    up.switch_direction_up = Some(false);
    assert_eq!(animated_default(&up).unwrap().press, "baisser.gif");
    assert_eq!(
        animated_default(&volume(false, "down")).unwrap().press,
        "baisser.gif"
    );
    assert_eq!(
        animated_default(&volume(true, "toggle_mute")).unwrap().icon,
        "media/mic"
    );
    let microphone = crate::catalog::presets()
        .into_iter()
        .find(|preset| preset.key.label == "Micro coupé = icône rouge")
        .unwrap()
        .key;
    let face = animated_default(&microphone).unwrap();
    assert!(follows_condition(&microphone));
    assert_eq!((face.icon, face.rest(true)), ("media/mic", "rest-muet.png"));
}
