//! Icônes par défaut des TOUCHES : écran LCD du périphérique et aperçu de la grille.
//!
//! Distinct de `iconset` (icônes de l'interface du PC) : même jeu de pictogrammes IconPark
//! embarqués, mais palette « écran » (contrastes forts, fond noir), pastille de couleur par
//! catégorie et composition dans l'image RVB envoyée au périphérique.
//!
//! Utilisées seulement quand la touche n'a ni image, ni symbole choisi par l'utilisateur
//! (`display_kind`) : les personnalisations ne changent jamais.
use crate::iconset::{Family, Ico};
use crate::model::Key;
use image::RgbImage;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub fn automatic_volume_image(image: &str, root: &std::path::Path, icon: &str) -> bool {
    if image.is_empty() {
        return true;
    }
    [
        "rest-0.png",
        "rest-25.png",
        "rest-50.png",
        "rest-75.png",
        "rest-100.png",
        "rest-muet.png",
    ]
    .iter()
    .any(|face| std::path::Path::new(image) == root.join("audio").join(icon).join(face))
}

/// The only persisted automatic image for a foreground app volume key is one
/// of our own generic-ring resting frames. Other catalog images are user choices.
pub fn automatic_app_image(image: &str) -> bool {
    if image.is_empty() {
        return true;
    }
    let Ok(root) = crate::assets::animated::installed_root() else {
        return false;
    };
    automatic_volume_image(image, &root, "app-generic-ring")
}

/// Automatic progressive foreground-app volume keys use a gauge without a pictogram.
/// Explicit images and symbols continue through the usual rendering path.
pub fn progressive_app_face(key: &Key) -> bool {
    matches!(key.steps.as_slice(), [crate::model::Step::AppVolume { target, hold_accelerate: true, .. }] if target == "foreground")
        && key.display_kind.is_none()
        && matches!(
            key.audio_icon.as_ref().map(|icon| icon.variant.as_str()),
            None | Some("app-generic-ring" | "app-generic-bar")
        )
        && (if key.audio_icon.is_none() {
            automatic_app_image(&key.image)
        } else {
            key.image.is_empty()
                || crate::assets::animated::installed_root().is_ok_and(|root| {
                    automatic_volume_image(
                        &key.image,
                        &root,
                        &key.audio_icon.as_ref().unwrap().variant,
                    )
                })
        })
}

/// Les symboles casque, enceintes et micro posés sur une touche ont le même dessin que les icônes
/// animées.
pub fn audio_symbol(kind: usize) -> Option<std::path::PathBuf> {
    let file = match kind {
        26 => "audio/switch-audio/rest-casque.png",
        27 => "audio/switch-audio/rest-enceintes.png",
        28 => "audio/input-switch/rest-casque.png",
        _ => return None,
    };
    let path = crate::assets::animated::installed_root().ok()?.join(file);
    path.is_file().then_some(path)
}

/// Icône par défaut d'une touche, ou `None` si l'utilisateur a choisi un visuel.
pub fn for_key(key: &Key) -> Option<Ico> {
    if progressive_app_face(key)
        || crate::widgets::of(key).is_some()
        || !key.image.is_empty()
        || key.display_kind.is_some()
        || key.steps.is_empty()
    {
        return None;
    }
    Some(crate::iconset::for_steps(&key.steps))
}

/// The same curated image must appear in the action library and on the LCD.
pub fn logical_for_key(key: &Key) -> Option<&'static str> {
    let ico = for_key(key)?;
    match key.steps.as_slice() {
        [crate::model::Step::Media { command }] if command == "next" => Some("track-next"),
        [crate::model::Step::Media { command }] if command == "previous" => Some("track-prev"),
        [crate::model::Step::Hotkey { keys }] if keys.eq_ignore_ascii_case("ALT+TAB") => {
            Some("window-switch")
        }
        [crate::model::Step::Hotkey { .. }] => Some("hotkey"),
        [crate::model::Step::Url { .. }] => Some("web-link"),
        [crate::model::Step::ObsVirtualCam { .. }] if key.runtime_animated_on => Some("webcam-off"),
        _ => crate::base_icons::name(ico),
    }
}

#[path = "key_icons_ha.rs"]
mod ha;

