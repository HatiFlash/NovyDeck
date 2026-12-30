//! Actions des logiciels Elgato Stream Deck et Stream Dock (FIFINE, AJAZZ, Mirabox…) traduites en
//! actions NovyDeck. Aucun code de plugin n'est lu ni lancé ici.
//!
//! Identifiants et réglages relevés dans des profils et des projets publics (faits seuls) :
//! Portfifine-Deck, LiteDock, FreeDock, OpenDeck-VSD-Inside-M18, StreamDock-Plugins.
use crate::i18n::{tr, trf};
use crate::model::Step;
use anyhow::{anyhow, bail, ensure, Result};
use serde_json::{json, Value};
use std::collections::HashMap;

const MAX_STEPS: usize = 256;

/// Ce que l'archive et ce PC apprennent sur les cibles des actions.
#[derive(Default)]
pub struct Context<'a> {
    /// Identifiant de page d'origine → identifiant NovyDeck.
    pub pages: Option<&'a HashMap<String, String>>,
    /// Pages dans l'ordre d'affichage (identifiants NovyDeck).
    pub order: &'a [String],
    /// Identifiant de profil d'origine → nom du profil importé.
    pub profiles: Option<&'a HashMap<String, String>>,
    /// Action de plugin utilisable (en minuscules) → plugin qui la fournit.
    pub plugins: Option<&'a HashMap<String, String>>,
}

/// Action confiée à un plugin : l'original, ou son équivalent NovyDeck.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginUse {
    pub plugin: String,
    pub action: String,
    pub settings: Value,
    pub name: String,
    pub equivalent: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Steps(Vec<Step>),
    Plugin(PluginUse),
}

pub fn text<'a>(v: &'a Value, names: &[&str]) -> Option<&'a str> {
    names
        .iter()
        .find_map(|n| v[*n].as_str())
        .filter(|s| !s.trim().is_empty())
}
fn number(v: &Value, names: &[&str]) -> Option<i64> {
    names.iter().find_map(|n| {
        v[*n]
            .as_i64()
            .or_else(|| v[*n].as_f64().map(|n| n as i64))
            .or_else(|| v[*n].as_str()?.trim().parse().ok())
    })
}
/// Identifiant de page ou de profil : sans suffixe de dossier, en minuscules.
pub fn id(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    lower.strip_suffix(".sdprofile").unwrap_or(&lower).into()
}
fn media(command: &str) -> Vec<Step> {
    vec![Step::Media {
        command: command.into(),
    }]
}
fn hotkey(keys: &str) -> Vec<Step> {
    vec![Step::Hotkey { keys: keys.into() }]
}
fn launch(program: &str, args: Vec<String>, focus_if_running: bool) -> Vec<Step> {
    vec![Step::Launch {
        program: program.into(),
        args,
        focus_if_running,
        hide_console: false,
    }]
}
fn device_volume(input: bool, action: &str, step: u8) -> Vec<Step> {
    vec![Step::DeviceVolume {
        input,
        device: "default".into(),
        action: action.into(),
        step,
        level: 50,
        hold_accelerate: false,
    }]
}
fn brightness(mode: &str) -> Vec<Step> {
    vec![Step::D6Brightness {
        mode: mode.into(),
        value: 10,
    }]
}

/// Nom court d'une action intégrée, commun aux deux logiciels.
fn builtin(uuid: &str) -> Option<&str> {
    ["com.elgato.streamdeck.", "com.hotspot.streamdock."]
        .iter()
        .find_map(|prefix| uuid.strip_prefix(prefix))
}

/// Traduit l'action d'une touche. L'erreur dit ce qui manquera.
pub fn key(a: &Value, ctx: &Context) -> Result<Outcome> {
    convert(a, ctx, 0)
}
fn convert(a: &Value, ctx: &Context, depth: usize) -> Result<Outcome> {
    ensure!(depth < 8, tr("Multi-action trop imbriquée"));
    let uuid = a["UUID"]
        .as_str()
        .ok_or_else(|| anyhow!(tr("Identifiant d’action absent")))?
        .to_ascii_lowercase();
    if let Some(steps) = native(&uuid, a, ctx, depth)? {
        ensure!(
            !steps.is_empty() && steps.len() <= MAX_STEPS,
            tr("Action vide ou trop longue")
        );
        return Ok(Outcome::Steps(steps));
    }
    if let Some(ours) = equivalent(&uuid, a) {
        return Ok(Outcome::Plugin(ours));
    }
    if builtin(&uuid).is_some_and(|short| {
        ["system.", "page.", "profile.", "multiactions.", "device."]
            .iter()
            .any(|family| short.starts_with(family))
    }) {
        bail!(trf(
            "Action sans équivalent dans NovyDeck ({uuid})",
            &[("uuid", &uuid)]
        ));
    }
    let action = a["UUID"].as_str().unwrap_or_default();
    let plugin = ctx
        .plugins
        .and_then(|known| known.get(&uuid).map(String::as_str))
        .or_else(|| a["Plugin"]["UUID"].as_str().filter(|id| !id.is_empty()))
        .or_else(|| action.rsplit_once('.').map(|(plugin, _)| plugin))
        .unwrap_or(action);
    Ok(Outcome::Plugin(PluginUse {
        plugin: plugin.into(),
        action: action.into(),
        settings: match &a["Settings"] {
            settings @ Value::Object(_) => settings.clone(),
            _ => json!({}),
        },
        name: a["Plugin"]["Name"]
            .as_str()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(plugin)
            .into(),
        equivalent: false,
    }))
}

/// Étapes d'une séquence : un plugin n'y entre que s'il est utilisable sur ce PC.
fn steps(actions: &[&Value], ctx: &Context, depth: usize) -> Result<Vec<Step>> {
    let mut result = Vec::new();
    for action in actions {
        match convert(action, ctx, depth + 1)? {
            Outcome::Steps(steps) => result.extend(steps),
            Outcome::Plugin(used) => {
                let known = ctx
                    .plugins
                    .is_some_and(|known| known.contains_key(&used.action.to_ascii_lowercase()));
                ensure!(
                    known,
                    trf(
                        "Plugin ou action non pris en charge ({action})",
                        &[("action", &used.action)]
                    )
                );
                result.push(Step::PluginAction {
                    plugin: used.plugin,
                    action: used.action,
                    settings: used.settings,
                    label: action["Name"].as_str().unwrap_or_default().into(),
                });
            }
        }
        ensure!(result.len() <= MAX_STEPS, tr("Plus de 256 étapes"));
    }
    Ok(result)
}
/// Suites d'actions d'une multi-action : une seule, ou une par état.
fn sequences(a: &Value) -> Vec<Vec<&Value>> {
    fn flat(value: &Value) -> Vec<&Value> {
        match value {
            Value::Array(list) => list.iter().collect(),
            // Stream Dock range les étapes par numéro : « 0 », « 1 », « 10 ».
            Value::Object(map) => {
                let mut entries: Vec<_> = map.iter().collect();
                entries.sort_by_key(|(k, _)| (k.parse::<u64>().unwrap_or(u64::MAX), k.as_str()));
                entries.into_iter().map(|(_, v)| v).collect()
            }
            _ => Vec::new(),
        }
    }
    let list = [
        &a["Actions"],
        &a["Settings"]["Actions"],
        &a["MultiActionData"],
    ]
    .into_iter()
    .map(flat)
    .find(|list| !list.is_empty())
    .unwrap_or_default();
    if list.iter().any(|item| item["UUID"].is_string()) {
        return vec![list];
    }
    list.into_iter()
        .map(|group| flat(&group["Actions"]))
        .filter(|group| !group.is_empty())
        .collect()
}

