use super::*;
use crate::model::{Key, PluginBinding};
use crate::plugins::Action;
use serde_json::json;
use std::path::PathBuf;

// Manifest fixture from HA 1.5.0 repository; the installed PC manifest could
// not be read while the permission bridge was unresponsive.
fn action(uuid: &str, filename: &str) -> Action {
    Action {
        uuid: format!("com.novydeck.homeassistant.{uuid}"),
        name: filename.into(),
        local_name: None,
        icon: Some(PathBuf::from(format!(
            "C:/plugins/images/{filename}-icon.png"
        ))),
        states: vec![Some(PathBuf::from(format!(
            "C:/plugins/images/{filename}.png"
        )))],
        titles: vec![None],
        multi_action: false,
        inspector: None,
    }
}

fn assigned(action: &Action, settings: serde_json::Value) -> Key {
    Key {
        label: "Brightness +/-".into(),
        image: action.states[0]
            .as_ref()
            .unwrap()
            .to_string_lossy()
            .into_owned(),
        plugin: Some(PluginBinding {
            plugin: "com.novydeck.homeassistant".into(),
            action: action.uuid.clone(),
            settings,
            state: 0,
        }),
        ..Default::default()
    }
}

#[test]
fn brightness_key_03_shape_with_manifest_image_is_an_automatic_default() {
    let manifest = action("brightness", "brightness");
    let mut key = assigned(&manifest, json!({"direction":"down"}));
    assert!(
        animated_default(&key).is_none(),
        "the persisted image reproduces the 0.23.1 failure"
    );
    assert!(automatic_ha_manifest_image(&key, &manifest));
    key.image.clear(); // presentation copy only; the profile retains the original image
    let clip = animated_default(&key).unwrap();
    assert_eq!((clip.icon, clip.press), ("lights/ampoule", "baisser.gif"));
    assert!(clip.path(clip.rest).is_some());
}

#[test]
fn scene_key_11_and_every_manifest_action_are_classified() {
    for (uuid, animated) in [
        ("toggle", false),
        ("service", false),
        ("state", false),
        ("auto", false),
        ("brightness", true),
        ("color_temp", true),
        ("cycle", true),
        ("scene", true),
        ("scenes_folder", true),
    ] {
        let manifest = action(uuid, uuid);
        let key = assigned(&manifest, json!({}));
        // Without an entity/service, toggle and service have no animation.
        assert_eq!(
            automatic_ha_manifest_image(&key, &manifest),
            animated,
            "{uuid}"
        );
    }
    for (uuid, settings, icon) in [
        (
            "toggle",
            json!({"entity":"light.kitchen"}),
            "lights/ampoule",
        ),
        (
            "service",
            json!({"domain":"switch","service":"turn_on"}),
            "home/plug",
        ),
    ] {
        let manifest = action(uuid, uuid);
        let mut key = assigned(&manifest, settings);
        assert!(automatic_ha_manifest_image(&key, &manifest), "{uuid}");
        key.image.clear();
        assert_eq!(animated_default(&key).unwrap().icon, icon, "{uuid}");
    }
    let manifest = action("scene", "scene");
    let mut scene = assigned(&manifest, json!({}));
    assert!(automatic_ha_manifest_image(&scene, &manifest));
    scene.image.clear();
    assert_eq!(animated_default(&scene).unwrap().icon, "home/scene");
}

#[test]
fn user_image_and_explicit_faces_are_preserved() {
    let manifest = action("brightness", "brightness");
    let mut key = assigned(&manifest, json!({"direction":"up"}));
    key.image = "C:/mine/brightness.png".into();
    assert!(!automatic_ha_manifest_image(&key, &manifest));
    key.image = manifest.states[0]
        .as_ref()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    key.display_kind = Some(3);
    assert!(!automatic_ha_manifest_image(&key, &manifest));
    key.display_kind = None;
    key.plugin_state = Some(crate::model::PluginStateTarget::Direct);
    assert!(!automatic_ha_manifest_image(&key, &manifest));
    key.plugin_state = None;
    key.plugin.as_mut().unwrap().plugin = "com.example.other".into();
    assert!(!automatic_ha_manifest_image(&key, &manifest));
}
