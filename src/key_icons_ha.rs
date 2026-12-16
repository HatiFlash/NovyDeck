//! Automatic animated faces for the first-party Home Assistant plugin actions.
//!
//! Only used when the key has no image of its own (see `animated_default`): the plugin
//! manifest icon is replaced by catalog resources that already ship with the app. The
//! resting frame is always the *starting* state of the one-shot press transition.
use super::AnimatedDefault;
use crate::model::PluginBinding;
use serde_json::Value;

pub const PLUGIN_ID: &str = "com.novydeck.homeassistant";
const PREFIX: &str = "com.novydeck.homeassistant.";

const fn face(
    icon: &'static str,
    rest: &'static str,
    press: &'static str,
    on_rest: Option<&'static str>,
    on_press: Option<&'static str>,
) -> AnimatedDefault {
    AnimatedDefault {
        icon,
        rest,
        press,
        on_rest,
        on_press,
    }
}

/// Two-state faces for a generic toggle, chosen from the entity domain.
fn toggle_face(domain: &str) -> Option<AnimatedDefault> {
    Some(match domain {
        "light" => face(
            "lights/ampoule",
            "rest-eteinte.png",
            "allumer.gif",
            Some("rest-chaud-80.png"),
            Some("eteindre.gif"),
        ),
        "switch" | "input_boolean" => face(
            "home/plug",
            "rest-off.png",
            "allumer.gif",
            Some("rest-on.png"),
            Some("eteindre.gif"),
        ),
        "fan" => face(
            "home/fan",
            "rest-off.png",
            "demarrer.gif",
            Some("rest-vit3.png"),
            Some("arreter.gif"),
        ),
        "cover" => face(
            "home/shutter",
            "rest-ferme.png",
            "ouvrir.gif",
            Some("rest-ouvert.png"),
            Some("fermer.gif"),
        ),
        "lock" => face(
            "home/lock",
            "rest-verrouille.png",
            "deverrouiller.gif",
            Some("rest-deverrouille.png"),
            Some("verrouiller.gif"),
        ),
        "climate" => face(
            "home/ac",
            "rest-off.png",
            "allumer.gif",
            Some("rest-froid.png"),
            Some("eteindre.gif"),
        ),
        "alarm_control_panel" => face(
            "home/alarm",
            "rest-desarmee.png",
            "armer.gif",
            Some("rest-armee.png"),
            Some("desarmer.gif"),
        ),
        "vacuum" => face(
            "home/vacuum",
            "rest-base.png",
            "demarrer.gif",
            Some("rest-en-cours.png"),
            Some("retour.gif"),
        ),
        "media_player" => face(
            "media/play-pause",
            "rest-lecture.png",
            "to-pause.gif",
            Some("rest-pause.png"),
            Some("to-play.gif"),
        ),
        "scene" | "script" | "automation" | "button" | "input_button" => scene_face(),
        _ => return None,
    })
}

const fn scene_face() -> AnimatedDefault {
    face("home/scene", "rest-repos.png", "activer.gif", None, None)
}

fn domain_of(settings: &Value) -> Option<&str> {
    settings
        .get("entity")
        .and_then(Value::as_str)
        .and_then(|id| id.split_once('.'))
        .map(|(domain, _)| domain)
        .filter(|domain| !domain.is_empty())
}