fn native(uuid: &str, a: &Value, ctx: &Context, depth: usize) -> Result<Option<Vec<Step>>> {
    let s = &a["Settings"];
    if let Some(steps) = obs(uuid, s)? {
        return Ok(Some(steps));
    }
    if let Some(steps) = audio(uuid, a) {
        return Ok(Some(steps));
    }
    if let Some(name) = uuid.strip_prefix("com.barraider.shadowplay.") {
        return shadowplay(name, nvidia_shortcut).map(Some);
    }
    if let Some(steps) = discord(uuid, ctx) {
        return Ok(Some(steps));
    }
    let Some(short) = builtin(uuid) else {
        return Ok(spotify(uuid));
    };
    let page = |raw: &str| ctx.pages.and_then(|pages| pages.get(&id(raw)).cloned());
    Ok(Some(match short {
        "system.hotkey" => combos(s)?
            .into_iter()
            .flat_map(|keys| hotkey(&keys))
            .collect(),
        "system.super.hotkey" => {
            let keys = text(s, &["display", "down"])
                .map(|keys| keys.replace(' ', ""))
                .ok_or_else(|| anyhow!(tr("Raccourci non réglé dans le profil d’origine")))?;
            crate::model::parse_hotkey(&keys)?;
            hotkey(&keys)
        }
        "system.hotkeyswitch" => {
            let mut keys = combos(s)?.into_iter();
            match (keys.next(), keys.next()) {
                (Some(a), Some(b)) => vec![Step::Toggle {
                    a: hotkey(&a),
                    b: hotkey(&b),
                }],
                (Some(a), None) => hotkey(&a),
                _ => bail!(tr("Raccourci non réglé dans le profil d’origine")),
            }
        }
        "system.website" => vec![Step::Url {
            url: text(s, &["path", "url", "Url"])
                .ok_or_else(|| anyhow!(tr("Adresse non réglée dans le profil d’origine")))?
                .into(),
        }],
        "system.text" | "plain.text" => {
            let mut steps = vec![Step::Text {
                text: text(s, &["text", "Text", "pastedText"])
                    .ok_or_else(|| anyhow!(tr("Texte vide dans le profil d’origine")))?
                    .into(),
            }];
            if ["isSendingEnter", "sendEnter", "SendEnter"]
                .iter()
                .any(|name| s[*name].as_bool().unwrap_or(false))
            {
                steps.extend(hotkey("ENTER"));
            }
            steps
        }
        "system.password" => bail!(tr("Mot de passe non importé, par sécurité")),
        "system.open" => open(
            text(s, &["path"])
                .ok_or_else(|| anyhow!(tr("Application non choisie dans le profil d’origine")))?,
            Vec::new(),
            false,
        )?,
        "system.openapp" | "system.openapps" => {
            let path = text(s, &["exec", "appPath", "bundle_path", "source", "path"])
                .ok_or_else(|| anyhow!(tr("Application non choisie dans le profil d’origine")))?;
            open(
                path,
                arguments(s["args"].as_str().unwrap_or_default()),
                s["bring_to_front"].as_bool().unwrap_or(false),
            )?
        }
        // Mêmes numéros dans les deux logiciels.
        "system.multimedia" => media(
            match number(s, &["actionIdx"])
                .ok_or_else(|| anyhow!(tr("Commande média non choisie dans le profil d’origine")))?
            {
                0 => "previous",
                1 => "play_pause",
                2 => "next",
                3 => "stop",
                4 => "mute",
                5 => "volume_up",
                6 => "volume_down",
                _ => bail!(tr("Commande média inconnue")),
            },
        ),
        "system.keybrightness" | "device.brightness" => {
            match number(s, &["actionIdx"]).unwrap_or(0) {
                0 => brightness("up"),
                1 => brightness("down"),
                _ => bail!(tr("Réglage de luminosité à refaire")),
            }
        }
        "system.sleep" | "device.devsleep" => vec![Step::D6Sleep],
        "system.volume" => device_volume(false, "toggle_mute", 5),
        "quickcontrol.microphone" => device_volume(true, "toggle_mute", 5),
        "profile.openchild" => {
            let raw = s["ProfileUUID"]
                .as_str()
                .ok_or_else(|| anyhow!(tr("Dossier non réglé dans le profil d’origine")))?;
            vec![Step::Folder {
                id: page(raw).ok_or_else(|| anyhow!(tr("Dossier cible absent du fichier")))?,
            }]
        }
        "profile.backtoparent" => vec![Step::Back],
        "profile.rotate" => {
            let raw = text(s, &["ProfileUUID"])
                .ok_or_else(|| anyhow!(tr("Profil non choisi dans le profil d’origine")))?;
            let name = ctx
                .profiles
                .and_then(|profiles| profiles.get(&id(raw)))
                .ok_or_else(|| anyhow!(tr("Profil cible absent du fichier")))?;
            vec![Step::Profile { name: name.clone() }]
        }
        "page.next" | "page.change" => vec![Step::PageNext],
        "page.previous" | "page.prev" => vec![Step::PagePrevious],
        "page.goto" => {
            let target = text(s, &["PageUUID", "ProfileUUID"])
                .and_then(page)
                .or_else(|| {
                    let index = number(s, &["PageIndex", "pageIndex"])?;
                    ctx.order
                        .get(usize::try_from(index - 1).ok()?.min(MAX_STEPS))
                        .cloned()
                })
                .ok_or_else(|| anyhow!(tr("Page cible absente du fichier")))?;
            vec![Step::Page { id: target }]
        }
        "page.indicator" => bail!(tr("NovyDeck affiche déjà la page dans sa fenêtre")),
        "multiactions"
        | "multiactions.routine"
        | "multiactions.routine2"
        | "multi.actions"
        | "multiactions.toggle" => {
            let groups = sequences(a);
            match groups.as_slice() {
                [] => bail!(tr("Multi-action vide")),
                [only] => steps(only, ctx, depth)?,
                [first, second] => vec![Step::Toggle {
                    a: steps(first, ctx, depth)?,
                    b: steps(second, ctx, depth)?,
                }],
                _ => bail!(tr("Alternance de plus de deux suites")),
            }
        }
        "multiactions.delay" | "multi.delay" => vec![Step::Delay {
            ms: number(s, &["delay", "Delay"])
                .and_then(|ms| u64::try_from(ms).ok())
                .ok_or_else(|| anyhow!(tr("Délai non réglé dans le profil d’origine")))?,
        }],
        "soundboard.playaudio" => vec![Step::PlaySound {
            path: text(s, &["path"])
                .ok_or_else(|| anyhow!(tr("Son non choisi dans le profil d’origine")))?
                .trim_matches('"')
                .into(),
            volume: number(s, &["volume"]).unwrap_or(100).clamp(0, 100) as u8,
        }],
        "soundboard.stopaudioplay" => vec![Step::StopSounds],
        "network.udp" => vec![Step::UdpSend {
            host: text(s, &["host", "ip", "address"])
                .unwrap_or("127.0.0.1")
                .into(),
            port: number(s, &["port"])
                .and_then(|port| u16::try_from(port).ok())
                .ok_or_else(|| anyhow!(tr("Port non réglé dans le profil d’origine")))?,
            text: text(s, &["message", "data"]).unwrap_or_default().into(),
        }],
        _ => match shortcut(short) {
            Some(steps) => steps,
            None => return Ok(None),
        },
    }))
}
/// Raccourcis prêts à l'emploi de Stream Dock.
fn shortcut(short: &str) -> Option<Vec<Step>> {
    let name = short
        .strip_prefix("hotkey.")
        .or_else(|| short.strip_prefix("touchbar."))
        .unwrap_or(short);
    Some(match name {
        "browser.back" => hotkey("BROWSER_BACK"),
        "browser.forward" => hotkey("BROWSER_FORWARD"),
        "browser.refresh" => hotkey("BROWSER_REFRESH"),
        "browser.collect" => hotkey("CTRL+D"),
        "quickcontrol.displaydesktop" | "showdesktop" => hotkey("WIN+D"),
        "quicktool.searchbar" => hotkey("WIN+S"),
        "quickcontrol.speechrecognition" | "dictation" => hotkey("WIN+H"),
        "quickcontrol.switchscreen" => hotkey("WIN+P"),
        "inputmethod" => hotkey("WIN+SPACE"),
        "screenlock" => hotkey("WIN+L"),
        "quicktool.notification" | "notificationcenter" => hotkey("WIN+N"),
        "quicktool.emoticons" => hotkey("WIN+PERIOD"),
        "screenshot" => hotkey("WIN+SHIFT+S"),
        "pr.copy" => hotkey("CTRL+C"),
        "pr.paste" => hotkey("CTRL+V"),
        "pr.cut" => hotkey("CTRL+X"),
        "pr.undo" => hotkey("CTRL+Z"),
        "pr.play" => hotkey("SPACE"),
        "pr.delete" => hotkey("DELETE"),
        "quickcontrol.volumedown" | "volumedown" => media("volume_down"),
        "quickcontrol.volumeup" | "volumeup" => media("volume_up"),
        "quickcontrol.mute" | "mute" => media("mute"),
        "playpause" => media("play_pause"),
        "nexttrack" => media("next"),
        "previoustrack" => media("previous"),
        "quicktool.calculator" => launch("calc.exe", Vec::new(), false),
        "quicktool.controlpanel" => launch("control.exe", Vec::new(), false),
        "quicktool.taskmanager" => launch("taskmgr.exe", Vec::new(), false),
        _ => return None,
    })
}
fn spotify(uuid: &str) -> Option<Vec<Step>> {
    Some(media(match uuid {
        "com.barraider.spotifyplaypause" => "play_pause",
        "com.barraider.spotifynext" => "next",
        "com.barraider.spotifyprevious" => "previous",
        _ => return None,
    }))
}
/// Les deux plugins OBS officiels : NovyDeck pilote OBS lui-même.
fn obs(uuid: &str, s: &Value) -> Result<Option<Vec<Step>>> {
    let Some(name) = uuid
        .strip_prefix("com.elgato.obsstudio.")
        .or_else(|| uuid.strip_prefix("com.hotspot.streamdock.obsstudio."))
    else {
        return Ok(None);
    };
    let toggle = || "toggle".to_string();
    Ok(Some(vec![match name {
        "record" => Step::ObsRecord { mode: toggle() },
        "record.pause" => Step::ObsRecord {
            mode: "pause".into(),
        },
        "stream" => Step::ObsStream { mode: toggle() },
        "virtualcam" | "virtualcamera" => Step::ObsVirtualCam { mode: toggle() },
        "replaybuffer" => Step::ObsReplay { mode: toggle() },
        "scene" => Step::ObsScene {
            name: text(s, &["scene", "sceneName", "sceneId"])
                .ok_or_else(|| anyhow!(tr("Scène OBS à choisir de nouveau")))?
                .into(),
        },
        "source" => Step::ObsSourceVisibility {
            scene: text(s, &["sceneitemscene", "scene"])
                .ok_or_else(|| anyhow!(tr("Source OBS à choisir de nouveau")))?
                .into(),
            source: text(s, &["sceneitemname", "source"])
                .ok_or_else(|| anyhow!(tr("Source OBS à choisir de nouveau")))?
                .into(),
            mode: toggle(),
        },
        "mixeraudio" => Step::ObsMute {
            input: text(s, &["source", "sourceName", "inputName", "sourceId"])
                .ok_or_else(|| anyhow!(tr("Source audio OBS à choisir de nouveau")))?
                .into(),
            mode: toggle(),
        },
        _ => bail!(trf(
            "Commande OBS sans équivalent ({name})",
            &[("name", &name)]
        )),
    }]))
}
/// Vrai si l'action vient de ce plugin, que son identifiant s'arrête là ou continue.
fn from(uuid: &str, plugin: &str) -> bool {
    uuid.strip_prefix(plugin)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}