/// The plugin picker persists its manifest icon as `image` on assignment. This
/// is an automatic default, not a user-selected picture. Only the exact path
/// supplied by the installed action may be treated as automatic; other images
/// (including catalog choices) retain priority.
pub fn automatic_ha_manifest_image(key: &Key, action: &crate::plugins::Action) -> bool {
    let Some(binding) = key.plugin.as_ref() else {
        return false;
    };
    if binding.action != action.uuid
        || ha::for_binding(binding).is_none()
        || key.display_kind.is_some()
        || key.audio_icon.is_some()
        || key.plugin_state.is_some()
        || key.image.is_empty()
    {
        return false;
    }
    let image = std::path::Path::new(&key.image);
    action
        .states
        .first()
        .and_then(Option::as_ref)
        .or(action.icon.as_ref())
        .is_some_and(|path| image == path)
}

/// Catalog-relative assets for an automatic face. `on` is only used when the
/// existing state display reports a real second state; other actions play a
/// one-shot press transition and return to their initial resting frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimatedDefault {
    pub icon: &'static str,
    pub rest: &'static str,
    pub press: &'static str,
    pub on_rest: Option<&'static str>,
    pub on_press: Option<&'static str>,
}

/// Raccourcis courants : sans texte, l'icône doit dire ce que fait la touche.
fn shortcut_face(keys: &str) -> Option<(&'static str, &'static str, &'static str)> {
    const REST: &str = "rest-repos.png";
    Some(match keys.to_ascii_uppercase().as_str() {
        "CTRL+C" => ("system/copy", REST, "copier.gif"),
        "CTRL+V" | "WIN+V" => ("system/clipboard", REST, "copied.gif"),
        "CTRL+X" => ("creative/cut", REST, "couper.gif"),
        "CTRL+Z" => ("creative/undo-redo", "rest-annuler.png", "annule.gif"),
        "CTRL+Y" => ("creative/undo-redo", "rest-retablir.png", "retablit.gif"),
        "CTRL+A" => ("system/select-all", REST, "selectionner.gif"),
        "CTRL+S" => ("creative/save", "rest-modifie.png", "enregistrer.gif"),
        "CTRL+F" => ("system/search", REST, "chercher.gif"),
        "CTRL+P" => ("system/printer", REST, "imprimer.gif"),
        "CTRL+T" => ("system/tab-new", REST, "ouvrir.gif"),
        "CTRL+SHIFT+T" => ("media/obs-replay", "rest-actif.png", "saved.gif"),
        "CTRL+TAB" | "BROWSER_FORWARD" => ("system/page-next", REST, "navigate.gif"),
        "CTRL+SHIFT+TAB" | "BROWSER_BACK" => ("system/page-previous", REST, "navigate.gif"),
        "CTRL+L" => ("system/link", REST, "ouvrir.gif"),
        "CTRL+R" | "BROWSER_REFRESH" => ("system/restart", REST, "hold-spin.gif"),
        "CTRL+SHIFT+ESC" => ("system/cpu", REST, "gauge.gif"),
        "CTRL+SHIFT+F13" => ("media/discord-mute", "rest-actif.png", "mute.gif"),
        "CTRL+SHIFT+F14" => ("media/discord-deafen", "rest-actif.png", "deafen.gif"),
        // Raccourcis d'origine de l'application NVIDIA.
        "ALT+F9" => ("gaming/record", "rest-arret.png", "demarrer.gif"),
        "ALT+F10" => ("media/clip", REST, "saved.gif"),
        "ALT+SHIFT+F10" => ("media/obs-replay", "rest-inactif.png", "enable.gif"),
        "ALT+F1" => ("media/screenshot", REST, "capture.gif"),
        "CTRL+ALT+M" => ("media/mic", "rest-actif.png", "mute.gif"),
        "ALT+TAB" => ("system/window-switch", REST, "changer.gif"),
        "WIN+L" => ("system/lock", "rest-verrouille.png", "lock.gif"),
        "ALT+F4" => ("system/close", REST, "fermer.gif"),
        "WIN+D" => ("system/display", REST, "changer.gif"),
        "WIN+E" => ("system/folder", "rest-ferme.png", "open.gif"),
        "WIN+H" => ("media/mic", "rest-actif.png", "level.gif"),
        "WIN+I" => ("system/settings", REST, "ouvrir.gif"),
        "WIN+P" => ("comms/share", "rest-on.png", "partager.gif"),
        "WIN+SHIFT+S" => ("media/screenshot", REST, "capture.gif"),
        "WIN+TAB" => ("system/desktops", REST, "changer.gif"),
        _ => return None,
    })
}

