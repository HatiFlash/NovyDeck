//! Logical names for the curated key-icon pack. Existing imported user images remain untouched.
use crate::iconset::Ico;
use crate::model::IconStyle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

static MISSING: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();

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
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    if let Some(root) = ROOT.get() {
        return root.clone();
    }
    match std::env::current_exe()
        .ok()
        .as_deref()
        .and_then(root_for_exe)
    {
        Some(root) => ROOT.get_or_init(|| root).clone(),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("res/icons/base"),
    }
}

/// Fichier livré avec l'application : une fois trouvé, le disque n'est plus interrogé.
/// L'interface pose la question pour chaque icône visible, à chaque image.
pub fn shipped(file: &Path) -> bool {
    static FOUND: OnceLock<Mutex<std::collections::HashSet<PathBuf>>> = OnceLock::new();
    let found = FOUND.get_or_init(Default::default);
    if found.lock().is_ok_and(|found| found.contains(file)) {
        return true;
    }
    let present = file.is_file();
    if present {
        if let Ok(mut found) = found.lock() {
            found.insert(file.to_owned());
        }
    }
    present
}

fn root_for_exe(exe: &Path) -> Option<PathBuf> {
    // Both the flat installer and the CI zip (target/release/novydeck.exe).
    exe.ancestors()
        .skip(1)
        .take(3)
        .map(|dir| dir.join("res/icons/base"))
        .find(|candidate| candidate.is_dir())
}

/// Détoure une icône de base : le pictogramme seul en monochrome, la tuile arrondie en iOS.
pub fn cut_out(mut icon: image::RgbaImage, style: IconStyle) -> image::RgbaImage {
    let size = icon.width().max(1) as f32;
    if style == IconStyle::Ios {
        // Géométrie des fichiers : tuile de 135 px sur 144, coins de 32 px.
        let (half, radius) = (size * 0.469, size * 0.222);
        let source = icon.clone();
        for (x, y, pixel) in icon.enumerate_pixels_mut() {
            let (dx, dy) = (x as f32 + 0.5 - size / 2.0, y as f32 + 0.5 - size / 2.0);
            let corner = |d: f32| (d.abs() - half + radius).max(0.0);
            let outside = corner(dx).hypot(corner(dy)) - radius;
            if outside > -1.5 {
                // La couleur du bord est prolongée : aucun liseré noir après réduction.
                let inner = |d: f32| ((d * 0.93 + size / 2.0) as u32).min(icon_last(size));
                *pixel = *source.get_pixel(inner(dx), inner(dy));
            }
            pixel[3] = ((0.5 - outside).clamp(0.0, 1.0) * 255.0) as u8;
        }
    } else {
        const BLACK: f32 = 10.0;
        for pixel in icon.pixels_mut() {
            let high = pixel.0[..3].iter().copied().max().unwrap_or(0) as f32;
            let alpha = ((high - BLACK) / (255.0 - BLACK)).clamp(0.0, 1.0);
            for channel in &mut pixel.0[..3] {
                *channel = if alpha > 0.0 {
                    ((f32::from(*channel) - BLACK * (1.0 - alpha)) / alpha).clamp(0.0, 255.0) as u8
                } else {
                    255
                };
            }
            pixel[3] = (alpha * 255.0).round() as u8;
        }
    }
    icon
}
fn icon_last(size: f32) -> u32 {
    size as u32 - 1
}
pub fn path(logical: &str, selected: IconStyle) -> Option<PathBuf> {
    let variant = if selected == IconStyle::Ios {
        "ios"
    } else {
        "mono"
    };
    let root = root().join(variant).join("png");
    let name = match canonical(logical) {
        Some(name) => name,
        None => {
            log_missing(logical, &root.join(format!("{logical}.png")));
            return None;
        }
    };
    let file = root.join(format!("{name}.png"));
    if !shipped(&file) {
        log_missing(logical, &file);
    }
    Some(file)
}

