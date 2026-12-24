//! Windows Core Audio enumeration. COM pointers never leave their owning thread.
use anyhow::{Context, Result};
use std::{
    sync::mpsc::Sender,
    time::{Duration, Instant},
};
use windows::{
    core::{Interface, PCWSTR},
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName, Media::Audio::*, System::Com::*,
    },
};

/// Classify a Windows friendly name conservatively; the endpoint ID is never a type.
pub fn endpoint_type(name: &str, input: bool) -> &'static str {
    let name = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if input {
        if has(&[
            "usb",
            "yeti",
            "studio",
            "blue snowball",
            "elgato wave",
            "rode",
            "røde",
        ]) {
            "usb-studio"
        } else {
            "casque"
        }
    } else if has(&["soundbar", "barre de son"]) {
        "soundbar"
    } else if has(&["bluetooth", "hands-free", "mains libres", "a2dp"]) {
        "bluetooth"
    } else if has(&[
        "hdmi",
        "display",
        "écran",
        "monitor",
        "television",
        "télévision",
        " tv",
        "nvidia high definition audio",
        "amd high definition audio",
        "intel high definition audio",
        "screen",
    ]) {
        "hdmi"
    } else if has(&[
        "headphone",
        "headset",
        "casque",
        "écouteur",
        "ecouteur",
        "earbud",
    ]) {
        "headphones"
    } else {
        "speakers"
    }
}

#[cfg(test)]
mod audio_icon_classification_tests {
    use super::*;

    #[test]
    fn friendly_names_fr_en_and_conservative_defaults() {
        for (name, input, expected) in [
            ("Headphones (Realtek)", false, "headphones"),
            ("Casque audio", false, "headphones"),
            ("Écouteurs filaires", false, "headphones"),
            ("Headset USB", false, "headphones"),
            ("Speakers (Realtek)", false, "speakers"),
            ("Haut-parleurs", false, "speakers"),
            ("Enceintes bureau", false, "speakers"),
            ("Périphérique inconnu", false, "speakers"),
            ("HDMI Output", false, "hdmi"),
            ("Écran principal", false, "hdmi"),
            ("NVIDIA High Definition Audio", false, "hdmi"),
            ("Bluetooth Audio", false, "bluetooth"),
            ("Hands-free headset", false, "bluetooth"),
            ("Barre de son", false, "soundbar"),
            ("Soundbar", false, "soundbar"),
            ("Micro casque", true, "casque"),
            ("Headset Microphone", true, "casque"),
            ("Blue Yeti USB", true, "usb-studio"),
            ("Micro studio", true, "usb-studio"),
            ("Micro inconnu", true, "casque"),
        ] {
            assert_eq!(endpoint_type(name, input), expected, "{name}");
        }
    }
    #[test]
    fn endpoint_overrides_follow_ids_and_disconnected_is_none() {
        let mut snapshot = Snapshot {
            output: "id-b".into(),
            devices: vec![Endpoint {
                id: "id-b".into(),
                name: "Headphones".into(),
                input: false,
            }],
            confirmed: true,
            ..Default::default()
        };
        assert_eq!(
            endpoint_state(&snapshot, false, "id-a", "id-b", "", "soundbar"),
            Some("soundbar")
        );
        snapshot.devices.clear();
        assert_eq!(
            endpoint_state(&snapshot, false, "id-a", "id-b", "", "soundbar"),
            None
        );
    }
}

pub fn endpoint_state<'a>(
    snapshot: &'a Snapshot,
    input: bool,
    first: &str,
    second: &str,
    override_first: &'a str,
    override_second: &'a str,
) -> Option<&'a str> {
    let active = if input {
        &snapshot.input
    } else {
        &snapshot.output
    };
    if active.is_empty()
        || (snapshot.confirmed
            && !snapshot
                .devices
                .iter()
                .any(|device| device.id == *active && device.input == input))
    {
        return None;
    }
    let device = snapshot
        .devices
        .iter()
        .find(|device| device.id == *active && device.input == input)?;
    let override_type = if active == first {
        override_first
    } else if active == second {
        override_second
    } else {
        ""
    };
    if !override_type.is_empty() {
        Some(override_type)
    } else {
        Some(endpoint_type(&device.name, input))
    }
}

pub fn switch2_face_name(kind: &str) -> Option<&'static str> {
    match kind {
        "headphones" => Some("casque"),
        "speakers" => Some("enceintes"),
        "hdmi" => Some("ecran"),
        _ => None,
    }
}

/// Only a configured pair of distinct supported outputs (headphones, speakers, monitor/HDMI) can use the two-face icon.
pub fn switch2_state<'a>(
    snapshot: &'a Snapshot,
    first: &str,
    second: &str,
    config: &'a crate::model::AudioIcon,
) -> Option<&'a str> {
    if !config.two_state || first.is_empty() || second.is_empty() || first == second {
        return None;
    }
    let kind = |id: &str, override_kind: &'a str| -> Option<&'a str> {
        let device = snapshot.devices.iter().find(|d| !d.input && d.id == id)?;
        Some(if override_kind.is_empty() {
            endpoint_type(&device.name, false)
        } else {
            override_kind
        })
    };
    let a = kind(first, &config.first_type)?;
    let b = kind(second, &config.second_type)?;
    if a == b || switch2_face_name(a).is_none() || switch2_face_name(b).is_none() {
        return None;
    }
    if snapshot.output == first {
        Some(a)
    } else if snapshot.output == second {
        Some(b)
    } else {
        None
    }
}

pub fn switch2_transition<'a>(
    before: &'a Snapshot,
    after: &'a Snapshot,
    first: &str,
    second: &str,
    config: &'a crate::model::AudioIcon,
) -> Option<(&'static str, &'static str)> {
    if before.output == after.output {
        return None;
    }
    let from = switch2_face_name(switch2_state(before, first, second, config)?)?;
    let to = switch2_face_name(switch2_state(after, first, second, config)?)?;
    (from != to).then_some((from, to))
}

/// Resolve a label-free `output-switch` transition for an automatic output switch.
/// Two-state `switch-audio` artwork already includes its own state name and must
/// never be used on a key whose title is rendered by the engine.
pub fn output_switch_transition_face(
    root: &std::path::Path,
    from: &str,
    to: &str,
    reduced: bool,
) -> Option<std::path::PathBuf> {
    if reduced || from == to {
        return None;
    }
    crate::assets::animated::audio_face(root, "output-switch", Some(from), to, false)?.1
}

#[cfg(test)]
mod switch2_tests {
    use super::*;

    fn snapshot(output: &str) -> Snapshot {
        Snapshot {
            output: output.into(),
            devices: [
                ("a", "Casque USB"),
                ("b", "Enceintes bureau"),
                ("c", "HDMI"),
            ]
            .into_iter()
            .map(|(id, name)| Endpoint {
                id: id.into(),
                name: name.into(),
                input: false,
            })
            .collect(),
            confirmed: true,
            ..Default::default()
        }
    }

    #[test]
    fn rests_and_transitions_only_for_exact_configured_pair() {
        let config = crate::model::AudioIcon {
            variant: "switch".into(),
            two_state: true,
            ..Default::default()
        };
        let a = snapshot("a");
        let b = snapshot("b");
        let c = snapshot("c");
        assert_eq!(switch2_state(&a, "a", "b", &config), Some("headphones"));
        assert_eq!(switch2_state(&b, "a", "b", &config), Some("speakers"));
        assert_eq!(switch2_state(&c, "a", "b", &config), None);
        let mut key = crate::audio::tests::key();
        if let crate::model::Step::AudioSwitch { first, second, .. } = &mut key.steps[0] {
            *first = "a".into();
            *second = "b".into();
        }
        key.audio_icon = Some(config.clone());
        assert!(present_key(&key, &a).image.ends_with("rest-casque.png"));
        assert!(present_key(&key, &b).image.ends_with("rest-enceintes.png"));
        assert!(present_key(&key, &c).image.ends_with("rest-hdmi.png"));
        assert_eq!(
            switch2_transition(&a, &b, "a", "b", &config),
            Some(("casque", "enceintes"))
        );
        assert_eq!(
            switch2_transition(&b, &a, "a", "b", &config),
            Some(("enceintes", "casque"))
        );
        assert_eq!(switch2_transition(&a, &a, "a", "b", &config), None);
        assert_eq!(switch2_transition(&a, &c, "a", "b", &config), None);
        assert_eq!(switch2_transition(&c, &b, "a", "b", &config), None);
        assert_eq!(switch2_transition(&a, &b, "a", "c", &config), None);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let (rest, gif) = crate::assets::animated::audio_face(
            &root,
            "switch-audio",
            Some("casque"),
            "enceintes",
            false,
        )
        .unwrap();
        assert!(rest.ends_with("rest-enceintes.png"));
        assert!(gif.unwrap().ends_with("casque-vers-enceintes.gif"));
    }

    #[test]
    fn option_off_and_legacy_configs_keep_existing_face() {
        let key = crate::audio::tests::key();
        let legacy = serde_json::to_value(&key).unwrap();
        let restored: crate::model::Key = serde_json::from_value(legacy).unwrap();
        assert!(restored.audio_icon.is_none());
        assert_eq!(
            present_key(&restored, &snapshot("a")).image,
            present_key(&key, &snapshot("a")).image
        );
        let mut old_icon: serde_json::Value = serde_json::json!({"variant":"switch"});
        let off: crate::model::AudioIcon = serde_json::from_value(old_icon.take()).unwrap();
        assert!(!off.two_state);
        assert_eq!(switch2_state(&snapshot("a"), "a", "b", &off), None);
        assert_eq!(
            switch2_transition(&snapshot("a"), &snapshot("b"), "a", "b", &off),
            None
        );
        let mut key = key;
        if let crate::model::Step::AudioSwitch { first, second, .. } = &mut key.steps[0] {
            *first = "a".into();
            *second = "b".into();
        }
        key.audio_icon = Some(off);
        let shown = present_key(&key, &snapshot("a"));
        assert!(shown.image.ends_with("rest-headphones.png"));
    }
}