/// Sens montré par une touche + / − : celui choisi sur la touche, sinon celui de son action.
fn volume_face(key: &Key, input: bool, action: &str) -> AnimatedDefault {
    let up = crate::model::single_key_direction(key).map_or(action != "down", |own| {
        key.switch_direction_up.unwrap_or(own)
    });
    let muting = matches!(action, "mute" | "toggle_mute");
    let (icon, rest, press) = match (input, action) {
        (true, "mute" | "toggle_mute") => ("media/mic", "rest-actif.png", "mute.gif"),
        (true, "unmute") => ("media/mic", "rest-muet.png", "unmute.gif"),
        (true, _) => ("media/mic", "rest-actif.png", "level.gif"),
        // Sans état connu, la touche montre ce qu'elle fait : couper le son.
        (false, "mute" | "toggle_mute") if key.state_display.is_none() => {
            ("media/sound", "rest-muet.png", "retablir.gif")
        }
        (false, "mute" | "toggle_mute") => ("media/sound", "rest-actif.png", "couper.gif"),
        (false, "unmute") => ("media/sound", "rest-actif.png", "couper.gif"),
        (false, _) if up => ("media/volume", "rest-fort.png", "monter.gif"),
        (false, _) => ("media/volume", "rest-faible.png", "baisser.gif"),
    };
    let on = (muting && (input || key.state_display.is_some())).then_some(if input {
        ("rest-muet.png", "unmute.gif")
    } else {
        ("rest-muet.png", "retablir.gif")
    });
    AnimatedDefault {
        icon,
        rest,
        press,
        on_rest: on.map(|on| on.0),
        on_press: on.map(|on| on.1),
    }
}

/// Condition affichée par la touche dont l'icône a deux états : le vrai état peut la piloter.
pub fn follows_condition(key: &Key) -> bool {
    use crate::conditions::Condition;
    matches!(key.steps.as_slice(), [crate::model::Step::Delay { .. }])
        && key.state_display.as_ref().is_some_and(|display| {
            !display.toggle
                && matches!(
                    display.condition,
                    Condition::DeviceMuted { .. }
                        | Condition::AppMuted { .. }
                        | Condition::AudioDevicePresent { .. }
                )
        })
}

/// Touche qui ne fait qu'afficher un état : l'icône vient de la condition, pas de l'attente.
fn condition_face(key: &Key) -> Option<AnimatedDefault> {
    use crate::conditions::Condition;
    if !follows_condition(key) {
        return None;
    }
    let (icon, rest, press, on_rest, on_press) = match key.state_display.as_ref()?.condition {
        Condition::DeviceMuted { input: true, .. } => (
            "media/mic",
            "rest-actif.png",
            "mute.gif",
            "rest-muet.png",
            "unmute.gif",
        ),
        Condition::AudioDevicePresent { input: false, .. } => (
            "audio/output-headphones",
            "rest-disponible.png",
            "select.gif",
            "rest-selectionne.png",
            "deselect.gif",
        ),
        Condition::AudioDevicePresent { .. } => return None,
        _ => (
            "media/sound",
            "rest-actif.png",
            "couper.gif",
            "rest-muet.png",
            "retablir.gif",
        ),
    };
    Some(AnimatedDefault {
        icon,
        rest,
        press,
        on_rest: Some(on_rest),
        on_press: Some(on_press),
    })
}