fn service_face(settings: &Value) -> Option<AnimatedDefault> {
    let text = |key: &str| settings.get(key).and_then(Value::as_str).unwrap_or("");
    let (domain, service) = (text("domain"), text("service"));
    let data = text("data");
    // Generic `homeassistant.*` calls and targets: fall back on the entity domain.
    let target = if matches!(domain, "" | "homeassistant") {
        domain_of(settings).unwrap_or("")
    } else {
        domain
    };
    match (target, service) {
        (_, "toggle") => toggle_face(target).or_else(|| group_face(settings)),
        ("light", "turn_on") => Some(light_on_face(data)),
        ("light", "turn_off") => Some(face(
            "lights/ampoule",
            "rest-chaud-80.png",
            "eteindre.gif",
            None,
            None,
        )),
        ("light", _) => None,
        ("switch" | "input_boolean", "turn_on") => {
            Some(face("home/plug", "rest-off.png", "allumer.gif", None, None))
        }
        ("switch" | "input_boolean", "turn_off") => {
            Some(face("home/plug", "rest-on.png", "eteindre.gif", None, None))
        }
        ("fan", "turn_on") => Some(face("home/fan", "rest-off.png", "demarrer.gif", None, None)),
        ("fan", "turn_off") => Some(face("home/fan", "rest-vit3.png", "arreter.gif", None, None)),
        ("cover", "open_cover") => Some(face(
            "home/shutter",
            "rest-ferme.png",
            "ouvrir.gif",
            None,
            None,
        )),
        ("cover", "close_cover") => Some(face(
            "home/shutter",
            "rest-ouvert.png",
            "fermer.gif",
            None,
            None,
        )),
        ("cover", "set_cover_position") => Some(face(
            "home/shutter",
            "rest-ferme.png",
            "mi-course.gif",
            None,
            None,
        )),
        ("lock", "lock") => Some(face(
            "home/lock",
            "rest-deverrouille.png",
            "verrouiller.gif",
            None,
            None,
        )),
        ("lock", "unlock") => Some(face(
            "home/lock",
            "rest-verrouille.png",
            "deverrouiller.gif",
            None,
            None,
        )),
        ("climate", "set_temperature") => Some(face(
            "home/thermostat",
            "rest-repos19.png",
            "consigne.gif",
            None,
            None,
        )),
        ("climate", "turn_on") => Some(face("home/ac", "rest-off.png", "allumer.gif", None, None)),
        ("climate", "turn_off") => Some(face(
            "home/ac",
            "rest-froid.png",
            "eteindre.gif",
            None,
            None,
        )),
        ("alarm_control_panel", s) if s.starts_with("alarm_arm") => Some(face(
            "home/alarm",
            "rest-desarmee.png",
            "armer.gif",
            None,
            None,
        )),
        ("alarm_control_panel", "alarm_disarm") => Some(face(
            "home/alarm",
            "rest-armee.png",
            "desarmer.gif",
            None,
            None,
        )),
        ("vacuum", "start" | "turn_on") => Some(face(
            "home/vacuum",
            "rest-base.png",
            "demarrer.gif",
            None,
            None,
        )),
        ("vacuum", "return_to_base") => Some(face(
            "home/vacuum",
            "rest-en-cours.png",
            "retour.gif",
            None,
            None,
        )),
        ("media_player", "media_play_pause") => toggle_face("media_player"),
        ("media_player", "media_next_track") => {
            Some(face("media/next", "rest-actif.png", "skip.gif", None, None))
        }
        ("media_player", "media_previous_track") => Some(face(
            "media/previous",
            "rest-actif.png",
            "skip.gif",
            None,
            None,
        )),
        ("media_player", "volume_set" | "volume_up") => Some(face(
            "audio/master-speaker-ring",
            "rest-50.png",
            "raise.gif",
            None,
            None,
        )),
        ("media_player", "volume_down") => Some(face(
            "audio/master-speaker-ring",
            "rest-50.png",
            "lower.gif",
            None,
            None,
        )),
        ("scene" | "script" | "automation" | "button" | "input_button", _) => Some(scene_face()),
        _ => None,
    }
}

/// A group key has no entity domain: groups are lights in the plugin's main use case.
fn group_face(settings: &Value) -> Option<AnimatedDefault> {
    let group = settings.get("group").and_then(Value::as_str)?;
    (!group.is_empty()).then(|| {
        face(
            "lights/ampoule",
            "rest-chaud-80.png",
            "groupe.gif",
            None,
            None,
        )
    })
}

/// True when the (lowercased) service data carries a negative `brightness_step[_pct]`.
fn is_dimming(data: &str) -> bool {
    data.find("brightness_step")
        .and_then(|i| data[i..].split_once(':'))
        .is_some_and(|(_, rest)| {
            rest.trim_start_matches(|c: char| c.is_whitespace() || c == '"')
                .starts_with('-')
        })
}

fn light_on_face(data: &str) -> AnimatedDefault {
    let data = data.to_ascii_lowercase();
    if data.contains("brightness") && is_dimming(&data) {
        face(
            "lights/ampoule",
            "rest-chaud-80.png",
            "baisser.gif",
            None,
            None,
        )
    } else if data.contains("brightness") {
        face(
            "lights/ampoule",
            "rest-chaud-25.png",
            "ajuster.gif",
            None,
            None,
        )
    } else if [
        "color_temp",
        "kelvin",
        "rgb",
        "hs_color",
        "xy_color",
        "color_name",
    ]
    .iter()
    .any(|k| data.contains(k))
    {
        face(
            "lights/ampoule",
            "rest-chaud-60.png",
            "couleur.gif",
            None,
            None,
        )
    } else {
        face(
            "lights/ampoule",
            "rest-eteinte.png",
            "allumer.gif",
            None,
            None,
        )
    }
}

/// Catalog face for a Home Assistant plugin binding, `None` for other plugins and for
/// read-only actions (state display) which keep their static icon.
pub fn for_binding(binding: &PluginBinding) -> Option<AnimatedDefault> {
    if binding.plugin != PLUGIN_ID {
        return None;
    }
    let settings = &binding.settings;
    match binding.action.strip_prefix(PREFIX)? {
        "brightness" => Some(if settings["direction"] == "down" {
            face(
                "lights/ampoule",
                "rest-chaud-80.png",
                "baisser.gif",
                None,
                None,
            )
        } else {
            face(
                "lights/ampoule",
                "rest-chaud-25.png",
                "ajuster.gif",
                None,
                None,
            )
        }),
        "color_temp" => Some(face(
            "lights/ampoule",
            "rest-chaud-60.png",
            "couleur.gif",
            None,
            None,
        )),
        "cycle" => Some(face(
            "lights/ampoule",
            "rest-chaud-60.png",
            "couleur.gif",
            None,
            None,
        )),
        "scene" | "scenes_folder" => Some(scene_face()),
        "toggle" => domain_of(settings)
            .and_then(toggle_face)
            .or_else(|| group_face(settings))
            .or_else(|| service_face(settings)),
        "service" => service_face(settings),
        _ => None,
    }
}

#[cfg(test)]
#[path = "key_icons_ha_tests.rs"]
mod tests;