fn log_missing(name: &str, file: &Path) {
    let seen = MISSING.get_or_init(Default::default);
    if seen
        .lock()
        .is_ok_and(|mut seen| seen.insert(name.to_owned()))
    {
        eprintln!(
            "Icône base non résolue : nom={name}, chemin={}",
            file.display()
        );
    }
}

/// Only explicit base references are remapped; arbitrary paths remain user-owned.
pub fn image_path(image: &str, selected: IconStyle) -> Option<PathBuf> {
    path(image.strip_prefix("base:")?, selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cut_out_removes_the_black_margin_and_keeps_the_pictogram() {
        for name in ALL {
            for style in [IconStyle::Monochrome, IconStyle::Ios] {
                let file = path(name, style).unwrap();
                let icon = cut_out(image::open(&file).unwrap().to_rgba8(), style);
                for (x, y) in [(0, 0), (143, 0), (0, 143), (143, 143), (6, 6)] {
                    assert_eq!(icon.get_pixel(x, y)[3], 0, "{} {x},{y}", file.display());
                }
                let opaque = icon.pixels().filter(|p| p[3] > 200).count();
                assert!(opaque > 300, "{} : {opaque}", file.display());
                if style == IconStyle::Ios {
                    assert_eq!(icon.get_pixel(72, 8)[3], 255, "{}", file.display());
                }
            }
        }
    }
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
    fn zip_layout_finds_res_above_target_release() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("res/icons/base");
        std::fs::create_dir_all(&root).unwrap();
        let exe = dir.path().join("target/release/novydeck.exe");
        assert_eq!(root_for_exe(&exe).as_deref(), Some(root.as_path()));
    }

    #[test]
    fn default_bureau_keys_have_renderable_previews_in_both_styles() {
        let config = crate::model::Config::default();
        let keys = &config.profiles[0].keys;
        let font = crate::key_render::font().unwrap();
        for selected in [IconStyle::Monochrome, IconStyle::Ios] {
            set_style(selected);
            for (index, key) in keys
                .iter()
                .enumerate()
                .filter(|(_, key)| !key.steps.is_empty())
            {
                // Resolve the exact default chosen by the device/editor renderer.
                let automatic = crate::key_icons::animated_default(key)
                    .and_then(|icon| icon.path(icon.rest(key.runtime_animated_on)));
                let curated = if automatic.is_none() {
                    crate::key_icons::for_key(key)
                        .and_then(name)
                        .and_then(|logical| path(logical, selected))
                } else {
                    None
                };
                let source = automatic.or(curated).expect("default artwork");
                image::open(&source).unwrap_or_else(|e| {
                    panic!("touche {index}, {selected:?}, {} : {e}", source.display())
                });
                let (jpeg, _) = crate::key_render::for_device(key, config.image_size, &font)
                    .unwrap_or_else(|e| panic!("aperçu touche {index}, {selected:?} : {e}"));
                image::load_from_memory(&jpeg).unwrap();
            }
        }
        set_style(IconStyle::Monochrome);
    }

    #[test]
    fn default_bureau_library_and_lcd_share_renderable_artwork() {
        let config = crate::model::Config::default();
        let keys: Vec<_> = config.profiles[0]
            .keys
            .iter()
            .filter(|key| !key.steps.is_empty())
            .collect();
        assert_eq!(keys.len(), 5);
        for selected in [IconStyle::Monochrome, IconStyle::Ios] {
            for key in &keys {
                let logical = crate::key_icons::logical_for_key(key).expect("catalog icon");
                let image = path(logical, selected).expect("base icon path");
                image::open(&image).unwrap_or_else(|e| {
                    panic!("{} ({selected:?}): {}: {e}", key.label, image.display())
                });
                // The library calls texture with the very same base reference.
                assert_eq!(
                    image_path(&format!("base:{logical}"), selected),
                    Some(image)
                );
            }
        }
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