/// Explicit action → catalog mapping: every native action has an animated face.
/// No guessed state for external applications.
pub fn animated_default(key: &Key) -> Option<AnimatedDefault> {
    use crate::model::Step;
    if let Some(binding) = key.plugin.as_ref() {
        // Home Assistant actions only, and never over a user image, symbol or state face.
        return (key.image.is_empty()
            && key.display_kind.is_none()
            && key.audio_icon.is_none()
            && key.plugin_state.is_none())
        .then(|| ha::for_binding(binding))
        .flatten();
    }
    const REST: &str = "rest-repos.png";
    // Un commutateur audio garde cette icône jusqu'à la première lecture du périphérique actif.
    if for_key(key).is_none()
        || key.audio_icon.is_some() && !matches!(key.steps.as_slice(), [Step::AudioSwitch { .. }])
    {
        return None;
    }
    if let Some(face) = condition_face(key) {
        return Some(face);
    }
    let step = match key.steps.as_slice() {
        [] => return None,
        [step] => step.active(),
        _ => {
            return Some(AnimatedDefault {
                icon: "system/macro",
                rest: REST,
                press: "send.gif",
                on_rest: None,
                on_press: None,
            })
        }
    };
    // Match exhaustif : une nouvelle action doit choisir son icône animée.
    let (icon, rest, press, on_rest, on_press) = match step {
        Step::Media { command } => match command.as_str() {
            "play_pause" => (
                "media/play-pause",
                "rest-lecture.png",
                "to-pause.gif",
                Some("rest-pause.png"),
                Some("to-play.gif"),
            ),
            "next" => ("media/next", "rest-actif.png", "skip.gif", None, None),
            "previous" => ("media/previous", "rest-actif.png", "skip.gif", None, None),
            // Sans état connu, la touche montre ce qu'elle fait : couper le son.
            "mute" if key.state_display.is_none() => {
                ("media/sound", "rest-muet.png", "retablir.gif", None, None)
            }
            "mute" => (
                "media/sound",
                "rest-actif.png",
                "couper.gif",
                Some("rest-muet.png"),
                Some("retablir.gif"),
            ),
            "stop" => ("media/stop", REST, "arreter.gif", None, None),
            "volume_down" => ("media/volume", "rest-faible.png", "baisser.gif", None, None),
            _ => ("media/volume", "rest-fort.png", "monter.gif", None, None),
        },
        Step::AppVolume { action, .. } => return Some(volume_face(key, false, action)),
        Step::DeviceVolume { input, action, .. } => return Some(volume_face(key, *input, action)),
        Step::AudioSwitch { input: true, .. } => {
            ("media/mic", "rest-actif.png", "level.gif", None, None)
        }
        Step::AudioSwitch { .. } => (
            "media/audio-output",
            "rest-casque.png",
            "to-speaker.gif",
            None,
            None,
        ),
        Step::Hotkey { keys } => {
            let (icon, rest, press) =
                shortcut_face(keys).unwrap_or(("system/keyboard", REST, "taper.gif"));
            (icon, rest, press, None, None)
        }
        Step::ObsRecord { .. } => (
            "media/obs-rec",
            "rest-arret.png",
            "start.gif",
            Some("rest-enregistrement.png"),
            Some("stop.gif"),
        ),
        Step::ObsStream { .. } => (
            "media/obs-live",
            "rest-hors-ligne.png",
            "go-live.gif",
            Some("rest-en-direct.png"),
            Some("end-live.gif"),
        ),
        Step::ObsVirtualCam { .. } => (
            "media/obs-vcam",
            "rest-arretee.png",
            "start.gif",
            Some("rest-active.png"),
            Some("stop.gif"),
        ),
        Step::ObsReplay { .. } => (
            "media/obs-replay",
            "rest-actif.png",
            "saved.gif",
            Some("rest-inactif.png"),
            Some("enable.gif"),
        ),
        Step::ObsMute { .. } => (
            "media/mic",
            "rest-actif.png",
            "mute.gif",
            Some("rest-muet.png"),
            Some("unmute.gif"),
        ),
        Step::ObsSourceVisibility { .. } => (
            "media/obs-source",
            "rest-visible.png",
            "hide.gif",
            Some("rest-masquee.png"),
            Some("show.gif"),
        ),
        Step::Notify { .. } => ("comms/bell", "rest-notif.png", "sonner.gif", None, None),
        Step::PagePrevious => ("system/page-previous", REST, "navigate.gif", None, None),
        Step::PageNext => ("system/page-next", REST, "navigate.gif", None, None),
        Step::Back => ("system/folder-back", REST, "navigate.gif", None, None),
        Step::Folder { .. } => (
            "system/folder",
            "rest-ferme.png",
            "open.gif",
            Some("rest-ouvert.png"),
            Some("close.gif"),
        ),
        Step::Launch { .. } => ("system/launch", REST, "launch.gif", None, None),
        Step::Url { .. } => ("system/browser", REST, "navigate.gif", None, None),
        Step::Clipboard { .. } => ("system/clipboard", REST, "copied.gif", None, None),
        Step::Widget { .. } => return None,
        Step::D6Sleep => ("system/sleep", "rest-eveille.png", "sleep.gif", None, None),
        Step::D6Brightness { mode, .. } if mode == "down" => (
            "system/brightness",
            "rest-haute.png",
            "down.gif",
            None,
            None,
        ),
        Step::D6Brightness { .. } => ("system/brightness", "rest-basse.png", "up.gif", None, None),
        Step::KeyHold { .. } => ("system/keyboard", REST, "taper.gif", None, None),
        Step::Text { .. } | Step::TextOp { .. } => ("system/text", REST, "ecrire.gif", None, None),
        Step::AutoHotkey { .. } => ("creative/terminal", REST, "lancer.gif", None, None),
        Step::MouseClick { .. } => ("system/click", REST, "cliquer.gif", None, None),
        Step::MouseMove { .. } => ("system/mouse-move", REST, "deplacer.gif", None, None),
        Step::MouseScroll { .. } => ("system/scroll", REST, "defiler.gif", None, None),
        Step::CloseWindow => ("system/close", REST, "fermer.gif", None, None),
        Step::WindowOp { op, .. } => match op.as_str() {
            "move_to_monitor" => ("system/display", REST, "changer.gif", None, None),
            "toggle_always_on_top" | "always_on_top_on" | "always_on_top_off" => {
                ("system/window-pin", REST, "epingler.gif", None, None)
            }
            "activate" => ("system/window-switch", REST, "changer.gif", None, None),
            "close_others" => ("system/close", REST, "fermer.gif", None, None),
            "minimize" | "minimize_others" => ("system/window", REST, "reduire.gif", None, None),
            _ => ("system/window", REST, "agrandir.gif", None, None),
        },
        Step::Delay { .. } | Step::WaitWindow { .. } | Step::WaitUntil { .. } => {
            ("system/timer", REST, "countdown.gif", None, None)
        }
        Step::IfCondition { .. } | Step::IfWindow { .. } | Step::IfVariable { .. } => {
            ("system/condition", REST, "choisir.gif", None, None)
        }
        Step::Repeat { .. } => ("system/loop", REST, "boucler.gif", None, None),
        Step::SetVariable { .. } => ("system/variable", REST, "definir.gif", None, None),
        Step::Math { .. } => ("system/calc", REST, "compute.gif", None, None),
        Step::Toggle { .. } => (
            "system/toggle",
            "rest-off.png",
            "allumer.gif",
            Some("rest-on.png"),
            Some("eteindre.gif"),
        ),
        Step::Profile { .. } => ("system/profile", REST, "changer.gif", None, None),
        Step::Page { .. } => ("system/page-jump", REST, "aller.gif", None, None),
        Step::PlaySound { .. } => ("media/soundboard", REST, "jouer.gif", None, None),
        Step::StopSounds => (
            "media/equalizer",
            "rest-joue.png",
            "stopper.gif",
            None,
            None,
        ),
        Step::UdpSend { .. } => ("comms/send", REST, "envoyer.gif", None, None),
        Step::HttpRequest { .. } => ("system/api", REST, "envoyer.gif", None, None),
        Step::ObsScene { .. } => ("media/obs-scene", REST, "changer.gif", None, None),
        Step::PluginAction { .. } => ("system/plugin", REST, "ajouter.gif", None, None),
        Step::Disabled { .. } => return None,
    };
    Some(AnimatedDefault {
        icon,
        rest,
        press,
        on_rest,
        on_press,
    })
}