/// Nom d'origine de l'action, sans majuscules : celui du plugin, pas le titre de la touche.
fn action_name(a: &Value) -> String {
    a["Name"].as_str().unwrap_or_default().trim().to_lowercase()
}
fn audio(uuid: &str, a: &Value) -> Option<Vec<Step>> {
    if from(uuid, "com.hotspot.volumecontroller") {
        // Les deux périphériques se choisissent ensuite : leurs noms d'origine ne suffisent pas.
        let input = match action_name(a).as_str() {
            "switch output device" => false,
            "switch input device" => true,
            _ => return None,
        };
        return Some(vec![Step::AudioSwitch {
            first: String::new(),
            second: String::new(),
            input,
            first_label: String::new(),
            second_label: String::new(),
            first_icon: String::new(),
            second_icon: String::new(),
            third: String::new(),
            third_label: String::new(),
            third_icon: String::new(),
        }]);
    }
    match uuid {
        "com.elgato.volume-controller.output-device-control" => {
            Some(device_volume(false, "toggle_mute", 5))
        }
        "com.elgato.volume-controller.input-device-control" => {
            Some(device_volume(true, "toggle_mute", 5))
        }
        _ => None,
    }
}

/// Raccourcis NVIDIA : nom dans le registre, puis touches d'origine de l'application NVIDIA.
fn shadowplay(name: &str, saved: fn(&str) -> Option<Vec<u16>>) -> Result<Vec<Step>> {
    let (value, default): (&str, &[u16]) = match name {
        "save" => ("DVRHKey", &[18, 121]),
        "replay" => ("IRToggleHKey", &[18, 16, 121]),
        "record" => ("ManualHKey", &[18, 120]),
        "screenshot" => ("ScreenshotHKey", &[18, 112]),
        "fps" => ("PMOCOverlayHKey", &[18, 82]),
        "mic" => ("MicToggleHKey", &[17, 18, 77]),
        "settings" => ("GFEOverlayHKeyV2", &[18, 90]),
        "gamefilteredit" => ("FSUIHKeyV1", &[18, 114]),
        "gamefilter" => ("FSToggleHKey", &[]),
        "gamefilternext" => ("FSPresetHKey", &[]),
        // Diffusion, caméra, incrustations : retirées de l'application NVIDIA actuelle.
        _ => bail!(tr("Commande NVIDIA qui n’existe plus")),
    };
    let codes = saved(value).unwrap_or_else(|| default.to_vec());
    let missing = || anyhow!(tr("Raccourci à choisir dans l’application NVIDIA"));
    let mut keys = Vec::new();
    for (code, modifier) in [(17, "CTRL"), (18, "ALT"), (16, "SHIFT"), (91, "WIN")] {
        if codes.contains(&code) {
            keys.push(modifier.to_string());
        }
    }
    let main = codes
        .iter()
        .find(|code| ![16, 17, 18, 91].contains(*code))
        .ok_or_else(missing)?;
    keys.push(vk_name(*main).ok_or_else(missing)?);
    Ok(hotkey(&keys.join("+")))
}
/// Raccourci choisi par l'utilisateur dans l'application NVIDIA de ce PC.
fn nvidia_shortcut(name: &str) -> Option<Vec<u16>> {
    if cfg!(test) {
        return None;
    }
    let read = |name: String| -> Option<u16> {
        use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_ANY};
        let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let path = wide("Software\\NVIDIA Corporation\\Global\\ShadowPlay\\NVSPCAPS");
        let (name, mut data, mut size) = (wide(&name), [0u8; 16], 16u32);
        // SAFETY: chaînes terminées par zéro et tampon de la taille annoncée.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                path.as_ptr(),
                name.as_ptr(),
                RRF_RT_ANY,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (status == 0 && size > 0).then(|| u16::from(data[0]))
    };
    let count = read(format!("{name}Count"))?.min(6);
    (0..count).map(|n| read(format!("{name}{n}"))).collect()
}
/// Micro et casque de Discord, si le plugin d'origine ne peut pas servir ici. Le même raccourci est
/// à choisir une fois dans Discord.
fn discord(uuid: &str, ctx: &Context) -> Option<Vec<Step>> {
    let keys = match uuid {
        "com.elgato.discord.mute" => DISCORD_MUTE,
        "com.elgato.discord.deafen" => DISCORD_DEAFEN,
        _ => return None,
    };
    let usable = ctx.plugins.is_some_and(|known| known.contains_key(uuid));
    (!usable).then(|| hotkey(keys))
}
pub const DISCORD_MUTE: &str = "CTRL+SHIFT+F13";
pub const DISCORD_DEAFEN: &str = "CTRL+SHIFT+F14";