#[cfg(test)]
mod switch_ecran_tests {
    use super::*;

    fn snapshot(output: &str) -> Snapshot {
        Snapshot {
            output: output.into(),
            devices: [
                ("a", "Casque USB"),
                ("b", "Enceintes bureau"),
                ("c", "LG ULTRAGEAR (NVIDIA High Definition Audio)"),
            ]
            .into_iter()
            .map(|(id, name)| Endpoint {
                id: id.into(),
                name: name.into(),
                input: false,
            })
            .collect(),
            confirmed: true,
            ..Default::default()
        }
    }

    #[test]
    fn two_state_supports_monitor_with_headphones_and_speakers() {
        let config = crate::model::AudioIcon {
            variant: "switch".into(),
            two_state: true,
            ..Default::default()
        };
        let a = snapshot("a");
        let b = snapshot("b");
        let c = snapshot("c");

        // Monitor <-> Headphones
        assert_eq!(switch2_state(&a, "a", "c", &config), Some("headphones"));
        assert_eq!(switch2_state(&c, "a", "c", &config), Some("hdmi"));
        assert_eq!(switch2_state(&b, "a", "c", &config), None);
        assert_eq!(
            switch2_transition(&c, &a, "a", "c", &config),
            Some(("ecran", "casque"))
        );
        assert_eq!(
            switch2_transition(&a, &c, "a", "c", &config),
            Some(("casque", "ecran"))
        );
        assert_eq!(switch2_transition(&c, &c, "a", "c", &config), None);

        // Monitor <-> Speakers
        assert_eq!(switch2_state(&b, "b", "c", &config), Some("speakers"));
        assert_eq!(switch2_state(&c, "b", "c", &config), Some("hdmi"));
        assert_eq!(
            switch2_transition(&c, &b, "b", "c", &config),
            Some(("ecran", "enceintes"))
        );
        assert_eq!(
            switch2_transition(&b, &c, "b", "c", &config),
            Some(("enceintes", "ecran"))
        );

        // Resting faces and retention
        let mut key = crate::audio::tests::key();
        if let crate::model::Step::AudioSwitch { first, second, .. } = &mut key.steps[0] {
            *first = "a".into();
            *second = "c".into();
        }
        key.audio_icon = Some(config);
        let ecran_face = present_key(&key, &c);
        assert!(ecran_face.image.ends_with("rest-ecran.png"));
        assert!(present_key(&key, &a).image.ends_with("rest-casque.png"));
        let no_default = Snapshot {
            devices: c.devices.clone(),
            confirmed: true,
            ..Default::default()
        };
        assert_eq!(
            present_key_retaining(&key, &no_default, &ecran_face).image,
            ecran_face.image
        );
    }

    #[test]
    fn output_switch_transition_selects_expected_gif_for_every_pair() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        for (from, to, expected) in [
            ("hdmi", "headphones", "hdmi-to-headphones.gif"),
            ("headphones", "hdmi", "headphones-to-hdmi.gif"),
            ("headphones", "speakers", "to-speakers.gif"),
            ("speakers", "headphones", "to-headphones.gif"),
            ("speakers", "hdmi", "to-hdmi.gif"),
            ("hdmi", "speakers", "hdmi-to-speakers.gif"),
        ] {
            let gif = output_switch_transition_face(&root, from, to, false)
                .expect("expected transition gif");
            assert!(gif.is_file());
            assert!(gif.ends_with(expected), "{from}->{to}: got {gif:?}");
            assert!(output_switch_transition_face(&root, from, to, true).is_none());
        }
        assert!(output_switch_transition_face(&root, "hdmi", "hdmi", false).is_none());
    }

    #[test]
    fn switch3_supports_ecran_role_and_transitions() {
        assert_eq!(switch3_role("Écran HDMI", 0), "ecran");
        assert_eq!(switch3_role("Moniteur DP", 1), "ecran");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        for other in ["casque", "enceintes", "ecouteurs"] {
            let (rest, gif) = switch3_face(&root, Some("ecran"), other, false).unwrap();
            assert!(rest.ends_with(format!("rest-{other}.png")));
            assert!(gif.unwrap().ends_with(format!("ecran-vers-{other}.gif")));
            let (rest2, gif2) = switch3_face(&root, Some(other), "ecran", false).unwrap();
            assert!(rest2.ends_with("rest-ecran.png"));
            assert!(gif2.unwrap().ends_with(format!("{other}-vers-ecran.gif")));
        }
    }
    #[test]
    fn automatic_output_switch_ends_with_the_configured_title_in_both_directions() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let mut key = crate::audio::tests::key();
        if let crate::model::Step::AudioSwitch {
            first,
            second,
            first_label,
            second_label,
            ..
        } = &mut key.steps[0]
        {
            *first = "a".into();
            *second = "c".into();
            *first_label = "Casque du bureau".into();
            *second_label = "Écran du bureau".into();
        }
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: "switch".into(),
            first_type: "headphones".into(),
            second_type: "hdmi".into(),
            ..Default::default()
        });
        for (from, to, expected_title) in [
            ("hdmi", "headphones", "Casque du bureau"),
            ("headphones", "hdmi", "Écran du bureau"),
        ] {
            let gif = output_switch_transition_face(&root, from, to, false).unwrap();
            assert!(gif.starts_with(root.join("audio/output-switch")));
            let output = if to == "hdmi" { "c" } else { "a" };
            let final_face = present_key(&key, &snapshot(output));
            assert!(final_face.image.ends_with(&format!("rest-{to}.png")));
            assert_eq!(final_face.label, expected_title);
            assert!(final_face.display_kind.is_none());
        }
        if let crate::model::Step::AudioSwitch { second_label, .. } = &mut key.steps[0] {
            second_label.clear();
        }
        assert_eq!(present_key(&key, &snapshot("c")).label, key.label);
    }

    #[test]
    fn two_state_monitor_headphones_keeps_embedded_title_and_transition() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let mut key = crate::audio::tests::key();
        if let crate::model::Step::AudioSwitch { first, second, .. } = &mut key.steps[0] {
            *first = "a".into();
            *second = "c".into();
        }
        let config = crate::model::AudioIcon {
            variant: "switch".into(),
            first_type: "headphones".into(),
            second_type: "hdmi".into(),
            two_state: true,
        };
        key.audio_icon = Some(config.clone());
        let from = snapshot("a");
        let to = snapshot("c");
        assert_eq!(
            switch2_transition(&from, &to, "a", "c", &config),
            Some(("casque", "ecran"))
        );
        assert!(crate::assets::animated::audio_face(
            &root,
            "switch-audio",
            Some("casque"),
            "ecran",
            false
        )
        .unwrap()
        .1
        .unwrap()
        .ends_with("casque-vers-ecran.gif"));
        let final_face = present_key(&key, &to);
        assert!(final_face.image.ends_with("switch-audio/rest-ecran.png"));
        assert!(final_face.label.is_empty());
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Endpoint {
    pub id: String,
    pub name: String,
    pub input: bool,
}
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Snapshot {
    pub devices: Vec<Endpoint>,
    /// All known endpoints, including disconnected devices, only for the editor.
    #[serde(skip)]
    pub known_devices: Vec<Endpoint>,
    pub output: String,
    pub input: String,
    pub error: String,
    /// A complete enumeration has succeeded repeatedly; only then may a missing
    /// configured endpoint be diagnosed from `devices`.
    #[serde(skip)]
    pub confirmed: bool,
}
struct Com;
impl Com {
    fn new() -> Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        }
        Ok(Self)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}