impl AnimatedDefault {
    pub fn rest(self, on: bool) -> &'static str {
        if on {
            self.on_rest.unwrap_or(self.rest)
        } else {
            self.rest
        }
    }
    pub fn press(self, on: bool) -> &'static str {
        if on {
            self.on_press.unwrap_or(self.press)
        } else {
            self.press
        }
    }
    /// A reduced-motion face always stays at its resting PNG.
    pub fn transition(self, was_on: bool, animations_enabled: bool) -> Option<&'static str> {
        animations_enabled.then(|| self.press(was_on))
    }
    pub fn path(self, file: &str) -> Option<std::path::PathBuf> {
        let root = crate::assets::animated::installed_root().ok()?;
        let path = root.join(self.icon).join(file);
        crate::base_icons::shipped(&path).then_some(path)
    }
}

/// Couleur de catégorie (pastille) et couleurs IconPark adaptées à un petit écran sombre.
pub fn palette(family: Family) -> ([u8; 3], [[u8; 3]; 4]) {
    let (fill, inner): ([u8; 3], [u8; 3]) = match family {
        Family::Input => ([0xF0, 0x8C, 0x3C], [0xFF, 0xD5, 0x8F]),
        Family::App => ([0x3A, 0x82, 0xFF], [0x9C, 0xCB, 0xFF]),
        Family::Web => ([0x1F, 0x9B, 0xE0], [0x6B, 0xE8, 0xD8]),
        Family::Logic => ([0x86, 0x6B, 0xF2], [0x4F, 0xE0, 0xD0]),
        Family::Media => ([0xB0, 0x52, 0xF0], [0xFF, 0x86, 0xC0]),
        Family::Audio => ([0x18, 0xA8, 0xE6], [0x86, 0xEA, 0xFF]),
        Family::System => ([0x6A, 0x8A, 0xAE], [0xB8, 0xD2, 0xEC]),
        Family::Streaming => ([0xF0, 0x4E, 0x55], [0xFF, 0xA8, 0x82]),
        Family::Plugin => ([0x26, 0xB8, 0x76], [0x74, 0xCC, 0xFF]),
        Family::Ai => ([0x76, 0x66, 0xF0], [0x80, 0xC0, 0xFF]),
        Family::Image => ([0xF5, 0x5E, 0x84], [0xFF, 0xC8, 0x66]),
        Family::Warning => ([0xF5, 0xAD, 0x42], [0xFF, 0xE2, 0xA8]),
        Family::Danger => ([0xF2, 0x5F, 0x70], [0xFF, 0xC2, 0xC9]),
        // Navigation (pages, dossiers, profils) : bleu NovyDeck.
        Family::Accent | Family::Mono => ([0x3C, 0x80, 0xF6], [0x9E, 0xC6, 0xFF]),
    };
    let line = [
        mix(fill[0], 255, 0.70),
        mix(fill[1], 255, 0.70),
        mix(fill[2], 255, 0.70),
    ];
    (fill, [line, fill, [255, 255, 255], inner])
}