/// Entité et commande d'une touche du plugin Home Assistant le plus répandu, toutes versions.
fn home_assistant(s: &Value) -> Option<(&'static str, Value)> {
    let press = &s["button"]["serviceShortPress"];
    let entity = [
        &s["display"]["entityId"],
        &s["entityId"],
        &press["entityId"],
    ]
    .into_iter()
    .find_map(|id| id.as_str().filter(|id| id.contains('.')))?;
    let (domain, service) = match press["serviceId"]
        .as_str()
        .and_then(|id| id.split_once('.'))
    {
        Some((domain, service)) => (domain, service),
        None => (
            s["domain"].as_str().unwrap_or_default(),
            text(&s["service"], &["id"]).unwrap_or_default(),
        ),
    };
    Some(match service {
        "" => ("state", json!({ "entity": entity })),
        "toggle" => ("toggle", json!({ "entity": entity })),
        _ => {
            let target = press["entityId"].as_str().filter(|id| id.contains('.'));
            // Un modèle Jinja n'est pas du JSON : la touche garde la commande, sans ses données.
            let data = press["serviceData"]
                .as_str()
                .filter(|data| serde_json::from_str::<Value>(data).is_ok_and(|v| v.is_object()))
                .unwrap_or_default();
            (
                "service",
                json!({ "entity": target.unwrap_or(entity), "domain": domain, "service": service, "data": data }),
            )
        }
    })
}