unsafe fn enumerator() -> Result<IMMDeviceEnumerator> {
    Ok(CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?)
}
unsafe fn id(device: &IMMDevice) -> Result<String> {
    let value = device.GetId()?;
    let result = value.to_string();
    CoTaskMemFree(Some(value.0.cast()));
    Ok(result?)
}
unsafe fn name(device: &IMMDevice, id: &str) -> String {
    device
        .OpenPropertyStore(STGM_READ)
        .and_then(|p| p.GetValue(&PKEY_Device_FriendlyName))
        .map(|v| v.to_string())
        .unwrap_or_else(|_| id.to_owned())
}
pub fn snapshot() -> Result<Snapshot> {
    snapshot_with(&[])
}
/// Lire le nom d'un périphérique coûte bien plus que lire son identifiant : `named` fournit ceux
/// déjà connus.
fn snapshot_with(named: &[Endpoint]) -> Result<Snapshot> {
    let known_name = |id: &str| named.iter().find(|e| e.id == id).map(|e| e.name.clone());
    let _com = Com::new()?;
    unsafe {
        let e = enumerator()?;
        let mut s = Snapshot::default();
        for (input, flow) in [(false, eRender), (true, eCapture)] {
            if let Ok(d) = e.GetDefaultAudioEndpoint(flow, eConsole) {
                if input {
                    s.input = id(&d)?;
                } else {
                    s.output = id(&d)?;
                }
            }
            let devices = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
            for i in 0..devices.GetCount()? {
                let d = devices.Item(i)?;
                let id = id(&d)?;
                let name = known_name(&id).unwrap_or_else(|| name(&d, &id));
                s.devices.push(Endpoint { id, name, input });
            }
            // Do not mix inactive endpoints into the presence/monitor snapshot.
            if let Ok(known) = e.EnumAudioEndpoints(
                flow,
                DEVICE_STATE(
                    DEVICE_STATE_UNPLUGGED.0 | DEVICE_STATE_NOTPRESENT.0 | DEVICE_STATE_DISABLED.0,
                ),
            ) {
                // Best effort: the editor list must never break presence monitoring.
                for i in 0..known.GetCount().unwrap_or(0) {
                    let Ok(d) = known.Item(i) else { continue };
                    let Ok(id) = id(&d) else { continue };
                    let name = known_name(&id).unwrap_or_else(|| name(&d, &id));
                    s.known_devices.push(Endpoint { id, name, input });
                }
            }
        }
        Ok(s)
    }
}
/// Resolve the endpoint for a hold once, on its audio worker thread.
/// Subsequent adjustments use this ID, never the moving Windows default.
pub fn capture_device(device: &str, input: bool) -> Result<String> {
    let _com = Com::new()?;
    unsafe {
        let e = enumerator()?;
        let flow = if input { eCapture } else { eRender };
        if device == "default" {
            id(&e
                .GetDefaultAudioEndpoint(flow, eConsole)
                .context("Aucun périphérique audio par défaut actif")?)
        } else {
            let active = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
            for i in 0..active.GetCount()? {
                if id(&active.Item(i)?)? == device {
                    return Ok(device.to_owned());
                }
            }
            anyhow::bail!("Périphérique audio déconnecté ou indisponible")
        }
    }
}
/// Volume du périphérique (capture ou rendu), jamais le volume d'une session.
pub fn device_volume(
    device: &str,
    input: bool,
    action: &str,
    step: u8,
    level: u8,
) -> Result<String> {
    let _com = Com::new()?;
    unsafe {
        let e = enumerator()?;
        let flow = if input { eCapture } else { eRender };
        let endpoint = if device == "default" {
            e.GetDefaultAudioEndpoint(flow, eConsole)
                .context("Aucun périphérique audio par défaut actif")?
        } else {
            let active = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
            let mut found = None;
            for i in 0..active.GetCount()? {
                let d = active.Item(i)?;
                if id(&d)? == device {
                    found = Some(d);
                    break;
                }
            }
            found.context("Périphérique audio déconnecté ou indisponible")?
        };
        let volume: windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume = endpoint
            .Activate(CLSCTX_ALL, None)
            .context("Contrôle du volume du périphérique indisponible")?;
        let context = windows::core::GUID::from_u128(0xe11c6b19_89ea_441e_8911_1ee94a8ac463);
        match action {
            "up" | "down" | "set" => {
                let current = volume
                    .GetMasterVolumeLevelScalar()
                    .context("Lecture du volume impossible")?;
                let value = crate::app_audio::adjust(current, action, step, level);
                volume
                    .SetMasterVolumeLevelScalar(value, &context)
                    .context("Réglage du volume impossible")?;
                Ok(format!(
                    "Périphérique audio : {} %",
                    (value * 100.0).round() as u8
                ))
            }
            "mute" | "unmute" | "toggle_mute" => {
                let muted = if action == "toggle_mute" {
                    !volume.GetMute()?.as_bool()
                } else {
                    action == "mute"
                };
                volume
                    .SetMute(muted, &context)
                    .context("Réglage du muet impossible")?;
                Ok(format!(
                    "Périphérique audio : {}",
                    if muted { "muet" } else { "son rétabli" }
                ))
            }
            _ => anyhow::bail!("Action de volume de périphérique inconnue"),
        }
    }
}
/// Relecture immédiate du niveau et du muet réels (après l'action), sans poll audio périodique.
/// Une erreur GetMute ne doit jamais être interprétée comme « non muet ».
pub fn read_state(device: &str, input: bool) -> Option<(f32, Option<bool>)> {
    let _com = Com::new().ok()?;
    unsafe {
        let e = enumerator().ok()?;
        let flow = if input { eCapture } else { eRender };
        let endpoint = if device == "default" {
            e.GetDefaultAudioEndpoint(flow, eConsole).ok()?
        } else {
            let active = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE).ok()?;
            (0..active.GetCount().ok()?)
                .filter_map(|i| active.Item(i).ok())
                .find(|candidate| id(candidate).ok().as_deref() == Some(device))?
        };
        let volume: windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume =
            endpoint.Activate(CLSCTX_ALL, None).ok()?;
        Some((
            volume.GetMasterVolumeLevelScalar().ok()?,
            volume.GetMute().ok().map(|mute| mute.as_bool()),
        ))
    }
}
pub fn read_level(device: &str, input: bool) -> Option<f32> {
    read_state(device, input).map(|(level, _)| level)
}
/// IPolicyConfig's stable Windows desktop ABI (not part of the public SDK).
/// Failures are surfaced to the user; no registry or elevated fallback is used.
pub fn set_default(target: &str, input: bool) -> Result<()> {
    let _com = Com::new()?;
    unsafe {
        let e = enumerator()?;
        let flow = if input { eCapture } else { eRender };
        let endpoints = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
        let mut found = false;
        for i in 0..endpoints.GetCount()? {
            found |= id(&endpoints.Item(i)?)? == target;
        }
        anyhow::ensure!(found, "Périphérique audio déconnecté ou indisponible");
        let cls = windows::core::GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        let iid = windows::core::GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
        let mut raw = std::ptr::null_mut();
        CoCreateInstance::<_, windows::core::IUnknown>(&cls, None, CLSCTX_ALL)?
            .query(&iid, &mut raw)
            .ok()?;
        let policy = windows::core::IUnknown::from_raw(raw);
        let table = *(policy.as_raw() as *const *const usize);
        type Set = unsafe extern "system" fn(
            *mut std::ffi::c_void,
            PCWSTR,
            ERole,
        ) -> windows::core::HRESULT;
        let set: Set = std::mem::transmute(*table.add(13));
        let text: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
        for role in [eConsole, eMultimedia, eCommunications] {
            set(policy.as_raw(), PCWSTR(text.as_ptr()), role)
                .ok()
                .context("Windows refuse le changement audio")?;
        }
        let active = id(&e.GetDefaultAudioEndpoint(flow, eConsole)?)?;
        anyhow::ensure!(
            active == target,
            "Windows n’a pas confirmé le changement audio"
        );
        Ok(())
    }
}
/// Select the next configured endpoint that is actually active in Core Audio.
/// The pair-only path retains the historical behaviour (including its error messages).
pub fn next_available<'a>(
    snapshot: &Snapshot,
    outputs: &[&'a str],
    input: bool,
) -> Option<&'a str> {
    let present: Vec<_> = outputs
        .iter()
        .copied()
        .filter(|id| {
            !id.is_empty()
                && snapshot
                    .devices
                    .iter()
                    .any(|device| device.input == input && device.id == *id)
        })
        .collect();
    let active = if input {
        &snapshot.input
    } else {
        &snapshot.output
    };
    if present.is_empty() {
        return None;
    }
    let current = outputs.iter().position(|id| *id == active.as_str());
    let start = current.map_or(0, |index| index + 1);
    outputs
        .iter()
        .cycle()
        .skip(start)
        .take(outputs.len())
        .copied()
        .find(|id| present.contains(id))
}

/// Role of one configured output: an explicit keyword in its label wins, otherwise
/// the position gives a distinct default face (headphones, speakers, earbuds).
pub fn switch3_role(label: &str, index: usize) -> &'static str {
    let label = label.to_lowercase();
    if label.contains("écouteur") || label.contains("ecouteur") || label.contains("earbud") {
        "ecouteurs"
    } else if label.contains("écran")
        || label.contains("ecran")
        || label.contains("moniteur")
        || label.contains("monitor")
        || label.contains("hdmi")
    {
        "ecran"
    } else if label.contains("casque") || label.contains("headphone") {
        "casque"
    } else if label.contains("enceinte") || label.contains("speaker") {
        "enceintes"
    } else {
        match index {
            0 => "casque",
            1 => "enceintes",
            _ => "ecouteurs",
        }
    }
}

/// Returns the configured role only for the actual active and present output.
pub fn switch3_state(
    snapshot: &Snapshot,
    outputs: [&str; 3],
    labels: [&str; 3],
) -> Option<&'static str> {
    let index = outputs
        .iter()
        .position(|id| !id.is_empty() && *id == snapshot.output.as_str())?;
    snapshot
        .devices
        .iter()
        .find(|device| !device.input && device.id == snapshot.output)?;
    Some(switch3_role(labels[index], index))
}

/// A missing optional asset never replaces a resting face with a generic icon.
pub fn switch3_face(
    root: &std::path::Path,
    from: Option<&str>,
    to: &str,
    reduced: bool,
) -> Option<(std::path::PathBuf, Option<std::path::PathBuf>)> {
    const ROLES: &[&str] = &["casque", "enceintes", "ecouteurs", "ecran"];
    if !ROLES.contains(&to) {
        return None;
    }
    let folder = root.join("audio").join("switch-audio");
    // The extra files may be installed separately: fall back on an existing resting
    // face, never on a generic icon.
    let rest = [to, "casque", "enceintes"]
        .iter()
        .map(|name| folder.join(format!("rest-{name}.png")))
        .find(|path| path.is_file())?;
    let transition = from
        .filter(|from| !reduced && *from != to && ROLES.contains(from))
        .map(|from| folder.join(format!("{from}-vers-{to}.gif")))
        .filter(|path| path.is_file());
    Some((rest, transition))
}

pub fn toggle_three(first: &str, second: &str, third: &str, input: bool) -> Result<String> {
    if third.is_empty() {
        return toggle(first, second, input);
    }
    anyhow::ensure!(
        !first.is_empty() && !second.is_empty(),
        "Choisis les deux périphériques audio principaux"
    );
    let state = snapshot()?;
    let target = next_available(&state, &[first, second, third], input)
        .context("Aucun périphérique audio configuré n'est connecté")?;
    set_default(target, input)?;
    Ok(target.into())
}