fn mix(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

/// RVBA prémultiplié d'une icône de `px` pixels, rastérisée une seule fois par taille.
fn raster(ico: Ico, px: u32) -> Option<Arc<Vec<u8>>> {
    static CACHE: OnceLock<
        Mutex<HashMap<(Ico, u32, crate::model::IconStyle), Option<Arc<Vec<u8>>>>>,
    > = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let style = crate::base_icons::style();
    if let Some(found) = cache.lock().ok()?.get(&(ico, px, style)) {
        return found.clone();
    }
    let logical = crate::base_icons::name(ico)?;
    let path = crate::base_icons::path(logical, crate::base_icons::style())?;
    let decoded = image::open(path).ok()?.to_rgba8();
    let resized = image::imageops::resize(&decoded, px, px, image::imageops::FilterType::Lanczos3);
    let pixels = Some(Arc::new(resized.into_raw()));
    let mut guard = cache.lock().ok()?;
    if guard.len() > 256 {
        guard.clear();
    }
    guard.insert((ico, px, style), pixels.clone());
    pixels
}

fn blend(image: &mut RgbImage, x: i64, y: i64, rgba: [u8; 4], premultiplied: bool) {
    if x < 0 || y < 0 || x >= image.width() as i64 || y >= image.height() as i64 || rgba[3] == 0 {
        return;
    }
    let target = image.get_pixel_mut(x as u32, y as u32);
    let a = rgba[3] as u32;
    for c in 0..3 {
        let source = if premultiplied {
            rgba[c] as u32 * 255
        } else {
            rgba[c] as u32 * a
        };
        target[c] = ((source + target[c] as u32 * (255 - a) + 127) / 255).min(255) as u8;
    }
}

/// Pastille arrondie de la couleur de catégorie, puis l'icône, centrées sur `center`.
/// `tile` : pastille seulement sur fond noir (sans fond choisi), pour ne pas lutter avec la couleur de l'utilisateur.
pub fn draw(image: &mut RgbImage, ico: Ico, center: (f32, f32), side: u32, tile: bool) {
    let side = side.clamp(12, 256);
    let _ = tile; // Both curated PNG variants already contain their designed background.
    let Some(pixels) = raster(ico, side) else {
        return;
    };
    let x0 = (center.0 - side as f32 / 2.0).round() as i64;
    let y0 = (center.1 - side as f32 / 2.0).round() as i64;
    for y in 0..side {
        for x in 0..side {
            let i = ((y * side + x) * 4) as usize;
            blend(
                image,
                x0 + x as i64,
                y0 + y as i64,
                [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]],
                false,
            );
        }
    }
}

/// Place l'icône d'une touche de `size` pixels : au-dessus du titre s'il est affiché, sinon centrée et
/// aussi grande que l'écran. Les fichiers ont déjà leur marge : au-delà de 100 %, rien ne doit déborder.
pub fn layout(size: u32, scale: u8, has_label: bool) -> ((f32, f32), u32) {
    let factor = scale.clamp(20, 200) as f32 / 100.0;
    let s = size as f32;
    if has_label {
        (
            (s * 0.5, s * 0.31),
            (s * 0.58 * factor.min(1.0)).round() as u32,
        )
    } else {
        ((s * 0.5, s * 0.5), (s * factor.min(1.0)).round() as u32)
    }
}

