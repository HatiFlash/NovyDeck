use super::*;
use crate::model::Key;
use serde_json::json;

fn binding(action: &str, settings: Value) -> PluginBinding {
    PluginBinding {
        plugin: PLUGIN_ID.into(),
        action: format!("{PREFIX}{action}"),
        settings,
        state: 0,
    }
}

fn key(action: &str, settings: Value) -> Key {
    Key {
        plugin: Some(binding(action, settings)),
        ..Default::default()
    }
}

fn assert_files_exist(icon: AnimatedDefault) {
    for file in [
        Some(icon.rest),
        Some(icon.press),
        icon.on_rest,
        icon.on_press,
    ]
    .into_iter()
    .flatten()
    {
        assert!(icon.path(file).is_some(), "{}/{file}", icon.icon);
    }
}

#[test]
fn brightness_color_cycle_and_scene_get_animated_faces() {
    let up =
        crate::key_icons::animated_default(&key("brightness", json!({"direction": "up"}))).unwrap();
    assert_eq!((up.icon, up.press), ("lights/ampoule", "ajuster.gif"));
    let default = crate::key_icons::animated_default(&key("brightness", json!({}))).unwrap();
    assert_eq!(default, up);
    let down = crate::key_icons::animated_default(&key("brightness", json!({"direction": "down"})))
        .unwrap();
    assert_eq!((down.icon, down.press), ("lights/ampoule", "baisser.gif"));
    assert_eq!(down.rest, "rest-chaud-80.png");
    assert_ne!(down.rest, up.rest);
    for action in ["color_temp", "cycle"] {
        let icon = crate::key_icons::animated_default(&key(action, json!({}))).unwrap();
        assert_eq!((icon.icon, icon.press), ("lights/ampoule", "couleur.gif"));
    }
    for action in ["scene", "scenes_folder"] {
        let icon = crate::key_icons::animated_default(&key(action, json!({}))).unwrap();
        assert_eq!(icon.icon, "home/scene");
    }
}

#[test]
fn read_only_and_foreign_actions_stay_static() {
    for action in ["state", "auto", "unknown"] {
        assert!(crate::key_icons::animated_default(&key(action, json!({}))).is_none());
    }
    let mut other = key("brightness", json!({}));
    other.plugin.as_mut().unwrap().plugin = "com.example.other".into();
    assert!(crate::key_icons::animated_default(&other).is_none());
}

#[test]
fn user_faces_are_never_replaced() {
    let mut k = key("brightness", json!({}));
    assert!(crate::key_icons::animated_default(&k).is_some());
    k.image = "C:\\mine.png".into();
    assert!(crate::key_icons::animated_default(&k).is_none());
    k.image.clear();
    k.display_kind = Some(3);
    assert!(crate::key_icons::animated_default(&k).is_none());
    k.display_kind = None;
    k.plugin_state = Some(crate::model::PluginStateTarget::Direct);
    assert!(crate::key_icons::animated_default(&k).is_none());
}

#[test]
fn toggle_follows_entity_domain_with_two_states() {
    let cases = [
        ("light.salon", "lights/ampoule"),
        ("switch.prise", "home/plug"),
        ("fan.chambre", "home/fan"),
        ("cover.volet", "home/shutter"),
        ("lock.porte", "home/lock"),
        ("climate.salon", "home/ac"),
        ("media_player.tv", "media/play-pause"),
        ("scene.film", "home/scene"),
    ];
    for (entity, expected) in cases {
        let icon = for_binding(&binding("toggle", json!({"entity": entity}))).expect(entity);
        assert_eq!(icon.icon, expected, "{entity}");
        assert_files_exist(icon);
    }
    let light = for_binding(&binding("toggle", json!({"entity": "light.a"}))).unwrap();
    assert_ne!(light.rest(false), light.rest(true));
    assert_ne!(light.press(false), light.press(true));
    assert!(for_binding(&binding("toggle", json!({"entity": "sensor.t"}))).is_none());
}