pub fn toggle(first: &str, second: &str, input: bool) -> Result<String> {
    anyhow::ensure!(
        !first.is_empty() && !second.is_empty(),
        "Basculer l'audio : choisis les deux périphériques dans l'inspecteur de la touche"
    );
    let s = snapshot()?;
    let active = if input { s.input } else { s.output };
    let target = if active == first { second } else { first };
    set_default(target, input)?;
    Ok(target.into())
}
/// Explicit hardware verification: preserve every role, including a distinct
/// communications device. The drop guard restores settings on early errors.
pub fn verify_roundtrip() -> Result<serde_json::Value> {
    let _com = Com::new()?;
    unsafe {
        let e = enumerator()?;
        let mut before = vec![];
        for role in [eConsole, eMultimedia, eCommunications] {
            before.push((id(&e.GetDefaultAudioEndpoint(eRender, role)?)?, role));
        }
        struct Restore(Vec<(String, ERole)>);
        impl Drop for Restore {
            fn drop(&mut self) {
                for (id, role) in &self.0 {
                    let _ = restore_role(id, *role);
                }
            }
        }
        let guard = Restore(before.clone());
        let state = snapshot()?;
        let target = state
            .devices
            .iter()
            .find(|d| !d.input && d.id != state.output && d.name.contains("Logitech"))
            .or_else(|| {
                state
                    .devices
                    .iter()
                    .find(|d| !d.input && d.id != state.output)
            })
            .context("Deux sorties audio actives sont nécessaires pour ce test")?;
        let forward = toggle(&state.output, &target.id, false)?;
        anyhow::ensure!(
            snapshot()?.output == target.id,
            "Le premier basculement n’a pas été confirmé"
        );
        let backward = toggle(&state.output, &target.id, false)?;
        anyhow::ensure!(
            snapshot()?.output == state.output,
            "Le retour audio n’a pas été confirmé"
        );
        for (id, role) in &before {
            restore_role(id, *role)?;
        }
        for (id_before, role) in &before {
            anyhow::ensure!(
                id(&e.GetDefaultAudioEndpoint(eRender, *role)?)? == *id_before,
                "Un rôle audio n’a pas été restauré"
            );
        }
        drop(guard);
        Ok(
            serde_json::json!({"passed":true,"forward":forward,"backward":backward,"all_roles_restored":true}),
        )
    }
}
fn restore_role(target: &str, role: ERole) -> Result<()> {
    unsafe {
        let cls = windows::core::GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        let iid = windows::core::GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
        let mut raw = std::ptr::null_mut();
        CoCreateInstance::<_, windows::core::IUnknown>(&cls, None, CLSCTX_ALL)?
            .query(&iid, &mut raw)
            .ok()?;
        let policy = windows::core::IUnknown::from_raw(raw);
        let table = *(policy.as_raw() as *const *const usize);
        let set: unsafe extern "system" fn(
            *mut std::ffi::c_void,
            PCWSTR,
            ERole,
        ) -> windows::core::HRESULT = std::mem::transmute(*table.add(13));
        let text: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
        set(policy.as_raw(), PCWSTR(text.as_ptr()), role).ok()?;
        Ok(())
    }
}
/// Polling uses a fresh COM apartment and enumerator on every attempt. A failed
/// call never becomes an empty device list; three complete reads are needed to
/// declare a configured endpoint missing. The next valid read repairs the face.
#[derive(Default)]
struct Monitor {
    last: Snapshot,
    successes: u8,
}
impl Monitor {
    fn observe(&mut self, result: Result<Snapshot>) -> Option<Snapshot> {
        let mut next = match result {
            Ok(s) => {
                // A changed device list starts a new confirmation window; a
                // single temporarily missing endpoint must not change its face.
                if s.devices != self.last.devices {
                    self.successes = 0;
                }
                self.successes = self.successes.saturating_add(1);
                s
            }
            Err(e) => {
                self.successes = 0;
                let mut retained = self.last.clone();
                retained.error = format!("{e:#}");
                retained
            }
        };
        if next.error.is_empty() {
            next.confirmed =
                self.successes >= 3 || (self.last.confirmed && next.devices == self.last.devices);
            // Some drivers momentarily return no default despite active endpoints.
            // Keep the previous default only while that same endpoint remains listed.
            for (input, current) in [(false, &mut next.output), (true, &mut next.input)] {
                let prior = if input {
                    &self.last.input
                } else {
                    &self.last.output
                };
                if current.is_empty()
                    && !prior.is_empty()
                    && next
                        .devices
                        .iter()
                        .any(|d| d.input == input && d.id == *prior)
                {
                    *current = prior.clone();
                }
            }
        }
        if next == self.last {
            return None;
        }
        self.last = next.clone();
        Some(next)
    }
}
pub fn spawn(tx: Sender<crate::Event>) {
    std::thread::spawn(move || {
        let mut monitor = Monitor::default();
        // Un périphérique renommé dans Windows est relu au plus tard ici.
        const NAMES: Duration = Duration::from_secs(30);
        let (mut names, mut named_at) = (Vec::new(), Instant::now());
        loop {
            if named_at.elapsed() >= NAMES {
                names.clear();
            }
            if names.is_empty() {
                named_at = Instant::now();
            }
            let read = snapshot_with(&names);
            if let Ok(s) = &read {
                names.clone_from(&s.devices);
                names.extend_from_slice(&s.known_devices);
            }
            if let Some(s) = monitor.observe(read) {
                if tx.send(crate::Event::Audio(s)).is_err() {
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}
pub const BUILTIN_ICONS: &[(&str, &str, usize)] = &[
    ("builtin:headphones", "Casque", 26),
    ("builtin:speakers", "Enceintes", 27),
    ("builtin:microphone", "Microphone", 28),
];
pub fn builtin_kind(icon: &str) -> Option<usize> {
    BUILTIN_ICONS
        .iter()
        .find(|(id, _, _)| *id == icon)
        .map(|(_, _, kind)| *kind)
}
/// Feedback is unambiguous only when the macro contains one audio switch.
pub fn single_switch(steps: &[crate::model::Step]) -> Option<&crate::model::Step> {
    fn collect<'a>(steps: &'a [crate::model::Step], out: &mut Vec<&'a crate::model::Step>) {
        for step in steps {
            if out.len() > 1 {
                return;
            }
            match step {
                crate::model::Step::AudioSwitch { .. } => out.push(step),
                crate::model::Step::Repeat { steps, .. } => collect(steps, out),
                crate::model::Step::IfWindow {
                    then_steps,
                    else_steps,
                    ..
                }
                | crate::model::Step::IfVariable {
                    then_steps,
                    else_steps,
                    ..
                } => {
                    collect(then_steps, out);
                    collect(else_steps, out);
                }
                _ => {}
            }
        }
    }
    let mut found = vec![];
    collect(steps, &mut found);
    if found.len() == 1 {
        Some(found[0])
    } else {
        None
    }
}
fn hide_two_state_artwork_title(shown: &mut crate::model::Key, two_state: Option<&str>) -> bool {
    // Un titre demandé par l'utilisateur reste affiché, avec le nom de l'appareil actif.
    if two_state.is_some() && shown.show_label != Some(true) {
        shown.label.clear();
        true
    } else {
        false
    }
}

/// Retain the last known custom face when Core Audio cannot identify either endpoint.
pub fn present_key_retaining(
    key: &crate::model::Key,
    snapshot: &Snapshot,
    previous: &crate::model::Key,
) -> crate::model::Key {
    let Some(crate::model::Step::AudioSwitch {
        first,
        second,
        input,
        first_icon,
        second_icon,
        third,
        ..
    }) = single_switch(&key.steps)
    else {
        return present_key(key, snapshot);
    };
    if !third.is_empty() {
        return present_key(key, snapshot);
    }
    let active = if *input {
        &snapshot.input
    } else {
        &snapshot.output
    };
    let previous_matches = |icon: &str| {
        !icon.is_empty()
            && if let Some(kind) = builtin_kind(icon) {
                previous.image.is_empty() && previous.display_kind == Some(kind)
            } else {
                previous.image == icon
            }
    };
    let previous_catalog_face = key.audio_icon.as_ref().is_some_and(|icon| {
        icon.variant == "switch"
            && icon.two_state
            && !*input
            && crate::assets::animated::installed_root().is_ok_and(|root| {
                ["rest-casque.png", "rest-enceintes.png", "rest-ecran.png"]
                    .iter()
                    .any(|name| {
                        std::path::Path::new(&previous.image)
                            == root.join("audio").join("switch-audio").join(name)
                    })
            })
    });
    if key
        .audio_icon
        .as_ref()
        .is_some_and(|icon| icon.variant == "switch")
        && active != first
        && active != second
        && previous.steps == key.steps
        && previous.audio_icon == key.audio_icon
        && (previous_catalog_face
            && (!snapshot.confirmed
                || ([first, second]
                    .iter()
                    .all(|id| snapshot.devices.iter().any(|d| !d.input && d.id == **id))
                    && !snapshot.devices.iter().any(|d| !d.input && d.id == *active)))
            || ((!first_icon.is_empty() || !second_icon.is_empty())
                && (previous_matches(first_icon) || previous_matches(second_icon))))
    {
        let mut shown = key.clone();
        shown.image = previous.image.clone();
        shown.display_kind = previous.display_kind;
        shown.label = previous.label.clone();
        shown.show_label = previous.show_label;
        return shown;
    }
    present_key(key, snapshot)
}

pub fn present_key(key: &crate::model::Key, snapshot: &Snapshot) -> crate::model::Key {
    let mut shown = present_state(key, snapshot);
    if shown.label != key.label {
        // Le nom du périphérique suit le choix fait pour le titre ; une panne reste toujours lisible.
        if shown.label == "Audio indisponible" {
            shown.show_label = Some(true);
        } else if !key.title_shown() {
            shown.show_label = Some(false);
        }
    }
    shown
}

/// Une bascule audio suit toujours l'appareil actif avec son icône animée, d'où qu'elle vienne :
/// bibliothèque, menu « Ajouter », atelier, IA ou ancienne sauvegarde. Rend `true` si elle a changé.
pub fn automatic_icon(key: &mut crate::model::Key) -> bool {
    let Some(crate::model::Step::AudioSwitch { input, .. }) = single_switch(&key.steps) else {
        return false;
    };
    if key.audio_icon.is_some() {
        return false;
    }
    let two_state = !*input;
    key.audio_icon = Some(crate::model::AudioIcon {
        variant: "switch".into(),
        two_state,
        ..Default::default()
    });
    true
}

/// Ce que montre la touche quand l'appareil `state` (0, 1 ou 2) est actif : pour les cartes de
/// réglage, même si l'appareil n'est pas encore choisi ou n'est pas branché.
pub fn state_preview(
    step: &crate::model::Step,
    icon: Option<&crate::model::AudioIcon>,
    snapshot: &Snapshot,
    state: usize,
) -> crate::model::Key {
    let mut step = step.active().clone();
    let mut fake = Snapshot::default();
    if let crate::model::Step::AudioSwitch {
        first,
        second,
        third,
        input,
        first_label,
        second_label,
        third_label,
        ..
    } = &mut step
    {
        let mut devices = Vec::new();
        for (n, (id, label)) in [
            (first, first_label),
            (second, second_label),
            (third, third_label),
        ]
        .into_iter()
        .enumerate()
        {
            if n == 2 && id.is_empty() && label.is_empty() {
                continue;
            }
            let known = snapshot
                .devices
                .iter()
                .chain(&snapshot.known_devices)
                .find(|d| !id.is_empty() && d.input == *input && d.id == *id);
            *id = format!("state-{n}");
            devices.push(Endpoint {
                id: id.clone(),
                name: known.map_or(label.clone(), |d| d.name.clone()),
                input: *input,
            });
        }
        let active = format!("state-{state}");
        if *input {
            fake.input = active;
        } else {
            fake.output = active;
        }
        fake.devices = devices;
    }
    let mut key = crate::model::Key {
        steps: vec![step],
        audio_icon: icon.cloned(),
        ..Default::default()
    };
    automatic_icon(&mut key);
    present_state(&key, &fake)
}

fn present_state(key: &crate::model::Key, snapshot: &Snapshot) -> crate::model::Key {
    let mut shown = key.clone();
    if let Some(crate::model::Step::AudioSwitch {
        first,
        second,
        input,
        first_label,
        second_label,
        first_icon,
        second_icon,
        third,
        third_label,
        third_icon,
    }) = single_switch(&key.steps)
    {
        if !third.is_empty() {
            let active = if *input {
                &snapshot.input
            } else {
                &snapshot.output
            };
            let outputs = [first.as_str(), second.as_str(), third.as_str()];
            let labels = [
                first_label.as_str(),
                second_label.as_str(),
                third_label.as_str(),
            ];
            let icons = [first_icon, second_icon, third_icon];
            let selected = outputs
                .iter()
                .position(|id| !id.is_empty() && *id == active.as_str());
            let present = selected.filter(|_| {
                snapshot
                    .devices
                    .iter()
                    .any(|d| d.input == *input && d.id == *active)
            });
            if let Some(index) = present {
                if !labels[index].is_empty() {
                    shown.label = labels[index].to_string();
                }
                let icon = icons[index];
                if !icon.is_empty() {
                    shown.image = if builtin_kind(icon).is_some() {
                        String::new()
                    } else {
                        icon.clone()
                    };
                    shown.display_kind = Some(builtin_kind(icon).unwrap_or(if *input {
                        28
                    } else if index == 0 {
                        26
                    } else {
                        27
                    }));
                    return shown;
                }
            }
            if !*input
                && key
                    .audio_icon
                    .as_ref()
                    .is_some_and(|c| c.variant == "switch")
            {
                let state = if present.is_some() {
                    switch3_state(snapshot, outputs, labels)
                } else if active.is_empty() || !snapshot.confirmed {
                    // Before the first reliable reading, keep the configured resting face.
                    Some(switch3_role(labels[0], 0))
                } else {
                    None
                };
                let root = crate::assets::animated::installed_root().ok();
                let face = match state {
                    Some(role) => root
                        .as_ref()
                        .and_then(|root| switch3_face(root, None, role, true))
                        .map(|(rest, _)| rest),
                    // Confirmed: the active output is not one of the configured, present ones.
                    None => root
                        .as_ref()
                        .and_then(|root| {
                            crate::assets::animated::audio_face(
                                root,
                                "disconnected",
                                None,
                                "indisponible",
                                true,
                            )
                        })
                        .map(|(rest, _)| rest),
                };
                if let Some(rest) = face {
                    shown.image = rest.to_string_lossy().into_owned();
                    shown.display_kind = None;
                    if present.is_some() {
                        // The artwork already tells the state.
                        hide_two_state_artwork_title(&mut shown, state);
                    } else if state.is_none() {
                        shown.label = "Audio indisponible".into();
                    }
                    return shown;
                }
            }
            if present.is_none() {
                if active.is_empty() && !snapshot.confirmed {
                    return shown;
                }
                shown.image.clear();
                shown.label = "Audio indisponible".into();
                shown.display_kind = Some(if *input { 28 } else { 27 });
            } else {
                shown.image.clear();
                shown.display_kind = Some(if *input {
                    28
                } else if present == Some(0) {
                    26
                } else {
                    27
                });
            }
            return shown;
        }
        if let Some(config) = &key.audio_icon {
            if config.variant == "switch" {
                // Rien de choisi encore : la touche garde son icône, ce n'est pas une panne.
                if first.is_empty() && second.is_empty() {
                    return shown;
                }
                let active = if *input {
                    &snapshot.input
                } else {
                    &snapshot.output
                };
                // A custom per-endpoint image takes precedence over catalog artwork.
                // An unrelated/temporarily unknown default is not a third visual state.
                if !first_icon.is_empty() || !second_icon.is_empty() {
                    if (!first.is_empty() && active == first)
                        || (!second.is_empty() && active == second)
                    {
                        let (label, image, kind) = if active == first {
                            (first_label, first_icon, if *input { 28 } else { 26 })
                        } else {
                            (second_label, second_icon, if *input { 28 } else { 27 })
                        };
                        if !label.is_empty() {
                            shown.label = label.clone();
                        }
                        shown.image = if image.is_empty() || builtin_kind(image).is_some() {
                            String::new()
                        } else {
                            image.clone()
                        };
                        shown.display_kind = Some(builtin_kind(image).unwrap_or(kind));
                    } else {
                        // No previous runtime face on a fresh page/connect: start with
                        // the configured first image rather than the generic catalog.
                        let fallback = if first_icon.is_empty() {
                            second_icon
                        } else {
                            first_icon
                        };
                        let fallback_label = if first_icon.is_empty() {
                            second_label
                        } else {
                            first_label
                        };
                        if !fallback_label.is_empty() {
                            shown.label = fallback_label.clone();
                        }
                        shown.image = if builtin_kind(fallback).is_some() {
                            String::new()
                        } else {
                            fallback.clone()
                        };
                        shown.display_kind =
                            Some(builtin_kind(fallback).unwrap_or(if *input { 28 } else { 26 }));
                    }
                    return shown;
                }
                if active.is_empty() && !snapshot.confirmed && !config.two_state {
                    return shown;
                }
                let configured_missing = snapshot.confirmed
                    && [first, second].iter().any(|id| {
                        !id.is_empty()
                            && !snapshot
                                .devices
                                .iter()
                                .any(|d| d.input == *input && d.id == **id)
                    });
                let state = (!configured_missing)
                    .then(|| {
                        endpoint_state(
                            snapshot,
                            *input,
                            first,
                            second,
                            &config.first_type,
                            &config.second_type,
                        )
                    })
                    .flatten();
                let two_state = (!*input)
                    .then(|| {
                        switch2_state(snapshot, first, second, config).or_else(|| {
                            // A profile may be uploaded before Core Audio has enumerated
                            // endpoints (or while the default is temporarily unknown).
                            // The configured two-state artwork is still the resting face.
                            if !config.two_state
                                || first.is_empty()
                                || second.is_empty()
                                || first == second
                                || (snapshot.confirmed
                                    && (configured_missing || !active.is_empty()))
                            {
                                // A confirmed third output (e.g. HDMI), or a
                                // confirmed missing endpoint, has its own face.
                                return None;
                            }
                            let first_is_hdmi = config.first_type == "hdmi"
                                || (config.first_type.is_empty()
                                    && (first_label.to_lowercase().contains("écran")
                                        || first_label.to_lowercase().contains("ecran")
                                        || first_label.to_lowercase().contains("moniteur")
                                        || first_label.to_lowercase().contains("hdmi")));
                            let second_is_hdmi = config.second_type == "hdmi"
                                || (config.second_type.is_empty()
                                    && (second_label.to_lowercase().contains("écran")
                                        || second_label.to_lowercase().contains("ecran")
                                        || second_label.to_lowercase().contains("moniteur")
                                        || second_label.to_lowercase().contains("hdmi")));
                            let first_is_speakers = config.first_type == "speakers"
                                || (config.first_type.is_empty()
                                    && first_label.to_lowercase().contains("enceinte"));
                            let second_is_headphones = config.second_type == "headphones"
                                || (config.second_type.is_empty()
                                    && second_label.to_lowercase().contains("casque"));
                            let selected_second = active == second;
                            Some(
                                if selected_second && second_is_hdmi
                                    || !selected_second && first_is_hdmi
                                {
                                    "hdmi"
                                } else if selected_second
                                    == (first_is_speakers || second_is_headphones)
                                {
                                    "headphones"
                                } else {
                                    "speakers"
                                },
                            )
                        })
                    })
                    .flatten();
                let icon = if two_state.is_some() {
                    "switch-audio"
                } else if *input {
                    "input-switch"
                } else {
                    "output-switch"
                };
                let resolved = two_state
                    .map(|state| switch2_face_name(state).unwrap_or("enceintes"))
                    .or(state)
                    .and_then(|state| {
                        crate::assets::animated::audio_face(
                            &crate::assets::animated::installed_root().ok()?,
                            icon,
                            None,
                            state,
                            true,
                        )
                    })
                    .or_else(|| {
                        crate::assets::animated::audio_face(
                            &crate::assets::animated::installed_root().ok()?,
                            "disconnected",
                            None,
                            "indisponible",
                            true,
                        )
                    });
                if let Some((rest, _)) = resolved {
                    // Keep the embedded-title face's path stable on Windows as well:
                    // the image loader accepts forward slashes, while PathBuf renders
                    // platform separators (backslashes on Windows).
                    shown.image = if two_state.is_some() {
                        rest.to_string_lossy().replace('\\', "/")
                    } else {
                        rest.to_string_lossy().into_owned()
                    };
                    shown.display_kind = None;
                    // The two-state artwork already contains its state name.
                    if hide_two_state_artwork_title(&mut shown, two_state.as_deref()) {
                        return shown;
                    }
                    if state.is_none() {
                        shown.label = "Audio indisponible".into();
                    } else {
                        let active = if *input {
                            &snapshot.input
                        } else {
                            &snapshot.output
                        };
                        let label = if active == first {
                            first_label
                        } else if active == second {
                            second_label
                        } else {
                            &key.label
                        };
                        if !label.is_empty() {
                            shown.label = label.clone();
                        }
                    }
                    return shown;
                }
                if let Some(state) = two_state {
                    // Missing catalog assets must not reveal the generic action title.
                    shown.image.clear();
                    shown.display_kind = Some(if state == "headphones" { 26 } else { 27 });
                    shown.label = if active == second {
                        second_label
                    } else {
                        first_label
                    }
                    .clone();
                    return shown;
                }
            }
        }
        let active = if *input {
            &snapshot.input
        } else {
            &snapshot.output
        };
        let missing = snapshot.confirmed
            && [first, second].iter().any(|id| {
                !id.is_empty()
                    && !snapshot
                        .devices
                        .iter()
                        .any(|d| d.input == *input && d.id == **id)
            });
        let (label, icon, kind) = if missing {
            shown.image.clear();
            shown.display_kind = Some(if *input { 28 } else { 27 });
            shown.label = "Audio indisponible".into();
            return shown;
        } else if !first.is_empty() && active == first {
            (first_label, first_icon, if *input { 28 } else { 26 })
        } else if !second.is_empty() && active == second {
            (second_label, second_icon, if *input { 28 } else { 27 })
        } else {
            if active.is_empty() {
                // No default is not evidence that either configured device is absent.
                // Keep the configured face until a complete poll can identify one.
                return shown;
            }
            shown.image.clear();
            shown.display_kind = Some(if *input { 28 } else { 27 });
            return shown;
        };
        if !label.is_empty() {
            shown.label = label.clone();
        }
        // A static image on the key must never mask the audio state's artwork.
        shown.image = if icon.is_empty() || builtin_kind(icon).is_some() {
            String::new()
        } else {
            icon.clone()
        };
        shown.display_kind = Some(builtin_kind(icon).unwrap_or(kind));
    }
    shown
}
#[cfg(test)]
mod switch3_tests {
    use super::*;

    fn state(output: &str, ids: &[&str]) -> Snapshot {
        Snapshot {
            output: output.into(),
            devices: ids
                .iter()
                .map(|id| Endpoint {
                    id: (*id).into(),
                    name: (*id).into(),
                    input: false,
                })
                .collect(),
            confirmed: true,
            ..Default::default()
        }
    }

    #[test]
    fn cycles_present_endpoints_and_recovers_after_hotplug() {
        let ids = ["a", "b", "c"];
        assert_eq!(next_available(&state("a", &ids), &ids, false), Some("b"));
        assert_eq!(next_available(&state("b", &ids), &ids, false), Some("c"));
        assert_eq!(next_available(&state("c", &ids), &ids, false), Some("a"));
        assert_eq!(
            next_available(&state("b", &["a", "b"]), &ids, false),
            Some("a")
        );
        assert_eq!(
            next_available(&state("c", &["a", "b"]), &ids, false),
            Some("a")
        );
        assert_eq!(
            next_available(&state("a", &["a", "b"]), &ids, false),
            Some("b")
        );
        assert_eq!(next_available(&state("a", &ids), &ids, false), Some("b"));
        assert_eq!(next_available(&state("a", &[]), &ids, false), None);
    }

    #[test]
    fn roles_and_artwork_cover_each_pair_without_missing_assets() {
        let outputs = ["a", "b", "c"];
        let labels = ["Casque", "Enceintes", "Écouteurs"];
        let roles = ["casque", "enceintes", "ecouteurs"];
        for (index, id) in outputs.iter().enumerate() {
            assert_eq!(
                switch3_state(&state(id, &outputs), outputs, labels),
                Some(roles[index])
            );
            assert_eq!(
                switch3_state(&state(id, &["a", "b"]), outputs, labels),
                (index != 2).then_some(roles[index])
            );
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        for from in roles {
            for to in roles {
                if from == to {
                    continue;
                }
                let (rest, transition) = switch3_face(&root, Some(from), to, false).unwrap();
                assert!(rest.is_file());
                assert!(rest.ends_with(format!("rest-{to}.png")));
                assert!(transition
                    .as_ref()
                    .is_some_and(|path| path.ends_with(format!("{from}-vers-{to}.gif"))));
                // Reduced motion or an unchanged role never plays a transition.
                assert!(switch3_face(&root, Some(from), to, true)
                    .unwrap()
                    .1
                    .is_none());
            }
        }
    }

    #[test]
    fn two_outputs_cycle_exactly_as_before() {
        let ids = ["a", "b"];
        assert_eq!(next_available(&state("a", &ids), &ids, false), Some("b"));
        assert_eq!(next_available(&state("b", &ids), &ids, false), Some("a"));
        // The default is something else: start from the first configured output.
        assert_eq!(
            next_available(&state("z", &["a", "b", "z"]), &ids, false),
            Some("a")
        );
    }

    #[test]
    fn absent_third_is_skipped_and_hotplug_is_picked_up() {
        let ids = ["a", "b", "c"];
        assert_eq!(
            next_available(&state("b", &["a", "b"]), &ids, false),
            Some("a")
        );
        assert_eq!(
            next_available(&state("a", &["a", "c"]), &ids, false),
            Some("c")
        );
        assert_eq!(
            next_available(&state("c", &["a", "c"]), &ids, false),
            Some("a")
        );
        // The third appears: the very next press reaches it.
        assert_eq!(
            next_available(&state("b", &["a", "b", "c"]), &ids, false),
            Some("c")
        );
        // Only the active output is present: it stays selected.
        assert_eq!(next_available(&state("a", &["a"]), &ids, false), Some("a"));
        // Inputs and outputs never mix.
        let mut mixed = state("a", &["a", "b", "c"]);
        mixed.devices[1].input = true;
        assert_eq!(next_available(&mixed, &ids, false), Some("c"));
    }

    #[test]
    fn active_output_outside_the_configuration_starts_the_cycle() {
        let ids = ["a", "b", "c"];
        assert_eq!(
            next_available(&state("hdmi", &["a", "b", "c", "hdmi"]), &ids, false),
            Some("a")
        );
        assert_eq!(next_available(&state("hdmi", &["hdmi"]), &ids, false), None);
        assert_eq!(
            switch3_state(&state("hdmi", &["a", "hdmi"]), ids, ["", "", ""]),
            None
        );
    }

    #[test]
    fn roles_follow_labels_then_position() {
        assert_eq!(switch3_role("Mes écouteurs", 0), "ecouteurs");
        assert_eq!(switch3_role("Earbuds", 1), "ecouteurs");
        assert_eq!(switch3_role("Casque", 2), "casque");
        assert_eq!(switch3_role("Enceintes", 0), "enceintes");
        assert_eq!(switch3_role("", 0), "casque");
        assert_eq!(switch3_role("", 1), "enceintes");
        assert_eq!(switch3_role("Bureau", 2), "ecouteurs");
    }

    #[test]
    fn missing_assets_fall_back_on_a_resting_face() {
        let dir = std::env::temp_dir().join(format!("novy-switch3-{}", std::process::id()));
        let folder = dir.join("audio").join("switch-audio");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(switch3_face(&dir, Some("casque"), "ecouteurs", false).is_none());
        std::fs::write(folder.join("rest-casque.png"), b"x").unwrap();
        let (rest, transition) = switch3_face(&dir, Some("casque"), "ecouteurs", false).unwrap();
        assert!(rest.ends_with("rest-casque.png"));
        assert!(transition.is_none());
        assert!(switch3_face(&dir, Some("casque"), "inconnu", false).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn serialization_preserves_legacy_fields_and_optional_third() {
        let mut key = crate::audio::tests::key();
        let legacy = serde_json::to_value(&key).unwrap();
        let step = &legacy["steps"][0];
        assert!(step.get("third").is_none());
        assert!(step.get("third_label").is_none());
        assert!(step.get("third_icon").is_none());
        let old: crate::model::Key = serde_json::from_value(legacy.clone()).unwrap();
        assert_eq!(serde_json::to_value(&old).unwrap(), legacy);
        if let crate::model::Step::AudioSwitch {
            third,
            third_label,
            third_icon,
            ..
        } = &mut key.steps[0]
        {
            *third = "c".into();
            *third_label = "Écouteurs".into();
            *third_icon = "custom.png".into();
        }
        let value = serde_json::to_value(&key).unwrap();
        assert_eq!(value["steps"][0]["third"], "c");
        assert_eq!(
            serde_json::to_value(
                serde_json::from_value::<crate::model::Key>(value.clone()).unwrap()
            )
            .unwrap(),
            value
        );
    }

    #[test]
    fn face_follows_actual_default_even_when_third_disappears() {
        let mut key = crate::audio::tests::key();
        if let crate::model::Step::AudioSwitch {
            first,
            second,
            third,
            third_label,
            ..
        } = &mut key.steps[0]
        {
            *first = "a".into();
            *second = "b".into();
            *third = "c".into();
            *third_label = "Écouteurs".into();
        }
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: "switch".into(),
            two_state: true,
            ..Default::default()
        });
        let active = present_key(&key, &state("c", &["a", "b", "c"]));
        assert!(active.image.ends_with("rest-ecouteurs.png"));
        let now = present_key_retaining(&key, &state("b", &["a", "b"]), &active);
        assert!(now.image.ends_with("rest-enceintes.png"));
        let lost = present_key_retaining(&key, &state("c", &["a", "b"]), &active);
        assert_eq!(lost.label, "Audio indisponible");
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::{Key, Step};

    #[test]
    fn artwork_title_is_hidden_only_for_two_state_audio() {
        let mut shown = Key::default();
        shown.label = "Enceintes".into();
        assert!(!hide_two_state_artwork_title(&mut shown, None));
        assert_eq!(shown.label, "Enceintes");
        assert!(hide_two_state_artwork_title(&mut shown, Some("speakers")));
        assert!(shown.label.is_empty());
    }
    pub(crate) fn key() -> Key {
        let mut k = crate::catalog::action(13, "Bureau");
        if let Step::AudioSwitch { first, second, .. } = &mut k.steps[0] {
            *first = "headset".into();
            *second = "speakers".into();
        }
        k.image = "old-static-image.png".into();
        k
    }
    #[test]
    fn switch_icon_keeps_configured_face_before_first_snapshot() {
        let mut key = key();
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: "switch".into(),
            ..Default::default()
        });
        let shown = present_key(&key, &Snapshot::default());
        assert_eq!(shown.image, key.image);
        assert_eq!(shown.label, key.label);
        assert_eq!(shown.display_kind, key.display_kind);
    }
    #[test]
    fn audio_defaults_override_static_image_and_support_audio_after_a_delay() {
        let mut k = key();
        k.steps.insert(0, Step::Delay { ms: 10 });
        let a = present_key(
            &k,
            &Snapshot {
                output: "headset".into(),
                ..Default::default()
            },
        );
        let b = present_key(
            &k,
            &Snapshot {
                output: "speakers".into(),
                ..Default::default()
            },
        );
        assert!(a.image.is_empty() && b.image.is_empty());
        assert_eq!(a.display_kind, Some(26));
        assert_eq!(b.display_kind, Some(27));
        assert_eq!(k.image, "old-static-image.png");
    }
    #[test]
    fn builtin_and_file_choices_are_independent_for_each_state() {
        let mut k = key();
        if let Step::AudioSwitch {
            first_icon,
            second_icon,
            ..
        } = &mut k.steps[0]
        {
            *first_icon = "builtin:speakers".into();
            *second_icon = "custom-headphones.png".into();
        }
        let a = present_key(
            &k,
            &Snapshot {
                output: "headset".into(),
                ..Default::default()
            },
        );
        let b = present_key(
            &k,
            &Snapshot {
                output: "speakers".into(),
                ..Default::default()
            },
        );
        assert!(a.image.is_empty());
        assert_eq!(a.display_kind, Some(27));
        assert_eq!(b.image, "custom-headphones.png");
        let serialized = serde_json::to_vec(&k).unwrap();
        let restored: Key = serde_json::from_slice(&serialized).unwrap();
        assert_eq!(
            present_key(
                &restored,
                &Snapshot {
                    output: "speakers".into(),
                    ..Default::default()
                }
            )
            .image,
            "custom-headphones.png"
        );
    }
    #[test]
    fn real_two_state_configuration_renders_without_an_audio_poll_and_after_navigation() {
        // Same fields as the installed key; only endpoint IDs have been anonymised.
        let key: Key = serde_json::from_value(serde_json::json!({
            "label": "Basculer le périphérique audio",
            "color": [108, 135, 236], "background": false, "image": "", "repeat": 1,
            "steps": [{"type": "audio_switch", "first": "output-a", "second": "output-b",
                "input": false, "first_label": "Casque", "second_label": "Enceintes",
                "first_icon": "", "second_icon": ""}],
            "audio_icon": {"variant": "switch", "first_type": "", "second_type": "",
                "two_state": true}
        }))
        .unwrap();
        let empty = Snapshot::default();
        let first = present_key(&key, &empty);
        assert_eq!(
            std::path::Path::new(&first.image)
                .file_name()
                .and_then(|name| name.to_str()),
            Some("rest-casque.png"),
            "{}",
            first.image
        );
        assert!(first.label.is_empty());
        assert_eq!(first.display_kind, None);
        let speakers = Snapshot {
            output: "output-b".into(),
            ..Default::default()
        };
        let second = present_key(&key, &speakers);
        assert_eq!(
            std::path::Path::new(&second.image)
                .file_name()
                .and_then(|name| name.to_str()),
            Some("rest-enceintes.png"),
            "{}",
            second.image
        );
        assert!(second.label.is_empty());
        let unknown = Snapshot {
            output: "unrelated".into(),
            ..Default::default()
        };
        let retained = present_key_retaining(&key, &unknown, &second);
        assert_eq!(retained.image, second.image);
        assert_eq!(retained.label, second.label);
        // A new page has no previous runtime face; its own configured first face wins.
        let new_page = present_key(&key, &unknown);
        assert_eq!(new_page.image, first.image);
    }

    #[test]
    fn retained_catalog_face_does_not_mask_confirmed_hdmi_or_missing_output() {
        let mut key = key();
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: "switch".into(),
            two_state: true,
            ..Default::default()
        });
        let devices = [
            ("headset", "Casque USB"),
            ("speakers", "Enceintes bureau"),
            ("hdmi", "HDMI"),
        ]
        .into_iter()
        .map(|(id, name)| Endpoint {
            id: id.into(),
            name: name.into(),
            input: false,
        })
        .collect::<Vec<_>>();
        let known = Snapshot {
            output: "headset".into(),
            devices: devices.clone(),
            confirmed: true,
            ..Default::default()
        };
        let previous = present_key(&key, &known);
        assert!(previous.image.ends_with("rest-casque.png"));
        let no_default = Snapshot {
            devices: devices.clone(),
            confirmed: true,
            ..Default::default()
        };
        assert!(present_key(&key, &no_default)
            .image
            .ends_with("rest-casque.png"));
        assert_eq!(
            present_key_retaining(&key, &no_default, &previous).image,
            previous.image
        );
        let hdmi = Snapshot {
            output: "hdmi".into(),
            devices: devices.clone(),
            confirmed: true,
            ..Default::default()
        };
        assert!(present_key_retaining(&key, &hdmi, &previous)
            .image
            .ends_with("rest-hdmi.png"));
        let missing = Snapshot {
            output: "hdmi".into(),
            devices: devices.into_iter().filter(|d| d.id != "speakers").collect(),
            confirmed: true,
            ..Default::default()
        };
        assert!(present_key_retaining(&key, &missing, &previous)
            .image
            .ends_with("rest-indisponible.png"));
    }

    #[test]
    fn explicit_images_override_two_state_catalog_during_startup_and_unknown_polls() {
        let mut key = key();
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: "switch".into(),
            two_state: true,
            ..Default::default()
        });
        if let Step::AudioSwitch {
            first_icon,
            second_icon,
            first_label,
            second_label,
            ..
        } = &mut key.steps[0]
        {
            *first_icon = "my-headphones.png".into();
            *second_icon = "my-speakers.png".into();
            *first_label = "My headphones".into();
            *second_label = "My speakers".into();
        }
        let initial = present_key(&key, &Snapshot::default());
        assert_eq!(initial.image, "my-headphones.png");
        let speakers = present_key(
            &key,
            &Snapshot {
                output: "speakers".into(),
                ..Default::default()
            },
        );
        assert_eq!(speakers.image, "my-speakers.png");
        assert_eq!(speakers.label, "My speakers");
        let unknown = present_key_retaining(&key, &Snapshot::default(), &speakers);
        assert_eq!(unknown.image, speakers.image);
        assert_eq!(unknown.label, speakers.label);
    }

    #[test]
    fn custom_two_state_face_survives_poll_and_unknown_default() {
        let mut key = key();
        if let Step::AudioSwitch {
            first_icon,
            second_icon,
            ..
        } = &mut key.steps[0]
        {
            *first_icon = "custom-casque.png".into();
            *second_icon = "custom-enceintes.png".into();
        }
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: "switch".into(),
            two_state: true,
            ..Default::default()
        });
        let poll = |output: &str| Snapshot {
            output: output.into(),
            confirmed: true,
            ..Default::default()
        };
        let casque = present_key(&key, &poll("headset"));
        let enceintes = present_key_retaining(&key, &poll("speakers"), &casque);
        assert_eq!(casque.image, "custom-casque.png");
        assert_eq!(enceintes.image, "custom-enceintes.png");
        for unknown in ["hdmi", ""] {
            let retained = present_key_retaining(&key, &poll(unknown), &enceintes);
            assert_eq!(retained.image, enceintes.image);
            assert_eq!(retained.display_kind, enceintes.display_kind);
            assert_eq!(retained.label, enceintes.label);
        }
    }
    #[test]
    fn builtin_switch_face_survives_unknown_default() {
        let mut key = key();
        if let Step::AudioSwitch {
            first_icon,
            second_icon,
            ..
        } = &mut key.steps[0]
        {
            *first_icon = "builtin:speakers".into();
            *second_icon = "builtin:headphones".into();
        }
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: "switch".into(),
            two_state: true,
            ..Default::default()
        });
        let poll = |output: &str| Snapshot {
            output: output.into(),
            confirmed: true,
            ..Default::default()
        };
        let first = present_key(&key, &poll("headset"));
        let second = present_key(&key, &poll("speakers"));
        assert_ne!(first.display_kind, second.display_kind);
        for previous in [&first, &second] {
            let retained = present_key_retaining(&key, &poll("hdmi"), previous);
            assert_eq!(retained.image, previous.image);
            assert_eq!(retained.display_kind, previous.display_kind);
            assert_eq!(retained.label, previous.label);
        }
    }

    #[test]
    fn every_state_card_shows_the_new_artwork() {
        let mut step = crate::catalog::action(13, "Bureau").steps.remove(0);
        let empty = Snapshot::default();
        let face = |step: &Step, state| {
            let shown = state_preview(step, None, &empty, state);
            std::path::Path::new(&shown.image)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        assert_eq!(face(&step, 0), "rest-casque.png");
        assert_eq!(face(&step, 1), "rest-enceintes.png");
        if let Step::AudioSwitch { third_label, .. } = &mut step {
            *third_label = "Écouteurs".into();
        }
        assert_eq!(face(&step, 2), "rest-ecouteurs.png");
        if let Step::AudioSwitch {
            input, third_label, ..
        } = &mut step
        {
            *input = true;
            third_label.clear();
        }
        assert_eq!(face(&step, 0), "rest-casque.png");
    }

    #[test]
    fn three_outputs_use_the_new_artwork_without_any_option() {
        let mut key = crate::catalog::action(13, "Bureau");
        if let Step::AudioSwitch {
            first,
            second,
            third,
            third_label,
            ..
        } = &mut key.steps[0]
        {
            *first = "a".into();
            *second = "b".into();
            *third = "c".into();
            *third_label = "Écouteurs".into();
        }
        assert!(automatic_icon(&mut key));
        assert!(!automatic_icon(&mut key), "le choix existant reste");
        let snapshot = Snapshot {
            output: "c".into(),
            devices: ["a", "b", "c"]
                .into_iter()
                .map(|id| Endpoint {
                    id: id.into(),
                    name: id.into(),
                    input: false,
                })
                .collect(),
            confirmed: true,
            ..Default::default()
        };
        let shown = present_key(&key, &snapshot);
        assert!(
            shown.image.ends_with("rest-ecouteurs.png"),
            "{}",
            shown.image
        );
        assert_eq!(shown.display_kind, None);
    }

    #[test]
    fn nested_single_switch_has_feedback_but_multiple_switches_are_not_guessed() {
        let mut k = key();
        k.steps = vec![Step::Repeat {
            count: 2,
            steps: k.steps,
        }];
        assert!(single_switch(&k.steps).is_some());
        let extra = key().steps.remove(0);
        k.steps.push(extra);
        assert!(single_switch(&k.steps).is_none());
    }
    #[test]
    fn transient_com_failure_preserves_face_and_recovers_without_press() {
        let key = key();
        let mut monitor = Monitor::default();
        let good = Snapshot {
            output: "headset".into(),
            devices: ["headset", "speakers"]
                .into_iter()
                .map(|id| Endpoint {
                    id: id.into(),
                    name: id.into(),
                    input: false,
                })
                .collect(),
            ..Default::default()
        };
        let first = monitor.observe(Ok(good.clone())).unwrap();
        assert_eq!(present_key(&key, &first).display_kind, Some(26));
        let failed = monitor
            .observe(Err(anyhow::anyhow!("RPC_E_DISCONNECTED 0x80010108")))
            .unwrap();
        assert!(failed.error.contains("0x80010108"));
        assert_eq!(present_key(&key, &failed).display_kind, Some(26));
        assert_ne!(present_key(&key, &failed).label, "Audio indisponible");
        let recovered = monitor
            .observe(Ok(Snapshot {
                output: "speakers".into(),
                ..good
            }))
            .unwrap();
        assert!(recovered.error.is_empty());
        assert_eq!(present_key(&key, &recovered).display_kind, Some(27));
    }
    #[test]
    fn only_repeated_complete_absence_shows_unavailable_and_reconnection_repairs_it() {
        let key = key();
        let mut monitor = Monitor::default();
        let both = Snapshot {
            output: "headset".into(),
            devices: ["headset", "speakers"]
                .into_iter()
                .map(|id| Endpoint {
                    id: id.into(),
                    name: id.into(),
                    input: false,
                })
                .collect(),
            ..Default::default()
        };
        let mut present = both.clone();
        for _ in 0..3 {
            present = monitor
                .observe(Ok(both.clone()))
                .unwrap_or_else(|| monitor.last.clone());
        }
        assert!(present.confirmed);
        let missing = Snapshot {
            devices: vec![both.devices[0].clone()],
            ..both.clone()
        };
        for _ in 0..2 {
            let transient = monitor
                .observe(Ok(missing.clone()))
                .unwrap_or_else(|| monitor.last.clone());
            assert_ne!(present_key(&key, &transient).label, "Audio indisponible");
        }
        let absent = monitor.observe(Ok(missing)).unwrap();
        assert_eq!(present_key(&key, &absent).label, "Audio indisponible");
        let failed = monitor
            .observe(Err(anyhow::anyhow!("COM 0x80010108")))
            .unwrap();
        assert_eq!(present_key(&key, &failed).label, "Audio indisponible");
        let repaired = monitor.observe(Ok(both)).unwrap();
        assert_eq!(present_key(&key, &repaired).display_kind, Some(26));
    }
    #[test]
    fn missing_default_does_not_diagnose_existing_configured_devices_as_absent() {
        let key = key();
        let mut monitor = Monitor::default();
        let mut s = Snapshot {
            output: "headset".into(),
            devices: ["headset", "speakers"]
                .into_iter()
                .map(|id| Endpoint {
                    id: id.into(),
                    name: id.into(),
                    input: false,
                })
                .collect(),
            ..Default::default()
        };
        monitor.observe(Ok(s.clone()));
        s.output.clear();
        let restored = monitor
            .observe(Ok(s))
            .unwrap_or_else(|| monitor.last.clone());
        assert_eq!(restored.output, "headset");
        assert_ne!(present_key(&key, &restored).label, "Audio indisponible");
    }
    #[test]
    fn unconfigured_audio_switch_is_not_marked_unavailable() {
        let key = crate::catalog::action(13, "Bureau");
        let confirmed = Snapshot {
            output: "headset".into(),
            devices: vec![Endpoint {
                id: "headset".into(),
                name: "headset".into(),
                input: false,
            }],
            confirmed: true,
            ..Default::default()
        };
        assert_ne!(present_key(&key, &confirmed).label, "Audio indisponible");
        let empty_default = Snapshot {
            confirmed: true,
            ..Default::default()
        };
        let shown = present_key(&key, &empty_default);
        assert_ne!(shown.label, "Audio indisponible");
        assert_eq!(shown.label, key.label);
        // La touche posée depuis la bibliothèque a déjà son icône animée, sans fausse panne.
        let placed = crate::catalog::library_action(13, "Bureau");
        let shown = present_key(&placed, &confirmed);
        assert_ne!(shown.label, "Audio indisponible");
        assert_eq!(
            crate::key_icons::animated_default(&shown).unwrap().icon,
            "media/audio-output"
        );
    }
    #[test]
    fn input_microphone_switch_follows_confirmation_and_recovery_rules() {
        let mut key = crate::catalog::action(13, "Bureau");
        if let Step::AudioSwitch {
            first,
            second,
            input,
            first_label,
            second_label,
            ..
        } = &mut key.steps[0]
        {
            *first = "mic-a".into();
            *second = "mic-b".into();
            *input = true;
            *first_label = "Micro A".into();
            *second_label = "Micro B".into();
        }
        let mut monitor = Monitor::default();
        let both = Snapshot {
            input: "mic-a".into(),
            devices: ["mic-a", "mic-b"]
                .into_iter()
                .map(|id| Endpoint {
                    id: id.into(),
                    name: id.into(),
                    input: true,
                })
                .collect(),
            ..Default::default()
        };
        let first = monitor.observe(Ok(both.clone())).unwrap();
        assert_eq!(present_key(&key, &first).label, "Micro A");
        assert_eq!(present_key(&key, &first).display_kind, Some(28));
        let failed = monitor
            .observe(Err(anyhow::anyhow!("COM 0x80010108")))
            .unwrap();
        assert_eq!(present_key(&key, &failed).label, "Micro A");
        let missing = Snapshot {
            devices: vec![both.devices[0].clone()],
            ..both.clone()
        };
        for _ in 0..2 {
            let transient = monitor
                .observe(Ok(missing.clone()))
                .unwrap_or_else(|| monitor.last.clone());
            assert_ne!(present_key(&key, &transient).label, "Audio indisponible");
        }
        let absent = monitor.observe(Ok(missing)).unwrap();
        assert_eq!(present_key(&key, &absent).label, "Audio indisponible");
        assert_eq!(present_key(&key, &absent).display_kind, Some(28));
        let repaired = monitor.observe(Ok(both)).unwrap();
        assert_eq!(present_key(&key, &repaired).label, "Micro A");
        assert_eq!(present_key(&key, &repaired).display_kind, Some(28));
    }
}