#[cfg(test)]
#[path = "key_icons_default_tests.rs"]
mod animated_default_tests;

#[cfg(test)]
#[path = "key_icons_ha_manifest_tests.rs"]
mod ha_manifest_tests;

#[cfg(test)]
#[path = "key_icons_navigation_tests.rs"]
mod navigation_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Step;

    fn key(steps: Vec<Step>) -> Key {
        Key {
            steps,
            ..Default::default()
        }
    }

    #[test]
    fn automatic_app_face_preserves_explicit_catalog_and_gif_choices() {
        let step = serde_json::from_value(serde_json::json!({
            "type": "app_volume", "target": "foreground", "hold_accelerate": true
        }))
        .unwrap();
        let mut key = key(vec![step]);
        assert!(progressive_app_face(&key));
        let root = crate::assets::animated::installed_root().unwrap();
        key.image = root
            .join("audio/app-generic-ring/rest-50.png")
            .to_string_lossy()
            .into_owned();
        assert!(automatic_app_image(&key.image));
        assert!(progressive_app_face(&key));
        for image in [
            root.join("audio/app-browser-ring/rest-50.png"),
            root.join("audio/app-generic-ring/raise.gif"),
            root.join("system/browser/rest-repos.png"),
        ] {
            key.image = image.to_string_lossy().into_owned();
            assert!(!automatic_app_image(&key.image));
            assert!(!progressive_app_face(&key));
        }
        key.image.clear();
        for variant in [
            "app-browser-ring",
            "app-game-ring",
            "app-voice-ring",
            "app-music-ring",
        ] {
            key.audio_icon = Some(crate::model::AudioIcon {
                variant: variant.into(),
                ..Default::default()
            });
            assert!(!progressive_app_face(&key), "{variant} keeps its pictogram");
        }
        for variant in ["app-generic-ring", "app-generic-bar"] {
            key.audio_icon = Some(crate::model::AudioIcon {
                variant: variant.into(),
                ..Default::default()
            });
            assert!(progressive_app_face(&key));
        }
    }

    #[test]
    fn default_icons_cover_native_actions_and_never_replace_user_choices() {
        let media = |c: &str| {
            for_key(&key(vec![Step::Media { command: c.into() }])).and_then(crate::base_icons::name)
        };
        assert_eq!(media("play_pause"), Some("play-pause"));
        assert_eq!(media("stop"), Some("stop"));
        assert_eq!(media("volume_up"), Some("volume-up"));
        assert_eq!(media("volume_down"), Some("volume-down"));
        assert_eq!(media("mute"), Some("volume-mute"));
        assert_eq!(
            for_key(&key(vec![Step::Launch {
                program: "x.exe".into(),
                args: vec![],
                focus_if_running: false,
                hide_console: false,
            }]))
            .and_then(crate::base_icons::name),
            Some("launch-app")
        );
        assert_eq!(
            for_key(&key(vec![Step::Hotkey {
                keys: "CTRL+C".into()
            }]))
            .and_then(crate::base_icons::name),
            Some("keyboard-text")
        );
        assert_eq!(
            for_key(&key(vec![Step::PageNext])).and_then(crate::base_icons::name),
            Some("page-next")
        );
        assert_eq!(
            for_key(&key(vec![Step::PagePrevious])).and_then(crate::base_icons::name),
            Some("page-prev")
        );
        assert_eq!(
            for_key(&key(vec![Step::Notify {
                title: String::new(),
                message: "x".into()
            }]))
            .and_then(crate::base_icons::name),
            Some("notify")
        );
        assert_eq!(
            for_key(&key(vec![Step::Delay { ms: 1 }, Step::CloseWindow]))
                .and_then(crate::base_icons::name),
            Some("macro")
        );
        let mut custom = key(vec![Step::Media {
            command: "mute".into(),
        }]);
        custom.display_kind = Some(11);
        assert_eq!(
            for_key(&custom),
            None,
            "symbole choisi par l'utilisateur conservé"
        );
        custom.display_kind = None;
        custom.image = "C:\\\\icone.png".into();
        assert_eq!(for_key(&custom), None, "image personnalisée conservée");
        assert_eq!(for_key(&Key::default()), None, "touche vide : pas d'icône");
        for kind in 0..crate::automation::NAMES.len() {
            let _ = for_key(&key(vec![crate::automation::step(kind)]));
        }
    }

    #[test]
    fn icons_are_centered_colourful_and_cached() {
        for size in [72u32, 96, 126] {
            let mut image = RgbImage::from_pixel(size, size, image::Rgb([0, 0, 0]));
            let (center, side) = layout(size, 100, false);
            draw(&mut image, Ico::VolumeUp, center, side, true);
            let lit: Vec<(u32, u32)> = image
                .enumerate_pixels()
                .filter(|(_, _, p)| p.0.iter().any(|c| *c > 60))
                .map(|(x, y, _)| (x, y))
                .collect();
            let (min_x, max_x) = (
                lit.iter().map(|p| p.0).min().unwrap(),
                lit.iter().map(|p| p.0).max().unwrap(),
            );
            let (min_y, max_y) = (
                lit.iter().map(|p| p.1).min().unwrap(),
                lit.iter().map(|p| p.1).max().unwrap(),
            );
            assert!(
                (min_x as i64 + max_x as i64 - size as i64 + 1).abs() <= 3
                    && (min_y as i64 + max_y as i64 - size as i64 + 1).abs() <= 3,
                "centrée à {size} px"
            );
            assert!(min_x >= 2 && max_x + 2 < size, "marges à {size} px");
            let colours: std::collections::HashSet<[u8; 3]> = image
                .pixels()
                .map(|p| [p[0] / 32, p[1] / 32, p[2] / 32])
                .collect();
            assert!(colours.len() >= 6, "plusieurs couleurs à {size} px");
        }
        let a = raster(Ico::Play, 40).unwrap();
        let b = raster(Ico::Play, 40).unwrap();
        assert!(Arc::ptr_eq(&a, &b), "rastérisée une seule fois");
    }

    /// Planche des icônes de touches : `NOVYDECK_UI_OUTPUT=dossier cargo test key_icons -- --ignored`.
    #[test]
    #[ignore = "écrit une planche PNG des icônes de touches"]
    fn key_icons_sheet() {
        let dir = std::env::var_os("NOVYDECK_UI_OUTPUT").expect("NOVYDECK_UI_OUTPUT");
        let samples: Vec<(&str, Vec<Step>)> = vec![
            (
                "Lecture",
                vec![Step::Media {
                    command: "play_pause".into(),
                }],
            ),
            (
                "Stop",
                vec![Step::Media {
                    command: "stop".into(),
                }],
            ),
            (
                "Volume +",
                vec![Step::Media {
                    command: "volume_up".into(),
                }],
            ),
            (
                "Volume -",
                vec![Step::Media {
                    command: "volume_down".into(),
                }],
            ),
            (
                "Muet",
                vec![Step::Media {
                    command: "mute".into(),
                }],
            ),
            (
                "Appli",
                vec![Step::Launch {
                    program: "x.exe".into(),
                    args: vec![],
                    focus_if_running: false,
                    hide_console: false,
                }],
            ),
            (
                "Raccourci",
                vec![Step::Hotkey {
                    keys: "CTRL+C".into(),
                }],
            ),
            ("Souris", vec![crate::automation::step(27)]),
            ("OBS", vec![crate::automation::step(20)]),
            ("Dossier", vec![Step::Folder { id: "x".into() }]),
            ("Page +", vec![Step::PageNext]),
            ("Page -", vec![Step::PagePrevious]),
            ("Notif", vec![crate::automation::step(41)]),
            ("Variable", vec![crate::automation::step(16)]),
            ("Si…", vec![crate::automation::step(39)]),
            (
                "Site",
                vec![Step::Url {
                    url: "https://x".into(),
                }],
            ),
        ];
        let font = crate::key_render::font().unwrap();
        let size = 126u32;
        let mut sheet =
            RgbImage::from_pixel(8 * (size + 8), 2 * (size + 8), image::Rgb([20, 26, 38]));
        for (i, (label, steps)) in samples.into_iter().enumerate() {
            let key = Key {
                label: label.into(),
                steps,
                ..Default::default()
            };
            let jpeg = crate::key_render::jpeg(&key, size, &font).unwrap();
            // Le JPEG est dans l'orientation du périphérique (retourné) : remis à l'endroit pour la planche.
            let tile =
                image::imageops::rotate180(&image::load_from_memory(&jpeg).unwrap().to_rgb8());
            image::imageops::overlay(
                &mut sheet,
                &tile,
                (4 + (i % 8) as u32 * (size + 8)) as i64,
                (4 + (i / 8) as u32 * (size + 8)) as i64,
            );
        }
        sheet
            .save(std::path::Path::new(&dir).join("touches-icones.png"))
            .unwrap();
    }
}