#[test]
fn service_presets_pick_the_matching_clip() {
    let light = |data: &str, service: &str| {
        for_binding(&binding(
            "service",
            json!({"domain": "light", "service": service, "entity": "light.a", "data": data}),
        ))
    };
    assert_eq!(
        light("{\"brightness_pct\":40}", "turn_on").unwrap().press,
        "ajuster.gif"
    );
    for dim in [
        "{\"brightness_step_pct\":-10}",
        "{\"brightness_step\": -20}",
        "{\"brightness_step_pct\":\"-10\"}",
    ] {
        assert_eq!(light(dim, "turn_on").unwrap().press, "baisser.gif", "{dim}");
    }
    assert_eq!(
        light("{\"brightness_step_pct\":10}", "turn_on")
            .unwrap()
            .press,
        "ajuster.gif"
    );
    assert_eq!(
        light("{\"color_temp_kelvin\":2700}", "turn_on")
            .unwrap()
            .press,
        "couleur.gif"
    );
    assert_eq!(light("", "turn_on").unwrap().press, "allumer.gif");
    assert_eq!(light("", "turn_off").unwrap().press, "eteindre.gif");
    let svc = |domain: &str, service: &str| {
        for_binding(&binding(
            "service",
            json!({"domain": domain, "service": service}),
        ))
    };
    assert_eq!(svc("lock", "unlock").unwrap().press, "deverrouiller.gif");
    assert_eq!(svc("cover", "open_cover").unwrap().icon, "home/shutter");
    assert_eq!(
        svc("climate", "set_temperature").unwrap().icon,
        "home/thermostat"
    );
    assert_eq!(
        svc("media_player", "volume_set").unwrap().icon,
        "audio/master-speaker-ring"
    );
    assert_eq!(svc("scene", "turn_on").unwrap().icon, "home/scene");
    assert!(svc("notify", "mobile_app").is_none());
    assert!(svc("", "").is_none());
    let generic = for_binding(&binding(
        "service",
        json!({"domain": "homeassistant", "service": "toggle", "entity": "switch.p"}),
    ))
    .unwrap();
    assert_eq!(generic.icon, "home/plug");
}

#[test]
fn every_mapped_face_points_to_shipped_files() {
    let actions = [
        ("brightness", json!({"direction": "up"})),
        ("brightness", json!({"direction": "down"})),
        ("color_temp", json!({})),
        ("cycle", json!({})),
        ("scene", json!({})),
        ("scenes_folder", json!({})),
        ("toggle", json!({"group": "g1"})),
    ];
    for (action, settings) in actions {
        assert_files_exist(for_binding(&binding(action, settings)).expect(action));
    }
    for (domain, service) in [
        ("light", "turn_on"),
        ("light", "turn_off"),
        ("switch", "turn_on"),
        ("switch", "turn_off"),
        ("fan", "turn_on"),
        ("fan", "turn_off"),
        ("cover", "open_cover"),
        ("cover", "close_cover"),
        ("cover", "set_cover_position"),
        ("lock", "lock"),
        ("lock", "unlock"),
        ("climate", "set_temperature"),
        ("climate", "turn_on"),
        ("climate", "turn_off"),
        ("alarm_control_panel", "alarm_arm_away"),
        ("alarm_control_panel", "alarm_disarm"),
        ("vacuum", "start"),
        ("vacuum", "return_to_base"),
        ("media_player", "media_play_pause"),
        ("media_player", "media_next_track"),
        ("media_player", "media_previous_track"),
        ("media_player", "volume_set"),
        ("media_player", "volume_down"),
        ("script", "turn_on"),
    ] {
        let icon = for_binding(&binding(
            "service",
            json!({"domain": domain, "service": service}),
        ))
        .unwrap_or_else(|| panic!("{domain}.{service}"));
        assert_files_exist(icon);
    }
}