/// Plugins du magasin NovyDeck qui remplacent un plugin tiers.
fn equivalent(uuid: &str, a: &Value) -> Option<PluginUse> {
    let s = &a["Settings"];
    let ours = |plugin: &str, action: &str, settings: Value, name: &str| {
        Some(PluginUse {
            plugin: format!("com.novydeck.{plugin}"),
            action: format!("com.novydeck.{plugin}.{action}"),
            settings,
            name: name.into(),
            equivalent: true,
        })
    };
    let weather = || {
        let city = text(s, &["inputCity", "city", "cityName", "location"]).unwrap_or_default();
        ours(
            "weather",
            "current",
            json!({ "city": city }),
            "NovyDeck Weather",
        )
    };
    let timer = |seconds: i64| {
        ours(
            "clock",
            "timer",
            json!({ "seconds": seconds.clamp(1, 86_400) }),
            "NovyDeck Clock",
        )
    };
    let part = |names: &[&str]| names.iter().any(|name| uuid.starts_with(name));
    if part(&[
        "com.hotspot.streamdock.weather",
        "com.mirabox.streamdock.weather",
    ]) {
        return weather();
    }
    if uuid.starts_with("de.perdoctus.streamdeck.homeassistant.") {
        let (action, settings) = home_assistant(s)?;
        return ours("homeassistant", action, settings, "NovyDeck Home Assistant");
    }
    if from(uuid, "com.hotspot.streamdock.discord") {
        let action = match action_name(a).as_str() {
            "麦克风静音" | "mute" | "microphone mute" => "mute",
            "耳机静音" | "deafen" | "headphone mute" => "deafen",
            _ => return None,
        };
        return ours("discord", action, json!({}), "NovyDeck Discord");
    }
    if from(uuid, "com.dahnandpartners.ytticker") {
        // Le nom du champ d'origine n'est pas connu : seule une chaîne reconnaissable est reprise.
        let is_channel = |text: &&str| {
            text.contains("youtube.com/")
                || text.len() > 1 && text.starts_with('@')
                || text.len() == 24 && text.starts_with("UC")
        };
        let mut texts = s.as_object().into_iter().flat_map(|all| all.values());
        let channel = texts.find_map(|v| v.as_str().map(str::trim).filter(is_channel));
        let settings = channel.map_or(json!({}), |channel| json!({ "channel": channel }));
        return ours("youtube", "videos", settings, "NovyDeck YouTube Live");
    }
    if from(uuid, "com.hotspot.streamdock.hotkey.ets2") {
        let (action, command) = match action_name(a).as_str() {
            "ignition/shutdown" => ("engine", "engine"),
            "cruise control" => ("cruise", "cruiectrl"),
            "boosting speed" => ("cruise", "cruiectrlinc"),
            "reduce speed" => ("cruise", "cruiectrldec"),
            "headlight" => ("lights", "light"),
            "high beam" => ("lights", "hblight"),
            "flashing headlights" => ("lights", "lighthorn"),
            "handbrake" => ("brake", "parkingbrake"),
            "horns" => ("horn", "horn"),
            "upshift" => ("gear", "gearup"),
            "downshift" => ("gear", "geardown"),
            "windshield wiper" => ("truck", "wipers"),
            "double flashing light" => ("signal", "flasher4way"),
            "left turn signal" => ("signal", "lblinker"),
            "right turn signal" => ("signal", "rblinker"),
            _ => return None,
        };
        let settings = json!({ "command": command });
        return ours("eurotruck", action, settings, "NovyDeck Euro Truck");
    }
    match uuid {
        "com.elgato.cpu.cpu" => ours("sysmonitor", "cpu", json!({}), "NovyDeck System Monitor"),
        "com.elgato.counter.action" => ours(
            "counter",
            "counter",
            json!({ "value": number(s, &["keyPressCounter"]).unwrap_or(0) }),
            "NovyDeck Counter",
        ),
        "com.elgato.analogclock.action" => ours("clock", "clock", json!({}), "NovyDeck Clock"),
        "com.mirabox.streamdock.time.action1"
        | "com.hotspot.streamdock.time.action1"
        | "com.mirabox.streamdock.datetime.action1" => {
            ours("clock", "clock", json!({}), "NovyDeck Clock")
        }
        "com.mirabox.streamdock.time.action2"
        | "com.hotspot.streamdock.time.action2"
        | "com.hotspot.streamdock.stopwatch.stopwatch" => {
            ours("clock", "stopwatch", json!({}), "NovyDeck Clock")
        }
        "com.mirabox.streamdock.time.action3" | "com.hotspot.streamdock.time.action3" => {
            timer(number(s, &["timing"]).unwrap_or(300_000) / 1000)
        }
        "com.elgato.streamdeck.system.timer" => {
            timer(number(s, &["duration", "seconds", "time"]).unwrap_or(300))
        }
        "com.hotspot.streamdock.memo.action1" | "com.hotspot.streamdock.memo.action2" => ours(
            "counter",
            "note",
            json!({ "text": text(s, &["content", "title"]).unwrap_or_default() }),
            "NovyDeck Counter",
        ),
        _ => None,
    }
}

/// Molette : un cran à gauche, l'appui, un cran à droite.
pub fn dial(a: &Value, ctx: &Context) -> Result<[Vec<Step>; 3]> {
    let uuid = a["UUID"]
        .as_str()
        .ok_or_else(|| anyhow!(tr("Identifiant d’action absent")))?
        .to_ascii_lowercase();
    let s = &a["Settings"];
    let amount = number(s, &["volumeStep", "volValue"])
        .unwrap_or(5)
        .clamp(1, 100) as u8;
    let input = uuid.ends_with("input-device-control");
    if input || uuid.ends_with("output-device-control") || builtin(&uuid) == Some("system.volume") {
        return Ok([
            device_volume(input, "down", amount),
            device_volume(input, "toggle_mute", amount),
            device_volume(input, "up", amount),
        ]);
    }
    Ok(match builtin(&uuid) {
        Some("page.change") => [vec![Step::PagePrevious], Vec::new(), vec![Step::PageNext]],
        Some("system.keybrightness" | "device.brightness") => {
            [brightness("down"), Vec::new(), brightness("up")]
        }
        // Stream Dock : gauche, droite, appui.
        Some("system.hotkey") if a["Controller"].is_string() => {
            let mut sides = [Vec::new(), Vec::new(), Vec::new()];
            let list = s["Hotkeys"].as_array().cloned().unwrap_or_default();
            for (entry, side) in list.iter().zip([0, 2, 1]) {
                if let Some(keys) = combo(entry)? {
                    sides[side] = hotkey(&keys);
                }
            }
            ensure!(
                sides.iter().any(|side| !side.is_empty()),
                tr("Raccourci non réglé dans le profil d’origine")
            );
            sides
        }
        // « Déclencheur d'action » : gauche, appui, droite.
        Some("keys.adaptor") => {
            let list = a["Actions"].as_array().cloned().unwrap_or_default();
            let side = |index: usize| match list.get(index) {
                Some(action) if action["UUID"].is_string() => steps(&[action], ctx, 0),
                _ => Ok(Vec::new()),
            };
            let sides = [side(0)?, side(1)?, side(2)?];
            ensure!(
                sides.iter().any(|side| !side.is_empty()),
                tr("Molette vide")
            );
            sides
        }
        _ => match key(a, ctx)? {
            Outcome::Steps(press) => [Vec::new(), press, Vec::new()],
            Outcome::Plugin(used) => bail!(trf(
                "Molette pilotée par un plugin ({name})",
                &[("name", &used.name)]
            )),
        },
    })
}

/// Arguments d'une ligne de commande, guillemets compris.
fn arguments(line: &str) -> Vec<String> {
    let (mut list, mut current, mut quoted) = (Vec::new(), String::new(), false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    list.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        list.push(current);
    }
    list
}
fn open(path: &str, args: Vec<String>, focus: bool) -> Result<Vec<Step>> {
    let path = path.trim();
    if path.starts_with("https://") || path.starts_with("http://") {
        return Ok(vec![Step::Url { url: path.into() }]);
    }
    // « "C:\App\app.exe" --option » : le programme, puis ses arguments.
    let (path, mut rest) = match path.strip_prefix('"').and_then(|p| p.split_once('"')) {
        Some((program, rest)) => (program, arguments(rest)),
        None => (path, Vec::new()),
    };
    rest.extend(args);
    ensure!(
        !path.is_empty() && !path.contains('"'),
        tr("Chemin illisible")
    );
    ensure!(
        !path.starts_with('/') && !path.to_ascii_lowercase().ends_with(".app"),
        tr("Chemin macOS : application à choisir de nouveau")
    );
    if path.to_ascii_lowercase().ends_with(".exe") {
        return Ok(launch(path, rest, focus));
    }
    // Dossier, document ou raccourci : l'Explorateur sait l'ouvrir.
    ensure!(rest.is_empty(), tr("Arguments non convertibles"));
    Ok(launch("explorer.exe", vec![path.replace('/', "\\")], false))
}

