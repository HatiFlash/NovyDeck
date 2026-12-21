//! Logical names for the curated key-icon pack. Existing imported user images remain untouched.
use crate::iconset::Ico;
use crate::model::IconStyle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};

static STYLE: AtomicU8 = AtomicU8::new(0);

pub fn set_style(style: IconStyle) {
    STYLE.store(u8::from(style == IconStyle::Ios), Ordering::Relaxed);
}
pub fn style() -> IconStyle {
    if STYLE.load(Ordering::Relaxed) == 1 {
        IconStyle::Ios
    } else {
        IconStyle::Monochrome
    }
}

pub fn name(ico: Ico) -> Option<&'static str> {
    Some(match ico {
        Ico::Keyboard | Ico::Text => "keyboard-text",
        Ico::Mouse => "mouse",
        Ico::Clipboard => "clipboard",
        Ico::Application => "launch-app",
        Ico::Window | Ico::CloseWindow => "window-switch",
        Ico::WebPage => "browser",
        Ico::Network => "api",
        Ico::Delay => "timer",
        Ico::Wait => "stopwatch",
        Ico::Condition => "condition",
        Ico::Repeat => "repeat",
        Ico::Toggle => "toggle-off",
        Ico::MultiAction | Ico::Actions => "macro",
        Ico::Variable => "code",
        Ico::Play => "play-pause",
        Ico::Pause => "pause",
        Ico::Next => "track-next",
        Ico::Previous => "track-prev",
        Ico::Music => "soundboard",
        Ico::Video | Ico::Camera => "webcam",
        Ico::VolumeUp => "volume-up",
        Ico::VolumeDown => "volume-down",
        Ico::Mute => "volume-mute",
        Ico::Headset => "headphones",
        Ico::Microphone => "mic",
        Ico::Speaker => "speaker",
        Ico::Notify => "notify",
        Ico::Brightness => "brightness",
        Ico::Device => "audio-hdmi",
        Ico::Settings => "settings",
        Ico::Advanced => "audio-mixer",
        Ico::Record => "rec",
        Ico::Broadcast => "live",
        Ico::Plugin | Ico::Workshop => "plugin",
        Ico::Plug => "plug-off",
        Ico::Picture => "screenshot",
        Ico::Sun => "weather",
        Ico::Moon => "sleep",
        Ico::Profile => "profile",
        Ico::Page => "page-jump",
        Ico::Folder => "folder",
        Ico::Stop => "stop",
        Ico::PageNext => "page-next",
        Ico::PagePrevious => "page-prev",
        Ico::Back => "back",
        _ => return None, // Editor-only IconPark icons.
    })
}

/// Resolve old IconPark names without changing stored user pictures.
pub fn canonical(legacy: &str) -> Option<&'static str> {
    if let Some(name) = ALL.iter().copied().find(|name| *name == legacy) {
        return Some(name);
    }
    // A few historical names map to a different logical default than the Ico variant.
    match legacy {
        "play" => return Some("play"),
        "keyboard" => return Some("keyboard-text"),
        "switch-one" => return Some("toggle-off"),
        _ => {}
    }
    let ico = Ico::ALL.iter().copied().find(|ico| ico.name() == legacy)?;
    name(ico)
}

pub const ALL: &[&str] = &[
    "page-next",
    "page-prev",
    "folder",
    "folder-open",
    "back",
    "home",
    "profile",
    "page-jump",
    "play",
    "pause",
    "play-pause",
    "track-prev",
    "track-next",
    "stop",
    "volume-up",
    "volume-down",
    "volume-mute",
    "mic",
    "mic-off",
    "headphones",
    "headphones-deafen",
    "speaker",
    "audio-hdmi",
    "soundboard",
    "audio-mixer",
    "rec",
    "live",
    "webcam",
    "webcam-off",
    "scene-switch",
    "replay-buffer",
    "power-off",
    "restart",
    "sleep",
    "lock",
    "screenshot",
    "settings",
    "terminal",
    "browser",
    "launch-app",
    "window-switch",
    "macro",
    "clipboard",
    "timer",
    "stopwatch",
    "brightness",
    "keyboard-text",
    "hotkey",
    "web-link",
    "mouse",
    "condition",
    "repeat",
    "toggle-off",
    "toggle-on",
    "code",
    "api",
    "notify",
    "plugin",
    "plug-off",
    "plug-on",
    "weather",
    "lightbulb-off",
    "lightbulb-on",
    "shutter",
    "thermostat",
    "cpu",
    "ram",
    "gpu",
    "clock",
    "home-assistant",
    "obs",
    "twitch",
    "spotify",
    "discord",
    "call",
    "hangup",
    "dnd",
    "dnd-on",
    "screen-share",
    "gamepad",
    "steam",
];

pub fn root() -> PathBuf {
    let beside = std::env::current_exe()
        .unwrap_or_default()
        .with_file_name("res")
        .join("icons/base");
    if beside.is_dir() {
        beside
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("res/icons/base")
    }
}

pub fn path(logical: &str, selected: IconStyle) -> Option<PathBuf> {
    let name = canonical(logical)?;
    let variant = if selected == IconStyle::Ios {
        "ios"
    } else {
        "mono"
    };
    Some(root().join(variant).join("png").join(format!("{name}.png")))
}

/// Only explicit base references are remapped; arbitrary paths remain user-owned.
pub fn image_path(image: &str, selected: IconStyle) -> Option<PathBuf> {
    path(image.strip_prefix("base:")?, selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matching_opaque_assets() {
        use std::collections::HashSet;
        assert_eq!(ALL.len(), 81);
        assert_eq!(ALL.iter().collect::<HashSet<_>>().len(), ALL.len());
        for name in ALL {
            for selected in [IconStyle::Monochrome, IconStyle::Ios] {
                let file = path(name, selected).unwrap();
                let image = image::open(&file).unwrap().to_rgba8();
                assert_eq!(image.dimensions(), (144, 144), "{}", file.display());
                assert!(
                    image.pixels().all(|pixel| pixel[3] == 255),
                    "{}",
                    file.display()
                );
            }
        }
    }
    #[test]
    fn legacy_names_and_custom_image() {
        assert_eq!(canonical("right-c"), Some("page-next"));
        assert_eq!(canonical("play"), Some("play"));
        assert_eq!(canonical("go-end"), Some("track-next"));
        assert_eq!(canonical("microphone-one"), Some("mic"));
        assert_eq!(canonical("all-application"), Some("macro"));
        assert_eq!(canonical("volume-mute"), Some("volume-mute"));
        let custom = "C:/my-icons/right-c.png";
        assert!(image_path(custom, IconStyle::Monochrome).is_none());
        assert!(image_path(custom, IconStyle::Ios).is_none());
        let reference = "base:right-c";
        assert!(image_path(reference, IconStyle::Monochrome)
            .unwrap()
            .ends_with("mono/png/page-next.png"));
        assert!(image_path(reference, IconStyle::Ios)
            .unwrap()
            .ends_with("ios/png/page-next.png"));
    }
    #[test]
    fn default_style_is_monochrome() {
        let config: crate::model::Config = serde_json::from_value(
            serde_json::to_value(crate::model::Config::default())
                .unwrap()
                .as_object()
                .unwrap()
                .iter()
                .filter(|(key, _)| *key != "icon_style")
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<serde_json::Map<String, serde_json::Value>>()
                .into(),
        )
        .unwrap();
        assert_eq!(config.icon_style, IconStyle::Monochrome);
    }
}