fn combos(s: &Value) -> Result<Vec<String>> {
    let hotkeys = s["Hotkeys"]
        .as_array()
        .ok_or_else(|| anyhow!(tr("Raccourci non réglé dans le profil d’origine")))?;
    let mut list = Vec::new();
    for entry in hotkeys {
        list.extend(combo(entry)?);
    }
    ensure!(
        !list.is_empty(),
        tr("Raccourci non réglé dans le profil d’origine")
    );
    Ok(list)
}
/// Une combinaison ; `None` pour un emplacement laissé vide.
fn combo(k: &Value) -> Result<Option<String>> {
    let qt = k["QTKeyCode"].as_u64().and_then(qt_vk);
    let vk = match k["VKeyCode"].as_i64() {
        // macOS n'enregistre pas de code Windows : le code Qt fait foi.
        None | Some(0) => match qt {
            Some(vk) => vk,
            None => return Ok(None),
        },
        Some(code) if code < 0 => return Ok(None),
        Some(code) => u16::try_from(code).map_err(|_| {
            anyhow!(tr(
                "Code de touche Windows hors limites : action non convertie"
            ))
        })?,
    };
    ensure!(
        qt.is_none_or(|qt| qt == vk),
        tr("Codes de touche Windows/Qt incohérents : à reconfigurer")
    );
    let bits = k["KeyModifiers"].as_u64().unwrap_or(0);
    let mut names = Vec::new();
    for (flag, bit, name) in [
        ("KeyCtrl", 2, "CTRL"),
        ("KeyOption", 4, "ALT"),
        ("KeyShift", 1, "SHIFT"),
        ("KeyCmd", 8, "WIN"),
    ] {
        if k[flag].as_bool().unwrap_or(bits < 16 && bits & bit != 0) {
            names.push(name.to_string());
        }
    }
    names.push(vk_name(vk).ok_or_else(|| {
        anyhow!(trf(
            "Touche Windows {vk} non prise en charge",
            &[("vk", &vk)]
        ))
    })?);
    Ok(Some(names.join("+")))
}
fn vk_name(vk: u16) -> Option<String> {
    Some(match vk {
        65..=90 | 48..=57 => (vk as u8 as char).to_string(),
        112..=135 => format!("F{}", vk - 111),
        8 => "BACKSPACE".into(),
        9 => "TAB".into(),
        13 => "ENTER".into(),
        27 => "ESC".into(),
        32 => "SPACE".into(),
        33 => "PAGEUP".into(),
        34 => "PAGEDOWN".into(),
        35 => "END".into(),
        36 => "HOME".into(),
        37 => "LEFT".into(),
        38 => "UP".into(),
        39 => "RIGHT".into(),
        40 => "DOWN".into(),
        45 => "INSERT".into(),
        46 => "DELETE".into(),
        0xBA => "SEMICOLON".into(),
        0xBB => "PLUS".into(),
        0xBC => "COMMA".into(),
        0xBD => "MINUS".into(),
        0xBE => "PERIOD".into(),
        0xBF => "SLASH".into(),
        0xC0 => "BACKTICK".into(),
        0xDB => "LBRACKET".into(),
        0xDC => "BACKSLASH".into(),
        0xDD => "RBRACKET".into(),
        0xDE => "QUOTE".into(),
        0xA6 => "BROWSER_BACK".into(),
        0xA7 => "BROWSER_FORWARD".into(),
        0xA8 => "BROWSER_REFRESH".into(),
        _ => return None,
    })
}
fn qt_vk(qt: u64) -> Option<u16> {
    Some(match qt {
        48..=57 | 65..=90 | 32 => qt as u16,
        16777216 => 27,
        16777217 => 9,
        16777219 => 8,
        16777220 | 16777221 => 13,
        16777222 => 45,
        16777223 => 46,
        16777232 => 36,
        16777233 => 35,
        16777234 => 37,
        16777235 => 38,
        16777236 => 39,
        16777237 => 40,
        16777238 => 33,
        16777239 => 34,
        16777264..=16777287 => (qt - 16777264 + 112) as u16,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(uuid: &str, settings: Value) -> Result<Outcome> {
        key(
            &json!({"UUID": uuid, "Name": "Test", "Settings": settings}),
            &Context::default(),
        )
    }
    fn native_steps(uuid: &str, settings: Value) -> Vec<Step> {
        match one(uuid, settings).unwrap() {
            Outcome::Steps(steps) => steps,
            other => panic!("{uuid} : {other:?}"),
        }
    }
    #[test]
    fn elgato_and_stream_dock_share_the_same_builtin_actions() {
        for brand in ["com.elgato.streamdeck", "com.hotspot.streamdock"] {
            let at =
                |name: &str, settings: Value| native_steps(&format!("{brand}.{name}"), settings);
            for (index, command) in [
                (0, "previous"),
                (1, "play_pause"),
                (2, "next"),
                (4, "mute"),
                (5, "volume_up"),
                (6, "volume_down"),
            ] {
                assert_eq!(
                    at("system.multimedia", json!({ "actionIdx": index })),
                    media(command)
                );
            }
            assert_eq!(
                at("system.website", json!({"path": "https://example.com"})),
                vec![Step::Url {
                    url: "https://example.com".into()
                }]
            );
            assert_eq!(at("profile.backtoparent", json!({})), vec![Step::Back]);
        }
    }
    #[test]
    fn several_combinations_are_played_in_order_and_empty_slots_ignored() {
        let empty = json!({"VKeyCode": -1, "QTKeyCode": 33554431, "KeyModifiers": 0});
        let keys = json!({"Hotkeys": [
            {"KeyCtrl": true, "VKeyCode": 67, "QTKeyCode": 67},
            {"KeyModifiers": 5, "VKeyCode": 0xBC},
            empty
        ]});
        assert_eq!(
            native_steps("com.elgato.streamdeck.system.hotkey", keys.clone()),
            [hotkey("CTRL+C"), hotkey("ALT+SHIFT+COMMA")].concat()
        );
        assert_eq!(
            native_steps("com.elgato.streamdeck.system.hotkeyswitch", keys),
            vec![Step::Toggle {
                a: hotkey("CTRL+C"),
                b: hotkey("ALT+SHIFT+COMMA")
            }]
        );
        // Enregistré sur Mac : seul le code Qt est utilisable.
        assert_eq!(
            native_steps(
                "com.elgato.streamdeck.system.hotkey",
                json!({"Hotkeys": [{"KeyCtrl": true, "VKeyCode": 0, "QTKeyCode": 67}]})
            ),
            hotkey("CTRL+C")
        );
    }
    #[test]
    fn programs_folders_and_links_open_with_their_arguments() {
        let open = |path: &str| one("com.elgato.streamdeck.system.open", json!({ "path": path }));
        assert_eq!(
            open("\"C:\\App\\app.exe\" --mode \"deux mots\"").unwrap(),
            Outcome::Steps(launch(
                "C:\\App\\app.exe",
                vec!["--mode".into(), "deux mots".into()],
                false
            ))
        );
        assert_eq!(
            open("C:/Users/moi/Documents").unwrap(),
            Outcome::Steps(launch(
                "explorer.exe",
                vec!["C:\\Users\\moi\\Documents".into()],
                false
            ))
        );
        assert!(open("/Applications/Notes.app").is_err());
        assert_eq!(
            native_steps(
                "com.elgato.streamdeck.system.openapp",
                json!({"exec": "C:\\Chat\\Update.exe", "args": "--processStart Chat.exe", "bring_to_front": true})
            ),
            launch(
                "C:\\Chat\\Update.exe",
                vec!["--processStart".into(), "Chat.exe".into()],
                true
            )
        );
    }
    #[test]
    fn multi_actions_keep_both_sides_and_refuse_a_missing_plugin() {
        let site = |url: &str| json!({"UUID": "com.elgato.streamdeck.system.website", "Settings": {"path": url}});
        let wait =
            json!({"UUID": "com.elgato.streamdeck.multiactions.delay", "Settings": {"delay": 250}});
        let multi = |actions: Value| json!({"UUID": "com.elgato.streamdeck.multiactions.routine2", "Actions": actions});
        let ctx = Context::default();
        let url = |url: &str| Step::Url { url: url.into() };
        assert_eq!(
            key(
                &multi(json!([{"Actions": [site("https://a.fr"), wait]}, {"Actions": [site("https://b.fr")]}])),
                &ctx
            )
            .unwrap(),
            Outcome::Steps(vec![Step::Toggle {
                a: vec![url("https://a.fr"), Step::Delay { ms: 250 }],
                b: vec![url("https://b.fr")]
            }])
        );
        // Stream Dock numérote ses étapes : 10 vient après 2.
        assert_eq!(
            key(
                &multi(
                    json!([{"Actions": {"10": site("https://c.fr"), "2": site("https://b.fr")}}])
                ),
                &ctx
            )
            .unwrap(),
            Outcome::Steps(vec![url("https://b.fr"), url("https://c.fr")])
        );
        let plugin =
            json!({"UUID": "fr.exemple.lampe.on", "Name": "Lampe", "Settings": {"piece": 1}});
        let mixed = multi(json!([{"Actions": [site("https://a.fr"), plugin]}]));
        assert!(key(&mixed, &ctx).is_err());
        let known = HashMap::from([("fr.exemple.lampe.on".into(), "fr.exemple.lampe".into())]);
        let ctx = Context {
            plugins: Some(&known),
            ..Context::default()
        };
        assert!(matches!(key(&mixed, &ctx).unwrap(), Outcome::Steps(steps)
            if matches!(&steps[1], Step::PluginAction { plugin, settings, .. }
                if plugin == "fr.exemple.lampe" && settings["piece"] == 1)));
    }
    #[test]
    fn known_plugins_become_native_or_ours_and_others_keep_their_settings() {
        assert_eq!(
            native_steps(
                "com.elgato.obsstudio.scene",
                json!({"scene": "Camera", "target": "preview"})
            ),
            vec![Step::ObsScene {
                name: "Camera".into()
            }]
        );
        assert_eq!(
            native_steps("com.barraider.spotifynext", json!({})),
            media("next")
        );
        let Outcome::Plugin(weather) = one(
            "com.hotspot.streamdock.weather.action1",
            json!({"inputCity": "Lyon"}),
        )
        .unwrap() else {
            panic!()
        };
        let Outcome::Plugin(counter) =
            one("com.elgato.counter.action", json!({"keyPressCounter": 12})).unwrap()
        else {
            panic!()
        };
        assert_eq!(counter.action, "com.novydeck.counter.counter");
        assert_eq!(counter.settings["value"], 12);
        assert!(weather.equivalent);
        assert_eq!(weather.plugin, "com.novydeck.weather");
        assert_eq!(weather.settings["city"], "Lyon");
        let Outcome::Plugin(other) = one(
            "com.elgato.discord.soundboard",
            json!({"isInMultiAction": false}),
        )
        .unwrap() else {
            panic!()
        };
        assert!(!other.equivalent);
        assert_eq!(other.plugin, "com.elgato.discord");
        assert_eq!(other.settings["isInMultiAction"], false);
        // Un mot de passe enregistré en clair n'est jamais recopié.
        let refused = one(
            "com.hotspot.streamdock.system.password",
            json!({"password": "secret"}),
        )
        .unwrap_err()
        .to_string();
        assert!(!refused.contains("secret"));
    }
    #[test]
    fn nvidia_and_discord_keys_work_without_their_plugin() {
        let keys = |uuid: &str| match native_steps(uuid, json!({})).as_slice() {
            [Step::Hotkey { keys }] => {
                crate::model::parse_hotkey(keys).unwrap();
                keys.clone()
            }
            other => panic!("{other:?}"),
        };
        assert_eq!(keys("com.barraider.shadowplay.save"), "ALT+F10");
        assert_eq!(keys("com.barraider.shadowplay.replay"), "ALT+SHIFT+F10");
        assert_eq!(keys("com.barraider.shadowplay.mic"), "CTRL+ALT+M");
        assert_eq!(keys("com.elgato.discord.mute"), DISCORD_MUTE);
        assert_eq!(keys("com.elgato.discord.deafen"), DISCORD_DEAFEN);
        // Le raccourci choisi par l'utilisateur dans NVIDIA passe avant celui d'origine.
        assert_eq!(
            shadowplay("save", |_| Some(vec![17, 16, 83])).unwrap(),
            hotkey("CTRL+SHIFT+S")
        );
        assert!(shadowplay("save", |_| Some(vec![])).is_err());
        assert!(one("com.barraider.shadowplay.broadcast", json!({})).is_err());
        // Le plugin d'origine, s'il est utilisable ici, garde ses touches.
        let known = HashMap::from([(
            "com.elgato.discord.mute".to_string(),
            "com.elgato.discord".to_string(),
        )]);
        let ctx = Context {
            plugins: Some(&known),
            ..Context::default()
        };
        assert!(matches!(
            key(&json!({"UUID": "com.elgato.discord.mute"}), &ctx).unwrap(),
            Outcome::Plugin(_)
        ));
    }
    #[test]
    fn the_youtube_ticker_keeps_its_channel_when_it_is_clear() {
        let read = |settings: Value| match one("com.dahnandpartners.ytticker.action", settings) {
            Ok(Outcome::Plugin(used)) if used.equivalent => {
                assert_eq!(used.action, "com.novydeck.youtube.videos");
                used.settings
            }
            other => panic!("{other:?}"),
        };
        for channel in ["@NovyDeck", "https://www.youtube.com/@NovyDeck"] {
            assert_eq!(
                read(json!({"title": "Ma chaîne", "x": channel, "n": 3})),
                json!({ "channel": channel })
            );
        }
        assert_eq!(read(json!({"title": "Ma chaîne"})), json!({}));
        assert_eq!(read(Value::Null), json!({}));
    }
    /// Noms relevés dans les demandes #18, #20 et #21.
    #[test]
    fn stream_dock_plugins_become_our_own() {
        let read = |uuid: &str, name: &str| {
            key(
                &json!({"UUID": uuid, "Name": name, "Settings": {}}),
                &Context::default(),
            )
            .unwrap()
        };
        let ours = |uuid: &str, name: &str| match read(uuid, name) {
            Outcome::Plugin(used) if used.equivalent => {
                let action = used.action.rsplit('.').next().unwrap().to_string();
                let command = used.settings["command"].as_str().unwrap_or("").to_string();
                (used.plugin, action, command)
            }
            other => panic!("{name} : {other:?}"),
        };
        let expect = |plugin: &str, action: &str, command: &str| {
            let plugin = format!("com.novydeck.{plugin}");
            (plugin, action.to_string(), command.to_string())
        };
        let discord = "com.hotspot.streamdock.discord.action1";
        assert_eq!(ours(discord, "麦克风静音"), expect("discord", "mute", ""));
        assert_eq!(ours(discord, "耳机静音"), expect("discord", "deafen", ""));
        let truck = "com.hotspot.streamdock.hotkey.ets2.action1";
        for (name, action, command) in [
            ("Ignition/Shutdown", "engine", "engine"),
            ("Cruise Control", "cruise", "cruiectrl"),
            ("Boosting Speed", "cruise", "cruiectrlinc"),
            ("Reduce Speed", "cruise", "cruiectrldec"),
            ("Headlight", "lights", "light"),
            ("High Beam", "lights", "hblight"),
            ("Handbrake", "brake", "parkingbrake"),
            ("Horns", "horn", "horn"),
            ("Upshift", "gear", "gearup"),
            ("Downshift", "gear", "geardown"),
            ("Windshield Wiper", "truck", "wipers"),
            ("Flashing Headlights", "lights", "lighthorn"),
            ("Double Flashing Light", "signal", "flasher4way"),
            ("Left Turn Signal", "signal", "lblinker"),
            ("Right Turn Signal", "signal", "rblinker"),
        ] {
            assert_eq!(ours(truck, name), expect("eurotruck", action, command));
        }
        let volume = "com.hotspot.VolumeController.switch";
        for (name, mic) in [
            ("Switch Output Device", false),
            ("Switch Input Device", true),
        ] {
            match read(volume, name) {
                Outcome::Steps(steps) => assert!(
                    matches!(steps.as_slice(), [Step::AudioSwitch { input, .. }] if *input == mic)
                ),
                other => panic!("{name} : {other:?}"),
            }
        }
        // Une action inconnue garde son plugin d'origine : elle reste à demander.
        for (uuid, name) in [
            (discord, "语音板"),
            (truck, "Autre"),
            (volume, "系统音量控制器"),
            ("com.hotspot.streamdock.discordance.x", "mute"),
        ] {
            assert!(matches!(read(uuid, name), Outcome::Plugin(used) if !used.equivalent));
        }
    }
    #[test]
    fn home_assistant_keys_keep_their_entity_and_command() {
        let ours =
            |settings: Value| match one("de.perdoctus.streamdeck.homeassistant.entity", settings)
                .unwrap()
            {
                Outcome::Plugin(used) => used,
                other => panic!("{other:?}"),
            };
        let used = ours(json!({"version":5,"display":{"entityId":"light.salon"},
            "button":{"serviceShortPress":{"serviceId":"light.toggle","entityId":"light.salon"}}}));
        assert!(used.equivalent);
        assert_eq!(used.action, "com.novydeck.homeassistant.toggle");
        assert_eq!(used.settings, json!({"entity": "light.salon"}));
        let used = ours(json!({"version":5,"display":{"entityId":"light.salon"},
            "button":{"serviceShortPress":{"serviceId":"light.turn_on","serviceData":"{\"brightness\":80}"}}}));
        assert_eq!(used.action, "com.novydeck.homeassistant.service");
        assert_eq!(used.settings["service"], "turn_on");
        assert_eq!(used.settings["data"], "{\"brightness\":80}");
        let used = ours(json!({"domain":"sensor","entityId":"sensor.salon"}));
        assert_eq!(used.action, "com.novydeck.homeassistant.state");
        // Sans entité, la touche d'origine est signalée telle quelle.
        assert!(!ours(json!({})).equivalent);
    }
    #[test]
    fn dials_give_three_actions() {
        let ctx = Context::default();
        let volume = json!({"UUID": "com.elgato.volume-controller.output-device-control", "Settings": {"volumeStep": "3"}});
        assert_eq!(
            dial(&volume, &ctx).unwrap(),
            [
                device_volume(false, "down", 3),
                device_volume(false, "toggle_mute", 3),
                device_volume(false, "up", 3)
            ]
        );
        let trigger = json!({"UUID": "com.elgato.streamdeck.keys.adaptor", "Settings": {}, "Actions": [
            {"UUID": "com.elgato.streamdeck.page.previous"},
            {"UUID": "com.elgato.streamdeck.system.sleep"},
            {"UUID": "com.elgato.streamdeck.page.next"}
        ]});
        assert_eq!(
            dial(&trigger, &ctx).unwrap(),
            [
                vec![Step::PagePrevious],
                vec![Step::D6Sleep],
                vec![Step::PageNext]
            ]
        );
        let knob = json!({"UUID": "com.hotspot.streamdock.system.hotkey", "Controller": "Knob", "Settings": {"Hotkeys": [
            {"KeyCtrl": true, "VKeyCode": 0xBD}, {"KeyCtrl": true, "VKeyCode": 0xBB}, {"KeyCtrl": true, "VKeyCode": 48}
        ]}});
        assert_eq!(
            dial(&knob, &ctx).unwrap(),
            [hotkey("CTRL+MINUS"), hotkey("CTRL+0"), hotkey("CTRL+PLUS")]
        );
        assert!(dial(
            &json!({"UUID": "com.elgato.wavelink.inputaction", "Settings": {}}),
            &ctx
        )
        .is_err());
    }
}
