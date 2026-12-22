use crate::deck_mockup::Kind;
use crate::devices::MAX_INPUTS;
use crate::i18n::{tr, trf};
use crate::iconset::{self, Family, Ico};
use crate::motion;
use crate::{
    catalog::{self, Library, Preferences},
    control::{Decision, InputGate, LongPress},
    device::{self, Command},
    engine::Engine,
    model::{validate_key, Config, Key, Profile, Step},
    store,
    theme::{self, *},
    Event,
};
use eframe::egui::{self, Color32, RichText, Vec2};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
    sync::{
        atomic::Ordering,
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};

#[path = "ui_about.rs"]
mod about;
#[path = "ui_update.rs"]
mod update_ui;

#[path = "ui_key_preview.rs"]
mod key_preview;

#[path = "ui_appearance.rs"]
mod appearance;

#[path = "ui_plugin_management.rs"]
mod plugin_management_ui;
#[path = "ui_plugin_market.rs"]
mod plugin_market_ui;
#[path = "ui_plugin_store.rs"]
mod plugin_store_ui;
#[path = "ui_plugin_validation.rs"]
mod plugin_validation_harness;
pub(crate) use plugin_validation_harness::validate_oracle;
#[cfg(test)]
pub(crate) use plugin_validation_harness::{validate_restart_persistence, validate_witness};

#[path = "ui_plugin_blocks.rs"]
mod plugin_blocks;
#[path = "ui_plugin_conditions.rs"]
mod plugin_conditions;
#[path = "ui_plugin_state.rs"]
mod ui_plugin_state;
#[path = "ui_workshop_chat.rs"]
mod workshop_chat_ui;

pub(crate) fn plugin_effect_enabled(
    preferences: &crate::catalog::Preferences,
    effect: crate::key_anim::Effect,
) -> bool {
    effect != crate::key_anim::Effect::Confirm
        || (preferences.plugin_ok_animation && !preferences.reduce_motion)
}

fn audio_icon_label(id: &str) -> &str {
    match id {
        "" => tr("Détection automatique"),
        "casque" | "headphones" => tr("Casque"),
        "usb-studio" => tr("Micro studio USB"),
        "speakers" => tr("Haut-parleurs"),
        "hdmi" => tr("Sortie HDMI"),
        "bluetooth" => tr("Bluetooth"),
        "soundbar" => tr("Barre de son"),
        "app-generic-ring" => tr("Application · anneau"),
        "app-generic-bar" => tr("Application · barre"),
        "app-browser-ring" => tr("Navigateur · anneau"),
        "app-game-ring" => tr("Jeu · anneau"),
        "app-voice-ring" => tr("Voix · anneau"),
        "app-music-ring" => tr("Musique · anneau"),
        "master-speaker-ring" => tr("Volume principal · anneau"),
        "master-speaker-bar" => tr("Volume principal · barre"),
        _ => id,
    }
}

#[cfg(test)]
#[test]
fn static_volume_gif_replaced_before_upload() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
    let mut key = Key {
        image: "old.gif".into(),
        audio_icon: Some(crate::model::AudioIcon {
            variant: "master-speaker-ring".into(),
            ..Default::default()
        }),
        steps: vec![Step::DeviceVolume {
            input: false,
            device: String::new(),
            action: "up".into(),
            step: 10,
            level: 50,
            hold_accelerate: false,
        }],
        ..Default::default()
    };
    App::volume_upload_face(&mut key, &root, None);
    assert!(key.image.ends_with("rest-50.png"));
    key.image = "old.gif".into();
    App::volume_upload_face(&mut key, &root, Some((25.0, Some(true))));
    assert!(key.image.ends_with("rest-muet.png"));
}

#[cfg(test)]
#[test]
fn progressive_app_explicit_catalog_and_gif_are_not_replaced() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
    let step = serde_json::from_value(serde_json::json!({
        "type": "app_volume", "target": "foreground", "hold_accelerate": true
    }))
    .unwrap();
    let mut key = Key {
        steps: vec![step],
        ..Default::default()
    };
    assert_eq!(App::volume_icon(&key), Some("app-generic-ring"));
    for path in [
        root.join("audio/app-browser-ring/rest-50.png"),
        root.join("audio/app-generic-ring/raise.gif"),
    ] {
        key.image = path.to_string_lossy().into_owned();
        assert_eq!(App::volume_icon(&key), None);
        App::volume_upload_face(&mut key, &root, Some((50.0, None)));
        assert_eq!(key.image, path.to_string_lossy());
    }
    key.audio_icon = Some(crate::model::AudioIcon {
        variant: "app-generic-ring".into(),
        ..Default::default()
    });
    key.image = root
        .join("audio/app-generic-ring/raise.gif")
        .to_string_lossy()
        .into_owned();
    App::volume_upload_face(&mut key, &root, Some((50.0, None)));
    assert!(key.image.ends_with("raise.gif"));
}

/// title-roll : titre numérique qui change (le seuil de 1 s est celui de state-fade).
fn title_roll_applies(old: Option<&str>, new: &str) -> bool {
    let numeric = |text: &str| text.chars().any(|c| c.is_ascii_digit());
    old.is_some_and(|old| old != new && numeric(old) && numeric(new))
}

/// Sens du glissement : dossier ouvert / page suivante = vers la gauche, retour = vers la droite.
fn nav_forward(old: &crate::model::Config, new: &crate::model::Config) -> bool {
    use std::cmp::Ordering::*;
    match new.trail.len().cmp(&old.trail.len()) {
        Greater => true,
        Less => false,
        Equal => {
            let position = |config: &crate::model::Config| {
                config.profiles[config.active]
                    .pages
                    .iter()
                    .position(|page| page.id == config.page)
                    .map_or(-1, |index| index as i64)
            };
            position(new) >= position(old)
        }
    }
}

/// Fondu d'état : pas pour les GIF, ni pour une face rafraîchie depuis moins
/// d'une seconde (images plugin en flux), ni en « Réduire les animations ».
pub(crate) fn state_fade_allowed(since_last: Duration, is_gif: bool, reduce_motion: bool) -> bool {
    !is_gif && !reduce_motion && since_last >= Duration::from_secs(1)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum FeedbackBrightness {
    #[default]
    NotReceived,
    Level(u8),
    Unavailable,
}

#[derive(Default, Clone)]
struct PluginFace {
    title: String,
    image_bytes: Option<Vec<u8>>,
    state: u8,
    brightness: FeedbackBrightness,
    flash: Option<(bool, Instant)>,
    version: u64,
}

/// Prefer exact feedback over the title emitted by older HA plugins.
fn ha_brightness_from_face(face: &PluginFace) -> Option<u8> {
    match face.brightness {
        FeedbackBrightness::Level(level) => Some(level),
        FeedbackBrightness::Unavailable => None,
        FeedbackBrightness::NotReceived => {
            let digits = face
                .title
                .strip_suffix(" %")
                .or_else(|| face.title.strip_suffix("\u{a0}%"))?;
            if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            digits.parse::<u8>().ok().filter(|&value| value <= 100)
        }
    }
}

#[cfg(test)]
mod ha_brightness_face_tests {
    use super::*;

    #[test]
    fn parses_legacy_brightness_titles() {
        let mut face = PluginFace::default();
        for (title, expected) in [("0 %", 0), ("80 %", 80), ("100\u{a0}%", 100)] {
            face.title = title.into();
            assert_eq!(ha_brightness_from_face(&face), Some(expected));
        }
    }

    #[test]
    fn rejects_invalid_or_unavailable_titles() {
        let mut face = PluginFace::default();
        for title in ["Hors ligne", "120 %", "-1 %", "42.5 %", "80%", "", " 80 %"] {
            face.title = title.into();
            assert_eq!(ha_brightness_from_face(&face), None);
        }
    }

    #[test]
    fn feedback_takes_priority_over_stale_title() {
        let face = PluginFace {
            title: "80 %".into(),
            brightness: FeedbackBrightness::Level(31),
            ..Default::default()
        };
        assert_eq!(ha_brightness_from_face(&face), Some(31));
    }

    #[test]
    fn unavailable_feedback_never_reuses_stale_title_but_numeric_feedback_recovers() {
        let mut face = PluginFace {
            title: "80 %".into(),
            ..Default::default()
        };
        assert_eq!(ha_brightness_from_face(&face), Some(80));
        for state in ["unknown", "unavailable"] {
            let update = crate::plugin_runtime::feedback_brightness_update(
                &serde_json::json!({"brightness": null, "state": state}),
            );
            face.brightness = update
                .unwrap()
                .map_or(FeedbackBrightness::Unavailable, FeedbackBrightness::Level);
            assert_eq!(ha_brightness_from_face(&face), None);
        }
        let update = crate::plugin_runtime::feedback_brightness_update(
            &serde_json::json!({"brightness": 40, "state": "on"}),
        );
        face.brightness = update
            .unwrap()
            .map_or(FeedbackBrightness::Unavailable, FeedbackBrightness::Level);
        assert_eq!(ha_brightness_from_face(&face), Some(40));
    }
}
#[cfg(test)]
#[test]
fn nav_direction_follows_trail_then_page_order() {
    let mut old = Config::default();
    let mut new = old.clone();
    new.trail.push("dossier".into());
    assert!(nav_forward(&old, &new));
    assert!(!nav_forward(&new, &old));
    old.trail.clear();
    assert!(nav_forward(&old, &old.clone()));
}

#[test]
fn title_roll_only_for_changing_numeric_titles() {
    assert!(title_roll_applies(Some("41%"), "42%"));
    assert!(!title_roll_applies(Some("41%"), "41%"));
    assert!(!title_roll_applies(Some("OK"), "42"));
    assert!(!title_roll_applies(None, "42"));
    // Même seuil que state-fade : rafraîchi en moins d'une seconde ou réduit = pas d'animation.
    assert!(!state_fade_allowed(
        Duration::from_millis(900),
        false,
        false
    ));
    assert!(!state_fade_allowed(Duration::from_secs(2), false, true));
    assert!(state_fade_allowed(Duration::from_secs(2), false, false));
}

#[test]
fn state_fade_skips_fast_refresh_gif_and_reduced_motion() {
    let slow = Duration::from_secs(2);
    assert!(state_fade_allowed(slow, false, false));
    assert!(!state_fade_allowed(
        Duration::from_millis(200),
        false,
        false
    ));
    assert!(!state_fade_allowed(slow, true, false));
    assert!(!state_fade_allowed(slow, false, true));
}

#[cfg(test)]
#[test]
fn plugin_image_formats_and_limits() {
    assert_eq!(decode_plugin_image("").unwrap(), None);
    assert_eq!(decode_plugin_image("<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'><rect width='16' height='16'/></svg>").unwrap().unwrap()[0],b'<');
    assert!(decode_plugin_image("data:image/png;base64,????").is_err());
    assert!(decode_plugin_image("data:text/html;base64,PHA+").is_err());
    assert!(decode_plugin_image(&"x".repeat(2_000_001)).is_err());
}
fn decode_plugin_image(value: &str) -> anyhow::Result<Option<Vec<u8>>> {
    use base64::Engine as _;
    if value.is_empty() {
        return Ok(None);
    }
    let bytes = if let Some((mime, payload)) = value.split_once(",") {
        anyhow::ensure!(
            matches!(
                mime,
                "data:image/png;base64" | "data:image/jpeg;base64" | "data:image/svg+xml;base64"
            ),
            "Format d'image non pris en charge"
        );
        anyhow::ensure!(payload.len() <= 2_000_000, "Image trop volumineuse");
        base64::engine::general_purpose::STANDARD.decode(payload)?
    } else {
        anyhow::ensure!(
            value.trim_start().starts_with("<svg") && value.len() <= 2_000_000,
            "SVG invalide"
        );
        value.as_bytes().to_vec()
    };
    anyhow::ensure!(bytes.len() <= 1_500_000, "Image trop volumineuse");
    crate::assets::decode_image(&bytes, 512)?;
    Ok(Some(bytes))
}
type DialogEffect = Box<dyn FnOnce(&mut App) + Send>;
type StepTarget = (usize, String, usize, Vec<usize>);
const SUPPORTED_APP_EXTENSIONS: &[&str] =
    &["exe", "com", "lnk", "url", "appref-ms", "bat", "cmd", "ps1"];
fn resolve_launcher_sibling(path: &std::path::Path) -> Option<PathBuf> {
    crate::engine::gui_launcher_sibling(path)
}
fn is_console_program_cached(program: &str) -> bool {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<String, bool>>> = OnceLock::new();
    let key = program.trim();
    if key.is_empty() {
        return false;
    }
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(&val) = map.get(key) {
            return val;
        }
    }
    let val = crate::engine::is_console_program(key);
    if let Ok(mut map) = cache.lock() {
        if map.len() >= 64 {
            map.clear();
        }
        map.insert(key.to_owned(), val);
    }
    val
}
fn launch_key_from_file(path: &std::path::Path) -> Option<Key> {
    let extension = path.extension()?.to_str()?;
    if !SUPPORTED_APP_EXTENSIONS
        .iter()
        .any(|e| extension.eq_ignore_ascii_case(e))
        || !path.is_file()
    {
        return None;
    }
    let effective = resolve_launcher_sibling(path).unwrap_or_else(|| path.to_path_buf());
    // Un exécutable console sans lanceur GUI ne doit pas ouvrir une fenêtre parasite.
    let hide_console = effective == path && crate::engine::is_console_exe(path);
    Some(Key {
        label: path.file_stem()?.to_string_lossy().into_owned(),
        show_label: Some(false),
        steps: vec![Step::Launch {
            program: effective.to_string_lossy().into_owned(),
            args: vec![],
            focus_if_running: false,
            hide_console,
        }],
        ..Key::default()
    })
}
/// Convert Win32 screen pixels to egui points relative to the viewport client area.
fn screen_pixels_to_egui_points(
    screen: (i32, i32),
    client_origin: (i32, i32),
    pixels_per_point: f32,
) -> Option<egui::Pos2> {
    (pixels_per_point.is_finite() && pixels_per_point > 0.0).then(|| {
        egui::pos2(
            (screen.0 as f64 - client_origin.0 as f64) as f32 / pixels_per_point,
            (screen.1 as f64 - client_origin.1 as f64) as f32 / pixels_per_point,
        )
    })
}

#[cfg(windows)]
fn windows_file_drop_pointer(hwnd: isize, pixels_per_point: f32) -> Option<egui::Pos2> {
    use windows_sys::Win32::{
        Foundation::POINT, Graphics::Gdi::ClientToScreen, UI::WindowsAndMessaging::GetCursorPos,
    };
    let mut cursor = POINT { x: 0, y: 0 };
    let mut client_origin = POINT { x: 0, y: 0 };
    // ClientToScreen(0,0) gives the physical-pixel origin of egui's viewport;
    // a window's outer rect would include its title bar and frame.
    if unsafe { GetCursorPos(&mut cursor) } == 0
        || unsafe { ClientToScreen(hwnd as _, &mut client_origin) } == 0
    {
        return None;
    }
    screen_pixels_to_egui_points(
        (cursor.x, cursor.y),
        (client_origin.x, client_origin.y),
        pixels_per_point,
    )
}

fn resolve_file_drop_target(
    pointer_pos: Option<egui::Pos2>,
    drop_targets: &[(egui::Rect, usize)],
    selected: Option<usize>,
    keys: &[Key],
) -> Option<usize> {
    if let Some(pos) = pointer_pos {
        if let Some((_, index)) = drop_targets
            .iter()
            .find(|(rect, index)| rect.contains(pos) && *index < keys.len())
        {
            return Some(*index);
        }
    }
    if let Some(index) = selected.filter(|&index| index < keys.len()) {
        return Some(index);
    }
    keys.iter()
        .position(|key| key.steps.is_empty() && key.image.is_empty() && key.label.is_empty())
        .or_else(|| (!keys.is_empty()).then_some(0))
}
enum FileDropPlan {
    Assign {
        path: PathBuf,
        original_path: Option<PathBuf>,
        key: Key,
        target: usize,
        extension: String,
        count: usize,
    },
    Rejected {
        #[cfg_attr(not(test), allow(dead_code))]
        target: Option<usize>,
        #[cfg_attr(not(test), allow(dead_code))]
        extension: String,
        #[cfg_attr(not(test), allow(dead_code))]
        count: usize,
        reason: String,
    },
}
fn plan_file_drop(paths: &[PathBuf], total_files: usize, target: Option<usize>) -> FileDropPlan {
    let count = total_files.max(paths.len());
    let first_ext = paths
        .first()
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_else(|| "aucune".into());
    let Some(target_index) = target else {
        return FileDropPlan::Rejected {
            target: None,
            extension: first_ext.clone(),
            count,
            reason: trf(
                "Dépôt refusé ({count} fichier(s), extension {ext}) : aucune touche cible disponible.",
                &[("count", &count.to_string()), ("ext", &first_ext)],
            ),
        };
    };
    if let Some((path, original_path, key)) = paths.iter().find_map(|dropped| {
        let key = launch_key_from_file(dropped)?;
        let (effective, original) = match resolve_launcher_sibling(dropped) {
            Some(launcher) => (launcher, Some(dropped.clone())),
            None => (dropped.clone(), None),
        };
        Some((effective, original, key))
    }) {
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or(first_ext);
        return FileDropPlan::Assign {
            path,
            original_path,
            key,
            target: target_index,
            extension,
            count,
        };
    }
    FileDropPlan::Rejected {
        target: Some(target_index),
        extension: first_ext.clone(),
        count,
        reason: trf(
            "Dépôt refusé sur la touche {key} ({count} fichier(s), extension {ext}) : format non pris en charge (.exe, .com, .lnk, .url, .appref-ms, .bat, .cmd, .ps1).",
            &[
                ("key", &format!("{:02}", target_index + 1)),
                ("count", &count.to_string()),
                ("ext", &first_ext),
            ],
        ),
    }
}
fn append_action(current: &mut Key, key: Key) {
    if current.steps.is_empty() {
        *current = key;
    } else if current.steps.len() == 1
        && matches!(&current.steps[0], Step::Launch { program, .. } if program.trim().is_empty())
        && matches!(key.steps.as_slice(), [Step::Launch { .. }])
    {
        current.steps = key.steps;
    } else {
        current.steps.extend(key.steps);
    }
}
fn apply_app_artwork(key: &mut Key, artwork: Option<String>) -> bool {
    if key.image.is_empty() {
        if let Some(image) = artwork {
            key.image = image;
            return true;
        }
    }
    false
}
#[cfg(test)]
mod launch_drop_tests {
    use super::*;

    #[test]
    fn dropped_executable_creates_exactly_one_launch_action() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("FusionLauncher.exe");
        std::fs::write(&file, b"sample").unwrap();
        let key = launch_key_from_file(&file).unwrap();
        assert_eq!(key.label, "FusionLauncher");
        assert!(
            matches!(key.steps.as_slice(), [Step::Launch { program, .. }] if program == &file.to_string_lossy())
        );
        assert!(launch_key_from_file(dir.path()).is_none());
        assert!(launch_key_from_file(&dir.path().join("missing.lnk")).is_none());
    }

    #[test]
    fn adding_launch_replaces_unconfigured_placeholder_without_second_block() {
        let empty = Step::Launch {
            program: String::new(),
            args: vec![],
            focus_if_running: false,
            hide_console: false,
        };
        let filled = Step::Launch {
            program: "FusionLauncher.exe".into(),
            args: vec![],
            focus_if_running: false,
            hide_console: false,
        };
        let mut key = Key {
            steps: vec![empty],
            ..Key::default()
        };
        append_action(
            &mut key,
            Key {
                steps: vec![filled],
                ..Key::default()
            },
        );
        assert!(
            matches!(key.steps.as_slice(), [Step::Launch { program, .. }] if program == "FusionLauncher.exe")
        );
    }

    #[test]
    fn existing_personal_image_is_not_overwritten_and_failed_extraction_is_safe() {
        let mut key = Key {
            image: "personal.png".into(),
            ..Key::default()
        };
        assert!(!apply_app_artwork(&mut key, Some("generated.png".into())));
        assert_eq!(key.image, "personal.png");
        key.image.clear();
        assert!(!apply_app_artwork(&mut key, None));
        assert!(key.image.is_empty());
        assert!(apply_app_artwork(&mut key, Some("generated.png".into())));
    }

    #[test]
    fn file_drop_target_falls_back_without_pointer_position() {
        let rects = vec![
            (
                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(50.0, 50.0)),
                0,
            ),
            (
                egui::Rect::from_min_size(egui::pos2(60.0, 0.0), egui::vec2(50.0, 50.0)),
                1,
            ),
            (
                egui::Rect::from_min_size(egui::pos2(120.0, 0.0), egui::vec2(50.0, 50.0)),
                2,
            ),
        ];
        let mut keys = vec![Key::default(), Key::default(), Key::default()];
        keys[0].label = "Occupied".into();
        // Pointer over key 1 wins
        assert_eq!(
            resolve_file_drop_target(Some(egui::pos2(75.0, 25.0)), &rects, Some(2), &keys),
            Some(1)
        );
        // Without pointer (Windows OLE drop), selected key wins
        assert_eq!(
            resolve_file_drop_target(None, &rects, Some(2), &keys),
            Some(2)
        );
        // Without pointer and without selected key, first empty key wins
        assert_eq!(resolve_file_drop_target(None, &rects, None, &keys), Some(1));
        // Stale pointer outside key rects falls back to selected key
        assert_eq!(
            resolve_file_drop_target(Some(egui::pos2(400.0, 400.0)), &rects, Some(2), &keys),
            Some(2)
        );
    }

    #[test]
    fn screen_pixel_drop_uses_client_origin_and_dpi_scale() {
        let rects = [
            (
                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(50.0, 50.0)),
                0,
            ),
            (
                egui::Rect::from_min_size(egui::pos2(60.0, 0.0), egui::vec2(50.0, 50.0)),
                1,
            ),
        ];
        let keys = vec![Key::default(), Key::default()];
        for scale in [1.0, 1.5, 2.0] {
            let origin = (140, 230);
            let screen = (
                origin.0 + (80.0 * scale) as i32,
                origin.1 + (24.0 * scale) as i32,
            );
            let pos = screen_pixels_to_egui_points(screen, origin, scale);
            assert_eq!(pos, Some(egui::pos2(80.0, 24.0)));
            // Key 0 is selected, but the live cursor points at key 1.
            assert_eq!(
                resolve_file_drop_target(pos, &rects, Some(0), &keys),
                Some(1)
            );
        }
        assert_eq!(
            screen_pixels_to_egui_points((215, 255), (140, 230), 0.0),
            None
        );
    }

    #[test]
    fn file_drop_targets_unselected_key_from_cursor_position() {
        let rects = [
            (
                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(50.0, 50.0)),
                6,
            ),
            (
                egui::Rect::from_min_size(egui::pos2(60.0, 0.0), egui::vec2(50.0, 50.0)),
                7,
            ),
        ];
        let keys = vec![Key::default(); 12];
        let pos = screen_pixels_to_egui_points((312, 345), (200, 300), 1.5);
        assert_eq!(
            resolve_file_drop_target(pos, &rects, Some(6), &keys),
            Some(7)
        );
        assert_eq!(
            resolve_file_drop_target(None, &rects, Some(6), &keys),
            Some(6)
        );
    }

    #[test]
    fn file_drop_accepts_exe_lnk_url_and_appref_ms() {
        let dir = tempfile::tempdir().unwrap();
        for (name, expected_ext) in [
            ("Blender.exe", "exe"),
            ("Blender.lnk", "lnk"),
            ("Blender.url", "url"),
            ("Blender.appref-ms", "appref-ms"),
        ] {
            let file = dir.path().join(name);
            std::fs::write(&file, b"sample").unwrap();
            match plan_file_drop(&[file.clone()], 1, Some(3)) {
                FileDropPlan::Assign {
                    key,
                    target,
                    extension,
                    count,
                    ..
                } => {
                    assert_eq!(key.label, "Blender");
                    assert_eq!(target, 3);
                    assert_eq!(extension, expected_ext);
                    assert_eq!(count, 1);
                }
                FileDropPlan::Rejected { reason, .. } => {
                    panic!("expected {name} to be accepted, got: {reason}");
                }
            }
        }
    }

    #[test]
    fn file_drop_rejects_unsupported_extension_with_diagnostic_message() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("notes.txt");
        std::fs::write(&file, b"hello").unwrap();
        match plan_file_drop(&[file], 1, Some(4)) {
            FileDropPlan::Rejected {
                target,
                extension,
                count,
                reason,
            } => {
                assert_eq!(target, Some(4));
                assert_eq!(extension, "txt");
                assert_eq!(count, 1);
                assert!(reason.contains("05"));
                assert!(reason.contains("txt"));
                assert!(reason.contains("1"));
            }
            FileDropPlan::Assign { .. } => panic!("expected .txt to be rejected"),
        }
    }

    fn synthetic_pe(subsystem: u16) -> Vec<u8> {
        let mut buf = vec![0u8; 0x100];
        buf[0..2].copy_from_slice(b"MZ");
        buf[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        buf[0x80..0x84].copy_from_slice(b"PE\0\0");
        buf[0x80 + 20..0x80 + 22].copy_from_slice(&96u16.to_le_bytes());
        buf[0x80 + 24..0x80 + 26].copy_from_slice(&0x020Bu16.to_le_bytes());
        buf[0x80 + 24 + 68..0x80 + 24 + 70].copy_from_slice(&subsystem.to_le_bytes());
        buf
    }

    #[test]
    fn exe_drop_prefers_sibling_launcher_and_sets_hide_console_for_console_targets() {
        let dir = tempfile::tempdir().unwrap();
        let blender = dir.path().join("blender.exe");
        let launcher = dir.path().join("blender-launcher.exe");
        std::fs::write(&blender, synthetic_pe(3)).unwrap();
        std::fs::write(&launcher, synthetic_pe(2)).unwrap();
        assert_eq!(resolve_launcher_sibling(&blender), Some(launcher.clone()));
        assert_eq!(resolve_launcher_sibling(&launcher), None);
        match plan_file_drop(&[blender.clone()], 1, Some(0)) {
            FileDropPlan::Assign {
                path,
                original_path,
                key,
                ..
            } => {
                assert_eq!(path, launcher);
                assert_eq!(original_path, Some(blender));
                assert_eq!(key.label, "blender");
                assert!(matches!(
                    key.steps.as_slice(),
                    [Step::Launch {
                        program,
                        hide_console: false,
                        ..
                    }] if program == &launcher.to_string_lossy()
                ));
            }
            FileDropPlan::Rejected { reason, .. } => panic!("unexpected rejection: {reason}"),
        }
        // Console exe without sibling launcher enables hide_console by default
        let solo_console = dir.path().join("cli-tool.exe");
        std::fs::write(&solo_console, synthetic_pe(3)).unwrap();
        let key = launch_key_from_file(&solo_console).unwrap();
        assert!(matches!(
            key.steps.as_slice(),
            [Step::Launch {
                program,
                hide_console: true,
                ..
            }] if program == &solo_console.to_string_lossy()
        ));
        // GUI exe without sibling launcher keeps hide_console false
        let solo_gui = dir.path().join("gui-app.exe");
        std::fs::write(&solo_gui, synthetic_pe(2)).unwrap();
        let key = launch_key_from_file(&solo_gui).unwrap();
        assert!(matches!(
            key.steps.as_slice(),
            [Step::Launch {
                hide_console: false,
                ..
            }]
        ));
    }
}
fn apply_launch_icon_from_path(
    tx: Sender<Option<DialogEffect>>,
    target: StepTarget,
    program: String,
) {
    let trimmed = program.trim().to_owned();
    if trimmed.is_empty() {
        return;
    }
    let reply_tx = tx.clone();
    let _ = tx.send(Some(Box::new(move |app: &mut App| {
        let assets = app.path.parent().unwrap().join("assets/mes-icones");
        let path = PathBuf::from(&trimmed);
        let program_label = trimmed.clone();
        let reply_tx = reply_tx.clone();
        std::thread::spawn(move || {
            let image = crate::app_icon::import_key_icon(&path, &assets);
            let _ = reply_tx.send(Some(Box::new(move |app: &mut App| {
                let (profile, page, index, step_path) = target;
                if let Some(image) = image {
                    if let Some(key) = app
                        .config
                        .profiles
                        .get_mut(profile)
                        .and_then(|p| p.keys_at_mut(&page))
                        .and_then(|keys| keys.get_mut(index))
                    {
                        if matches!(
                            extras::step_mut(&mut key.steps, &step_path),
                            Some(Step::Launch { .. })
                        ) {
                            key.image = image;
                            app.edited();
                            app.log(trf(
                                "Icône de l'application appliquée sur la touche {key}.",
                                &[("key", &format!("{:02}", index + 1))],
                            ));
                        }
                    }
                } else {
                    app.fail(trf(
                        "Impossible d'extraire l'icône de {program}.",
                        &[("program", &program_label)],
                    ));
                }
            }) as DialogEffect));
        });
    }) as DialogEffect));
}
fn choose_step_file(tx: Sender<Option<DialogEffect>>, target: StepTarget, executable: bool) {
    std::thread::spawn(move || {
        let path = rfd::FileDialog::new()
            .add_filter(
                if executable {
                    "AutoHotkey"
                } else {
                    tr("Application ou raccourci")
                },
                if executable {
                    &["exe"][..]
                } else {
                    SUPPORTED_APP_EXTENSIONS
                },
            )
            .pick_file();
        let icon_tx = tx.clone();
        let _ = tx.send(path.map(|path| {
            Box::new(move |app: &mut App| {
                let (chosen_path, original_path) = if !executable {
                    match resolve_launcher_sibling(&path) {
                        Some(launcher) => (launcher, Some(path)),
                        None => (path, None),
                    }
                } else {
                    (path, None)
                };
                let icon_path = chosen_path.clone();
                let fallback_icon = original_path.clone();
                let expected_program = chosen_path.to_string_lossy().into_owned();
                let expected_program_for_icon = expected_program.clone();
                let hide_console_default = false;
                let icon_target = target.clone();
                let assets = app.path.parent().unwrap().join("assets/mes-icones");
                if !executable {
                    if let Some(orig) = original_path.as_ref() {
                        let launcher_name = chosen_path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| expected_program.clone());
                        let original_name = orig
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| orig.to_string_lossy().into_owned());
                        app.log(trf(
                            "Lanceur détecté : {launcher} utilisé à la place de {original}.",
                            &[("launcher", &launcher_name), ("original", &original_name)],
                        ));
                    }
                    let icon_tx = icon_tx.clone();
                    std::thread::spawn(move || {
                        let image = crate::app_icon::import_key_icon(&icon_path, &assets)
                            .or_else(|| {
                                fallback_icon.as_deref().and_then(|orig| {
                                    crate::app_icon::import_key_icon(orig, &assets)
                                })
                            });
                        if let Some(image) = image {
                            let _ = icon_tx.send(Some(Box::new(move |app: &mut App| {
                                let (profile, page, index, step_path) = icon_target;
                                if let Some(key) = app
                                    .config
                                    .profiles
                                    .get_mut(profile)
                                    .and_then(|p| p.keys_at_mut(&page))
                                    .and_then(|keys| keys.get_mut(index))
                                {
                                    if key.image.is_empty()
                                        && matches!(extras::step_mut(&mut key.steps, &step_path), Some(Step::Launch { program, .. }) if program == &expected_program_for_icon)
                                    {
                                        key.image = image;
                                        app.edited();
                                    }
                                }
                            }) as DialogEffect));
                        }
                    });
                }
                let (profile, page, key, step_path) = target;
                if let Some(step) = app
                    .config
                    .profiles
                    .get_mut(profile)
                    .and_then(|p| p.keys_at_mut(&page))
                    .and_then(|keys| keys.get_mut(key))
                    .and_then(|key| extras::step_mut(&mut key.steps, &step_path))
                {
                    match step {
                        Step::Launch {
                            program,
                            hide_console,
                            ..
                        } if !executable => {
                            *program = expected_program;
                            *hide_console = hide_console_default;
                        }
                        Step::AutoHotkey {
                            executable: file, ..
                        } if executable => *file = expected_program,
                        _ => return,
                    }
                    app.edited();
                }
            }) as DialogEffect
        }));
    });
}

fn choose_profile(config: &Config, exe: Option<&str>, base: usize) -> usize {
    if !config.auto_profile {
        return base;
    }
    exe.and_then(|exe| {
        config.profiles.iter().position(|profile| {
            profile
                .apps
                .iter()
                .any(|name| !name.trim().is_empty() && name.trim().eq_ignore_ascii_case(exe))
        })
    })
    .unwrap_or(base)
}
struct SleepState {
    last: Instant,
    sleeping: bool,
}
impl SleepState {
    fn new(now: Instant) -> Self {
        Self {
            last: now,
            sleeping: false,
        }
    }
    fn activity(&mut self, now: Instant) {
        self.last = now;
        self.sleeping = false;
    }
    fn due(&mut self, now: Instant, minutes: u16) -> bool {
        if minutes == 0
            || self.sleeping
            || now.saturating_duration_since(self.last)
                < Duration::from_secs(u64::from(minutes) * 60)
        {
            return false;
        }
        self.sleeping = true;
        true
    }
    fn press(&mut self, now: Instant) -> bool {
        let wake = self.sleeping;
        self.activity(now);
        wake
    }
}

/// Décalage, dans le cache des aperçus, des icônes dessinées sur les molettes et les boutons.
const CONTROL_PREVIEWS: usize = 2000;
/// Deck affiché : sa grille, ses autres entrées et sa maquette.
#[derive(Clone)]
struct DeviceGrid {
    name: String,
    /// Touches de la grille.
    keys: usize,
    /// Touches, écrans annexes, molettes et boutons.
    inputs: usize,
    rows: usize,
    cols: usize,
    experimental: bool,
    model: Option<&'static crate::devices::DeviceModel>,
    /// `None` : châssis du Fifine D6.
    mockup: Option<std::sync::Arc<crate::deck_mockup::Mockup>>,
}
/// A video import that is waiting for FFmpeg to be installed.
#[derive(Clone)]
struct FfmpegOffer {
    video: PathBuf,
    assets: PathBuf,
    size: u32,
    profile: usize,
    page: String,
    index: usize,
}
impl Default for DeviceGrid {
    fn default() -> Self {
        Self {
            name: "Aucun périphérique".into(),
            keys: 15,
            inputs: 15,
            rows: 3,
            cols: 5,
            experimental: false,
            model: None,
            mockup: None,
        }
    }
}
impl DeviceGrid {
    fn new(name: String, keys: u8, rows: u8, cols: u8, experimental: bool) -> Option<Self> {
        let (keys, rows, cols) = (keys as usize, rows as usize, cols as usize);
        let model = crate::devices::by_name(&name);
        let complete = match model {
            Some(model) => keys == model.keys as usize,
            None => rows * cols == keys,
        };
        if keys == 0 || keys > crate::devices::MAX_INPUTS || !complete {
            return None;
        }
        let mockup = match model {
            Some(model) if model.is_d6() => None,
            Some(model) => Some(crate::deck_mockup::of(model)),
            None if crate::deck_chassis::applies(cols, rows) => None,
            None => Some(crate::deck_mockup::generic(rows, cols)),
        };
        Some(Self {
            name,
            keys,
            inputs: model.map_or(keys, |model| model.inputs()),
            rows,
            cols,
            experimental,
            model,
            mockup: mockup.map(std::sync::Arc::new),
        })
    }
    fn of(model: &crate::devices::DeviceModel) -> Option<Self> {
        Self::new(
            model.name.into(),
            model.keys,
            model.rows,
            model.cols,
            !model.verified,
        )
    }
    /// Ce qu'il faut savoir pour lire la maquette et configurer ce deck.
    fn hints(&self) -> Vec<&'static str> {
        use crate::devices::Control;
        let Some(model) = self.model else {
            return Vec::new();
        };
        let has = |wanted: fn(&Control) -> bool| model.controls().iter().any(wanted);
        let mut hints = Vec::new();
        if has(|c| matches!(c, Control::EncoderPress(_))) {
            hints.push(tr(
                "Molette : appui au centre, une action par cran à gauche (−) et à droite (+)",
            ));
        } else if has(|c| matches!(c, Control::EncoderLeft(_))) {
            hints.push(tr(
                "Molette : une action par cran à gauche (−) et à droite (+)",
            ));
        }
        if has(|c| matches!(c, Control::LeverPress(_))) {
            hints.push(tr("Levier : appui au centre, une action de chaque côté"));
        }
        if has(|c| matches!(c, Control::SwipeLeft)) {
            hints.push(tr("Flèches : glissement du doigt sur la bande"));
        }
        if model.surfaces().iter().any(|surface| !surface.touch) {
            hints.push(tr("Écrans S : affichage seul"));
        }
        if model.press_only() {
            hints.push(tr("Appui long indisponible sur ce modèle"));
        }
        hints
    }
}
pub struct App {
    export_without_secrets: bool,
    config: Config,
    applied: Config,
    pending: Option<(u64, Config)>, // revision, deployed config
    pending_pop_generation: Option<u64>,
    repaint_after_abort: bool,
    path: PathBuf,
    selected: usize,
    engine: Engine,
    device: Sender<Command>,
    events: Receiver<Event>,
    state_monitor: Sender<crate::state_display::Command>,
    state_generation: u64,
    state_values: [Option<bool>; MAX_INPUTS],
    toggle_faces: std::collections::HashMap<String, bool>,
    device_model: Option<DeviceGrid>,
    /// Deck choisi dans les réglages, affiché tant qu'aucun n'est branché.
    preview_grid: Option<DeviceGrid>,
    gate: InputGate,
    long_press: LongPress,
    /// Physical edges survive a page apply; a release must not trigger the new page.
    physical_down: [bool; MAX_INPUTS],
    app_holds: HashMap<usize, crate::volume_hold::Active>,
    brightness_holds: HashMap<usize, (crate::volume_hold::VolumeHold, Instant)>,
    switch_presses: HashMap<usize, Instant>,
    hold_events: Sender<Event>,
    had_focus: bool,
    /// Only release a plugin gesture to the same visible binding and applied generation.
    plugin_presses: [Option<(u64, crate::plugin_runtime::Visible)>; MAX_INPUTS],
    /// Périphérique virtuel déjà annoncé aux plugins depuis le dernier « connecté ».
    virtual_announced: bool,
    plugin_generation: u64,
    folder_overlay: Option<(crate::plugin_runtime::Folder, usize)>,
    folder_keys_down: [bool; MAX_INPUTS],
    closing_folder: Option<(String, u64)>,
    long_editor: bool,
    wanted: bool,
    status: String,
    logs: VecDeque<String>,
    journal: crate::app_log::Journal,
    dirty_since: Option<Instant>,
    dirty_warning: bool,
    autosave_skip: Option<&'static str>,
    /// Une écriture d'autosave (hors verrou) est en cours : pas de second déclenchement.
    autosave_in_flight: bool,
    last_ui_edit: Instant,
    started: Instant,
    last_edit: Instant,
    base_profile: usize,
    foreground: Option<String>,
    auto_active: bool,
    sleep: SleepState,
    show_apps: bool,
    show_logs: bool,
    settings: bool,
    show_device_report: bool,
    hardware_report: Option<crate::hardware_report::Report>,
    show_hardware_test: bool,
    hardware_test: Option<crate::devices::test_assistant::Session>,
    hardware_test_prior_enabled: bool,
    show_saved_variables: bool,
    show_about: bool,
    crop_session: Option<crate::ui_media_crop::CropSession>,
    ffmpeg_offer: Option<FfmpegOffer>,
    ffmpeg_installing: bool,
    update_result: Option<Result<crate::app_update::Status, String>>,
    update_rx: Option<Receiver<about::UpdateEvent>>,
    update_phase: Option<&'static str>,
    update_installing: bool,
    update_target: Option<crate::app_update::Latest>,
    update_confirm: Option<crate::app_update::Latest>,
    update_installed: bool,
    startup_prompts: bool,
    startup_checked: bool,
    startup_rx: Option<Receiver<Result<crate::app_update::Status, String>>>,
    startup_offer: Option<crate::app_update::Latest>,
    whats_new: bool,
    whats_new_notes: String,
    rename: bool,
    notice: String,
    error: bool,
    smoke: bool,
    frames: usize,
    capturing: bool,
    last_key: Option<(usize, Instant)>,
    key_previews: key_preview::Cache,
    key_anim: Sender<crate::key_anim::Request>,
    page_generation: std::sync::Arc<std::sync::atomic::AtomicU64>,
    page_ack: Option<Sender<usize>>,
    page_final_frame: Option<usize>,
    boot_ack: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    boot_generation: u64,
    boot_batch_frame: Option<usize>,
    boot_batch_images: Vec<Option<Vec<u8>>>,
    boot_indices: Vec<usize>,
    boot_used: bool,
    boot_active: bool,
    boot_finished: Vec<bool>,
    anim_levels: std::collections::HashMap<String, f32>,
    volume_levels: HashMap<String, (f32, Option<bool>)>,
    app_icon_generation: u64,
    volume_changed_since_apply: HashSet<String>,
    face_frames: std::cell::RefCell<HashMap<String, (Vec<u8>, Instant)>>,
    face_titles: std::cell::RefCell<HashMap<String, String>>,
    plugins: Option<crate::plugin_runtime::Manager>,
    block_inspector: Option<plugin_blocks::BlockInspector>,
    block_inspector_nonce: u64,
    plugin_faces: HashMap<String, PluginFace>,
    plugin_states: crate::plugin_state_display::Cache,
    plugin_state_triggers: crate::plugin_state_triggers::Evaluator,
    plugin_state_options: HashMap<(String, String), Vec<crate::plugin_states::StateOption>>,
    plugin_state_options_pending: HashMap<(String, String), (String, Instant)>,
    plugin_state_options_errors: HashSet<(String, String)>,
    plugin_state_options_nonce: u64,
    plugin_errors: HashMap<String, String>,
    /// Demandes externes capturées dans une App de validation ; jamais exécutées.
    plugin_external_effects: Option<Vec<String>>,
    plugin_report_cache: HashMap<String, Option<crate::plugin_validation::Report>>,
    plugin_oracle_cache: HashMap<String, Option<crate::plugin_validation::OracleFile>>,
    plugin_real_confirmation: Option<crate::plugins::Plugin>,
    plugin_inventory: Option<std::sync::Arc<plugin_store_ui::Inventory>>,
    plugin_management: plugin_management_ui::State,
    assistant: Option<crate::mcp_server::Server>,
    proposals: crate::assistant::Proposals,
    assistant_cache: HashMap<String, Result<serde_json::Value, String>>,
    assistant_settings: bool,
    connect_window: bool,
    http_child: Option<std::process::Child>,
    preferences: Preferences,
    preferences_valid: bool,
    catalog_tab: usize,
    catalog_search: String,
    catalog_category: String,
    catalog_selection: Option<usize>,
    save_bind: bool,
    bind_name: String,
    clipboard: Option<Key>,
    history: Vec<Config>,
    future: Vec<Config>,
    last_field: Option<egui::Id>,
    history_at: Instant,
    replaying: bool,
    drag: crate::gesture::Drag<DragItem>,
    drag_visual: Option<DragVisual>,
    drag_sources: Vec<(egui::Rect, DragItem)>,
    drop_targets: Vec<(egui::Rect, usize)>,
    #[cfg(windows)]
    main_hwnd: Option<isize>,
    recording: Option<(usize, String, usize, Vec<usize>, bool)>,
    recording_error: String,
    import_reports: Vec<crate::elgato::Report>,
    dialog_tx: Sender<Option<DialogEffect>>,
    dialog_rx: Receiver<Option<DialogEffect>>,
    dialog_pending: bool,
    page_manager: bool,
    delete_page: Option<String>,
    desktop: Option<crate::desktop::Desktop>,
    audio: crate::audio::Snapshot,
    obs_state: crate::obs_monitor::Snapshot,
    running_block: Vec<usize>,
    workshop_journal: crate::workshop_journal::Journal,
    open_requested: bool,
    /// Images restantes pendant lesquelles la fenêtre est recachée (eframe l'affiche après la première image).
    hide_frames: u8,
    tray_ready: bool,
    quitting: bool,
    show_workflow: bool,
    pending_chat_focus: bool,
    workshop_chat: workshop_chat_ui::WorkshopChat,
    local_ai: crate::local_llm::Runtime,
    local_ai_check: Option<crate::local_llm::Job>,
    local_ai_install: Option<crate::local_llm::Install>,
    local_ai_status: String,
    /// Onglet de la fenêtre Assistant IA : 0 = IA locale, 1 = IA connectée (MCP).
    assistant_tab: u8,
    /// Onglet des Réglages : 0 = Général, 1 = Périphérique, 2 = Diagnostic.
    settings_tab: u8,
    show_assets: bool,
    show_desktop_settings: bool,
    available_icons: Vec<crate::assets::Icon>,
    animated_icons: Vec<crate::assets::animated::Entry>,
    animated_category: bool,
    available_plugins: Vec<crate::assets::Plugin>,
    icon_search: String,
    icon_pack: String,
    asset_tab: usize,
    trigger_recording: bool,
    plugin_trigger_log: HashMap<String, std::collections::VecDeque<Instant>>,
    plugin_trigger_refusals: HashMap<(String, &'static str), Instant>,
    plugin_trigger_running: HashMap<usize, Instant>,
    /// F-01 : sauvegarde des réglages de plugin en attente (au plus une écriture par 500 ms), compteur d'écritures pour les tests.
    plugin_save_pending: bool,
    plugin_save_at: Option<Instant>,
    plugin_saves: u32,
    /// F-01 : plafond de 50 messages/s par connexion plugin.
    plugin_rate: HashMap<String, crate::plugin_host::RateWindow>,
    /// F-04 : setSettings reçus pendant une modification en cours ou sur une autre page (plugin, message, profil et page appliqués).
    plugin_settings_deferred: Vec<(String, serde_json::Value, usize, String)>,
    /// F-06 c : touches (profil, page, numéro) portant encore une condition Home Assistant retirée ; notification unique.
    legacy_ha_keys: Vec<String>,
    trigger_kind: String,
    trigger_value: String,
    trigger_days: Vec<u8>,
    trigger_minutes: u32,
    trigger_input: bool,
    icon_target: Option<icon_ui::Target>,
    icon_selected: Option<PathBuf>,
    icon_notice: String,
    assistant_request: String,
    flicker: Option<crate::flicker_diagnostic::Session>,
    flicker_path: Option<PathBuf>,
    diagnostic_deck: Option<egui::Rect>,
    diagnostic_inspector: Option<egui::Rect>,
    diagnostic_key_width: f32,
}
#[derive(Clone)]
enum DragItem {
    Bind(Key),
    Action(Key),
    Position(usize, String, usize),
    NewFolder,
}
/// Presentation only: the business drop remains exclusively in gesture::Drag.
#[derive(Clone)]
struct DragVisual {
    item: DragItem,
    source: egui::Rect,
    center: egui::Pos2,
    goal: egui::Pos2,
    target: Option<(usize, egui::Rect)>,
    phase: u8, // 0 = follow, 1 = successful drop, 2 = cancel
    started: f64,
    last: f64,
}
impl DragVisual {
    fn label(&self) -> String {
        match &self.item {
            DragItem::Bind(k) | DragItem::Action(k) => k.label.clone(),
            DragItem::Position(_, _, i) => {
                trf("Touche {key}", &[("key", &format!("{:02}", i + 1))])
            }
            DragItem::NewFolder => tr("Nouveau dossier").into(),
        }
    }
    fn icon(&self) -> Ico {
        match &self.item {
            DragItem::Bind(k) | DragItem::Action(k) => iconset::for_steps(&k.steps),
            _ => Ico::Folder,
        }
    }
    fn advance(&mut self, now: f64, enabled: bool) -> bool {
        if !enabled {
            return false;
        }
        let dt = (now - self.last).clamp(0.0, 0.05) as f32;
        self.last = now;
        if self.phase == 0 {
            // Critically damped follow; never changes the actual pointer or target hit-test.
            let alpha = 1.0 - (-dt * 24.0).exp();
            self.center = self.center.lerp(self.goal, alpha);
            true
        } else {
            let duration = if self.phase == 1 { 0.16 } else { 0.20 };
            let t = ((now - self.started) / duration) as f32;
            self.center = self
                .center
                .lerp(self.goal, motion::ease_out(t).max(1.0 - (-dt * 30.0).exp()));
            t < if self.phase == 1 { 3.0 } else { 1.0 }
        }
    }
    fn paint(&self, ctx: &egui::Context, now: f64) {
        let p = theme::palette(ctx);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("drag_visual"),
        ));
        let t = if self.phase == 0 {
            0.0
        } else {
            ((now - self.started) / if self.phase == 1 { 0.16 } else { 0.20 }) as f32
        };
        let eased = motion::ease_out(t);
        let alpha = if self.phase == 2 { 1.0 - eased } else { 1.0 };
        let scale = if self.phase == 1 {
            1.05 - 0.65 * eased
        } else {
            1.05
        };
        let size = Vec2::new(190.0, 56.0) * scale;
        let rect = egui::Rect::from_center_size(self.center, size);
        if self.phase != 1 || t < 1.0 {
            // Soft layered shadow, then a subtly tilted card.
            for (spread, opacity) in [(13.0, 0.045), (7.0, 0.09), (3.0, 0.13)] {
                painter.rect_filled(
                    rect.translate(Vec2::new(0.0, 6.0)).expand(spread),
                    13.0 + spread,
                    Color32::BLACK.gamma_multiply(alpha * opacity),
                );
            }
            let tilt = 0.070_f32;
            let c = self.center;
            let corners = [
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
            ];
            let rotated: Vec<_> = corners
                .iter()
                .map(|v| {
                    let d = *v - c;
                    c + Vec2::new(d.x - d.y * tilt, d.y + d.x * tilt)
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(
                rotated,
                p.raised.gamma_multiply(alpha),
                egui::Stroke::new(1.0, p.accent.gamma_multiply(alpha * 0.55)),
            ));
            let icon = self.icon();
            let badge = egui::Rect::from_center_size(
                self.center - Vec2::new(size.x * 0.36, 0.0),
                Vec2::splat(36.0 * scale),
            );
            painter.rect_filled(
                badge,
                9.0,
                iconset::family_color(ctx, icon).gamma_multiply(alpha * 0.22),
            );
            iconset::paint(
                &painter,
                badge.center(),
                23.0 * scale,
                icon,
                icon.family(),
                alpha,
                15,
            );
            painter.text(
                self.center + Vec2::new(-size.x * 0.23, 0.0),
                egui::Align2::LEFT_CENTER,
                self.label(),
                egui::FontId::proportional(13.0 * scale),
                p.ink.gamma_multiply(alpha),
            );
        }
        if self.phase == 1 {
            if let Some((_, target)) = self.target {
                let pulse = ((now - self.started - 0.16) / 0.32) as f32;
                if (0.0..1.0).contains(&pulse) {
                    let ring = target.expand(3.0 + 14.0 * motion::ease_out(pulse));
                    painter.rect_stroke(
                        ring,
                        12.0,
                        egui::Stroke::new(2.0, p.accent.gamma_multiply(1.0 - pulse)),
                        egui::StrokeKind::Outside,
                    );
                }
            }
        }
    }
}

fn paused_key_notice_due(enabled: bool, connected: bool, since_key: Option<Duration>) -> bool {
    !enabled && connected && since_key.is_some_and(|age| age < Duration::from_secs(15))
}

#[cfg(test)]
#[test]
fn physical_press_in_pause_shows_reactivation_notice_only_while_recent_and_connected() {
    assert!(paused_key_notice_due(false, true, Some(Duration::ZERO)));
    assert!(paused_key_notice_due(
        false,
        true,
        Some(Duration::from_secs(14))
    ));
    assert!(!paused_key_notice_due(
        false,
        true,
        Some(Duration::from_secs(15))
    ));
    assert!(!paused_key_notice_due(true, true, Some(Duration::ZERO)));
    assert!(!paused_key_notice_due(false, false, Some(Duration::ZERO)));
    assert!(!paused_key_notice_due(false, true, None));
}

impl App {
    /// OLE file drags do not reliably emit egui pointer movement events on Windows.
    fn file_drop_pointer(&self, ctx: &egui::Context) -> Option<egui::Pos2> {
        #[cfg(windows)]
        if let Some(hwnd) = self.main_hwnd {
            return windows_file_drop_pointer(hwnd, ctx.pixels_per_point());
        }
        ctx.input(|i| i.pointer.hover_pos())
    }

    pub fn new(cc: &eframe::CreationContext<'_>) -> Runner {
        use raw_window_handle::HasWindowHandle;
        let mut app = Self::init(&cc.egui_ctx, None);
        if let Ok(handle) = cc.window_handle() {
            if let raw_window_handle::RawWindowHandle::Win32(handle) = handle.as_raw() {
                #[cfg(windows)]
                {
                    app.main_hwnd = Some(handle.hwnd.get());
                }
                crate::plugin_host::set_main_window(handle.hwnd.get());
                if let Some(desktop) = &app.desktop {
                    let _ = desktop
                        .tx
                        .send(crate::desktop::Command::Window(handle.hwnd.get()));
                }
            }
        }
        Runner::new(app, cc.egui_ctx.clone())
    }
    fn init(ctx: &egui::Context, override_path: Option<PathBuf>) -> Self {
        Self::init_with(ctx, override_path, true)
    }
    /// `configure_variables=false` keeps the process-wide saved variables untouched; used by the
    /// background plugin validation, which runs while the real application is open.
    fn init_with(
        ctx: &egui::Context,
        override_path: Option<PathBuf>,
        configure_variables: bool,
    ) -> Self {
        let isolated = override_path.is_some();
        let _ = motion::system_animations();
        theme::install(ctx);
        let path = override_path.unwrap_or_else(|| {
            std::env::current_exe()
                .unwrap_or_else(|_| PathBuf::from("NovyDeck.exe"))
                .with_file_name("config.json")
        });
        let mut load_error = None;
        let config = if path.exists() {
            store::load(&path).unwrap_or_else(|e| {
                load_error = Some(trf(
                    "Configuration illisible : {error}. Importe une sauvegarde pour la récupérer.",
                    &[("error", &e)],
                ));
                Config::default()
            })
        } else {
            Config::fresh()
        };
        crate::base_icons::set_style(config.icon_style);
        if !configure_variables {
        } else if let Err(e) =
            crate::persistent_variables::configure(&path.with_file_name("variables.json"))
        {
            load_error = Some(trf(
                "Variables enregistrées illisibles : {error}",
                &[("error", &e)],
            ));
        }
        let smoke = !isolated && std::env::args().any(|a| a == "--ui-smoke");
        let preferences_path = path.with_file_name("preferences.json");
        let preferences_existed = preferences_path.exists();
        let preferences_result = Preferences::load(&preferences_path);
        let preferences_valid = preferences_result.is_ok();
        let mut preferences = preferences_result.unwrap_or_default();
        let whats_new_notes =
            include_str!(concat!(env!("OUT_DIR"), "/release_notes.md")).to_owned();
        let startup_prompts = !isolated && !smoke && !cfg!(test);
        let whats_new = startup_prompts
            && Self::needs_whats_new(&preferences, preferences_existed, &whats_new_notes);
        crate::i18n::set_language(crate::i18n::resolve(&preferences.language));
        #[cfg(test)]
        if isolated && preferences.language.is_empty() {
            crate::i18n::set_language("fr");
        }
        if std::env::args().any(|a| a == "--light") {
            preferences.dark = false;
        }
        theme::set_theme(&preferences.scheme, &preferences.accent);
        theme::apply(ctx, preferences.dark);
        let (tx, events) = mpsc::channel();
        let device = if isolated {
            mpsc::channel().0
        } else {
            device::spawn(tx.clone(), path.clone(), ctx.clone())
        };
        let desktop = if isolated || smoke {
            None
        } else {
            crate::audio::spawn(tx.clone());
            Some(crate::desktop::spawn(tx.clone(), ctx.clone()))
        };
        let state_monitor = if isolated || smoke {
            mpsc::channel().0
        } else {
            crate::state_display::spawn(tx.clone())
        };
        let hold_events = tx.clone();
        let boot_ack = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let key_anim = crate::key_anim::spawn_with_ack(tx.clone(), boot_ack.clone());
        let engine = Engine::new(tx);
        let mut gate = InputGate::default();
        let ui_test = isolated || std::env::args().any(|a| a == "--ui-test");
        if ui_test {
            gate.enabled = false;
        }
        gate.invalid = load_error.is_some();
        let assistant = if isolated {
            None
        } else {
            crate::mcp_server::Server::new(path.with_file_name("mcp-connection.json")).ok()
        };
        if preferences_valid && !isolated && preferences.allow_connected_ai {
            if let Some(server) = &assistant {
                server.set_enabled(true);
            }
        }
        let (dialog_tx, dialog_rx) = mpsc::channel();
        let journal = crate::app_log::Journal::start(&path);
        if let Some(label) = crate::PRESENT_MODE_LABEL.get() {
            journal.event(0.0, &format!("mode de présentation wgpu : {label}"));
        }
        let mut app = Self {
            applied: config.clone(),
            base_profile: config.active,
            export_without_secrets: true,
            config,
            foreground: None,
            auto_active: false,
            sleep: SleepState::new(Instant::now()),
            show_apps: false,
            pending: None,
            pending_pop_generation: None,
            repaint_after_abort: false,
            path: path.clone(),
            selected: 0,
            engine,
            device,
            events,
            state_monitor,
            state_generation: 0,
            state_values: [None; MAX_INPUTS],
            toggle_faces: std::collections::HashMap::new(),
            device_model: None,
            preview_grid: None,
            gate,
            long_press: LongPress::default(),
            physical_down: [false; MAX_INPUTS],
            app_holds: HashMap::new(),
            brightness_holds: HashMap::new(),
            switch_presses: HashMap::new(),
            hold_events,
            had_focus: false,
            plugin_presses: std::array::from_fn(|_| None),
            virtual_announced: false,
            plugin_generation: 0,
            folder_overlay: None,
            folder_keys_down: [false; MAX_INPUTS],
            closing_folder: None,
            long_editor: false,
            wanted: false,
            status: tr("Aucun périphérique").into(),
            logs: VecDeque::new(),
            journal,
            dirty_since: None,
            dirty_warning: false,
            autosave_skip: None,
            autosave_in_flight: false,
            last_ui_edit: Instant::now(),
            started: Instant::now(),
            last_edit: Instant::now(),
            show_logs: false,
            settings: false,
            show_device_report: false,
            hardware_report: None,
            show_hardware_test: false,
            hardware_test: None,
            hardware_test_prior_enabled: false,
            show_saved_variables: false,
            show_about: false,
            crop_session: None,
            ffmpeg_offer: None,
            ffmpeg_installing: false,
            update_result: None,
            update_rx: None,
            update_phase: None,
            update_installing: false,
            update_target: None,
            update_confirm: None,
            update_installed: crate::app_update::installed(),
            startup_prompts,
            startup_checked: false,
            startup_rx: None,
            startup_offer: None,
            whats_new,
            whats_new_notes,
            rename: false,
            notice: tr("Tout est prêt.").into(),
            error: false,
            smoke,
            frames: 0,
            capturing: false,
            last_key: None,
            key_previews: key_preview::Cache::default(),
            key_anim,
            page_generation: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            page_ack: None,
            page_final_frame: None,
            boot_ack,
            boot_generation: 0,
            boot_batch_frame: None,
            boot_batch_images: vec![None; 15],
            boot_indices: Vec::new(),
            boot_used: false,
            boot_active: false,
            boot_finished: vec![false; 15],
            anim_levels: std::collections::HashMap::new(),
            volume_levels: HashMap::new(),
            app_icon_generation: 0,
            volume_changed_since_apply: HashSet::new(),
            face_frames: std::cell::RefCell::new(HashMap::new()),
            face_titles: std::cell::RefCell::new(HashMap::new()),
            plugin_faces: HashMap::new(),
            plugin_states: Default::default(),
            plugin_state_triggers: Default::default(),
            plugin_state_options: HashMap::new(),
            plugin_state_options_pending: HashMap::new(),
            plugin_state_options_errors: HashSet::new(),
            plugin_state_options_nonce: 0,
            block_inspector: None,
            block_inspector_nonce: 0,
            plugin_errors: HashMap::new(),
            plugin_external_effects: isolated.then(Vec::new),
            plugin_report_cache: HashMap::new(),
            plugin_oracle_cache: HashMap::new(),
            plugin_real_confirmation: None,
            plugin_inventory: None,
            plugin_management: Default::default(),
            plugins: if isolated || smoke {
                None
            } else {
                Some(crate::plugin_runtime::Manager::new_with_config(
                    crate::plugin_import::installed_root()
                        .map(|root| crate::plugin_import::inventory(&root))
                        .unwrap_or_default(),
                    Some(path.clone()),
                ))
            },
            assistant,
            proposals: Default::default(),
            assistant_cache: HashMap::new(),
            assistant_settings: false,
            connect_window: false,
            http_child: None,
            preferences,
            preferences_valid,
            catalog_tab: 1,
            catalog_search: String::new(),
            catalog_category: "Tout".into(),
            catalog_selection: Some(0),
            save_bind: false,
            bind_name: String::new(),
            clipboard: None,
            history: Vec::new(),
            future: Vec::new(),
            last_field: None,
            history_at: Instant::now(),
            replaying: false,
            drag: Default::default(),
            drag_visual: None,
            drag_sources: vec![],
            drop_targets: vec![],
            #[cfg(windows)]
            main_hwnd: None,
            recording: None,
            recording_error: String::new(),
            import_reports: Vec::new(),
            dialog_tx,
            dialog_rx,
            dialog_pending: false,
            page_manager: false,
            delete_page: None,
            desktop,
            audio: Default::default(),
            obs_state: Default::default(),
            running_block: vec![],
            workshop_journal: Default::default(),
            open_requested: false,
            hide_frames: if !cfg!(test) && std::env::args().any(|a| a == "--background") {
                3
            } else {
                0
            },
            tray_ready: false,
            quitting: false,
            show_workflow: false,
            pending_chat_focus: false,
            workshop_chat: Default::default(),
            local_ai: Default::default(),
            local_ai_check: None,
            local_ai_install: None,
            local_ai_status: String::new(),
            assistant_tab: 0,
            settings_tab: 0,
            show_assets: false,
            show_desktop_settings: false,
            available_icons: vec![],
            animated_icons: vec![],
            animated_category: false,
            available_plugins: vec![],
            icon_search: String::new(),
            icon_pack: String::new(),
            asset_tab: 0,
            trigger_recording: false,
            plugin_trigger_log: HashMap::new(),
            plugin_trigger_refusals: HashMap::new(),
            plugin_trigger_running: HashMap::new(),
            plugin_save_pending: false,
            plugin_save_at: None,
            plugin_saves: 0,
            plugin_rate: HashMap::new(),
            plugin_settings_deferred: Vec::new(),
            legacy_ha_keys: Vec::new(),
            trigger_kind: "app_open".into(),
            trigger_value: "obs64.exe".into(),
            trigger_days: vec![],
            trigger_minutes: 5,
            trigger_input: false,
            icon_target: None,
            icon_selected: None,
            icon_notice: String::new(),
            assistant_request: String::new(),
            flicker: None,
            flicker_path: None,
            diagnostic_deck: None,
            diagnostic_inspector: None,
            diagnostic_key_width: 0.0,
        };
        if let Some(desktop) = &app.desktop {
            let _ = desktop.tx.send(crate::desktop::Command::Triggers(
                app.preferences.triggers.clone(),
            ));
        }
        if let Some(e) = load_error {
            app.fail(e);
        } else if (!ui_test && !smoke) || (!isolated && std::env::args().any(|a| a == "--connect"))
        {
            app.connect();
        }
        if !preferences_valid {
            app.fail(tr("Préférences illisibles : le fichier est conservé. Restaure preferences.json.bak avant d’enregistrer mes raccourcis enregistrés.").into());
        }
        if app.startup_prompts
            && !app.whats_new
            && app.preferences.last_seen_version != env!("CARGO_PKG_VERSION")
        {
            app.preferences.last_seen_version = env!("CARGO_PKG_VERSION").into();
            app.save_preferences();
        }
        if app.startup_prompts && !app.path.with_file_name("legacy-ha-notice.seen").exists() {
            app.legacy_ha_keys = crate::conditions::legacy_ha_keys(&app.config);
            if !app.legacy_ha_keys.is_empty() {
                app.log(trf("{count} touche(s) utilisent encore une condition Home Assistant retirée : utilise le plugin Home Assistant.", &[("count", &app.legacy_ha_keys.len())]));
            }
        }
        app.show_preview_deck();
        app.refresh_hotkeys();
        app.sync_state_display();
        app
    }
    fn needs_whats_new(preferences: &Preferences, existed: bool, notes: &str) -> bool {
        preferences.last_seen_version != env!("CARGO_PKG_VERSION")
            && !(preferences.last_seen_version.is_empty() && !existed)
            && !crate::app_update::release_notes(notes, crate::i18n::resolve(&preferences.language))
                .is_empty()
    }
    fn start_update_check(&mut self, ctx: &egui::Context, startup: bool) {
        if startup {
            if self.startup_checked {
                return;
            }
            self.startup_checked = true;
            let (tx, rx) = mpsc::channel();
            self.startup_rx = Some(rx);
            let context = ctx.clone();
            std::thread::spawn(move || {
                let result = crate::app_update::check().map_err(|e| e.to_string());
                let _ = tx.send(result);
                context.request_repaint();
            });
        } else {
            self.update_installing = false;
            self.update_result = None;
            self.update_phase = Some(tr("Vérification en cours…"));
            let (tx, rx) = mpsc::channel();
            self.update_rx = Some(rx);
            let context = ctx.clone();
            std::thread::spawn(move || {
                let result = crate::app_update::check()
                    .map_err(|e| trf("Vérification impossible : {error}", &[("error", &e)]));
                let _ = tx.send(about::UpdateEvent::Checked(result));
                context.request_repaint();
            });
        }
    }
    fn open_hardware_report(&mut self) {
        self.hardware_report = Some(crate::hardware_report::collect(
            &self.path,
            &self.status,
            &self.device_label(),
            self.gate.connected,
            &self.logs,
        ));
    }
    fn log(&mut self, s: String) {
        self.journal
            .record(self.started.elapsed().as_secs_f32(), &s);
        while self.logs.len() >= 300 {
            self.logs.pop_front();
        }
        self.notice = s.clone();
        self.error = false;
        self.logs.push_back(format!(
            "{:>6.1}s  {s}",
            self.started.elapsed().as_secs_f32()
        ));
    }
    fn fail(&mut self, s: String) {
        self.log(s);
        self.error = true;
    }
    fn toggle_face_id(&self, index: usize) -> String {
        crate::engine::identity(
            &self.config.profiles[self.config.active].name,
            &self.config.page,
            index,
        )
    }
    fn sync_state_display(&mut self) {
        self.state_generation = self.state_generation.wrapping_add(1);
        self.state_values = [None; MAX_INPUTS];
        for index in 0..self.config.keys().len().min(self.state_values.len()) {
            if self.config.keys()[index].plugin_state.is_none()
                && self.config.keys()[index]
                    .state_display
                    .as_ref()
                    .is_some_and(|s| s.toggle)
            {
                self.state_values[index] = Some(
                    *self
                        .toggle_faces
                        .get(&self.toggle_face_id(index))
                        .unwrap_or(&false),
                );
            }
        }
        let _ = self.state_monitor.send(crate::state_display::Command::Page(
            self.state_generation,
            self.config.keys().clone(),
        ));
    }
    fn state_key(&self, index: usize, key: Key) -> Key {
        self.state_key_in(&self.config, index, key)
    }
    fn volume_icon(key: &Key) -> Option<&str> {
        if crate::key_icons::progressive_app_face(key) && key.audio_icon.is_none() {
            return Some("app-generic-ring");
        }
        let icon = key.audio_icon.as_ref()?.variant.as_str();
        match key.steps.as_slice() {
            [Step::AppVolume { .. }]
                if matches!(
                    icon,
                    "app-generic-ring"
                        | "app-generic-bar"
                        | "app-browser-ring"
                        | "app-game-ring"
                        | "app-voice-ring"
                        | "app-music-ring"
                ) =>
            {
                Some(icon)
            }
            [Step::DeviceVolume { .. }]
                if matches!(icon, "master-speaker-ring" | "master-speaker-bar") =>
            {
                Some(icon)
            }
            _ => None,
        }
    }
    fn volume_upload_face(
        key: &mut Key,
        root: &std::path::Path,
        state: Option<(f32, Option<bool>)>,
    ) {
        if !key.image.to_ascii_lowercase().ends_with(".gif")
            || matches!(key.steps.as_slice(), [Step::AppVolume { .. }])
        {
            return;
        }
        let Some(icon) = Self::volume_icon(key) else {
            return;
        };
        let (level, muted) = state.unwrap_or((50.0, None));
        if let Some((rest, _)) =
            crate::assets::animated::volume_face_state(root, icon, None, level, muted, true)
        {
            key.image = rest.to_string_lossy().into_owned();
        }
    }
    fn state_key_in(&self, config: &Config, index: usize, key: Key) -> Key {
        if key.plugin_state.is_some() {
            return self.plugin_states.apply(config, index, &key);
        }
        let mut key = match (
            key.state_display.clone(),
            self.state_values.get(index).copied().flatten(),
        ) {
            (Some(display), active) if display.toggle => {
                display.apply(&key, active.unwrap_or(false))
            }
            (Some(display), Some(active)) => display.apply(&key, active),
            _ => key,
        };
        if let Some(icon) = Self::volume_icon(&key) {
            let id =
                crate::engine::identity(&config.profiles[config.active].name, &config.page, index);
            if let Some(level) = self.volume_levels.get(&id) {
                if let Ok(root) = crate::assets::animated::installed_root() {
                    if let Some((rest, _)) = crate::assets::animated::volume_face_state(
                        &root, icon, None, level.0, level.1, true,
                    ) {
                        if crate::key_icons::automatic_volume_image(&key.image, &root, icon) {
                            key.image = rest.to_string_lossy().into_owned();
                        }
                    }
                }
            }
        }
        if let [Step::AppVolume {
            target,
            include_children,
            ..
        }] = key.steps.as_slice()
        {
            if key.display_kind.is_none()
                && (crate::key_icons::progressive_app_face(&key)
                    || key.audio_icon.as_ref().is_some_and(|icon| {
                        matches!(
                            icon.variant.as_str(),
                            "app-generic-ring"
                                | "app-generic-bar"
                                | "app-browser-ring"
                                | "app-game-ring"
                                | "app-voice-ring"
                                | "app-music-ring"
                        )
                    }))
                && (if key.audio_icon.is_none() {
                    crate::key_icons::automatic_app_image(&key.image)
                } else {
                    key.image.is_empty()
                        || crate::assets::animated::installed_root().is_ok_and(|root| {
                            crate::key_icons::automatic_volume_image(
                                &key.image,
                                &root,
                                &key.audio_icon.as_ref().unwrap().variant,
                            )
                        })
                })
            {
                key.runtime_app_icon = crate::app_icon::get(target, *include_children);
            }
        }
        if key
            .state_display
            .as_ref()
            .is_some_and(|display| display.toggle)
        {
            key.runtime_animated_on = self
                .state_values
                .get(index)
                .copied()
                .flatten()
                .unwrap_or(false);
        }
        key
    }
    /// Anticiper la première image sans attendre la capture audio ni le sondage.
    /// Une cible partagée donne exactement la même valeur aux deux touches liées.
    fn anticipate_step_face(&mut self, index: usize) {
        let Some(key) = self.applied.keys().get(index) else {
            return;
        };
        let (source, up, amount) = match key.steps.as_slice() {
            [Step::DeviceVolume {
                input,
                device,
                action,
                step,
                ..
            }] if matches!(action.as_str(), "up" | "down") => (
                crate::key_anim::ValueSource::DeviceVolume {
                    input: *input,
                    device: device.clone(),
                },
                action == "up",
                *step as f32,
            ),
            [Step::AppVolume {
                target,
                include_children,
                action,
                step,
                ..
            }] if matches!(action.as_str(), "up" | "down") => (
                crate::key_anim::ValueSource::AppVolume {
                    target: target.clone(),
                    include_children: *include_children,
                },
                action == "up",
                *step as f32,
            ),
            _ => return,
        };
        let up = active_switch_direction(key).unwrap_or(up);
        let sign = if up { 1.0 } else { -1.0 };
        let peers: Vec<_> = (0..self.device_keys().min(self.applied.keys().len()))
            .filter(
                |&i| match (self.applied.keys()[i].steps.as_slice(), &source) {
                    (
                        [Step::DeviceVolume { input, device, .. }],
                        crate::key_anim::ValueSource::DeviceVolume {
                            input: a,
                            device: b,
                        },
                    ) => input == a && device == b,
                    (
                        [Step::AppVolume {
                            target,
                            include_children,
                            ..
                        }],
                        crate::key_anim::ValueSource::AppVolume {
                            target: a,
                            include_children: b,
                        },
                    ) => target == a && include_children == b,
                    _ => false,
                },
            )
            .collect();
        let Some((base, _)) = self.volume_levels.get(&self.face_id(index)) else {
            // Wait for the first volume reading instead of guessing a 50% baseline.
            return;
        };
        let level = (*base + sign * amount).clamp(0.0, 100.0);
        for peer in peers {
            let id = self.face_id(peer);
            let muted = self.volume_levels.get(&id).and_then(|v| v.1);
            self.volume_levels.insert(id.clone(), (level, muted));
            if Self::volume_icon(&self.applied.keys()[peer]).is_some() {
                self.send_state_face(peer);
            } else if let Some((rendered, _)) = self.rendered_face(peer) {
                if let Some(value) = rendered
                    .anim
                    .as_ref()
                    .and_then(|anim| anim.normalize(level))
                {
                    self.anim_levels.insert(id.clone(), value);
                    let _ = self.key_anim.send(crate::key_anim::Request {
                        id,
                        key: rendered,
                        size: self.applied.image_size,
                        value,
                        reduce_motion: self.preferences.reduce_motion,
                        effect: None,
                        fade_from: None,
                    });
                }
            }
        }
    }
    fn toggle_key_face(&mut self, index: usize) {
        if let Some(key) = self.applied.keys().get(index) {
            if key.plugin_state.is_some() {
                if self
                    .plugin_states
                    .toggle_local(&self.applied, index, key)
                    .is_some()
                {
                    self.send_state_face(index);
                }
                return;
            }
        }
        if self.applied.keys().get(index).is_some_and(|key| {
            key.plugin_state.is_none()
                && key.state_display.as_ref().is_some_and(|state| state.toggle)
        }) {
            self.state_values[index] = Some(!self.state_values[index].unwrap_or(false));
            self.toggle_faces.insert(
                self.toggle_face_id(index),
                self.state_values[index].unwrap(),
            );
            self.send_state_face(index);
        }
    }
    fn refresh_audio_faces(&mut self, before: Option<&crate::audio::Snapshot>) {
        // Core Audio's default-endpoint notification is not a profile edit. A full
        // HID Update clears and repaints every key, briefly exposing plugin defaults.
        if !self.wanted || !self.gate.connected || self.gate.dirty || self.pending.is_some() {
            return;
        }
        for index in 0..self.device_keys().min(self.applied.keys().len()) {
            let Some(source) = self.config.keys().get(index) else {
                continue;
            };
            if crate::audio::single_switch(&source.steps).is_none() {
                continue;
            }
            let previous = &self.applied.keys()[index];
            let shown = crate::audio::present_key_retaining(source, &self.audio, previous);
            if previous.image == shown.image
                && previous.label == shown.label
                && previous.display_kind == shown.display_kind
            {
                continue;
            }
            let current = &mut self.applied.keys_mut()[index];
            current.image = shown.image;
            current.label = shown.label;
            current.show_label = shown.show_label;
            current.display_kind = shown.display_kind;
            let transition = before.and_then(|old| {
                let icon_config = source
                    .audio_icon
                    .as_ref()
                    .filter(|c| c.variant == "switch")?;
                let crate::model::Step::AudioSwitch {
                    first,
                    second,
                    third,
                    first_label,
                    second_label,
                    third_label,
                    input,
                    ..
                } = crate::audio::single_switch(&source.steps)?
                else {
                    return None;
                };
                let old_id = if *input { &old.input } else { &old.output };
                let new_id = if *input {
                    &self.audio.input
                } else {
                    &self.audio.output
                };
                if old_id.is_empty() || old_id == new_id {
                    return None;
                }
                if !third.is_empty() {
                    if *input || !icon_config.two_state || self.preferences.reduce_motion {
                        return None;
                    }
                    let outputs = [first.as_str(), second.as_str(), third.as_str()];
                    let labels = [
                        first_label.as_str(),
                        second_label.as_str(),
                        third_label.as_str(),
                    ];
                    let from = crate::audio::switch3_state(old, outputs, labels)?;
                    let to = crate::audio::switch3_state(&self.audio, outputs, labels)?;
                    return crate::audio::switch3_face(
                        &crate::assets::animated::installed_root().ok()?,
                        Some(from),
                        to,
                        false,
                    )?
                    .1;
                }
                let from = crate::audio::endpoint_state(
                    old,
                    *input,
                    first,
                    second,
                    &icon_config.first_type,
                    &icon_config.second_type,
                )?;
                let to = crate::audio::endpoint_state(
                    &self.audio,
                    *input,
                    first,
                    second,
                    &icon_config.first_type,
                    &icon_config.second_type,
                )?;
                let root = crate::assets::animated::installed_root().ok()?;
                let pair = (!*input)
                    .then(|| {
                        crate::audio::switch2_transition(
                            old,
                            &self.audio,
                            first,
                            second,
                            icon_config,
                        )
                    })
                    .flatten();
                // No other catalog transition may replace a two-state face.
                if let Some((a, b)) = pair {
                    crate::assets::animated::audio_face(
                        &root,
                        "switch-audio",
                        Some(a),
                        b,
                        self.preferences.reduce_motion,
                    )?
                    .1
                } else if icon_config.two_state
                    && !*input
                    && (crate::audio::switch2_state(old, first, second, icon_config).is_some()
                        || crate::audio::switch2_state(&self.audio, first, second, icon_config)
                            .is_some())
                {
                    return None;
                } else if *input {
                    crate::assets::animated::audio_face(
                        &root,
                        "input-switch",
                        Some(from),
                        to,
                        self.preferences.reduce_motion,
                    )?
                    .1
                } else {
                    crate::audio::output_switch_transition_face(
                        &root,
                        from,
                        to,
                        self.preferences.reduce_motion,
                    )
                }
            });
            if let Some(gif) = transition.filter(|_| {
                self.applied.d6_animations && !self.sleep.sleeping && self.folder_overlay.is_none()
            }) {
                if let Some((mut key, rest)) = self.rendered_face(index) {
                    key.image = gif.to_string_lossy().into_owned();
                    let _ = self.key_anim.send(crate::key_anim::Request {
                        id: self.face_id(index),
                        key,
                        size: self.applied.image_size,
                        value: 0.0,
                        reduce_motion: false,
                        effect: Some((crate::key_anim::Effect::AudioGif, rest)),
                        fade_from: None,
                    });
                    continue;
                }
            }
            if source
                .audio_icon
                .as_ref()
                .is_some_and(|icon| icon.variant == "switch")
            {
                self.send_applied_face(index);
            } else {
                self.send_state_face(index);
            }
        }
    }
    fn face_id(&self, index: usize) -> String {
        crate::engine::identity(
            &self.applied.profiles[self.applied.active].name,
            &self.applied.page,
            index,
        )
    }
    fn start_boot(&mut self) {
        if !self.gate.connected {
            self.journal.event(
                0.0,
                "DEBUG Intro Convergence sautée : périphérique déconnecté",
            );
            return;
        }
        let grid = self.grid();
        let reason = crate::boot_anim::skip_reason(
            self.boot_used,
            self.preferences.boot_animation,
            self.preferences.reduce_motion,
            grid.cols,
            grid.rows,
            grid.keys,
            self.applied.image_size,
            self.applied.d6_animations,
            self.gate.connected,
            self.folder_overlay.is_some(),
            self.sleep.sleeping,
        );
        self.boot_used = true;
        if let Some(reason) = reason {
            self.journal
                .event(0.0, &format!("DEBUG Intro Convergence sautée : {reason}"));
            return;
        }
        let faces =
            crate::boot_anim::available_faces(grid.keys, self.applied.keys().len(), |index| {
                self.rendered_face(index)
            });
        if faces.len() != grid.keys {
            self.journal
                .event(0.0, "DEBUG Intro Convergence sautée : page incomplète");
            return;
        }
        self.journal.event(
            0.0,
            &format!(
                "INFO Intro Convergence démarrée : {} px",
                self.applied.image_size
            ),
        );
        self.boot_generation = self.boot_generation.wrapping_add(1);
        self.boot_ack.store(0, std::sync::atomic::Ordering::Release);
        self.boot_batch_frame = None;
        let count = faces.len();
        self.boot_batch_images = vec![None; grid.keys];
        self.boot_indices = faces.iter().map(|(index, _)| *index).collect();
        self.boot_active = true;
        self.boot_finished = vec![false; grid.keys];
        for (index, (key, jpeg)) in faces {
            let _ = self.key_anim.send(crate::key_anim::Request {
                id: self.face_id(index),
                key,
                size: self.applied.image_size,
                value: crate::key_anim::boot_value(index, grid.cols, grid.rows, count),
                reduce_motion: false,
                effect: Some((crate::key_anim::Effect::Boot, jpeg)),
                fade_from: None,
            });
        }
    }
    fn cancel_boot(&mut self) {
        if !self.boot_active {
            return;
        }
        self.boot_active = false;
        self.boot_batch_frame = None;
        self.boot_batch_images.fill(None);
        for index in self.boot_indices.clone() {
            let _ = self.key_anim.send(crate::key_anim::Request {
                id: self.face_id(index),
                key: Key::default(),
                size: self.applied.image_size,
                value: 0.0,
                reduce_motion: false,
                effect: Some((crate::key_anim::Effect::BootCancel, Vec::new())),
                fade_from: None,
            });
            self.send_applied_face(index);
        }
    }
    fn cancel_audio_gifs(&self) {
        for index in 0..self.device_keys().min(self.applied.keys().len()) {
            let _ = self.key_anim.send(crate::key_anim::Request {
                id: self.face_id(index),
                key: Key::default(),
                size: self.applied.image_size,
                value: 0.0,
                reduce_motion: false,
                effect: Some((crate::key_anim::Effect::AudioCancel, Vec::new())),
                fade_from: None,
            });
        }
    }
    fn rendered_face(&self, index: usize) -> Option<(Key, Vec<u8>)> {
        let key = self.state_key_in(
            &self.applied,
            index,
            self.applied.keys().get(index)?.clone(),
        );
        let face = self.plugin_face(index);
        let key = if let Some(face) = face {
            self.plugin_render_key(index, key, face, &self.applied)
        } else {
            self.automatic_plugin_key(key, &self.applied, index)
        };
        let jpeg = crate::key_render::for_plugin(
            &key,
            self.applied.image_size,
            &crate::key_render::font().ok()?,
            self.plugin_image_bytes(index, face, &self.applied),
            None,
        )
        .ok()?;
        Some((key, jpeg))
    }
    /// Faces actuellement affichées (rendu identique à l'envoi) avant un changement de page.
    fn nav_faces(&self) -> Vec<Option<Vec<u8>>> {
        (0..self.device_keys().min(self.applied.keys().len()))
            .map(|index| self.rendered_face(index).map(|(_, jpeg)| jpeg))
            .collect()
    }
    /// Repaint the visible destination if a superseding transition cannot start.
    fn repaint_visible_faces(&self) {
        if !self.wanted
            || !self.gate.connected
            || self.gate.dirty
            || self.pending.is_some()
            || self.sleep.sleeping
        {
            // Event::Applied will repaint after an update/reconnect.
            return;
        }
        if self.folder_overlay.is_some() {
            for (index, jpeg) in self.folder_faces().into_iter().enumerate() {
                if let Some(jpeg) = jpeg {
                    let _ = self.device.send(Command::KeyImage(index, jpeg));
                }
            }
        } else {
            for index in 0..self.device_keys().min(self.applied.keys().len()) {
                self.send_applied_face(index);
            }
        }
    }
    fn repaint_after_page_abort(&mut self) {
        self.repaint_after_abort = true;
        self.retry_page_repaint();
    }
    fn page_repaint_ready(
        wanted: bool,
        connected: bool,
        dirty: bool,
        pending: bool,
        sleeping: bool,
    ) -> bool {
        wanted && connected && !dirty && !pending && !sleeping
    }
    fn retry_page_repaint(&mut self) {
        if self.repaint_after_abort
            && Self::page_repaint_ready(
                self.wanted,
                self.gate.connected,
                self.gate.dirty,
                self.pending.is_some(),
                self.sleep.sleeping,
            )
        {
            self.repaint_after_abort = false;
            self.repaint_visible_faces();
        }
    }
    /// A final static transition frame must not replace animated, gauge or volume faces.
    fn needs_final_applied_face(key: &Key, has_level: bool) -> bool {
        key.anim.is_some() || Self::volume_icon(key).is_some() || has_level
    }
    /// Every deck-wide transition uses one acknowledged batch per frame.
    fn send_deck_transition(
        &mut self,
        from: Vec<Option<Vec<u8>>>,
        targets: Vec<Option<Vec<u8>>>,
        forward: bool,
    ) {
        use std::sync::atomic::Ordering;
        let generation = self
            .page_generation
            .fetch_add(1, Ordering::AcqRel)
            .wrapping_add(1);
        self.page_ack.take();
        self.page_final_frame = None;
        let _ = self.device.send(Command::PageCancel(generation));
        if !self.wanted
            || !self.gate.connected
            || self.gate.dirty
            || self.pending.is_some()
            || self.sleep.sleeping
            || !self.applied.d6_animations
            || self.preferences.reduce_motion
        {
            let _ = self.device.send(Command::PageAbort(generation));
            self.repaint_after_page_abort();
            return;
        }
        let changes: Vec<crate::page_anim::Change> = targets
            .into_iter()
            .enumerate()
            .filter_map(|(index, target)| {
                let target = target?;
                let old = from
                    .get(index)
                    .and_then(|face| face.clone())
                    .unwrap_or_else(|| target.clone());
                Some((index, old, target))
            })
            .collect();
        if changes.is_empty() {
            let _ = self.device.send(Command::PageAbort(generation));
            self.repaint_after_page_abort();
            return;
        }
        // Keep the first frame at zero even with a legacy 12 fps preference.
        let steps = crate::page_anim::pop_steps(self.applied.animation_fps);
        let effect = if forward {
            crate::key_anim::Effect::NavNext
        } else {
            crate::key_anim::Effect::NavBack
        };
        let (ack, rx) = std::sync::mpsc::channel();
        self.page_ack = Some(ack);
        self.page_final_frame = Some(steps);
        crate::page_anim::spawn_grid(
            generation,
            self.page_generation.clone(),
            changes,
            effect,
            steps,
            self.applied.animation_fps,
            self.grid().cols,
            self.device.clone(),
            rx,
        );
    }
    fn send_nav_slide(&mut self, from: Vec<Option<Vec<u8>>>, forward: bool) {
        if self.folder_overlay.is_some() {
            self.send_deck_transition(from, Vec::new(), forward);
            return;
        }
        let targets = self
            .nav_faces()
            .into_iter()
            .enumerate()
            .map(|(index, face)| {
                self.applied
                    .keys()
                    .get(index)
                    .and_then(|key| key.anim.as_ref())
                    .map_or(face.clone(), |_| None)
            })
            .collect();
        self.send_deck_transition(from, targets, forward);
    }
    fn send_face_transition(&self, index: usize) {
        if self.folder_overlay.is_some()
            || !self.wanted
            || !self.gate.connected
            || self.gate.dirty
            || self.pending.is_some()
            || self.sleep.sleeping
            || index >= self.device_keys()
            || !self.applied.d6_animations
        {
            return;
        }
        let Some((key, target)) = self.rendered_face(index) else {
            return;
        };
        let id = self.face_id(index);
        let previous = self.face_frames.borrow().get(&id).cloned();
        self.face_frames
            .borrow_mut()
            .insert(id.clone(), (target.clone(), Instant::now()));
        let is_gif = key.image.to_ascii_lowercase().ends_with(".gif")
            || self
                .plugin_face(index)
                .and_then(|face| face.image_bytes.as_deref())
                .is_some_and(|bytes| bytes.starts_with(b"GIF8"));
        let previous_title = self
            .face_titles
            .borrow_mut()
            .insert(id.clone(), key.title().to_owned());
        if let Some((from, when)) = previous {
            if from != target
                && state_fade_allowed(when.elapsed(), is_gif, self.preferences.reduce_motion)
            {
                let effect = if title_roll_applies(previous_title.as_deref(), key.title()) {
                    crate::key_anim::Effect::TitleRoll
                } else {
                    crate::key_anim::Effect::StateFade
                };
                let _ = self.key_anim.send(crate::key_anim::Request {
                    id,
                    key,
                    size: self.applied.image_size,
                    value: 0.0,
                    reduce_motion: false,
                    effect: Some((effect, target)),
                    fade_from: Some(from),
                });
                return;
            }
        }
        let _ = self.device.send(Command::KeyImage(index, target));
    }
    fn send_state_face(&self, index: usize) {
        if self.gate.dirty {
            return;
        }
        let identity = self.face_id(index);
        if self
            .applied
            .keys()
            .get(index)
            .and_then(Self::volume_icon)
            .is_some()
            || self.anim_levels.contains_key(&identity)
        {
            self.send_applied_face(index);
        } else {
            self.send_face_transition(index);
        }
    }
    fn send_applied_face(&self, index: usize) {
        if self.folder_overlay.is_some()
            || !self.wanted
            || !self.gate.connected
            || self.pending.is_some()
            || self.sleep.sleeping
            || index >= self.device_keys()
            || index >= self.applied.keys().len()
        {
            return;
        }
        let key = self.state_key_in(&self.applied, index, self.applied.keys()[index].clone());
        let face = self.plugin_face(index);
        let key = if let Some(face) = face {
            self.plugin_render_key(index, key, face, &self.applied)
        } else {
            self.automatic_plugin_key(key, &self.applied, index)
        };
        if let Ok(font) = crate::key_render::font() {
            let identity = crate::engine::identity(
                &self.applied.profiles[self.applied.active].name,
                &self.applied.page,
                index,
            );
            if face.is_none() && Self::volume_icon(&key).is_none() {
                if let Some(value) = self.anim_levels.get(&identity) {
                    if key.anim.as_ref().is_some_and(|anim| {
                        matches!(
                            anim.overlay.style,
                            crate::key_anim::GaugeStyle::Ring | crate::key_anim::GaugeStyle::Arc
                        )
                    }) {
                        if let Ok(jpeg) = crate::key_render::jpeg_gauge(
                            &key,
                            self.applied.image_size,
                            &font,
                            *value,
                            0.0,
                        ) {
                            let _ = self.device.send(Command::KeyImage(index, jpeg));
                            return;
                        }
                    }
                }
            }
            if let Ok(jpeg) = crate::key_render::for_plugin(
                &key,
                self.applied.image_size,
                &font,
                self.plugin_image_bytes(index, face, &self.applied),
                None,
            ) {
                self.face_frames
                    .borrow_mut()
                    .insert(self.face_id(index), (jpeg.clone(), Instant::now()));
                let _ = self.device.send(Command::KeyImage(index, jpeg));
            }
        }
    }
    fn send_edited_plugin_face(&self, index: usize) {
        if self.folder_overlay.is_some()
            || !self.wanted
            || !self.gate.connected
            || self.pending.is_some()
            || self.sleep.sleeping
            || self.config.active != self.applied.active
            || self.config.page != self.applied.page
            || index >= self.device_keys()
        {
            return;
        }
        let Some(key) = self.config.keys().get(index) else {
            return;
        };
        let Some(target) = key.plugin_state.as_ref() else {
            return;
        };
        let Some(applied) = self.applied.keys().get(index) else {
            return;
        };
        if key.state_display == applied.state_display
            || crate::plugin_state_display::source(&self.config, index, target)
                != applied.plugin_state.as_ref().and_then(|target| {
                    crate::plugin_state_display::source(&self.applied, index, target)
                })
        {
            return;
        }
        let presented = self.state_key_in(&self.config, index, key.clone());
        if let Ok(font) = crate::key_render::font() {
            if let Ok(jpeg) =
                crate::key_render::for_plugin(&presented, self.config.image_size, &font, None, None)
            {
                let _ = self.device.send(Command::KeyImage(index, jpeg));
            }
        }
    }
    fn edited(&mut self) {
        self.edited_from("utilisateur/UI");
    }
    fn edited_from(&mut self, source: &'static str) {
        if !self.gate.dirty {
            self.dirty_since = Some(Instant::now());
            self.dirty_warning = false;
            let event = match source {
                "historique" => "dirty : historique/annuler",
                _ => "dirty : utilisateur/UI",
            };
            self.journal
                .event(self.started.elapsed().as_secs_f32(), event);
        }
        if source == "utilisateur/UI" {
            self.last_ui_edit = Instant::now();
        }
        self.plugin_states.retain(&self.config);
        self.send_edited_plugin_face(self.selected);
        self.sync_state_display();
        self.cancel_app_holds();
        self.long_press.clear();
        self.gate.dirty = true;
        self.last_edit = Instant::now();
        let was_sleeping = self.sleep.sleeping;
        self.sleep.activity(self.last_edit);
        if was_sleeping {
            self.wake_display();
        }
    }
    fn upload(&mut self, connect: bool) {
        self.cancel_boot();
        self.cancel_app_holds();
        self.long_press.clear();
        let revision = self.gate.request_apply();
        let mut deployed = match self.config.deployment() {
            Ok(c) => c,
            Err(e) => {
                self.fail(e.to_string());
                return;
            }
        };
        let animated_root = crate::assets::animated::installed_root().ok();
        for p in &mut deployed.profiles {
            let profile_name = p.name.clone();
            for (page_id, keys) in std::iter::once(("", &mut p.keys)).chain(
                p.pages
                    .iter_mut()
                    .map(|page| (page.id.as_str(), &mut page.keys)),
            ) {
                for (index, key) in keys.iter_mut().enumerate() {
                    let previous = self
                        .applied
                        .profiles
                        .iter()
                        .find(|p| p.name == profile_name)
                        .and_then(|p| {
                            if page_id.is_empty() {
                                p.keys.get(index)
                            } else {
                                p.pages
                                    .iter()
                                    .find(|page| page.id == page_id)
                                    .and_then(|page| page.keys.get(index))
                            }
                        });
                    let audio_key = if let Some(previous) = previous {
                        crate::audio::present_key_retaining(key, &self.audio, previous)
                    } else {
                        crate::audio::present_key(key, &self.audio)
                    };
                    *key = crate::obs_monitor::present_key(&audio_key, &self.obs_state);
                    if let Some(root) = &animated_root {
                        let state = self
                            .volume_levels
                            .get(&crate::engine::identity(&profile_name, page_id, index))
                            .copied();
                        Self::volume_upload_face(key, root, state);
                    }
                }
            }
        }
        self.sync_state_display();
        let command = if connect {
            Command::Connect(deployed.clone(), revision)
        } else if self.gate.connected
            && self.is_d6()
            && !self.sleep.sleeping
            && self.folder_overlay.is_none()
            && self.applied.d6_animations
            && deployed.d6_animations
            && !self.preferences.reduce_motion
            && (self.applied.active != deployed.active
                || self.applied.page != deployed.page
                || self.applied.profiles[self.applied.active].name
                    != deployed.profiles[deployed.active].name)
            && self.grid().cols > 0
        {
            Command::UpdatePop(deployed.clone(), revision)
        } else {
            Command::Update(deployed.clone(), revision)
        };
        self.pending_pop_generation =
            matches!(command, Command::UpdatePop(_, _)).then_some(revision);
        self.pending = Some((revision, deployed));
        if self.device.send(command).is_err() {
            self.fail(tr("Le service USB s’est arrêté. Relance NovyDeck.").into());
            self.gate.disconnect();
        }
    }
    fn connect(&mut self) {
        if self.gate.invalid {
            return;
        }
        if let Err(e) = self.config.validate_structure() {
            self.fail(trf("Configuration à corriger : {error}", &[("error", &e)]));
            return;
        }
        if self.gate.dirty {
            if let Err(e) = store::save(&self.path, &self.config) {
                self.fail(trf("Sauvegarde impossible : {error}", &[("error", &e)]));
                return;
            }
        }
        self.wanted = true;
        self.upload(true);
        self.log(tr("Connexion au périphérique…").into());
    }
    fn autosave_skipped(&mut self, reason: &'static str) {
        if self.autosave_skip != Some(reason) {
            self.autosave_skip = Some(reason);
            self.journal
                .event(self.started.elapsed().as_secs_f32(), reason);
        }
    }
    fn autosave_if_due(&mut self) {
        if let Some((path, snapshot, stamp, ticket)) = self.autosave_prepare() {
            let result = store::save_ticketed(&path, &snapshot, ticket, true);
            self.autosave_finish(stamp, &snapshot, result);
        }
    }
    /// Vérifie les conditions d'autosave (sous verrou, bref) et renvoie ce qu'il faut écrire :
    /// chemin, copie de la config et empreinte de la dernière édition. L'écriture disque se fait
    /// ensuite hors verrou (`autosave_finish` réapplique le résultat).
    fn autosave_prepare(&mut self) -> Option<(PathBuf, Config, Instant, u64)> {
        if !self.gate.dirty || self.autosave_in_flight {
            return None;
        }
        if self.gate.invalid {
            self.autosave_skipped("autosave sautée : configuration invalide");
            return None;
        }
        if self.last_edit.elapsed() <= Duration::from_millis(800) {
            self.autosave_skipped("autosave sautée : debounce");
            return None;
        }
        if let Err(e) = self.config.validate_structure() {
            self.autosave_skipped("autosave sautée : structure invalide");
            let message = trf("Configuration à corriger : {error}", &[("error", &e)]);
            if !self.error || self.notice != message {
                self.fail(message);
            }
            return None;
        }
        self.autosave_in_flight = true;
        Some((
            self.path.clone(),
            self.config.clone(),
            self.last_edit,
            store::next_ticket(),
        ))
    }
    /// Réapplique le résultat d'une écriture faite hors verrou. Si la config a été éditée entre
    /// temps, le fichier est déjà écrit mais l'état reste « modifié » : le prochain autosave
    /// écrira la version à jour (rien n'est perdu).
    fn autosave_finish(&mut self, stamp: Instant, snapshot: &Config, result: anyhow::Result<()>) {
        self.autosave_in_flight = false;
        if result.is_ok() && (self.last_edit != stamp || !snapshot.same_as(&self.config)) {
            return;
        }
        self.save_finished(result);
    }
    fn save(&mut self) {
        if self.gate.invalid {
            self.fail(tr("Importe une configuration valide avant d’enregistrer.").into());
            return;
        }
        self.save_finished(store::save(&self.path, &self.config));
    }
    fn save_finished(&mut self, result: anyhow::Result<()>) {
        match result {
            Ok(()) => {
                self.plugin_save_pending = false;
                self.gate.dirty = false;
                self.dirty_since = None;
                self.autosave_skip = None;
                self.journal
                    .event(self.started.elapsed().as_secs_f32(), "autosave effectuée");
                self.refresh_hotkeys();
                if self.wanted {
                    self.upload(false);
                }
                self.log(if !self.config.binding_errors().is_empty() {
                    tr("Brouillons enregistrés. Synchronisation des touches valides…").into()
                } else if self.device_model.is_none() {
                    tr("Modifications enregistrées.").into()
                } else {
                    trf(
                        "Modifications enregistrées, envoi au {device}…",
                        &[("device", &self.device_name())],
                    )
                });
            }
            Err(e) => {
                self.autosave_skipped("autosave sautée : erreur écriture");
                self.fail(trf("Sauvegarde impossible : {error}", &[("error", &e)]));
            }
        }
    }
    fn reject_automation(&mut self, key: &Key) {
        if let Some((profile, page, index, on)) = &key.runtime_auto {
            self.plugin_state_triggers
                .rejected(profile, page, *index, *on);
        }
    }
    fn execute_key(&mut self, mut key: Key, dry: bool, delayed: bool, config: &Config) {
        if let Err(e) = validate_key(&key, config) {
            self.fail(trf("Action à corriger : {error}", &[("error", &e)]));
            self.reject_automation(&key);
            return;
        }
        if key.steps.is_empty() && key.plugin.is_some() && !dry && !delayed {
            // Physical plugin keys are already sent through Manager::key from the HID event.
            // Do not dispatch a second virtual keyDown from the macro engine.
            self.reject_automation(&key);
            return;
        }
        if key.steps.is_empty() && key.plugin.is_none() {
            self.log(tr("Cette touche n’a pas encore d’action. Ajoute une action depuis la bibliothèque.").into());
            self.reject_automation(&key);
            return;
        }
        if key.steps.is_empty() {
            let binding = key.plugin.as_ref().expect("checked plugin binding");
            key.steps.push(Step::PluginAction {
                plugin: binding.plugin.clone(),
                action: binding.action.clone(),
                settings: binding.settings.clone(),
                label: String::new(),
            });
        }
        self.engine
            .start(key, dry, if delayed { 3000 } else { 0 }, config.obs.clone());
    }
    fn grid(&self) -> DeviceGrid {
        self.shown_grid().cloned().unwrap_or_default()
    }
    /// Deck branché, sinon celui choisi pour l'aperçu.
    fn shown_grid(&self) -> Option<&DeviceGrid> {
        self.device_model.as_ref().or(self.preview_grid.as_ref())
    }
    /// Entrées configurables du deck affiché.
    fn device_keys(&self) -> usize {
        self.shown_grid().map_or(15, |grid| grid.inputs)
    }
    fn shown_model(&self) -> Option<&'static crate::devices::DeviceModel> {
        self.shown_grid().and_then(|grid| grid.model)
    }
    fn key_badge(&self, index: usize) -> String {
        self.shown_model()
            .map_or_else(|| format!("{:02}", index + 1), |model| model.badge(index))
    }
    /// Le deck annonce le relâchement de cette entrée : l'appui long y a un sens.
    fn can_hold(&self, index: usize) -> bool {
        self.shown_model().is_none_or(|model| {
            !model.press_only() && model.control(index).is_none_or(|c| !c.is_momentary())
        })
    }
    /// Nom complet d'un emplacement, pour l'inspecteur et les infobulles.
    fn input_name(&self, index: usize) -> String {
        use crate::devices::Control;
        let Some(model) = self.shown_model() else {
            return trf("Touche {key}", &[("key", &self.key_badge(index))]);
        };
        if model.surface(index).is_some() {
            let n = index - model.keys as usize;
            return trf("Écran annexe {n}", &[("n", &(n + 1))]);
        }
        match model.control(index) {
            None => trf("Touche {key}", &[("key", &self.key_badge(index))]),
            Some(Control::Button(n)) => trf("Bouton {n}", &[("n", &(n + 1))]),
            Some(Control::EncoderPress(n)) => trf("Molette {n} · appui", &[("n", &(n + 1))]),
            Some(Control::EncoderLeft(n)) => {
                trf("Molette {n} · vers la gauche", &[("n", &(n + 1))])
            }
            Some(Control::EncoderRight(n)) => {
                trf("Molette {n} · vers la droite", &[("n", &(n + 1))])
            }
            Some(Control::LeverPress(n)) => trf("Levier {n} · appui", &[("n", &(n + 1))]),
            Some(Control::LeverLeft(n)) => trf("Levier {n} · vers la gauche", &[("n", &(n + 1))]),
            Some(Control::LeverRight(n)) => trf("Levier {n} · vers la droite", &[("n", &(n + 1))]),
            Some(Control::Touch(n)) => trf("Zone tactile {n}", &[("n", &(n + 1))]),
            Some(Control::SwipeLeft) => tr("Bande tactile · glissement à gauche").into(),
            Some(Control::SwipeRight) => tr("Bande tactile · glissement à droite").into(),
        }
    }
    /// Applique le choix « deck affiché » des réglages ; sans effet sur un deck branché.
    fn show_preview_deck(&mut self) {
        self.preview_grid = crate::devices::MODELS
            .iter()
            .find(|model| model.id == self.preferences.preview_deck)
            .and_then(DeviceGrid::of);
        if self.device_model.is_none() {
            let count = self.device_keys();
            crate::model::extend_for_device(&mut self.config, count);
            crate::model::extend_for_device(&mut self.applied, count);
            self.selected = self.selected.min(count - 1);
            self.sync_state_display();
            if let Some(plugins) = &self.plugins {
                plugins.device(self.sdk_device());
            }
        }
    }
    /// Deck annoncé aux plugins : le vrai, ou l'aperçu choisi, ou le deck virtuel.
    fn sdk_device(&self) -> crate::plugin_runtime::Device {
        self.shown_grid()
            .map_or_else(crate::plugin_runtime::Device::virtual_device, |d| {
                crate::plugin_runtime::Device::from_grid(d.name.clone(), d.cols, d.rows)
            })
    }
    /// Name of the connected model, or a neutral word when nothing is plugged in.
    fn device_name(&self) -> String {
        self.device_model
            .as_ref()
            .map_or_else(|| tr("périphérique").into(), |d| d.name.clone())
    }
    fn is_d6(&self) -> bool {
        self.shown_grid().is_none_or(|d| d.name.contains("D6"))
    }
    /// Animations d'interface actives si l'utilisateur et Windows les autorisent.
    fn animations(&self) -> bool {
        self.preferences.interface_animations
            && !self.preferences.reduce_motion
            && motion::system_animations()
    }
    /// État résumé des deux IA (locale et connectée) pour un seul bouton.
    fn ai_status_label(&self) -> &'static str {
        let connected = self.assistant.as_ref().is_some_and(|s| s.enabled());
        match (self.preferences.local_ai.enabled, connected) {
            (true, true) => tr("IA : locale + connectée"),
            (true, false) => tr("IA : locale"),
            (false, true) => tr("IA : connectée"),
            (false, false) if self.preferences.allow_connected_ai => tr("IA : en attente"),
            _ => tr("IA : désactivée"),
        }
    }
    fn device_label(&self) -> String {
        self.device_model.as_ref().map_or_else(
            || tr("Aucun périphérique").into(),
            |d| {
                trf(
                    "{name} · {keys} touches{experimental}",
                    &[
                        ("name", &d.name),
                        ("keys", &d.keys),
                        (
                            "experimental",
                            &if d.experimental {
                                tr(" · expérimental")
                            } else {
                                ""
                            },
                        ),
                    ],
                )
            },
        )
    }
    fn preview(&mut self, dry: bool) {
        let Some(mut key) = self.config.keys().get(self.selected).cloned() else {
            return;
        };
        key.runtime_id = Some(crate::engine::identity(
            &self.config.profiles[self.config.active].name,
            &self.config.page,
            self.selected,
        ));
        let c = self.config.clone();
        self.execute_key(key, dry, !dry, &c);
    }
    fn cancel_app_holds(&mut self) {
        self.switch_presses.clear();
        self.brightness_holds.clear();
        for (_, hold) in self.app_holds.drain() {
            hold.cancel();
        }
    }
    fn restore_folder_overlay_faces(&mut self, from: Vec<Option<Vec<u8>>>) {
        if !self.applied.d6_animations || self.preferences.reduce_motion {
            self.send_deck_transition(from, Vec::new(), false);
        } else {
            let targets = self.nav_faces();
            self.send_deck_transition(from, targets, false);
        }
    }
    fn close_folder_overlay(&mut self) {
        let from = self.folder_faces();
        if let Some((folder, _)) = self.folder_overlay.take() {
            if let Some(manager) = &self.plugins {
                self.closing_folder = Some((folder.id.clone(), folder.generation));
                manager.close_folder(&folder.id, folder.generation);
            } else {
                self.closing_folder = None;
            }
            self.restore_folder_overlay_faces(from);
        }
    }
    fn poll_folder_overlay(&mut self) {
        let Some(snapshot) = self.plugins.as_ref().and_then(|m| m.try_folder()) else {
            return;
        };
        if let Some((id, generation)) = &self.closing_folder {
            if snapshot
                .as_ref()
                .is_some_and(|f| f.id == *id && f.generation == *generation)
            {
                return;
            }
            self.closing_folder = None;
        }
        if let Some(folder) = snapshot {
            let same = self
                .folder_overlay
                .as_ref()
                .is_some_and(|(current, _)| current == &folder);
            if !same {
                let from = if self.folder_overlay.is_some() {
                    self.folder_faces()
                } else {
                    self.nav_faces()
                };
                self.cancel_boot();
                self.cancel_audio_gifs();
                self.cancel_app_holds();
                self.long_press.clear();
                self.folder_keys_down = self.physical_down;
                self.plugin_presses.fill(None);
                self.folder_overlay = Some((folder, 0));
                self.draw_folder_overlay(from);
            }
        } else if self.folder_overlay.is_some() {
            let from = self.folder_faces();
            self.folder_overlay = None;
            self.restore_folder_overlay_faces(from);
        }
    }
    fn folder_faces(&self) -> Vec<Option<Vec<u8>>> {
        let Some((folder, page)) = &self.folder_overlay else {
            return Vec::new();
        };
        let mut view = crate::plugin_runtime::FolderPage::for_keys(folder, self.grid().keys);
        view.set_page(*page);
        let Ok(font) = crate::key_render::font() else {
            return Vec::new();
        };
        (0..self.grid().keys)
            .map(|index| {
                let label = match view.slot(index) {
                    Some(crate::plugin_runtime::FolderSlot::Back) => "← Retour".to_owned(),
                    Some(crate::plugin_runtime::FolderSlot::Previous) => "‹".to_owned(),
                    Some(crate::plugin_runtime::FolderSlot::Next) => "›".to_owned(),
                    Some(crate::plugin_runtime::FolderSlot::Item { index, .. }) => {
                        folder.items[index].label.chars().take(24).collect()
                    }
                    None => String::new(),
                };
                let key = Key {
                    label,
                    ..Key::default()
                };
                crate::key_render::for_plugin(&key, self.applied.image_size, &font, None, None).ok()
            })
            .collect()
    }
    fn draw_folder_overlay(&mut self, from: Vec<Option<Vec<u8>>>) {
        if !self.applied.d6_animations || self.preferences.reduce_motion {
            self.send_deck_transition(from, Vec::new(), true);
        } else {
            let targets = self.folder_faces();
            self.send_deck_transition(from, targets, true);
        }
    }
    fn press_folder_overlay(&mut self, index: usize) {
        let Some((folder, page)) = &self.folder_overlay else {
            return;
        };
        let mut view = crate::plugin_runtime::FolderPage::for_keys(folder, self.grid().keys);
        view.set_page(*page);
        let page_count = view.page_count();
        let slot = view.slot(index);
        match slot {
            Some(crate::plugin_runtime::FolderSlot::Back) => self.close_folder_overlay(),
            Some(crate::plugin_runtime::FolderSlot::Previous) => {
                let from = self.folder_faces();
                if let Some((_, page)) = &mut self.folder_overlay {
                    *page = page.saturating_sub(1);
                }
                self.draw_folder_overlay(from);
            }
            Some(crate::plugin_runtime::FolderSlot::Next) => {
                let from = self.folder_faces();
                if let Some((_, page)) = &mut self.folder_overlay {
                    *page = (*page + 1).min(page_count.saturating_sub(1));
                }
                self.draw_folder_overlay(from);
            }
            Some(crate::plugin_runtime::FolderSlot::Item { index, item_id }) => {
                if let Some(manager) = &self.plugins {
                    manager.select_folder(&folder.id, folder.generation, index, item_id);
                }
                // The runtime closes only after validating and delivering the selection.
            }
            None => {}
        }
    }
    /// Nettoyage unique de la transition connecté → déconnecté (événement matériel ou
    /// clic « Déconnecter le périphérique »). Idempotent.
    fn cleanup_device_disconnect(&mut self) {
        self.close_folder_overlay();
        if let Some(test) = &mut self.hardware_test {
            test.active = false;
            test.brightness = tr("ÉCHEC : périphérique déconnecté").into();
        }
        self.cancel_app_holds();
        self.long_press.clear();
        self.physical_down.fill(false);
        self.folder_keys_down.fill(false);
        self.plugin_presses.fill(None);
        self.gate.disconnect();
        self.cancel_boot();
        self.engine.stop();
    }
    fn pause_keys(&mut self) {
        self.close_folder_overlay();
        self.cancel_app_holds();
        self.engine.stop();
    }
    fn stop_macros_and_pause(&mut self) {
        self.pause_keys();
        self.gate.enabled = false;
    }
    fn start_ha_brightness_hold(&mut self, index: usize) {
        let Some(key) = self.applied.keys().get(index) else {
            return;
        };
        let Some(up) = ha_brightness_direction(key) else {
            return;
        };
        let Some(plugins) = &self.plugins else { return };
        let Some(visible) = plugins
            .visible()
            .values()
            .find(|v| v.index == index)
            .cloned()
        else {
            return;
        };
        plugins.key_direction(index, true, up);
        self.plugin_presses[index] = Some((self.plugin_generation, visible));
        // Brightness feedback drives the live bulb; a catalog GIF would hide updates.
        self.send_plugin_face(index);
    }
    fn execute_physical(&mut self, index: usize, long: bool) {
        if self.gate.decision() != Decision::Execute {
            return;
        }
        let c = self.applied.clone();
        if !long && c.keys()[index].switch_direction_up.is_some() {
            if let [Step::D6Brightness { value, .. }] = c.keys()[index].steps.as_slice() {
                if let Some(up) = crate::model::single_key_direction(&c.keys()[index]) {
                    let up = c.keys()[index].switch_direction_up.unwrap_or(up);
                    let direction = if up {
                        crate::volume_hold::Direction::Up
                    } else {
                        crate::volume_hold::Direction::Down
                    };
                    let now = Instant::now();
                    let mut hold = crate::volume_hold::VolumeHold::default();
                    hold.down(now, direction);
                    self.brightness_holds.insert(index, (hold, now));
                    self.toggle_key_face(index);
                    let _ = self.hold_events.send(Event::D6Brightness(
                        if up { "up" } else { "down" }.into(),
                        *value,
                    ));
                    return;
                }
            }
        }
        if !long && c.keys()[index].plugin.is_none() && validate_key(&c.keys()[index], &c).is_ok() {
            let switch_direction = active_switch_direction(&c.keys()[index]);
            let held = match c.keys()[index].steps.as_slice() {
                [Step::AppVolume {
                    target,
                    action,
                    include_children,
                    hold_accelerate: true,
                    step: 1,
                    ..
                }] => crate::volume_hold::repeat_direction(action, true).map(|direction| {
                    let direction = match switch_direction {
                        Some(true) => crate::volume_hold::Direction::Up,
                        Some(false) => crate::volume_hold::Direction::Down,
                        None => direction,
                    };
                    crate::volume_hold::start_app_with_key(
                        target.clone(),
                        *include_children,
                        direction,
                        self.hold_events.clone(),
                        Some(crate::engine::identity(
                            &c.profiles[c.active].name,
                            &c.page,
                            index,
                        )),
                    )
                }),
                [Step::DeviceVolume {
                    device,
                    input,
                    action,
                    hold_accelerate: true,
                    step: 1,
                    ..
                }] => crate::volume_hold::repeat_direction(action, true).map(|direction| {
                    let direction = match switch_direction {
                        Some(true) => crate::volume_hold::Direction::Up,
                        Some(false) => crate::volume_hold::Direction::Down,
                        None => direction,
                    };
                    crate::volume_hold::start_device_with_key(
                        device.clone(),
                        *input,
                        direction,
                        self.hold_events.clone(),
                        Some(crate::engine::identity(
                            &c.profiles[c.active].name,
                            &c.page,
                            index,
                        )),
                    )
                }),
                _ => None,
            };
            if let Some(held) = held {
                self.toggle_key_face(index);
                match held {
                    Ok(hold) => {
                        // A hold can still fail after starting: wait for the volume probe
                        // instead of storing an unconfirmed level.
                        if self.applied.d6_animations {
                            self.send_state_face(index);
                        }
                        self.app_holds.insert(index, hold);
                    }
                    Err(error) => self.fail(format!("Volume progressif : {error}")),
                }
                return;
            }
        }
        // Only the short action toggles: for long-press keys this happens on release,
        // never at press time or when a long action has been selected.
        if !long {
            self.plugin_state_triggers
                .manual_press(&c.profiles[c.active].name, &c.page, index);
            self.toggle_key_face(index);
            self.send_default_icon_press(index);
        }
        let mut key = c.keys()[index].clone();
        key.runtime_id = Some(crate::engine::identity(
            &c.profiles[c.active].name,
            &c.page,
            index,
        ));
        if long {
            key.steps = std::mem::take(&mut key.long_steps);
        }
        // Le statut d'exécution reste visible dans l'UI PC ; ne jamais superposer
        // l'arc `Run` aux animations de la face physique du deck.
        if !long && self.applied.d6_animations {
            self.anticipate_step_face(index);
        }
        self.execute_key(key, false, false, &c);
    }
    fn events(&mut self) {
        for _ in 0..1000 {
            let Ok(event) = self.events.try_recv() else {
                break;
            };
            match event {
                Event::InitialVolume {
                    revision,
                    key,
                    level,
                    muted,
                } => {
                    if !self.wanted
                        || !self.gate.connected
                        || self.gate.dirty
                        || !self.gate.is_applied_revision(revision)
                        || self.pending.is_some()
                    {
                        continue;
                    }
                    if let Some(index) = (0..self.device_keys().min(self.applied.keys().len()))
                        .find(|&index| self.face_id(index) == key)
                    {
                        if Self::volume_icon(&self.applied.keys()[index]).is_some()
                            && !self.volume_changed_since_apply.contains(&key)
                        {
                            let source_step = self.applied.keys()[index].steps[0].clone();
                            for peer in 0..self.device_keys().min(self.applied.keys().len()) {
                                if Self::volume_icon(&self.applied.keys()[peer]).is_none() {
                                    continue;
                                }
                                let same_target = match (
                                    &source_step,
                                    self.applied.keys()[peer].steps.as_slice(),
                                ) {
                                    (
                                        Step::DeviceVolume {
                                            input: a,
                                            device: b,
                                            ..
                                        },
                                        [Step::DeviceVolume {
                                            input: c,
                                            device: d,
                                            ..
                                        }],
                                    ) => a == c && b == d,
                                    (
                                        Step::AppVolume {
                                            target: a,
                                            include_children: b,
                                            ..
                                        },
                                        [Step::AppVolume {
                                            target: c,
                                            include_children: d,
                                            ..
                                        }],
                                    ) => a == c && b == d,
                                    _ => false,
                                };
                                let id = self.face_id(peer);
                                if same_target && !self.volume_changed_since_apply.contains(&id) {
                                    self.volume_levels.insert(id, (level, muted));
                                    if !self.boot_active {
                                        self.send_applied_face(peer);
                                    }
                                }
                            }
                        }
                    }
                }
                Event::ValueChanged {
                    key,
                    source,
                    level,
                    muted,
                } => {
                    if self.pending.is_some() || self.gate.dirty {
                        continue;
                    }
                    let Some(index) =
                        self.applied
                            .keys()
                            .iter()
                            .enumerate()
                            .position(|(index, _)| {
                                key == crate::engine::identity(
                                    &self.applied.profiles[self.applied.active].name,
                                    &self.applied.page,
                                    index,
                                )
                            })
                    else {
                        continue;
                    };
                    let image = self.applied.keys()[index].clone();
                    if let Some(icon) = Self::volume_icon(&image) {
                        let matching = match (image.steps.as_slice(), &source) {
                            (
                                [Step::DeviceVolume { input, device, .. }],
                                crate::key_anim::ValueSource::DeviceVolume {
                                    input: other_input,
                                    device: other_device,
                                },
                            ) => input == other_input && device == other_device,
                            (
                                [Step::AppVolume {
                                    target,
                                    include_children,
                                    ..
                                }],
                                crate::key_anim::ValueSource::AppVolume {
                                    target: other_target,
                                    include_children: other_children,
                                },
                            ) => target == other_target && include_children == other_children,
                            _ => false,
                        };
                        if !matching {
                            continue;
                        }
                        self.volume_changed_since_apply.insert(key.clone());
                        // A level belongs to the audio endpoint, not to the physical key.
                        // Update all visible faces bound to this source before rendering.
                        let peers: Vec<_> = (0..self.device_keys().min(self.applied.keys().len()))
                            .filter(|&peer| peer != index)
                            .filter(|&peer| {
                                match (self.applied.keys()[peer].steps.as_slice(), &source) {
                                    (
                                        [Step::DeviceVolume { input, device, .. }],
                                        crate::key_anim::ValueSource::DeviceVolume {
                                            input: other_input,
                                            device: other_device,
                                        },
                                    ) => input == other_input && device == other_device,
                                    (
                                        [Step::AppVolume {
                                            target,
                                            include_children,
                                            ..
                                        }],
                                        crate::key_anim::ValueSource::AppVolume {
                                            target: other_target,
                                            include_children: other_children,
                                        },
                                    ) => {
                                        target == other_target && include_children == other_children
                                    }
                                    _ => false,
                                }
                            })
                            .collect();
                        for peer in peers {
                            let id = self.face_id(peer);
                            self.volume_changed_since_apply.insert(id.clone());
                            self.volume_levels.insert(id, (level, muted));
                            self.send_state_face(peer);
                        }
                        let previous = self.volume_levels.insert(key.clone(), (level, muted));
                        let face =
                            crate::assets::animated::installed_root()
                                .ok()
                                .and_then(|root| {
                                    crate::assets::animated::volume_face_state(
                                        &root,
                                        icon,
                                        previous,
                                        level,
                                        muted,
                                        self.preferences.reduce_motion
                                            || !self.applied.d6_animations,
                                    )
                                });
                        if let Some((_, Some(gif))) = face {
                            if !self.sleep.sleeping && self.folder_overlay.is_none() {
                                if let Some((mut rendered, rest)) = self.rendered_face(index) {
                                    rendered.image = gif.to_string_lossy().into_owned();
                                    let _ = self.key_anim.send(crate::key_anim::Request {
                                        id: key,
                                        key: rendered,
                                        size: self.applied.image_size,
                                        value: 0.0,
                                        reduce_motion: false,
                                        effect: Some((crate::key_anim::Effect::AudioGif, rest)),
                                        fade_from: None,
                                    });
                                    continue;
                                }
                            }
                        }
                        // This opt-in replaces the HID gauge: exactly one face per event.
                        self.send_state_face(index);
                        continue;
                    }
                    if !self.applied.d6_animations {
                        continue;
                    }
                    let Some(anim) = &image.anim else { continue };
                    if anim.overlay.source != crate::key_anim::ValueSource::Auto
                        && anim.overlay.source != source
                    {
                        continue;
                    }
                    if let Some(value) = anim.normalize(level) {
                        self.anim_levels.insert(key.clone(), value);
                        let _ = self.key_anim.send(crate::key_anim::Request {
                            id: key,
                            key: image,
                            size: self.applied.image_size,
                            value,
                            reduce_motion: self.preferences.reduce_motion,
                            effect: None,
                            fade_from: None,
                        });
                    }
                }
                Event::PageBatchSent(generation, frame) => {
                    if generation
                        == self
                            .page_generation
                            .load(std::sync::atomic::Ordering::Acquire)
                    {
                        if let Some(ack) = &self.page_ack {
                            let _ = ack.send(frame);
                        }
                        if self.page_final_frame == Some(frame) {
                            self.page_final_frame = None;
                            self.page_ack = None;
                            if self.folder_overlay.is_none() {
                                for index in 0..self.device_keys().min(self.applied.keys().len()) {
                                    let key = &self.applied.keys()[index];
                                    let has_level =
                                        self.anim_levels.contains_key(&self.face_id(index));
                                    if Self::needs_final_applied_face(key, has_level) {
                                        self.send_applied_face(index);
                                    }
                                }
                            }
                        }
                    }
                }
                Event::BootBatchSent(generation, frame) => {
                    if self.boot_active && generation == self.boot_generation {
                        self.boot_ack
                            .store(frame + 1, std::sync::atomic::Ordering::Release);
                    }
                }
                Event::BootBatchFailed(generation) if generation == self.boot_generation => {
                    if self.boot_active {
                        self.cancel_boot();
                    } else {
                        for index in 0..self.grid().keys {
                            self.send_applied_face(index);
                        }
                    }
                }
                Event::BootIntroFailed => {
                    if self.boot_active {
                        self.cancel_boot();
                    } else if self.gate.connected
                        && !self.sleep.sleeping
                        && !self.hardware_test.as_ref().is_some_and(|test| test.active)
                    {
                        for index in 0..self.grid().keys {
                            self.send_applied_face(index);
                        }
                    }
                }
                Event::BootBatchFailed(_) => {}
                Event::BootFrame {
                    index,
                    frame,
                    jpeg,
                    final_frame,
                } => {
                    if !self.boot_active
                        || self.pending.is_some()
                        || !self.gate.connected
                        || self.folder_overlay.is_some()
                        || self.sleep.sleeping
                        || !self.boot_indices.contains(&index)
                    {
                        continue;
                    }
                    if self.boot_batch_frame != Some(frame) {
                        self.boot_batch_frame = Some(frame);
                        self.boot_batch_images.fill(None);
                    }
                    self.boot_batch_images[index] = Some(if final_frame {
                        self.rendered_face(index)
                            .map_or(jpeg.clone(), |(_, face)| face)
                    } else {
                        jpeg
                    });
                    if self
                        .boot_indices
                        .iter()
                        .all(|&index| self.boot_batch_images[index].is_some())
                    {
                        let images = self
                            .boot_indices
                            .iter()
                            .map(|&index| {
                                (
                                    index,
                                    self.boot_batch_images[index]
                                        .take()
                                        .expect("complete boot batch"),
                                )
                            })
                            .collect();
                        let _ = self.device.send(Command::BootBatch(
                            self.boot_generation,
                            frame,
                            images,
                        ));
                        if final_frame {
                            self.boot_active = false;
                        }
                    }
                }
                Event::AnimFrame { key, jpeg, effect } => {
                    if matches!(
                        effect,
                        Some(crate::key_anim::Effect::Boot | crate::key_anim::Effect::BootEnd)
                    ) {
                        if !self.boot_active
                            || self.pending.is_some()
                            || !self.gate.connected
                            || self.folder_overlay.is_some()
                            || (self.sleep.sleeping
                                && effect != Some(crate::key_anim::Effect::BootEnd))
                        {
                            continue;
                        }
                        // Legacy per-key BootEnd events can arrive without a boot batch.
                        // A started intro has explicit grid indices; otherwise use the
                        // existing completion slots instead of an empty index list.
                        if self.boot_indices.is_empty() {
                            self.boot_indices = (0..self.boot_finished.len()).collect();
                        }
                        if let Some(index) = self
                            .boot_indices
                            .iter()
                            .copied()
                            .find(|&index| self.face_id(index) == key)
                        {
                            if effect == Some(crate::key_anim::Effect::BootEnd) {
                                self.boot_finished[index] = true;
                                self.send_applied_face(index);
                                if self
                                    .boot_indices
                                    .iter()
                                    .all(|&index| self.boot_finished[index])
                                {
                                    self.boot_active = false;
                                }
                            } else if !self.boot_finished[index] {
                                let _ = self.device.send(Command::KeyImage(index, jpeg));
                            }
                        }
                        continue;
                    }
                    if self.boot_active {
                        self.cancel_boot();
                    }
                    if effect == Some(crate::key_anim::Effect::Confirm)
                        && self.preferences.reduce_motion
                    {
                        continue;
                    }
                    if self.pending.is_some()
                        || self.gate.dirty
                        || !self.applied.d6_animations
                        || (effect == Some(crate::key_anim::Effect::AudioGif)
                            && self.folder_overlay.is_some())
                    {
                        continue;
                    }
                    if let Some(index) =
                        self.applied
                            .keys()
                            .iter()
                            .enumerate()
                            .position(|(index, _)| {
                                key == crate::engine::identity(
                                    &self.applied.profiles[self.applied.active].name,
                                    &self.applied.page,
                                    index,
                                )
                            })
                    {
                        // A queued catalog frame must not overwrite live HA feedback.
                        if effect == Some(crate::key_anim::Effect::AudioGif)
                            && ha_brightness_switch(&self.applied.keys()[index])
                        {
                            continue;
                        }
                        if self.wanted && self.gate.connected && !self.sleep.sleeping {
                            let _ = self.device.send(Command::KeyImage(index, jpeg));
                        }
                    }
                }
                Event::AnimRest(key) => {
                    if let Some(index) =
                        self.applied
                            .keys()
                            .iter()
                            .enumerate()
                            .position(|(index, _)| {
                                key == crate::engine::identity(
                                    &self.applied.profiles[self.applied.active].name,
                                    &self.applied.page,
                                    index,
                                )
                            })
                    {
                        // AudioGif already sends its final still frame. Do not send it twice.
                        if self
                            .applied
                            .keys()
                            .get(index)
                            .and_then(Self::volume_icon)
                            .is_none()
                        {
                            self.send_state_face(index);
                        }
                    }
                }
                Event::PluginAutomationFinished {
                    profile,
                    page,
                    index,
                    on,
                    ok,
                    run,
                } => {
                    self.plugin_state_triggers
                        .finished(&profile, &page, index, on, ok, run);
                    if profile == self.applied.profiles[self.applied.active].name
                        && page == self.applied.page
                    {
                        self.send_key_effect(
                            index,
                            if ok {
                                crate::key_anim::Effect::Confirm
                            } else {
                                crate::key_anim::Effect::Error
                            },
                        );
                    }
                }
                Event::Log(s) => {
                    self.workshop_journal.log(&s);
                    self.log(s);
                }
                Event::Notification(title, message) => {
                    self.log(format!("Notification — {title} : {message}"));
                    if self.tray_ready {
                        if let Some(desktop) = &self.desktop {
                            let _ = desktop
                                .tx
                                .send(crate::desktop::Command::Notify(title, message));
                        }
                    }
                }
                Event::Block(path) => self.running_block = path,
                Event::WorkshopStep {
                    path,
                    name,
                    elapsed,
                } => self.workshop_journal.step(path, name, elapsed),
                Event::WorkshopFinished {
                    ok,
                    elapsed,
                    message,
                } => self.workshop_journal.finish(ok, elapsed, message),
                Event::D6Brightness(mode, value) => {
                    let previous = self.config.brightness;
                    self.config.brightness = crate::model::d6_brightness(previous, &mode, value);
                    if self.wanted && self.gate.connected && !self.sleep.sleeping {
                        let _ = self
                            .device
                            .send(Command::Brightness(self.config.brightness));
                    }
                    if !self.switch_presses.is_empty() && !self.gate.dirty {
                        // A brightness event must not invalidate another key's pending
                        // short press. Persist it without entering the input gate's dirty state.
                        match store::save_light(&self.path, &self.config) {
                            Ok(()) => self.applied.brightness = self.config.brightness,
                            Err(e) => {
                                self.config.brightness = previous;
                                self.fail(trf(
                                    "Sauvegarde impossible : {error}",
                                    &[("error", &e.to_string())],
                                ));
                            }
                        }
                    } else {
                        // Keep the active brightness hold across edited() for ordinary edits.
                        let brightness_holds = std::mem::take(&mut self.brightness_holds);
                        self.edited();
                        self.brightness_holds = brightness_holds;
                    }
                }
                Event::StateDisplay(generation, index, active) => {
                    if generation == self.state_generation && index < self.state_values.len() {
                        self.state_values[index] = Some(active);
                        self.send_state_face(index);
                    }
                }
                // La face d'état est envoyée seule par toggle_key_face : aucun ré-envoi complet du deck.
                Event::ToggleVisual => {}
                Event::D6Sleep => {
                    self.sleep.sleeping = true;
                    self.cancel_boot();
                    if self.wanted && self.gate.connected {
                        let _ = self
                            .device
                            .send(Command::Brightness(self.config.sleep_brightness));
                    }
                }
                Event::Foreground(exe) => {
                    self.foreground = exe;
                    self.update_auto_profile();
                }
                Event::Open => {
                    self.open_requested = true;
                    self.hide_frames = 0;
                }
                Event::TrayReady(ready) => {
                    self.tray_ready = ready;
                    if !ready {
                        self.open_requested = true;
                        self.hide_frames = 0;
                    }
                }
                Event::Quit => {
                    self.cancel_app_holds();
                    crate::plugin_runtime::set_shutting_down(true);
                    self.plugins.take();
                    self.quitting = true;
                    self.engine.stop();
                }
                Event::Toggle => {
                    self.close_folder_overlay();
                    self.cancel_app_holds();
                    self.gate.enabled = !self.gate.enabled;
                    self.engine.stop();
                }
                Event::Audio(snapshot) => {
                    if self.audio.error.is_empty() != snapshot.error.is_empty() {
                        let reason = if snapshot.error.is_empty() {
                            "Lecture audio rétablie".to_owned()
                        } else {
                            format!(
                                "Lecture audio transitoire échouée (état conservé) : {}",
                                snapshot.error
                            )
                        };
                        self.journal
                            .event(self.started.elapsed().as_secs_f32(), &reason);
                    }
                    for (index, key) in self.config.keys().iter().enumerate() {
                        if crate::audio::single_switch(&key.steps).is_none() {
                            continue;
                        }
                        let was = crate::audio::present_key(key, &self.audio).label
                            == "Audio indisponible";
                        let now =
                            crate::audio::present_key(key, &snapshot).label == "Audio indisponible";
                        if was != now {
                            let message = if now {
                                format!("Audio touche {index} : indisponible (périphérique configuré absent de trois énumérations complètes)")
                            } else {
                                format!("Audio touche {index} : périphériques rétablis")
                            };
                            self.journal
                                .event(self.started.elapsed().as_secs_f32(), &message);
                        }
                    }
                    let changed = self.audio.output != snapshot.output
                        || self.audio.input != snapshot.input
                        || self.audio.confirmed != snapshot.confirmed
                        || self.audio.devices != snapshot.devices;
                    let previous = std::mem::replace(&mut self.audio, snapshot);
                    if changed {
                        self.refresh_audio_faces(Some(&previous));
                    }
                }
                Event::Automatic(trigger, at) => {
                    if at.elapsed() < Duration::from_secs(3)
                        && self.gate.enabled
                        && !self.gate.invalid
                        && !self.gate.dirty
                        && !self.trigger_recording
                        && self.recording.is_none()
                        && self.engine.allows_global_press(at)
                        && self.preferences.triggers.contains(&trigger)
                    {
                        if let Some(profile) = self
                            .config
                            .profiles
                            .iter()
                            .find(|p| p.name == trigger.profile)
                        {
                            if let Some(key) = profile
                                .keys_at(&trigger.page)
                                .and_then(|keys| keys.get(trigger.key))
                            {
                                let mut key = key.clone();
                                key.runtime_id = Some(crate::engine::identity(
                                    &trigger.profile,
                                    &trigger.page,
                                    trigger.key,
                                ));
                                self.log(trf(
                                    "Déclencheur : {trigger} → touche {key}",
                                    &[
                                        ("trigger", &trigger.description()),
                                        ("key", &(trigger.key + 1)),
                                    ],
                                ));
                                let config = self.config.clone();
                                self.execute_key(key, false, false, &config);
                            }
                        }
                    }
                }
                Event::Hotkey(index, at) => {
                    if self.engine.allows_global_press(at)
                        && index < self.device_keys()
                        && index < self.applied.keys().len()
                        && at.elapsed() < Duration::from_millis(500)
                        && self.gate.enabled
                        && !self.trigger_recording
                        && self.recording.is_none()
                        && !self.gate.invalid
                        && !self.gate.dirty
                    {
                        let c = self.config.clone();
                        let mut key = c.keys()[index].clone();
                        key.runtime_id = Some(crate::engine::identity(
                            &c.profiles[c.active].name,
                            &c.page,
                            index,
                        ));
                        self.execute_key(key, false, false, &c);
                    }
                }
                Event::HardwareTestPress(raw, index) => {
                    let decoded = self.input_name(index);
                    let expected = self.hardware_test.as_ref().and_then(|test| test.expected());
                    let expected = expected.map_or("—".into(), |index| self.input_name(index));
                    if let Some(test) = &mut self.hardware_test {
                        test.press(&raw, index);
                        let finished = test.next == test.keys;
                        self.log(trf(
                            "Test : brut [{raw}] ; décodé {decoded} ; attendu {expected}",
                            &[
                                ("raw", &raw),
                                ("decoded", &decoded),
                                ("expected", &expected),
                            ],
                        ));
                        if finished {
                            let _ = self.device.send(Command::TestBrightness);
                        }
                    }
                }
                Event::HardwareTestStatus(message) => {
                    if let Some(test) = &mut self.hardware_test {
                        if message.starts_with("Images numérotées") {
                            test.image = message.clone();
                        }
                        if message.starts_with("Luminosité")
                            || message.starts_with("ÉCHEC luminosité")
                        {
                            test.brightness = message.clone();
                        }
                        if message.starts_with("ÉCHEC")
                            || message.starts_with("Images numérotées : ÉCHEC")
                            || message.starts_with("Test arrêté")
                            || (message.contains("100 %") && test.next == test.keys)
                        {
                            test.active = false;
                            self.gate.enabled = self.hardware_test_prior_enabled;
                            let _ = self.device.send(Command::TestStop);
                        }
                    }
                    self.log(trf(
                        "Assistant périphérique : {message}",
                        &[("message", &message)],
                    ));
                }
                Event::DeviceModel {
                    name,
                    keys,
                    rows,
                    cols,
                    experimental,
                } => {
                    if let Some(grid) =
                        DeviceGrid::new(name.clone(), keys, rows, cols, experimental)
                    {
                        let count = grid.inputs;
                        crate::model::extend_for_device(&mut self.config, count);
                        crate::model::extend_for_device(&mut self.applied, count);
                        self.selected = self.selected.min(count - 1);
                        if let Some(plugins) = &self.plugins {
                            plugins.device(crate::plugin_runtime::Device::from_grid(
                                grid.name.clone(),
                                grid.cols,
                                grid.rows,
                            ));
                        }
                        self.device_model = Some(grid);
                        // Un périphérique réel est annoncé : le prochain « non connecté »
                        // doit ré-annoncer le périphérique virtuel.
                        self.virtual_announced = false;
                        self.sync_state_display();
                    } else {
                        self.fail(trf(
                            "Grille HID invalide : {name}, {keys} touches ({rows} × {cols})",
                            &[
                                ("name", &name),
                                ("keys", &keys),
                                ("rows", &rows),
                                ("cols", &cols),
                            ],
                        ));
                    }
                    self.log(trf("Modèle HID détecté : {name} · {keys} touches ({rows} × {cols}){verification}",
                        &[("name", &name), ("keys", &keys), ("rows", &rows), ("cols", &cols), ("verification", &if experimental { tr(" · EXPÉRIMENTAL, non vérifié sur matériel") } else { tr(" · vérifié") })]));
                }
                Event::Device(connected, message) => {
                    if self.status != message {
                        self.log(message.clone());
                    }
                    self.status = message;
                    // Sans périphérique, « En attente » revient toutes les ~3 s :
                    // le nettoyage et l'arrêt du moteur ne valent qu'à la transition
                    // connecté → déconnecté, sinon une macro en attente d'ACK est annulée.
                    if connected {
                        self.gate.connected = true;
                        self.virtual_announced = false;
                    } else {
                        let was_connected = self.gate.connected;
                        // Effets idempotents du premier événement non connecté (une fois).
                        if was_connected || !self.virtual_announced {
                            self.virtual_announced = true;
                            self.device_model = None;
                            self.show_preview_deck();
                        }
                        // Nettoyage destructif + arrêt du moteur : seulement à la vraie
                        // transition connecté → déconnecté.
                        if was_connected {
                            self.cleanup_device_disconnect();
                        }
                    }
                }
                Event::Applied(revision) => {
                    if self.gate.applied(revision) {
                        self.volume_changed_since_apply.clear();
                        self.plugin_generation = self.plugin_generation.wrapping_add(1);
                        self.cancel_app_holds();
                        self.long_press.clear();
                        let mut nav_slide = None;
                        let pop_requested = self.pending_pop_generation == Some(revision);
                        if pop_requested {
                            self.pending_pop_generation = None;
                        }
                        if let Some((r, c)) = self.pending.take() {
                            if r == revision {
                                if self.applied.active != c.active
                                    || self.applied.page != c.page
                                    || self.applied.profiles[self.applied.active].name
                                        != c.profiles[c.active].name
                                {
                                    self.cancel_audio_gifs();
                                }
                                if (self.applied.active != c.active
                                    || self.applied.page != c.page
                                    || self.applied.profiles[self.applied.active].name
                                        != c.profiles[c.active].name)
                                    && self.folder_overlay.is_none()
                                    && self.applied.d6_animations
                                    && !self.preferences.reduce_motion
                                {
                                    nav_slide =
                                        Some((self.nav_faces(), nav_forward(&self.applied, &c)));
                                }
                                self.applied = c;
                                self.plugin_states.retain(&self.applied);
                                if let Some(plugins) = &mut self.plugins {
                                    plugins.sync(&self.applied);
                                }
                                if self.sleep.sleeping {
                                    let _ = self
                                        .device
                                        .send(Command::Brightness(self.config.sleep_brightness));
                                }
                            }
                        }
                        if let Some((from, forward)) = nav_slide {
                            self.send_nav_slide(from, forward);
                        } else if pop_requested {
                            use std::sync::atomic::Ordering;
                            let generation = self
                                .page_generation
                                .fetch_add(1, Ordering::AcqRel)
                                .wrapping_add(1);
                            let _ = self.device.send(Command::PageCancel(generation));
                            let _ = self.device.send(Command::PageAbort(generation));
                            self.repaint_after_page_abort();
                        }
                        // An audio notification may have arrived while an apply was
                        // pending. Correct its face after the HID generation completes.
                        self.refresh_audio_faces(None);
                        // Core Audio and process snapshots belong on an MTA worker, never
                        // on the STA UI thread. Discard replies from superseded applies.
                        let keys: Vec<_> = (0..self.device_keys().min(self.applied.keys().len()))
                            .filter_map(|index| {
                                let key = &self.applied.keys()[index];
                                Self::volume_icon(key)
                                    .map(|_| (self.face_id(index), key.steps.clone()))
                            })
                            .collect();
                        if !keys.is_empty() {
                            let events = self.hold_events.clone();
                            std::thread::spawn(move || {
                                for (key, steps) in keys {
                                    let state = match steps.as_slice() {
                                        [Step::DeviceVolume { input, device, .. }] => {
                                            crate::audio::read_state(device, *input)
                                        }
                                        [Step::AppVolume {
                                            target,
                                            include_children,
                                            ..
                                        }] => crate::app_audio::capture(target, *include_children)
                                            .ok()
                                            .and_then(|selected| {
                                                crate::app_audio::read_state(&selected)
                                            }),
                                        _ => None,
                                    };
                                    if let Some((level, muted)) = state {
                                        if events
                                            .send(Event::InitialVolume {
                                                revision,
                                                key,
                                                level: level * 100.0,
                                                muted,
                                            })
                                            .is_err()
                                        {
                                            break;
                                        }
                                    }
                                }
                            });
                        }
                        // A full HID apply overwrites every runtime face; replay even when
                        // there was no pending UI edit (USB reconnect / wake / profile refresh).
                        for index in 0..self.device_keys() {
                            if self.state_values[index].is_some()
                                || self.plugin_face(index).is_some()
                                || self.applied.keys().get(index).is_some_and(|k| {
                                    k.plugin_state.is_some()
                                        || k.state_display.as_ref().is_some_and(|s| s.toggle)
                                })
                            {
                                self.send_state_face(index);
                            }
                        }
                        if self.folder_overlay.is_some() {
                            self.draw_folder_overlay(self.nav_faces());
                        }
                        self.start_boot();
                        self.log(trf(
                            "{device} synchronisé. Les touches suivent le mode affiché en haut.",
                            &[("device", &self.device_name())],
                        ));
                    }
                }
                Event::Key(index, at) => {
                    if index >= self.device_keys()
                        || index >= self.applied.keys().len()
                        || index >= self.physical_down.len()
                    {
                        continue;
                    }
                    let already_down = self.physical_down[index];
                    if crate::boot_anim::should_cancel_on_press(self.boot_active, already_down) {
                        self.cancel_boot();
                    }
                    if already_down {
                        continue;
                    }
                    self.physical_down[index] = true;
                    self.plugin_presses[index] = None;
                    if self.folder_overlay.is_some() {
                        self.folder_keys_down[index] = true;
                        self.press_folder_overlay(index);
                        continue;
                    }
                    if self.hardware_test.as_ref().is_some_and(|t| t.active) {
                        continue;
                    }
                    let wake = self.sleep.press(Instant::now());
                    if wake {
                        self.wake_display();
                        self.cancel_app_holds();
                        self.long_press.clear();
                        continue;
                    }
                    self.last_key = Some((index, Instant::now()));
                    match if self.trigger_recording {
                        Decision::Blocked(tr("Enregistrement du raccourci en cours"))
                    } else {
                        self.gate.decision_for_age(at.elapsed())
                    } {
                        Decision::Inspect => {
                            self.selected = index;
                            self.log(trf(
                                "Diagnostic : touche {key} reçue, aucune action exécutée.",
                                &[("key", &format!("{:02}", index + 1))],
                            ));
                        }
                        Decision::Blocked(reason) => self.log(trf(
                            "Touche {key} : {reason}",
                            &[("key", &format!("{:02}", index + 1)), ("reason", &reason)],
                        )),
                        Decision::Execute => {
                            if ha_brightness_switch(&self.applied.keys()[index]) {
                                // Same short-tap-to-reverse / hold-to-adjust gate as app volume.
                                // Do not dispatch keyDown on a tap: that would change the light.
                                self.switch_presses.insert(index, at);
                                continue;
                            }
                            if self.applied.keys()[index].plugin.is_some() {
                                if let Some(plugins) = &self.plugins {
                                    if let Some(visible) = plugins
                                        .visible()
                                        .values()
                                        .find(|v| v.index == index)
                                        .cloned()
                                    {
                                        plugins.key(index, true);
                                        self.plugin_presses[index] =
                                            Some((self.plugin_generation, visible));
                                    }
                                }
                            }
                            if self.applied.keys()[index].switch_direction_up.is_some()
                                && crate::model::single_key_direction(&self.applied.keys()[index])
                                    .is_some()
                                && (matches!(
                                    self.applied.keys()[index].steps.as_slice(),
                                    [Step::D6Brightness { .. }]
                                ) || matches!(
                                    self.applied.keys()[index].steps.as_slice(),
                                    [Step::AppVolume {
                                        hold_accelerate: true,
                                        step: 1,
                                        ..
                                    } | Step::DeviceVolume {
                                        hold_accelerate: true,
                                        step: 1,
                                        ..
                                    }]
                                ))
                            {
                                self.switch_presses.insert(index, at);
                                continue;
                            }
                            let has_long = !self.applied.keys()[index].long_steps.is_empty();
                            if self.long_press.press(index, at, has_long) {
                                self.execute_physical(index, false);
                            } else if has_long {
                                self.send_ring_effect(
                                    index,
                                    crate::key_anim::Effect::LongPress,
                                    self.applied.long_press_ms as f32,
                                );
                            }
                        }
                    }
                }
                Event::KeyRelease(index, at) => {
                    if index >= self.physical_down.len() || !self.physical_down[index] {
                        continue;
                    }
                    self.physical_down[index] = false;
                    if std::mem::take(&mut self.folder_keys_down[index])
                        || self.folder_overlay.is_some()
                    {
                        self.plugin_presses[index] = None;
                        self.long_press.clear();
                        continue;
                    }
                    if let Some(pressed) = self.switch_presses.remove(&index) {
                        if self.gate.decision() == Decision::Execute
                            && index < self.applied.keys().len()
                        {
                            match crate::volume_hold::switch_release(
                                at.saturating_duration_since(pressed),
                            ) {
                                crate::volume_hold::SwitchRelease::Reverse => {
                                    if ha_brightness_switch(&self.applied.keys()[index]) {
                                        self.plugin_presses[index] = None;
                                    }
                                    if reverse_single_key(
                                        &mut self.config,
                                        &mut self.applied,
                                        index,
                                    ) {
                                        match store::save_light(&self.path, &self.config) {
                                            Ok(())
                                                if ha_brightness_switch(
                                                    &self.applied.keys()[index],
                                                ) =>
                                            {
                                                if self.plugin_face(index).is_some() {
                                                    self.send_plugin_face(index);
                                                } else {
                                                    self.send_applied_face(index);
                                                }
                                            }
                                            Ok(()) => self.send_applied_face(index),
                                            Err(e) => {
                                                reverse_single_key(
                                                    &mut self.config,
                                                    &mut self.applied,
                                                    index,
                                                );
                                                self.fail(trf(
                                                    "Sauvegarde impossible : {error}",
                                                    &[("error", &e.to_string())],
                                                ));
                                            }
                                        }
                                    }
                                }
                                crate::volume_hold::SwitchRelease::Adjust => {
                                    if ha_brightness_switch(&self.applied.keys()[index]) {
                                        self.start_ha_brightness_hold(index);
                                        if let Some(plugins) = &self.plugins {
                                            plugins.key(index, false);
                                        }
                                        self.plugin_presses[index] = None;
                                    } else {
                                        self.execute_physical(index, false);
                                        if let Some(hold) = self.app_holds.remove(&index) {
                                            hold.release();
                                        }
                                        self.brightness_holds.remove(&index);
                                    }
                                }
                            }
                        }
                        continue;
                    }
                    if let Some(hold) = self.app_holds.remove(&index) {
                        hold.release();
                    }
                    self.brightness_holds.remove(&index);
                    let plugin_press = self.plugin_presses[index].take();
                    if self.hardware_test.as_ref().is_some_and(|t| t.active) {
                        continue;
                    }
                    if index < self.device_keys() && index < self.applied.keys().len() {
                        if self.gate.decision() == Decision::Execute {
                            if let (Some((generation, pressed)), Some(plugins)) =
                                (plugin_press, &self.plugins)
                            {
                                if generation == self.plugin_generation
                                    && plugins.visible().get(&pressed.context).is_some_and(|now| {
                                        now.index == index
                                            && now.plugin == pressed.plugin
                                            && now.action == pressed.action
                                    })
                                {
                                    plugins.key(index, false);
                                }
                            }
                        }
                        if !self.applied.keys()[index].long_steps.is_empty() {
                            self.send_ring_effect(
                                index,
                                crate::key_anim::Effect::LongPressEnd,
                                1.0,
                            );
                        }
                        if let Some(long) =
                            self.long_press
                                .release(index, at, self.applied.long_press_ms)
                        {
                            self.execute_physical(index, long);
                        }
                    }
                }
                Event::Navigate(step) => {
                    self.navigate(step);
                }
                Event::Profile(name) => {
                    if let Some(index) = self.config.profiles.iter().position(|p| p.name == name) {
                        self.select_profile(index);
                    }
                }
            }
        }
    }
    fn navigate(&mut self, step: Step) {
        match self.config.navigate(&step) {
            Ok(()) => {
                self.close_folder_overlay();
                self.cancel_app_holds();
                self.last_field = None;
                self.selected = 0;
                self.save();
            }
            Err(e) => self.fail(trf("Navigation impossible : {error}", &[("error", &e)])),
        }
    }
    fn create_page(&mut self, folder: bool) {
        if self.config.profiles[self.config.active].pages.len() >= 128 {
            self.fail(tr("128 pages et dossiers maximum par profil.").into());
            return;
        }
        let id = format!(
            "page-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let prefix = if folder { "Dossier" } else { "Page" };
        let mut number = if folder { 1 } else { 2 };
        while self.config.profiles[self.config.active]
            .pages
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&format!("{prefix} {number}")))
        {
            number += 1;
        }
        let name = format!("{prefix} {number}");
        let mut page = crate::model::Page::new(id.clone(), name.clone(), folder);
        let count = self.config.keys().len().max(page.keys.len());
        page.keys.resize_with(count, Key::default);
        // Les deux dernières touches de la grille ; un pédalier garde ses trois touches libres.
        let keys = self.grid().keys;
        if !folder && keys >= 6 {
            for (index, step, label) in [
                (keys - 2, Step::PagePrevious, "Page précédente"),
                (keys - 1, Step::PageNext, "Page suivante"),
            ] {
                page.keys[index] = Key {
                    label: label.into(),
                    color: [137, 165, 218],
                    steps: vec![step],
                    ..Key::default()
                };
                if self
                    .config
                    .keys()
                    .get(index)
                    .is_some_and(|key| key.steps.is_empty())
                {
                    self.config.keys_mut()[index] = page.keys[index].clone();
                }
            }
        }
        self.config.profiles[self.config.active].pages.push(page);
        if folder {
            self.assign(
                DragItem::Bind(Key {
                    label: name.into(),
                    color: [230, 175, 74],
                    steps: vec![Step::Folder { id: id.clone() }],
                    ..Key::default()
                }),
                self.selected,
            );
        } else {
            self.config.page = id;
            self.config.trail.clear();
            self.selected = 0;
            self.edited();
        }
    }
    fn remove_page(&mut self, id: &str) {
        let profile = &mut self.config.profiles[self.config.active];
        profile.pages.retain(|p| p.id != id);
        for keys in
            std::iter::once(&mut profile.keys).chain(profile.pages.iter_mut().map(|p| &mut p.keys))
        {
            for key in keys {
                if key
                    .steps
                    .iter()
                    .any(|s| matches!(s,Step::Page{id:target}|Step::Folder{id:target}if target==id))
                {
                    *key = Key::default();
                }
            }
        }
        if self.config.page == id {
            self.config.reset_navigation();
        } else {
            self.config.trail.retain(|p| p != id);
        }
        self.edited();
        self.log(tr("Page supprimée et touches de navigation correspondantes retirées.").into());
    }
    fn record_events(&mut self, ctx: &egui::Context) {
        let Some((profile, page, key, step, enabled)) = self.recording.clone() else {
            return;
        };
        if !ctx.input(|i| i.focused) {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        if let Some(result) = crate::recorder::combination(&events) {
            ctx.input_mut(|i| i.events.clear());
            match result {
                Ok(text) => {
                    if let Some(Step::Hotkey { keys }) = self
                        .config
                        .profiles
                        .get_mut(profile)
                        .and_then(|p| p.keys_at_mut(&page))
                        .and_then(|keys| keys.get_mut(key))
                        .and_then(|key| extras::step_mut(&mut key.steps, &step))
                    {
                        *keys = text.clone();
                        self.edited();
                        self.log(trf("Raccourci enregistré : {text}", &[("text", &text)]));
                    }
                    self.recording = None;
                    self.gate.enabled = enabled;
                    self.refresh_hotkeys();
                }
                Err(e) => self.recording_error = e,
            }
        }
    }
    fn select_profile(&mut self, index: usize) {
        self.base_profile = index;
        self.auto_active = false;
        if index != self.config.active {
            self.close_folder_overlay();
            self.cancel_app_holds();
            self.last_field = None;
            self.engine.stop();
            self.config.active = index;
            self.config.reset_navigation();
            self.selected = 0;
            self.save();
        }
    }
    fn update_auto_profile(&mut self) {
        if self.engine.running.load(Ordering::SeqCst) {
            return;
        }
        let target = choose_profile(&self.config, self.foreground.as_deref(), self.base_profile);
        self.auto_active = self.config.auto_profile && target != self.base_profile;
        if target != self.config.active {
            self.close_folder_overlay();
            self.cancel_app_holds();
            self.last_field = None;
            self.config.active = target;
            self.config.reset_navigation();
            self.selected = 0;
            self.save();
        }
    }
    fn wake_display(&mut self) {
        if self.wanted && self.gate.connected {
            let _ = self
                .device
                .send(Command::Brightness(self.config.brightness));
        }
    }
    fn housekeeping(&mut self) {
        self.update_auto_profile();
        if self.wanted
            && self.gate.connected
            && self.sleep.due(Instant::now(), self.config.sleep_after_min)
        {
            let _ = self
                .device
                .send(Command::Brightness(self.config.sleep_brightness));
        }
    }
    fn add_profile(&mut self, duplicate: bool) {
        let mut n = self.config.profiles.len() + 1;
        while self
            .config
            .profiles
            .iter()
            .any(|p| p.name == format!("Profil {n}"))
        {
            n += 1;
        }
        let mut p = if duplicate {
            self.config.profiles[self.config.active].clone()
        } else {
            Profile::new(String::new())
        };
        p.name = format!("Profil {n}");
        self.config.profiles.push(p);
        self.config.active = self.config.profiles.len() - 1;
        self.base_profile = self.config.active;
        self.auto_active = false;
        self.config.reset_navigation();
        self.selected = 0;
        self.edited();
    }
    /// Ajoute (ou réinitialise) le profil de démonstration, sans toucher aux autres profils.
    pub(super) fn add_demo_profile(&mut self) {
        let dir = self.path.parent().unwrap().join("assets").join("demo");
        let profile = match crate::demo_profile::write_media(&dir) {
            Ok((photo, animation)) => crate::demo_profile::profile(&photo, &animation),
            Err(e) => {
                self.fail(trf(
                    "Profil de démonstration non créé : {error}",
                    &[("error", &e)],
                ));
                return;
            }
        };
        let index = match self
            .config
            .profiles
            .iter()
            .position(|p| p.name == crate::demo_profile::NAME)
        {
            Some(i) => {
                self.config.profiles[i] = profile;
                i
            }
            None if self.config.profiles.len() < 64 => {
                self.config.profiles.push(profile);
                self.config.profiles.len() - 1
            }
            None => {
                self.fail(
                    tr("64 profils au maximum : supprime un profil pour ajouter la démonstration.")
                        .into(),
                );
                return;
            }
        };
        self.config.active = index;
        self.base_profile = index;
        self.auto_active = false;
        self.config.reset_navigation();
        self.selected = 0;
        self.edited();
    }
    fn start_dialog(&mut self, task: impl FnOnce() -> Option<DialogEffect> + Send + 'static) {
        if self.dialog_pending {
            return;
        }
        self.dialog_pending = true;
        let tx = self.dialog_tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(task());
        });
    }
    fn dialog_results(&mut self) {
        while let Ok(result) = self.dialog_rx.try_recv() {
            self.dialog_pending = false;
            if let Some(effect) = result {
                effect(self);
            }
        }
    }
    fn import(&mut self) {
        self.stop_macros_and_pause();
        self.start_dialog(|| {
            let path = rfd::FileDialog::new()
                .add_filter(
                    tr("Configuration NovyDeck ou sauvegarde Stream Deck"),
                    &[
                        "json",
                        "bak",
                        "StreamDeckProfilesBackup",
                        "streamdeckprofilesbackup",
                        "streamDeckProfile",
                        "streamdeckprofile",
                    ],
                )
                .add_filter(tr("Configuration NovyDeck (*.json, *.bak)"), &["json", "bak"])
                .add_filter(
                    tr("Sauvegarde Stream Deck (*.StreamDeckProfilesBackup)"),
                    &["StreamDeckProfilesBackup", "streamdeckprofilesbackup"],
                )
                .add_filter(
                    tr("Profil Stream Deck (*.streamDeckProfile)"),
                    &["streamDeckProfile", "streamdeckprofile"],
                )
                .pick_file()?;
            let is_streamdeck = path
                .extension()
                .map(|ext| {
                    let s = ext.to_string_lossy().to_ascii_lowercase();
                    s.contains("streamdeck")
                })
                .unwrap_or(false);
            if is_streamdeck {
                let result = crate::elgato::load_all(&path);
                return Some(Box::new(move |app| match result {
                    Ok(reports) => app.import_reports = reports,
                    Err(e) => app.fail(trf("Import Stream Deck impossible : {error}", &[("error", &e)])),
                }));
            }
            let loaded = store::load(&path);
            Some(Box::new(move |app| match loaded {
                Ok(mut c) => {
                    let stripped = std::mem::take(&mut c.secrets_stripped);
                    app.config = c;
                    app.base_profile = app.config.active;
                    app.auto_active = false;
                    app.selected = 0;
                    app.gate.invalid = false;
                    app.edited();
                    app.log(tr("Profils importés. Les touches restent en pause jusqu'à leur réactivation.").into());
                    if stripped { app.log(tr("Export sans secrets : réglages de plugin et mot de passe OBS à refaire.").into()); }
                }
                Err(e) => {
                    if let Ok(reports) = crate::elgato::load_all(&path) {
                        app.import_reports = reports;
                    } else {
                        app.fail(trf("Import impossible : {error}", &[("error", &e)]));
                    }
                }
            }))
        });
    }
    fn export(&mut self) {
        self.stop_macros_and_pause();
        // S-07 : « Exporter sans secrets » (coché par défaut) retire le mot de passe OBS et les réglages de plugin.
        let config = if self.export_without_secrets {
            self.config.without_secrets()
        } else {
            self.config.clone()
        };
        self.start_dialog(move || {
            let path = rfd::FileDialog::new()
                .set_file_name("deckforge-profils.json")
                .add_filter("JSON", &["json"])
                .save_file()?;
            let result = store::save(&path, &config);
            Some(Box::new(move |app| match result {
                Ok(()) => {
                    app.log(tr("Profils exportés. Réactive les touches quand tu es prêt.").into())
                }
                Err(e) => app.fail(trf("Export impossible : {error}", &[("error", &e)])),
            }))
        });
    }
    fn assistant_events(&mut self) {
        if self
            .http_child
            .as_mut()
            .is_some_and(|child| child.try_wait().ok().flatten().is_some())
        {
            self.http_child = None;
            self.fail(
                tr("Mode HTTP arrêté. Vérifie que le port local 9846 est disponible.").into(),
            );
        }
        loop {
            let call = match self
                .assistant
                .as_ref()
                .and_then(|s| s.requests.try_recv().ok())
            {
                Some(c) => c,
                None => break,
            };
            let result = if !self.assistant.as_ref().is_some_and(|s| s.enabled()) {
                Err("Assistant IA est désactivé".into())
            } else if let Some(cached) = self.assistant_cache.get(&call.id) {
                cached.clone()
            } else {
                let result = self.assistant_call(&call.name, &call.arguments);
                if self.assistant_cache.len() >= 128 {
                    self.assistant_cache.clear();
                }
                self.assistant_cache.insert(call.id.clone(), result.clone());
                result
            };
            let _ = call
                .reply
                .send(result.map(|v| crate::mcp_protocol::redact_json(&v)));
        }
    }
    fn assistant_call(
        &mut self,
        name: &str,
        args: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        use serde_json::json;
        let tools = crate::mcp_protocol::tools();
        if matches!(
            name,
            "deckforge_configure_key" | "deckforge_simulate_macro" | "deckforge_request_run"
        ) {
            let key = args["key"].as_u64().ok_or("Numéro de touche requis")?;
            if key == 0 || key > self.device_keys() as u64 {
                return Err(format!(
                    "Touche hors grille : 1 à {} pour le modèle actif",
                    self.device_keys()
                ));
            }
        }
        let schema = tools["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .ok_or("Outil inconnu")?;
        let map = args
            .as_object()
            .ok_or("Les arguments doivent être un objet JSON")?;
        let allowed = schema["inputSchema"]["properties"].as_object().unwrap();
        if map.keys().any(|k| !allowed.contains_key(k)) {
            return Err("Argument non pris en charge".into());
        }
        if let Some(required) = schema["inputSchema"]["required"].as_array() {
            if required
                .iter()
                .any(|r| !map.contains_key(r.as_str().unwrap()))
            {
                return Err("Argument requis manquant".into());
            }
        }
        self.log(trf("Assistant IA : {name}", &[("name", &name)]));
        match name {
            "deckforge_get_icons" => {
                let query = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(30);
                if !(1..=50).contains(&limit) || query.len() > 128 {
                    return Err("Recherche invalide : 1 à 50 icônes, 128 caractères maximum".into());
                }
                if self.available_icons.is_empty() {
                    self.available_icons =
                        crate::assets::scan(&[self.path.parent().unwrap().join("assets")]);
                }
                let icons = self
                    .available_icons
                    .iter()
                    .filter(|i| crate::assets::builtin_pack::matches_icon(i, &query))
                    .take(limit as usize)
                    .map(|i| json!({"name":i.name,"pack":i.pack,"path":i.path}))
                    .collect::<Vec<_>>();
                Ok(
                    json!({"icons":icons,"audio_defaults":crate::audio::BUILTIN_ICONS.iter().map(|(id,name,_)|json!({"id":id,"name":name})).collect::<Vec<_>>(),"usage":"For audio_switch set first_icon and second_icon to a returned path or builtin id; an empty icon selects the default headphones/speakers. Propose the binding with deckforge_configure_key."}),
                )
            }
            "deckforge_get_state" => {
                let scope = (self.config.active, self.config.page.clone(), self.selected);
                let pending_request =
                    workshop_chat_ui::mcp_request(&mut self.workshop_chat, &scope);
                let mut state = json!({"connected":self.gate.connected,"physical_keys":format!("{:?}",self.gate.decision()),"current_profile":self.config.profiles[self.config.active].name,"current_page":self.config.page,"trail":self.config.trail,"profiles":self.config.profiles.iter().map(|p|json!({"name":p.name,"pages":p.pages.iter().map(|page|json!({"id":page.id,"name":page.name,"folder":page.folder})).collect::<Vec<_>>(),"keys":p.keys.iter().enumerate().map(|(i,k)|json!({"key":i+1,"label":k.label,"steps":k.steps.len()})).collect::<Vec<_>>()})).collect::<Vec<_>>(),"pending_proposals":self.proposals.pending.len(),"configuration_invalid":self.gate.invalid});
                if let Some(request) = pending_request {
                    state["pending_request"] = request;
                }
                Ok(state)
            }
            "deckforge_get_audio_devices" => Ok(serde_json::to_value(&self.audio).unwrap()),
            "deckforge_get_profile" => {
                let name = args["profile"].as_str().ok_or("Nom de profil requis")?;
                let profile = self
                    .config
                    .profiles
                    .iter()
                    .find(|p| p.name == name)
                    .ok_or("Profil introuvable")?;
                let value =
                    crate::mcp_protocol::redact_json(&serde_json::to_value(profile).unwrap());
                if value.to_string().len() > crate::mcp_protocol::MAX_FRAME - 1024 {
                    return Err("Ce profil est trop volumineux pour le connecteur".into());
                }
                Ok(json!({"profile":value}))
            }
            "deckforge_create_profile"
            | "deckforge_create_page"
            | "deckforge_configure_key"
            | "deckforge_request_run" => {
                if self.gate.invalid {
                    return Err("Récupère d’abord la configuration dans NovyDeck".into());
                }
                let result = self.proposals.propose(name, args, &self.config);
                if result.is_ok() && self.workshop_chat.awaiting.take().is_some() {
                    self.workshop_chat.say(tr(
                        "Proposition de ton IA reçue. Vérifie-la dans la fenêtre de validation.",
                    ));
                }
                result
            }
            "deckforge_simulate_macro" => {
                let (p, page, k) = crate::assistant::position(&self.config, args)?;
                let c = self.config.clone();
                let key = c.profiles[p].keys_at(&page).unwrap()[k].clone();
                self.execute_key(key, true, false, &c);
                Ok(json!({"status":"simulation_requested","effects_on_pc":false}))
            }
            "deckforge_stop_macro" => {
                self.stop_macros_and_pause();
                Ok(json!({"status":"stop_requested","physical_keys_paused":true}))
            }
            "deckforge_proposal_status" => self.proposals.status(args),
            _ => Err("Outil inconnu".into()),
        }
    }
    fn start_http(&mut self) {
        use std::os::windows::process::CommandExt;
        if !self.assistant.as_ref().is_some_and(|s| s.enabled()) {
            self.fail(tr("Active d’abord Assistant IA.").into());
            return;
        }
        if self.http_child.is_some() {
            return;
        }
        match std::process::Command::new(self.path.with_file_name("novydeck-mcp.exe"))
            .args(["--http", "127.0.0.1:9846"])
            .creation_flags(0x08000000)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(child) => {
                self.http_child = Some(child);
                self.log(tr("Mode MCP HTTP local activé sur le port 9846.").into());
            }
            Err(e) => self.fail(trf("Mode HTTP indisponible : {error}", &[("error", &e)])),
        }
    }
    fn stop_http(&mut self) {
        if let Some(mut child) = self.http_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    fn connect_ai_window(&mut self, ctx: &egui::Context) {
        if !self.connect_window {
            return;
        }
        let mut open = true;
        theme::fixed_window(tr("Connecter une IA")).open(&mut open).default_width(530.0).resizable(true).vscroll(true).show(ctx,|ui|{
            ui.label(tr("Choisis ton application IA. NovyDeck n'écrit jamais de clé dans ses réglages."));
            let locations=crate::mcp_connect::Locations::system();
            let exe=crate::mcp_connect::connector(&self.path);
            for client in [crate::mcp_connect::Client::Desktop,crate::mcp_connect::Client::Code,crate::mcp_connect::Client::Codex,crate::mcp_connect::Client::Cursor] {
                egui::Frame::group(ui.style()).show(ui,|ui|{
                    ui.label(RichText::new(client.name()).strong().size(17.0));
                    let configured=locations.as_ref().is_ok_and(|loc|crate::mcp_connect::configured(client,loc));
                    ui.label(if configured {tr("Configuré sur ce PC")} else {tr("Pas encore configuré")});
                    ui.horizontal(|ui|{
                        if ui.add_enabled(exe.is_ok() && locations.is_ok(),egui::Button::new(tr("Configurer automatiquement"))).clicked() {
                            match if client==crate::mcp_connect::Client::Code {crate::mcp_connect::configure_code(locations.as_ref().unwrap(),exe.as_ref().unwrap(),false)} else {crate::mcp_connect::configure(client,locations.as_ref().unwrap(),exe.as_ref().unwrap(),false)}{Ok(msg)=>self.log(msg),Err(err)=>self.fail(err)}
                        }
                        if ui.add_enabled(configured,egui::Button::new(tr("Retirer"))).clicked() {
                            match if client==crate::mcp_connect::Client::Code {crate::mcp_connect::configure_code(locations.as_ref().unwrap(),&self.path,true)} else {crate::mcp_connect::configure(client,locations.as_ref().unwrap(),&self.path,true)}{Ok(msg)=>self.log(msg),Err(err)=>self.fail(err)}
                        }
                    });
                });ui.add_space(8.0);
            }
            if let Err(e)=&exe { ui.colored_label(Color32::DARK_RED,e); }
            egui::Frame::group(ui.style()).show(ui,|ui|{
                ui.label(RichText::new(tr("ChatGPT : Secure MCP Tunnel")).strong());
                ui.label(tr("1. Ouvre la documentation du tunnel. 2. Copie le chemin du connecteur stdio à fournir au tunnel. 3. Dans ChatGPT : Plugins, Ajouter un serveur MCP, puis Tunnel. Disponibilité à vérifier selon ton compte. Le port HTTP reste local."));
                if ui.button(tr("Ouvrir la page du tunnel")).clicked(){let _={ui.ctx().open_url(egui::OpenUrl::new_tab("https://developers.openai.com/api/docs/guides/secure-mcp-tunnels"));Ok::<(),String>(())};}
                if ui.button(tr("Copier la commande stdio")).clicked(){ui.ctx().copy_text(self.path.with_file_name("novydeck-mcp.exe").to_string_lossy().into_owned());}
            });
            if ui.button(tr("Autre client : copier le JSON standard")).clicked(){
                let config=serde_json::json!({"mcpServers":{"deckforge":{"command":self.path.with_file_name("novydeck-mcp.exe").to_string_lossy(),"args":[]}}});
                ui.ctx().copy_text(serde_json::to_string_pretty(&config).unwrap());
            }
            if ui.button(tr("Tester la connexion")).clicked(){
                let result=if !self.assistant.as_ref().is_some_and(|s|s.enabled()) {Err(tr("Assistant désactivé : active d'abord Autoriser les IA connectées").into())} else {crate::mcp_connect::test_connection(&self.path)};
                match result {Ok(msg)=>self.log(msg),Err(e)=>self.fail(e)}
            }
            ui.label(&self.notice);
        });
        self.connect_window = open;
    }
    fn assistant_window(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        if self.assistant_settings {
            let mut open = true;
            theme::fixed_window(tr("Assistant IA")).open(&mut open).collapsible(false).resizable(true).default_width(510.0).vscroll(true).max_height((ctx.screen_rect().height()-100.0).max(400.0)).show(ctx,|ui|{
            ui.horizontal(|ui| {
                for (i, (ico, label)) in [(Ico::Brain, tr("IA locale (sur ce PC)")), (Ico::Connection, tr("IA connectée (Claude, ChatGPT…)"))].into_iter().enumerate() {
                    if iconset::tab(ui, self.assistant_tab == i as u8, ico, RichText::new(label).size(15.0)).clicked() { self.assistant_tab = i as u8; }
                }
            });
            ui.separator();
            motion::fade(ui, "assistant_tab", self.assistant_tab, 0.15, self.animations());
            if self.assistant_tab == 0 {
                ui.label(RichText::new(tr("IA locale de l'assistant (facultative)")).size(18.0).strong());
                self.local_ai_settings(ui, &p);
                return;
            }
            ui.label(RichText::new(tr("Prépare tes macros avec ton IA connectée.")).size(18.0).strong());ui.add_space(6.0);
            let mut enabled=self.assistant.as_ref().is_some_and(|s|s.enabled());
            ui.horizontal(|ui|{if theme::toggle(ui,&mut enabled).changed(){if let Some(server)=&self.assistant{server.set_enabled(enabled);}if !enabled{self.stop_http();self.proposals.reject_all();self.assistant_cache.clear();self.workshop_chat.awaiting=None;}self.preferences.allow_connected_ai=enabled;self.save_preferences();self.log(if enabled{tr("Connecteur MCP activé.")}else{tr("Connecteur MCP désactivé.")}.into());}ui.label(RichText::new(if enabled{tr("IA connectée activée")}else{tr("IA connectée désactivée")}).strong());});
            ui.add_space(10.0);ui.label(tr("Ton assistant peut lire les profils et proposer des actions. Les changements et les exécutions réelles attendent toujours ta validation ici."));ui.add_space(8.0);
            ui.separator();ui.label(RichText::new(tr("Décris l’automatisation souhaitée")).strong());
            ui.add(egui::TextEdit::multiline(&mut self.assistant_request).desired_rows(3).desired_width(f32::INFINITY).hint_text(tr("Ex. : basculer entre mon casque et mes enceintes, avec une icône pour chaque état.")));
            ui.label(RichText::new(trf("Destination : {profile} · touche {key}", &[("profile", &self.config.profiles[self.config.active].name), ("key", &format!("{:02}", self.selected+1))])).small());
            if ui.add_enabled(!self.assistant_request.trim().is_empty(),egui::Button::new(tr("Copier la demande pour mon IA"))).clicked(){ui.ctx().copy_text(self.automation_prompt());self.log(tr("Demande copiée. Colle-la dans ton IA connectée au MCP NovyDeck.").into());}
            ui.label(RichText::new(tr("Ton IA doit être connectée au MCP. Elle proposera les blocs ici ; tu pourras les valider puis les modifier dans l’Atelier. Aucun modèle local ni appel d’IA n’est lancé par ce champ.")).small().color(p.muted));
            ui.separator();
            if self.assistant.is_none(){ui.colored_label(Color32::DARK_RED,tr("Le connecteur local n’a pas pu démarrer."));}
            ui.label(RichText::new(tr("Connexion locale MCP · Claude, Codex et clients compatibles stdio. Aucune clé d’IA à saisir dans NovyDeck.")).small().color(p.muted));
            if ui.button(tr("Connecter une IA")).clicked(){self.connect_window=true;}
            if ui.button(tr("Copier la configuration MCP")).clicked(){let exe=self.path.with_file_name("novydeck-mcp.exe");let config=serde_json::json!({"mcpServers":{"deckforge":{"command":exe.to_string_lossy(),"args":[]}}});ui.ctx().copy_text(serde_json::to_string_pretty(&config).unwrap());self.log(tr("Configuration MCP copiée.").into());}
            ui.label(RichText::new(tr("Le guide MCP fourni avec l’application détaille la connexion à ChatGPT et aux autres clients.")).small().color(p.muted));
            ui.add_space(14.0);ui.separator();ui.label(RichText::new(tr("ChatGPT web / clients HTTP")).strong());
            ui.label(RichText::new(tr("Le mode HTTP reste local au PC. Un tunnel ou un proxy compatible est nécessaire pour un service IA distant.")).small().color(p.muted));
            ui.horizontal(|ui|{if ui.add_enabled(enabled,egui::Button::new(if self.http_child.is_some(){tr("Arrêter HTTP")}else{tr("Démarrer HTTP")})).clicked(){if self.http_child.is_some(){self.stop_http();}else{self.start_http();}}if self.http_child.is_some()&&ui.button(tr("Copier l’adresse")).clicked(){ui.ctx().copy_text("http://127.0.0.1:9846/mcp".into());}});
            if self.http_child.is_some()&&ui.button(tr("Copier la clé HTTP")).clicked(){match std::fs::read_to_string(self.path.with_file_name("mcp-http-token.txt")){Ok(t)=>{ui.ctx().copy_text(t.trim().into());self.log(tr("Clé HTTP copiée. Utilise-la uniquement dans ton client MCP.").into());},Err(_)=>self.fail(tr("La clé n’est pas encore prête. Réessaie dans un instant.").into())}}
        });
            self.assistant_settings = open;
        }
        self.connect_ai_window(ctx);
        let mut decision = None;
        if let Some(p) = self.proposals.pending.front() {
            theme::fixed_window(tr("Proposition de ton assistant")).id(egui::Id::new("ai_review")).collapsible(false).resizable(true).default_width(570.0).show(ctx,|ui|{
                theme::pill(ui,tr("VALIDATION NÉCESSAIRE"),accent());ui.add_space(8.0);ui.label(RichText::new(&p.title).size(18.0).strong());
                ui.label(RichText::new(tr("Aucun changement ni lancement n’a encore eu lieu. Vérifie les actions avant de continuer.")).color(theme::palette(ctx).muted));
                egui::ScrollArea::vertical().max_height(360.0).show(ui,|ui|{ui.label(&p.details);});ui.add_space(12.0);
                ui.horizontal(|ui|{if ui.button(tr("Refuser")).clicked(){decision=Some(false);}if ui.add(theme::primary(RichText::new(tr("Valider cette proposition")).color(Color32::WHITE))).clicked(){decision=Some(true);}});
            });
        }
        if let Some(accept) = decision {
            self.workshop_chat.awaiting = None;
            match self.proposals.decide(accept, &self.config) {
                Ok(Some(crate::assistant::Change::Config(c))) => {
                    self.engine.stop();
                    self.config = c;
                    self.selected = 0;
                    self.edited();
                    self.log(
                        tr("Proposition appliquée. Sauvegarde et synchronisation en cours.").into(),
                    );
                }
                Ok(Some(crate::assistant::Change::Run(key))) => {
                    let c = self.config.clone();
                    self.execute_key(key, false, true, &c);
                }
                Ok(None) => self.log(tr("Proposition refusée.").into()),
                Err(e) => self.fail(e),
            }
        }
    }
    fn screenshot(&mut self, ctx: &egui::Context) {
        if !self.smoke {
            return;
        }
        if !self.capturing
            && self.frames >= 20
            && (!self.wanted || self.gate.connected || self.frames >= 100)
        {
            self.capturing = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        if let Some(img) = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        }) {
            let bytes = img
                .pixels
                .iter()
                .flat_map(|p| p.to_array())
                .collect::<Vec<_>>();
            let name = if std::env::args().any(|a| a == "--small") {
                "preview-small.png"
            } else {
                "preview.png"
            };
            let _ = image::save_buffer(
                self.path.with_file_name(name),
                &bytes,
                img.size[0] as u32,
                img.size[1] as u32,
                image::ExtendedColorType::Rgba8,
            );
            let report = serde_json::json!({"rendered":true,"connected":self.gate.connected,"physical_keys":format!("{:?}",self.gate.decision()),"version":env!("CARGO_PKG_VERSION"),"dark":self.preferences.dark,"catalog_binds":catalog::presets().len(),"image_size":img.size,"assistant_enabled":self.assistant.as_ref().is_some_and(|s|s.enabled())});
            let _ = std::fs::write(
                self.path.with_file_name("ui-smoke.json"),
                serde_json::to_vec_pretty(&report).unwrap(),
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.frames > 140 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    fn sidebar(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        let compact = ctx.screen_rect().width() < 1150.0;
        let width = if compact { 100.0 } else { 200.0 };
        egui::SidePanel::left("navigation")
            .exact_width(width)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .stroke(egui::Stroke::NONE)
                    .inner_margin(egui::Margin::symmetric(if compact { 6 } else { 12 }, 12)),
            )
            .show(ctx, |ui| {
                let footer_h = if compact { 54.0 } else { 64.0 };
                let scroll_max = (ui.available_height() - footer_h - 8.0).max(80.0);
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .max_height(scroll_max)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if !compact {
                                theme::overline(ui, tr("PROFILS"));
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.menu_button("•••", |ui| {
                                        if ui
                                            .add_enabled(
                                                self.config.profiles.len() < 64,
                                                egui::Button::new(tr("Nouveau profil")),
                                            )
                                            .clicked()
                                        {
                                            self.add_profile(false);
                                            ui.close_menu();
                                        }
                                        if ui.button(tr("Renommer / dupliquer")).clicked() {
                                            self.rename = true;
                                            ui.close_menu();
                                        }
                                        if ui.button(tr("Applications associées")).clicked() {
                                            self.show_apps = true;
                                            ui.close_menu();
                                        }
                                        if ui.button(tr("Profil de démonstration (15 touches)"))
                                            .on_hover_text(tr("Ajoute ou réinitialise « NovyDeck Demo / README ». Tes autres profils ne sont pas modifiés."))
                                            .clicked()
                                        {
                                            self.add_demo_profile();
                                            ui.close_menu();
                                        }
                                    });
                                    if ui
                                        .add_enabled(
                                            self.config.profiles.len() < 64,
                                            egui::Button::new("+").small(),
                                        )
                                        .on_hover_text(tr("Nouveau profil"))
                                        .clicked()
                                    {
                                        self.add_profile(false);
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        let mut next_profile = None;
                        for (i, profile) in self.config.profiles.iter().enumerate() {
                            let selected = i == self.config.active;
                            let (r, response) = theme::list_row(ui, 34.0, selected, egui::Sense::click());
                            let icon_color = if selected { accent() } else { p.muted };
                            let text_color = if selected { p.ink } else { p.muted };
                            let icon_pos = if compact {
                                r.center()
                            } else {
                                r.left_center() + Vec2::new(16.0, 0.0)
                            };
                            let _ = icon_color;
                            iconset::paint(ui.painter(), icon_pos, 18.0, Ico::Profile, Family::Accent, if selected { 1.0 } else { 0.6 }, 15);
                            if !compact {
                                let mut job = egui::text::LayoutJob::simple_singleline(
                                    profile.name.clone(),
                                    egui::FontId::proportional(13.0),
                                    text_color,
                                );
                                job.wrap.max_width = (r.width() - 36.0).max(20.0);
                                job.wrap.max_rows = 1;
                                let galley = ui.painter().layout_job(job);
                                ui.painter().galley(
                                    egui::pos2(
                                        r.min.x + 32.0,
                                        r.center().y - galley.size().y * 0.5,
                                    ),
                                    galley,
                                    text_color,
                                );
                            }
                            let response = response.on_hover_text(&profile.name);
                            if response.clicked() && !selected {
                                next_profile = Some(i);
                            }
                        }
                        if let Some(i) = next_profile {
                            self.select_profile(i);
                        }

                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if !compact {
                                theme::overline(ui, tr("PAGES"));
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.menu_button("+", |ui| {
                                        if ui.button(tr("Nouvelle page")).clicked() {
                                            self.create_page(false);
                                            ui.close_menu();
                                        }
                                        if ui.button(tr("Gérer pages et dossiers…")).clicked() {
                                            self.page_manager = true;
                                            ui.close_menu();
                                        }
                                        if ui
                                            .button(tr("Dossier sur la touche sélectionnée"))
                                            .clicked()
                                        {
                                            self.create_page(true);
                                            ui.close_menu();
                                        }
                                    });
                                },
                            );
                        });
                        ui.add_space(4.0);
                        let mut pages: Vec<(String, String)> =
                            vec![(String::new(), "Page 1".into())];
                        for page in self.config.profiles[self.config.active]
                            .pages
                            .iter()
                            .filter(|p| !p.folder)
                        {
                            pages.push((page.id.clone(), page.name.clone()));
                        }
                        let mut next_page = None;
                        for (idx, (id, name)) in pages.iter().enumerate() {
                            let selected = *id == self.config.page;
                            let (r, response) = theme::list_row(ui, 32.0, selected, egui::Sense::click());
                            let dot_color = if selected { accent() } else { p.muted };
                            let text_color = if selected { p.ink } else { p.muted };
                            if compact {
                                ui.painter().text(
                                    r.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{}", idx + 1),
                                    egui::FontId::proportional(12.0),
                                    text_color,
                                );
                            } else {
                                ui.painter().circle_filled(
                                    r.left_center() + Vec2::new(16.0, 0.0),
                                    3.0,
                                    dot_color,
                                );
                                let mut job = egui::text::LayoutJob::simple_singleline(
                                    name.clone(),
                                    egui::FontId::proportional(12.5),
                                    text_color,
                                );
                                job.wrap.max_width = (r.width() - 34.0).max(20.0);
                                job.wrap.max_rows = 1;
                                let galley = ui.painter().layout_job(job);
                                ui.painter().galley(
                                    egui::pos2(
                                        r.min.x + 28.0,
                                        r.center().y - galley.size().y * 0.5,
                                    ),
                                    galley,
                                    text_color,
                                );
                            }
                            let response = response.on_hover_text(name);
                            if response.clicked() && !selected {
                                next_page = Some(id.clone());
                            }
                        }
                        if let Some(id) = next_page {
                            self.navigate(Step::Page { id });
                        }
                    });

                let spacer = (ui.available_height() - footer_h).max(0.0);
                ui.add_space(spacer);
                let (status_label, status_color) = if self.gate.connected {
                    (tr("Connecté"), GREEN)
                } else if self.wanted {
                    (tr("En attente"), theme::WARNING)
                } else {
                    (tr("Déconnecté"), p.muted)
                };
                let (card_r, card_resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), footer_h - 4.0),
                    egui::Sense::click(),
                );
                let card_resp = if !self.gate.connected && !self.wanted {
                    card_resp.on_hover_text(tr("Cliquer pour connecter le périphérique"))
                } else {
                    card_resp
                }
                .on_hover_cursor(egui::CursorIcon::PointingHand);
                if card_resp.clicked() {
                    if !self.gate.connected && !self.wanted {
                        self.connect();
                    } else {
                        self.settings = true;
                        self.settings_tab = 1;
                    }
                }
                ui.painter().rect_filled(card_r, 10.0, if card_resp.hovered() { p.hover } else { p.card });
                if compact {
                    motion::status_dot(ui.painter(), card_r.center() - Vec2::new(0.0, 7.0), status_color, self.wanted && !self.gate.connected, self.animations());
                    ui.painter().text(
                        card_r.center() + Vec2::new(0.0, 8.0),
                        egui::Align2::CENTER_CENTER,
                        "Deck",
                        egui::FontId::proportional(10.0),
                        p.ink,
                    );
                    card_resp.on_hover_text(format!("{} · {status_label}", self.device_label()));
                } else {
                    // Les noms longs sont coupés au bord de la carte, entiers au survol.
                    let label = self.device_label();
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        label.clone(),
                        egui::FontId::proportional(11.0),
                        p.ink,
                    );
                    job.wrap = egui::text::TextWrapping::truncate_at_width(card_r.width() - 24.0);
                    let galley = ui.fonts(|fonts| fonts.layout_job(job));
                    ui.painter()
                        .galley(card_r.min + Vec2::new(12.0, 10.0), galley, p.ink);
                    if self.gate.connected || self.wanted {
                        card_resp.on_hover_text(label);
                    }
                    let dot_center = card_r.min + Vec2::new(16.0, 36.0);
                    motion::status_dot(ui.painter(), dot_center, status_color, self.wanted && !self.gate.connected, self.animations());
                    ui.painter().text(
                        egui::pos2(dot_center.x + 8.0, dot_center.y),
                        egui::Align2::LEFT_CENTER,
                        if !self.gate.connected && !self.wanted {
                            tr("Cliquer pour connecter")
                        } else {
                            status_label
                        },
                        egui::FontId::proportional(10.5),
                        p.muted,
                    );
                }
            });
    }
    fn header(&mut self, ctx: &egui::Context) {
        if !self.show_workflow {
            self.header_standard(ctx);
            return;
        }
        let p = theme::palette(ctx);
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .stroke(egui::Stroke::new(1.0, p.hairline))
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                    let logo = theme::logo_texture(ctx);
                    ui.add(egui::Image::new((logo.id(), Vec2::splat(34.0))));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new("NovyDeck").size(18.0).strong());
                        ui.label(RichText::new(self.device_label()).size(10.0).color(p.muted));
                    });
                    ui.add_space(12.0);
                    if ui
                        .add_enabled(!self.history.is_empty(), iconset::secondary_button(ctx, Ico::Undo, if ctx.screen_rect().width() < 1320.0 { "" } else { tr("Annuler ") }))
                        .on_hover_text(tr("Annuler — Ctrl+Z"))
                        .clicked()
                    {
                        self.undo_edit();
                    }
                    if ui
                        .add_enabled(!self.future.is_empty(), iconset::secondary_button(ctx, Ico::Redo, if ctx.screen_rect().width() < 1320.0 { "" } else { tr("Rétablir") }))
                        .on_hover_text(tr("Rétablir — Ctrl+Y"))
                        .clicked()
                    {
                        self.redo_edit();
                    }
                    iconset::menu(ui, Ico::Settings, tr("Réglages"), |ui| {
                        if ui
                            .add(iconset::secondary_button(ctx, Ico::Robot, self.ai_status_label()))
                            .on_hover_text(tr("Assistant IA : IA locale sur ce PC et IA connectée (Claude, ChatGPT…)"))
                            .clicked()
                        {
                            self.assistant_settings = true;
                        }
                        if ui
                            .add(iconset::secondary_button(ctx, if self.preferences.dark { Ico::Sun } else { Ico::Moon }, if self.preferences.dark {
                                tr("Thème clair")
                            } else {
                                tr("Thème sombre")
                            }))
                            .on_hover_text(tr("Changer le thème de toute l’interface"))
                            .clicked()
                        {
                            self.preferences.dark = !self.preferences.dark; self.preferences.scheme = theme::current_scheme(self.preferences.dark).into();
                            theme::apply(ctx, self.preferences.dark);
                            self.save_preferences();
                        }

 ui.separator();
                            if ui.add(iconset::button(ctx, Ico::Keyboard, tr("Windows et raccourcis…"))).clicked() {
                                self.show_desktop_settings = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Picture, tr("Icônes et extensions…"))).clicked() {
                                self.reload_icons();
                                self.show_assets = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(tr("Quitter NovyDeck")).clicked() {
                                self.quitting = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Install, tr("Importer depuis Stream Deck…"))).clicked() {
                                self.import_elgato();
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Variable, tr("Variables enregistrées…"))).clicked() {
                                self.show_saved_variables = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Diagnostic, tr("Tester mon périphérique…"))).clicked() {
                                self.show_hardware_test = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Log, tr("Rapport périphérique…"))).clicked() {
                                self.show_device_report = true;
                                ui.close_menu();
                            }
                            if ui.button(tr("Signaler un problème avec mon deck")).clicked() {
                                self.open_hardware_report();
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Device, trf("Réglages — {device}", &[("device", &self.device_name())]))).clicked() {
                                self.settings = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Info, tr("À propos de NovyDeck"))).clicked() {
                                self.show_about = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Robot, tr("Assistant IA…"))).clicked() {
                                self.assistant_settings = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.add(iconset::button(ctx, Ico::Profile, tr("Importer des profils…"))).clicked() {
                                self.import();
                                ui.close_menu();
                            }
                            ui.checkbox(&mut self.export_without_secrets, tr("Exporter sans secrets")).on_hover_text(tr("Retire le mot de passe OBS et les réglages des plugins du fichier exporté."));
                            if ui.add(iconset::button(ctx, Ico::Save, tr("Exporter les profils…"))).clicked() {
                                self.export();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .button(if self.wanted {
                                    tr("Déconnecter le périphérique")
                                } else {
                                    tr("Connecter le périphérique")
                                })
                                .clicked()
                            {
                                if self.wanted {
                                    self.wanted = false;
                                    let _ = self.device.send(Command::Disconnect);
                                    self.cleanup_device_disconnect();
                                } else {
                                    self.connect();
                                }
                                ui.close_menu();
                            }
                        });
                        // Visible seulement pendant une exécution (Ctrl + Alt + F12 reste toujours actif).
                        if (self.engine.running.load(Ordering::SeqCst) || !self.app_holds.is_empty())
                            && ui
                            .add(
                                theme::danger_button(
                                    RichText::new(tr("Arrêter les macros"))
                                        .color(theme::DANGER),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(egui::Stroke::new(1.0_f32, theme::DANGER)),
                            )
                            .on_hover_text(tr("Arrête les macros en cours et met les touches en pause (Ctrl + Alt + F12). Les applications déjà ouvertes restent ouvertes."))
                            .clicked()
                        {
                            self.stop_macros_and_pause();
                            self.log(tr("Macros arrêtées. Touches en pause.").into());
                        }
                        if theme::toggle(ui, &mut self.gate.enabled).changed() {
                            if !self.gate.enabled {
                                self.pause_keys();
                            } else {
                                self.gate.inspect = false;
                            }
                        }
                        let (label, color) = match self.gate.decision() {
                            Decision::Execute => (tr("Touches : actives"), p.text_primary),
                            Decision::Inspect => ("Diagnostic", accent()),
                            Decision::Blocked(_) => (
                                if !self.gate.enabled {
                                    tr("Touches : en pause")
                                } else if !self.gate.connected {
                                    if self.wanted {
                                        tr("En attente")
                                    } else {
                                        tr("Déconnecté")
                                    }
                                } else if self.gate.dirty {
                                    tr("Modifications…")
                                } else {
                                    tr("Synchronisation…")
                                },
                                if self.gate.enabled { p.muted } else { p.warning },
                            ),
                        };
                        if ctx.screen_rect().width() >= 1200.0 {
                            let detail = if matches!(self.gate.decision(), Decision::Execute) {
                                tr("Exécution des touches : active")
                            } else if !self.gate.enabled {
                                tr("Exécution des touches : en pause")
                            } else { label };
                            ui.label(RichText::new(label).size(12.0).strong().color(color)).on_hover_text(detail);
                        }
                });
                self.paused_key_notice(ui);
            });
            });
    }
    fn paused_key_notice(&mut self, ui: &mut egui::Ui) {
        if paused_key_notice_due(
            self.gate.enabled,
            self.gate.connected,
            self.last_key.map(|(_, at)| at.elapsed()),
        ) {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
            ui.horizontal(|ui| {
                ui.colored_label(
                    theme::WARNING,
                    tr("Touche reçue — touches en pause : aucune action exécutée."),
                );
                if ui.button(tr("Réactiver les touches")).clicked() {
                    self.gate.enabled = true;
                    self.gate.inspect = false;
                }
            });
        }
    }
    fn header_standard(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .stroke(egui::Stroke::new(1.0, p.hairline))
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let logo = theme::logo_texture(ctx);
                    ui.add(egui::Image::new((logo.id(), Vec2::splat(28.0))));
                    ui.label(RichText::new("NovyDeck").font(theme::strong(15.0)).color(p.text_primary));
                    theme::status_badge(ui, if self.gate.connected { tr("Connecté") } else if self.wanted { tr("En attente") } else { tr("Déconnecté") },
                        if self.gate.connected { p.success } else if self.wanted { p.warning } else { p.text_tertiary });
                    ui.add_space(12.0);
                    if ui
                        .add_enabled(!self.history.is_empty(), iconset::secondary_button(ctx, Ico::Undo, if ctx.screen_rect().width() < 1320.0 { "" } else { tr("Annuler ") }))
                        .on_hover_text(tr("Annuler — Ctrl+Z"))
                        .clicked()
                    {
                        self.undo_edit();
                    }
                    if ui
                        .add_enabled(!self.future.is_empty(), iconset::secondary_button(ctx, Ico::Redo, if ctx.screen_rect().width() < 1320.0 { "" } else { tr("Rétablir") }))
                        .on_hover_text(tr("Rétablir — Ctrl+Y"))
                        .clicked()
                    {
                        self.redo_edit();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        iconset::menu(ui, Ico::Settings, tr("Réglages"), |ui| {
                            if ui.add(iconset::button(ctx, Ico::Keyboard, tr("Windows et raccourcis…"))).clicked() {
                                self.show_desktop_settings = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Picture, tr("Icônes et extensions…"))).clicked() {
                                self.reload_icons();
                                self.show_assets = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(tr("Quitter NovyDeck")).clicked() {
                                self.quitting = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Install, tr("Importer depuis Stream Deck…"))).clicked() {
                                self.import_elgato();
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Variable, tr("Variables enregistrées…"))).clicked() {
                                self.show_saved_variables = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Diagnostic, tr("Tester mon périphérique…"))).clicked() {
                                self.show_hardware_test = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Log, tr("Rapport périphérique…"))).clicked() {
                                self.show_device_report = true;
                                ui.close_menu();
                            }
                            if ui.button(tr("Signaler un problème avec mon deck")).clicked() {
                                self.open_hardware_report();
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Device, trf("Réglages — {device}", &[("device", &self.device_name())]))).clicked() {
                                self.settings = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Info, tr("À propos de NovyDeck"))).clicked() {
                                self.show_about = true;
                                ui.close_menu();
                            }
                            if ui.add(iconset::button(ctx, Ico::Robot, tr("Assistant IA…"))).clicked() {
                                self.assistant_settings = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.add(iconset::button(ctx, Ico::Profile, tr("Importer des profils…"))).clicked() {
                                self.import();
                                ui.close_menu();
                            }
                            ui.checkbox(&mut self.export_without_secrets, tr("Exporter sans secrets")).on_hover_text(tr("Retire le mot de passe OBS et les réglages des plugins du fichier exporté."));
                            if ui.add(iconset::button(ctx, Ico::Save, tr("Exporter les profils…"))).clicked() {
                                self.export();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .button(if self.wanted {
                                    tr("Déconnecter le périphérique")
                                } else {
                                    tr("Connecter le périphérique")
                                })
                                .clicked()
                            {
                                if self.wanted {
                                    self.wanted = false;
                                    let _ = self.device.send(Command::Disconnect);
                                    self.cleanup_device_disconnect();
                                } else {
                                    self.connect();
                                }
                                ui.close_menu();
                            }
                        });
                        if ui
                            .add(iconset::secondary_button(ctx, Ico::Robot, self.ai_status_label()))
                            .on_hover_text(tr("Assistant IA : IA locale sur ce PC et IA connectée (Claude, ChatGPT…)"))
                            .clicked()
                        {
                            self.assistant_settings = true;
                        }
                        if ui
                            .add(iconset::secondary_button(ctx, if self.preferences.dark { Ico::Sun } else { Ico::Moon }, if self.preferences.dark {
                                tr("Thème clair")
                            } else {
                                tr("Thème sombre")
                            }))
                            .on_hover_text(tr("Changer le thème de toute l’interface"))
                            .clicked()
                        {
                            self.preferences.dark = !self.preferences.dark; self.preferences.scheme = theme::current_scheme(self.preferences.dark).into();
                            theme::apply(ctx, self.preferences.dark);
                            self.save_preferences();
                        }
                        // Visible seulement pendant une exécution (Ctrl + Alt + F12 reste toujours actif).
                        if (self.engine.running.load(Ordering::SeqCst) || !self.app_holds.is_empty())
                            && ui
                            .add(
                                theme::danger_button(
                                    RichText::new(tr("Arrêter les macros en cours"))
                                        .color(theme::DANGER),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(egui::Stroke::new(1.0_f32, theme::DANGER)),
                            )
                            .on_hover_text(tr("Arrête les macros en cours et met les touches en pause (Ctrl + Alt + F12). Les applications déjà ouvertes restent ouvertes."))
                            .clicked()
                        {
                            self.stop_macros_and_pause();
                            self.log(tr("Macros arrêtées. Touches en pause.").into());
                        }
                        if theme::toggle(ui, &mut self.gate.enabled).changed() {
                            if !self.gate.enabled {
                                self.pause_keys();
                            } else {
                                self.gate.inspect = false;
                            }
                        }
                        let (label, color) = match self.gate.decision() {
                            Decision::Execute => (tr("Touches : actives"), p.text_primary),
                            Decision::Inspect => ("Diagnostic", accent()),
                            Decision::Blocked(_) => (
                                if !self.gate.enabled {
                                    tr("Touches : en pause")
                                } else if !self.gate.connected {
                                    if self.wanted {
                                        tr("En attente")
                                    } else {
                                        tr("Déconnecté")
                                    }
                                } else if self.gate.dirty {
                                    tr("Modifications…")
                                } else {
                                    tr("Synchronisation…")
                                },
                                if self.gate.enabled { p.muted } else { p.warning },
                            ),
                        };
                        if ctx.screen_rect().width() >= 1200.0 {
                            let detail = if matches!(self.gate.decision(), Decision::Execute) {
                                tr("Exécution des touches : active")
                            } else if !self.gate.enabled {
                                tr("Exécution des touches : en pause")
                            } else { label };
                            ui.label(RichText::new(label).size(12.0).strong().color(color)).on_hover_text(detail);
                        }
                    });
                });
                self.paused_key_notice(ui);
            });
    }
    fn save_preferences(&mut self) -> bool {
        if !self.preferences_valid {
            self.fail(tr("Le fichier preferences.json est illisible et reste préservé. Restaure sa sauvegarde avant d’enregistrer.").into());
            return false;
        }
        match self
            .preferences
            .save(&self.path.with_file_name("preferences.json"))
        {
            Ok(()) => {
                if let Some(desktop) = &self.desktop {
                    let _ = desktop.tx.send(crate::desktop::Command::Triggers(
                        self.preferences.triggers.clone(),
                    ));
                }
                true
            }
            Err(e) => {
                self.fail(trf(
                    "Enregistrement de mes raccourcis enregistrés impossible : {error}",
                    &[("error", &e)],
                ));
                false
            }
        }
    }
    fn assign(&mut self, item: DragItem, target: usize) {
        if self.config.keys().get(target).is_none() {
            return;
        }
        if matches!(item, DragItem::NewFolder) {
            self.selected = target;
            self.create_page(true);
            return;
        }
        let active = self.config.active;
        let before = self.config.keys().clone();
        let page = self.config.page.clone();

        match item {
            DragItem::Position(profile, origin, from)
                if profile == active
                    && origin == page
                    && from < self.device_keys()
                    && target < self.device_keys()
                    && from != target =>
            {
                self.config.keys_mut().swap(from, target);
            }
            DragItem::Position(_, _, _) => return,
            DragItem::NewFolder => unreachable!(),
            DragItem::Bind(key) => {
                if let Err(e) = crate::model::validate_key_in_profile(
                    &key,
                    &self.config,
                    &self.config.profiles[active],
                ) {
                    self.fail(trf("Bind incompatible : {error}", &[("error", &e)]));
                    return;
                }
                self.config.keys_mut()[target] = key;
            }
            DragItem::Action(key) => {
                let current = &mut self.config.keys_mut()[target];
                if current.steps.len() >= 256 {
                    self.fail(tr("Une macro contient au maximum 256 étapes.").into());
                    return;
                }
                append_action(current, key);
            }
        }
        self.selected = target;
        if let Err(e) = crate::model::validate_key_in_profile(
            &self.config.keys()[target],
            &self.config,
            &self.config.profiles[active],
        ) {
            *self.config.keys_mut() = before;
            self.fail(trf("Affectation refusée : {error}", &[("error", &e)]));
            return;
        }
        self.edited();
        let audio_unset = self.config.keys()[target].steps.iter().any(|s| matches!(s, Step::AudioSwitch { first, second, .. } if first.is_empty() || second.is_empty()));

        self.log(trf(
            "Touche {key} mise à jour.{hint} Ctrl+Z pour annuler.",
            &[
                ("key", &format!("{:02}", target + 1)),
                (
                    "hint",
                    &if audio_unset {
                        tr(" Choisis maintenant les deux périphériques audio dans l'inspecteur.")
                    } else {
                        ""
                    },
                ),
            ],
        ));
    }
    fn record_history(&mut self, before: Config, ctx: &egui::Context) {
        if self.replaying || before.same_as(&self.config) {
            return;
        }
        let field = ctx.memory(|m| m.focused());
        let grouped = field.is_some()
            && field == self.last_field
            && self.history_at.elapsed() < Duration::from_millis(800)
            && self.future.is_empty();
        if !grouped {
            self.history.push(before);
            if self.history.len() > 50 {
                self.history.remove(0);
            }
        }
        self.future.clear();
        self.last_field = field;
        self.history_at = Instant::now();
    }
    fn migrate_focus_audio_now(&mut self) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        for name in ["config", "preferences"] {
            let source = self.path.with_file_name(format!("{name}.json"));
            if source.exists() {
                if let Err(e) = std::fs::copy(
                    &source,
                    self.path
                        .with_file_name(format!("{name}.avant-migration-{stamp}.json")),
                ) {
                    self.fail(trf(
                        "Conversion annulée : sauvegarde de {name}.json impossible ({error}).",
                        &[("name", &name), ("error", &e)],
                    ));
                    return;
                }
            }
        }
        self.history.push(self.config.clone());
        self.future.clear();
        let keys = self.config.migrate_focus_audio();
        let binds: usize = self
            .preferences
            .library
            .binds
            .iter_mut()
            .map(|b| crate::model::migrate_focus_audio_key(&mut b.key))
            .sum();
        self.edited();
        self.save();
        if binds > 0 {
            self.save_preferences();
        }
        self.log(trf("{keys} action(s) de touches et {binds} de mes raccourcis enregistrés converties en blocs natifs. Sauvegardes : *.avant-migration-{stamp}.json (Ctrl+Z annule côté touches).", &[("keys", &keys), ("binds", &binds), ("stamp", &stamp)]));
    }
    fn undo_edit(&mut self) {
        if let Some(previous) = self.history.pop() {
            self.future.push(self.config.clone());
            self.config = previous;
            self.replaying = true;
            self.edited_from("historique");
            self.log(tr("Modification annulée.").into());
        }
    }
    fn redo_edit(&mut self) {
        if let Some(next) = self.future.pop() {
            self.history.push(self.config.clone());
            self.config = next;
            self.replaying = true;
            self.edited_from("historique");
            self.log(tr("Modification rétablie.").into());
        }
    }
    fn copy_key(&mut self) {
        let Some(key) = self.config.keys().get(self.selected) else {
            return;
        };
        self.clipboard = Some(key.clone());
        self.log(tr("Touche copiée.").into());
    }
    fn paste_key(&mut self, target: usize) {
        if let Some(key) = self.clipboard.clone() {
            self.assign(DragItem::Bind(key), target);
        }
    }
    fn duplicate_key(&mut self, from: usize) {
        let Some(key) = self.config.keys().get(from).cloned() else {
            return;
        };
        let Some(target) = ((from + 1)..self.device_keys())
            .find(|&i| self.config.keys().get(i).is_none_or(Self::empty_key))
        else {
            self.log(tr("Aucune touche vide après celle-ci sur cette page.").into());
            return;
        };
        self.assign(DragItem::Bind(key), target);
    }
    fn empty_key(key: &Key) -> bool {
        key.label.is_empty() && key.image.is_empty() && key.steps.is_empty()
    }
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.plugin_management.confirmation.is_some()
            || self.plugin_management.working.is_some()
            || ctx.wants_keyboard_input()
        {
            return;
        }
        let pressed = |key| {
            ctx.input(|i| {
                i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.shift && i.key_pressed(key)
            })
        };
        if pressed(egui::Key::Z) {
            self.undo_edit();
        } else if pressed(egui::Key::Y) {
            self.redo_edit();
        } else if self.show_workflow {
        } else if pressed(egui::Key::C) {
            self.copy_key();
        } else if pressed(egui::Key::V) {
            self.paste_key(self.selected);
        } else if ctx.input(|i| !i.modifiers.ctrl && i.key_pressed(egui::Key::Delete)) {
            self.assign(DragItem::Bind(Key::default()), self.selected);
        }
    }
    fn import_elgato(&mut self) {
        self.stop_macros_and_pause();
        self.start_dialog(|| {
            let path = rfd::FileDialog::new()
                .add_filter(
                    tr("Profil ou sauvegarde Stream Deck"),
                    &[
                        "StreamDeckProfilesBackup",
                        "streamdeckprofilesbackup",
                        "streamDeckProfile",
                        "streamdeckprofile",
                        "streamDeckAction",
                        "streamdeckaction",
                        "json",
                    ],
                )
                .pick_file()?;
            let result = crate::elgato::load_all(&path);
            Some(Box::new(move |app| match result {
                Ok(reports) => app.import_reports = reports,
                Err(e) => app.fail(trf(
                    "Import Stream Deck impossible : {error}",
                    &[("error", &e)],
                )),
            }))
        });
    }
    fn apply_elgato(&mut self) {
        if self.import_reports.is_empty() {
            return;
        }
        let reports = std::mem::take(&mut self.import_reports);
        if self.config.profiles.len() + reports.len() > 64 {
            self.fail(trf(
                "64 profils maximum (actuels: {current}, importés: {imported}).",
                &[
                    ("current", &self.config.profiles.len()),
                    ("imported", &reports.len()),
                ],
            ));
            self.import_reports = reports;
            return;
        }
        let mut total_converted = 0;
        let mut total_warnings = 0;
        let result = (|| -> anyhow::Result<()> {
            let mut next = self.config.clone();
            let base_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos();
            for (r_idx, mut report) in reports.into_iter().enumerate() {
                total_converted += report.converted;
                total_warnings += report.warnings.len();
                let original = report.profile.name.clone();
                let mut suffix = 2;
                while next
                    .profiles
                    .iter()
                    .any(|p| p.name.eq_ignore_ascii_case(&report.profile.name))
                {
                    report.profile.name = format!("{original} ({suffix})");
                    suffix += 1;
                }
                if !report.icons.is_empty() {
                    let dir = self
                        .path
                        .parent()
                        .unwrap()
                        .join("assets")
                        .join(format!("import-{base_time}-{r_idx}"));
                    std::fs::create_dir_all(&dir)?;
                    for (i, (page, key, bytes)) in report.icons.iter().enumerate() {
                        let path = dir.join(format!("icon-{i}.png"));
                        std::fs::write(&path, bytes)?;
                        if let Some(keys) = report.profile.keys_at_mut(page) {
                            if let Some(target_key) = keys.get_mut(*key) {
                                target_key.image = path.to_string_lossy().into_owned();
                            }
                        }
                    }
                }
                next.profiles.push(report.profile);
            }
            next.active = next.profiles.len() - 1;
            next.reset_navigation();
            next.validate()?;
            store::save(&self.path, &next)?;
            self.config = next;
            self.selected = 0;
            self.last_field = None;
            self.gate.dirty = false;
            if self.wanted {
                self.upload(false);
            }
            Ok(())
        })();
        match result {
            Ok(()) => self.log(trf("Import Stream Deck terminé : {total_converted} actions converties, {total_warnings} avertissements. Touches en pause.", &[("total_converted", &total_converted), ("total_warnings", &total_warnings)])),
            Err(e) => {
                self.fail(trf("Import non enregistré : {error}", &[("error", &e)]));
            }
        }
    }
    fn open_crop_editor(
        &mut self,
        profile: usize,
        page: String,
        index: usize,
        path: std::path::PathBuf,
        size: u32,
    ) {
        let assets = self.path.parent().unwrap().join("assets/mes-icones");
        match crate::ui_media_crop::CropSession::open(path, profile, page, index, size, assets) {
            Ok(session) => {
                self.crop_session = Some(session);
            }
            Err(e) => {
                self.fail(trf(
                    "Impossible d'ouvrir le média pour recadrage : {error}",
                    &[("error", &e)],
                ));
            }
        }
    }
    fn import_binds(&mut self) {
        self.stop_macros_and_pause();
        self.start_dialog(|| {
            let path = rfd::FileDialog::new()
                .add_filter(tr("Pack NovyDeck"), &["json"])
                .pick_file()?;
            let pack = (|| -> anyhow::Result<Library> {
                let bytes = std::fs::read(path)?;
                anyhow::ensure!(bytes.len() <= 8_000_000, "Pack trop volumineux");
                Ok(serde_json::from_slice(&bytes)?)
            })();
            Some(Box::new(move |app| match pack {
                Ok(pack) => {
                    let result = (|| -> anyhow::Result<usize> {
                        let mut next = app.preferences.library.clone();
                        let count = next.merge(pack, &app.config)?;
                        let previous = std::mem::replace(&mut app.preferences.library, next);
                        if !app.save_preferences() {
                            app.preferences.library = previous;
                            anyhow::bail!(tr("Pack non enregistré"));
                        }
                        Ok(count)
                    })();
                    match result {
                        Ok(n) => app.log(trf(
                            "{n} raccourcis importés. Les touches sont en pause.",
                            &[("n", &n)],
                        )),
                        Err(e) => app.fail(trf("Import refusé : {error}", &[("error", &e)])),
                    }
                }
                Err(e) => app.fail(trf("Import refusé : {error}", &[("error", &e)])),
            }))
        });
    }
    fn export_binds(&mut self) {
        self.stop_macros_and_pause();
        let library = self.preferences.library.clone();
        self.start_dialog(move || {
            let path = rfd::FileDialog::new()
                .set_file_name("mes-binds-novydeck.json")
                .add_filter(tr("Pack NovyDeck"), &["json"])
                .save_file()?;
            let result = serde_json::to_vec_pretty(&library)
                .map_err(anyhow::Error::from)
                .and_then(|b| std::fs::write(path, b).map_err(Into::into));
            Some(Box::new(move |app| match result {
                Ok(()) => app.log(tr("Pack exporté. Les touches sont en pause.").into()),
                Err(e) => app.fail(trf("Export impossible : {error}", &[("error", &e)])),
            }))
        });
    }
    fn catalog(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        egui::SidePanel::right("action_catalog")
            .exact_width(296.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.surface).stroke(egui::Stroke::new(1.0, p.hairline)).inner_margin(16))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("Bibliothèque d'actions")).font(theme::strong(15.0)).color(p.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        theme::pill(ui, &trf("{count} modèles", &[("count", &catalog::presets().len())]), p.text_tertiary);
                    });
                });
                ui.add_space(6.0);
                theme::search_field(ui, &mut self.catalog_search, tr("Rechercher une action…"));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let tab_width = ((ui.available_width() - 15.0) / 4.0).floor();
                    let mut active_pill = None;
                    for (i, label) in [tr("Actions"), tr("Modèles"), tr("Enregistrés"), tr("Plugins")]
                        .iter()
                        .enumerate()
                    {
                        let (r, response) =
                            ui.allocate_exact_size(Vec2::new(tab_width, 48.0), egui::Sense::click());
                        let selected = i == self.catalog_tab;
                        if selected { active_pill = Some(r); }
                        ui.painter().rect_filled(
                            r,
                            8.0,
                            if response.hovered() { p.hover } else { p.sunken },
                        );
                        iconset::paint(
                            ui.painter(),
                            r.center_top() + Vec2::new(0.0, 15.0),
                            20.0,
                            [Ico::Actions, Ico::Shop, Ico::Bookmark, Ico::Plugin][i],
                            [Family::Accent, Family::Plugin, Family::Accent, Family::Plugin][i],
                            if selected { 1.0 } else { 0.55 },
                            [21, 20, 15, 15][i],
                        );
                        ui.painter().text(
                            r.center_bottom() - Vec2::new(0.0, 6.0),
                            egui::Align2::CENTER_BOTTOM,
                            *label,
                            egui::FontId::proportional(11.0),
                            if selected { p.ink } else { p.muted },
                        );
                        if response.clicked() {
                            if i == 3 && self.catalog_tab != 3 {
                                self.plugin_inventory = None;
                            }
                            self.catalog_tab = i;
                            self.catalog_selection = None;
                            self.catalog_search.clear();
                        }
                    }
                    if let Some(target) = active_pill {
                        let rect = motion::indicator(ui.ctx(), egui::Id::new("library_pill"), target, self.animations());
                        ui.painter().rect_stroke(rect, 8.0, egui::Stroke::new(1.5, p.accent), egui::StrokeKind::Inside);
                    }
                });
                ui.add_space(6.0);
                let library_slide = motion::begin_slide(ui, "library", self.catalog_tab as i32, self.animations());
                motion::fade(ui, "library_tab", self.catalog_tab, 0.15, self.animations());
                let search = self.catalog_search.to_lowercase();
                if self.catalog_tab == 3 {
                    self.plugin_store(ui, &search);
                } else if self.catalog_tab == 0 {
                    ui.label(
                        RichText::new(
                            tr("Glisse une action sur une touche. Elle s’ajoute à la fin de sa macro."),
                        )
                        .small()
                        .color(p.muted),
                    );
                    let actions = crate::automation::NAMES;
                    egui::ScrollArea::vertical()
                        .id_salt("action_browser")
                        .show(ui, |ui| {
                            for (i, label) in actions.iter().enumerate() {
                                if !label.to_lowercase().contains(&search) {
                                    continue;
                                }
                                let item = if i == 12 {
                                    DragItem::NewFolder
                                } else {
                                    DragItem::Action(catalog::action(
                                        i,
                                        &self.config.profiles[self.config.active].name,
                                    ))
                                };
                                ui.push_id(i, |ui| {
                                    let (r, response) = theme::list_row(ui, 50.0, false, egui::Sense::click_and_drag());
                                    let badge = egui::Rect::from_center_size(
                                        r.left_center() + Vec2::new(23.0, 0.0),
                                        Vec2::splat(32.0),
                                    );
                                    let (ico, kind) = match &item {
                                        DragItem::Action(key) => (iconset::for_steps(&key.steps), crate::icons::kind(key)),
                                        _ => (Ico::Folder, 15),
                                    };
                                    // The library shows the artwork that a dropped key receives.
                                    let logical = match &item {
                                        DragItem::Action(key) => crate::key_icons::logical_for_key(key),
                                        _ => crate::base_icons::name(Ico::Folder),
                                    };
                                    let artwork = match &item {
                                        DragItem::Action(key) => crate::key_icons::animated_default(key)
                                            .and_then(|icon| icon.path(icon.rest(key.runtime_animated_on)))
                                            .and_then(|path| path.to_str().and_then(|path| icon_ui::texture(ui.ctx(), path)))
                                            .or_else(|| logical.and_then(|name| icon_ui::texture(ui.ctx(), &format!("base:{name}")))),
                                        _ => logical.and_then(|name| icon_ui::texture(ui.ctx(), &format!("base:{name}"))),
                                    };
                                    if let Some(texture) = artwork {
                                        ui.painter().image(texture.id(), badge, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), Color32::WHITE);
                                    } else {
                                        ui.painter().rect_filled(badge, 8.0, iconset::family_color(ui.ctx(), ico).gamma_multiply(0.18));
                                        iconset::paint(ui.painter(), badge.center(), 22.0, ico, ico.family(), 1.0, kind);
                                    }
                                    ui.painter().text(
                                        r.min + Vec2::new(47.0, 9.0),
                                        egui::Align2::LEFT_TOP,
                                        *label,
                                        egui::FontId::proportional(13.0),
                                        p.text_primary,
                                    );
                                    ui.painter().text(
                                        r.min + Vec2::new(47.0, 28.0),
                                        egui::Align2::LEFT_TOP,
                                        tr("Action · Glisser ou cliquer"),
                                        egui::FontId::proportional(10.0),
                                        p.muted,
                                    );
                                    if response.hovered() {
                                        ui.painter().text(
                                            r.right_center() - Vec2::new(12.0, 0.0),
                                            egui::Align2::RIGHT_CENTER,
                                            "›",
                                            egui::FontId::proportional(16.0),
                                            p.text_tertiary,
                                        );
                                    }
                                    self.drag_sources
                                        .push((response.rect.intersect(ui.clip_rect()), item.clone()));
                                    if response.clicked() {
                                        self.assign(item, self.selected);
                                    }
                                    response.on_hover_text(
                                        tr("Glisser sur une touche, ou cliquer pour ajouter à la touche sélectionnée"),
                                    );
                                });
                            }
                            ui.add_space(14.0);
                            ui.label(RichText::new(tr("Macro personnalisée")).strong());
                            ui.label(
                                RichText::new(tr("Combine plusieurs actions dans l’inspecteur du bas, puis enregistre le résultat dans mes raccourcis enregistrés."))
                                    .small()
                                    .color(p.muted),
                            );
                        });
                } else {
                    if self.catalog_tab == 1 {
                        egui::ComboBox::from_id_salt("catalog_category")
                            .width(ui.available_width() - 8.0)
                            .selected_text(crate::catalog::display_category(&self.catalog_category))
                            .show_ui(ui, |ui| {
                                for category in [
                                    "Tout",
                                    "Média",
                                    "Windows",
                                    "Édition",
                                    "Navigateur",
                                    "Sites",
                                    "Workflows",
                                ] {
                                    ui.selectable_value(
                                        &mut self.catalog_category,
                                        category.into(),
                                        crate::catalog::display_category(category),
                                    );
                                }
                            });
                        ui.label(
                            RichText::new(tr("Gratuit · hors ligne · modifiable"))
                                .small()
                                .color(p.muted),
                        );
                    } else {
                        ui.horizontal(|ui| {
                            if ui.button(tr("Enregistrer la touche")).clicked() {
                                if let Some(key) = self.config.keys().get(self.selected) {
                                    self.bind_name = key.label.clone();
                                    self.save_bind = true;
                                }
                            }
                            ui.menu_button("•••", |ui| {
                                if ui.add(iconset::button(ui.ctx(), Ico::Album, tr("Importer un pack…"))).clicked() {
                                    self.import_binds();
                                    ui.close_menu();
                                }
                                if ui.button(tr("Exporter mes raccourcis enregistrés…")).clicked() {
                                    self.export_binds();
                                    ui.close_menu();
                                }
                            });
                        });
                    }
                    let items: Vec<(String, String, Key)> = if self.catalog_tab == 1 {
                        catalog::presets()
                            .into_iter()
                            .map(|v| (v.category.into(), catalog::display_description(v.description).into(), v.key))
                            .collect()
                    } else {
                        self.preferences
                            .library
                            .binds
                            .iter()
                            .map(|b| {
                                (
                                    "Personnel".into(),
                                    trf(
                                        "{name} · {steps} étape(s). Les images restent liées à leur fichier local.",
                                        &[("name", &b.name), ("steps", &b.key.steps.len())]
                                    ),
                                    {
                                        let mut k = b.key.clone();
                                        k.label = b.name.clone();
                                        k
                                    },
                                )
                            })
                            .collect()
                    };
                    let selected = self.catalog_selection.filter(|i| *i < items.len());
                    let detail_height = if selected.is_some() { 128.0 } else { 34.0 };
                    let mut found = 0;
                    egui::ScrollArea::vertical()
                        .id_salt("preset_list")
                        .max_height((ui.available_height() - detail_height).max(90.0))
                        .show(ui, |ui| {
                            for (i, (category, description, key)) in items.iter().enumerate() {
                                if self.catalog_tab == 1
                                    && self.catalog_category != "Tout"
                                    && self.catalog_category != *category
                                {
                                    continue;
                                }
                                if !format!("{} {} {}", key.label, category, description)
                                    .to_lowercase()
                                    .contains(&search)
                                {
                                    continue;
                                }
                                found += 1;
                                let response = ui
                                    .push_id(i, |ui| {
                                        let (r, response) = theme::list_row(ui, 42.0, selected == Some(i), egui::Sense::click_and_drag());
                                        let color = Color32::from_rgb(
                                            key.color[0],
                                            key.color[1],
                                            key.color[2],
                                        );
                                        let badge = egui::Rect::from_center_size(
                                            r.left_center() + Vec2::new(24.0, 0.0),
                                            Vec2::splat(28.0),
                                        );
                                        let ico = iconset::for_steps(&key.steps);
                                        let _ = color;
                                        ui.painter().rect_filled(
                                            badge,
                                            9.0,
                                            iconset::family_color(ui.ctx(), ico).gamma_multiply(0.16),
                                        );
                                        iconset::paint(
                                            ui.painter(),
                                            badge.center(),
                                            22.0,
                                            ico,
                                            ico.family(),
                                            1.0,
                                            crate::icons::kind(key),
                                        );
                                        let mut title =
                                            egui::text::LayoutJob::simple_singleline(
                                                if self.catalog_tab == 1 { catalog::display_name(&key.label).to_owned() } else { key.label.clone() },
                                                theme::strong(13.0),
                                                p.text_primary,
                                            );
                                        title.wrap.max_width = (r.width() - 72.0).max(20.0);
                                        title.wrap.max_rows = 1;
                                        ui.painter().galley(
                                            r.min + Vec2::new(49.0, 4.0),
                                            ui.painter().layout_job(title),
                                            p.ink,
                                        );
                                        ui.painter().text(
                                            r.min + Vec2::new(49.0, 23.0),
                                            egui::Align2::LEFT_TOP,
                                            trf(
                                                "{name} · {count} action(s)",
                                                &[("name", &crate::catalog::display_category(category)), ("count", &key.steps.len())],
                                            ),
                                            egui::FontId::proportional(10.0),
                                            p.muted,
                                        );
                                        if response.hovered() {
                                            ui.painter().text(
                                                r.right_center() - Vec2::new(12.0, 0.0),
                                                egui::Align2::RIGHT_CENTER,
                                                "›",
                                                egui::FontId::proportional(16.0),
                                                p.text_tertiary,
                                            );
                                        }
                                        response
                                    })
                                    .inner;
                                self.drag_sources.push((
                                    response.rect.intersect(ui.clip_rect()),
                                    DragItem::Bind(key.clone()),
                                ));
                                if response.clicked() {
                                    self.catalog_selection = Some(i);
                                }
                                response.on_hover_text(description);
                            }
                            if found == 0 {
                                ui.add_space(14.0);
                                ui.label(if self.catalog_tab == 2 && items.is_empty() {
                                    tr("Tes raccourcis enregistrés apparaîtront ici.")
                                } else {
                                    tr("Aucun résultat. Essaie un autre mot.")
                                });
                            }
                        });
                    ui.separator();
                    if let Some(i) = self.catalog_selection.filter(|i| *i < items.len()) {
                        let (_, description, key) = &items[i];
                        egui::ScrollArea::vertical()
                            .id_salt("preset_details")
                            .max_height(112.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new(if self.catalog_tab == 1 { catalog::display_name(&key.label) } else { key.label.as_str() }).strong());
                                ui.label(RichText::new(description).small().color(p.muted));
                                ui.label(
                                    RichText::new(
                                        key.steps
                                            .iter()
                                            .map(step_summary)
                                            .collect::<Vec<_>>()
                                            .join(" → "),
                                    )
                                    .size(10.0)
                                    .color(p.muted),
                                );
                                if ui
                                    .add(theme::primary(
                                        RichText::new(trf("Utiliser sur la touche {key}", &[("key", &format!("{:02}", self.selected + 1))]))
                                        .color(Color32::WHITE),
                                    ))
                                    .clicked()
                                {
                                    self.assign(DragItem::Bind(key.clone()), self.selected);
                                }
                                if self.catalog_tab == 2
                                    && ui.small_button(tr("Supprimer de mes raccourcis enregistrés")).clicked()
                                {
                                    let previous = self.preferences.library.clone();
                                    self.preferences.library.binds.remove(i);
                                    if self.save_preferences() {
                                        self.catalog_selection = None;
                                    } else {
                                        self.preferences.library = previous;
                                    }
                                }
                            });
                    } else {
                        ui.label(
                            RichText::new(
                                tr("Glisse un raccourci sur une touche, ou clique pour voir ses actions."),
                            )
                            .small()
                            .color(p.muted),
                        );
                    }
                }
                motion::end_slide(ui, library_slide);
            });
    }
    /// Onglet Général : une carte par sujet, libellés à gauche et réglages alignés à droite.
    fn general_settings(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = theme::palette(&ctx);
        let group = |ui: &mut egui::Ui, ico, title: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
            theme::card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                // Boutons et listes restent visibles sur le fond de la carte.
                ui.visuals_mut().widgets.inactive.weak_bg_fill = p.hover;
                iconset::heading(ui, ico, RichText::new(title).size(15.0).strong());
                ui.add_space(2.0);
                add(ui);
            });
            ui.add_space(4.0);
        };
        let row = |ui: &mut egui::Ui, label: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.set_min_height(28.0);
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    add(ui)
                });
            });
        };
        group(ui, Ico::Palette, tr("Apparence"), &mut |ui| {
            let mut theme_changed = false;
            row(ui, tr("Thème de l'interface"), &mut |ui| {
                let current = theme::SCHEMES
                    .iter()
                    .find(|s| s.0 == self.preferences.scheme)
                    .or_else(|| theme::SCHEMES.iter().find(|s| s.2 == self.preferences.dark))
                    .map_or(tr("Bleu nuit"), |s| theme::display_color_name(s.1));
                egui::ComboBox::from_id_salt("theme_scheme")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for (id, label, dark) in theme::SCHEMES {
                            let mode = if dark {
                                tr(" (sombre)")
                            } else {
                                tr(" (clair)")
                            };
                            let label = format!("{}{mode}", theme::display_color_name(label));
                            if ui
                                .selectable_label(self.preferences.scheme == id, label)
                                .clicked()
                            {
                                self.preferences.scheme = id.into();
                                self.preferences.dark = dark;
                                theme_changed = true;
                            }
                        }
                    });
            });
            row(ui, tr("Accent"), &mut |ui| {
                for (id, label, color) in theme::ACCENTS.iter().rev() {
                    let chosen = self.preferences.accent == *id
                        || (self.preferences.accent.is_empty() && *id == "bleu");
                    let (r, response) =
                        ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                    ui.painter().circle_filled(r.center(), 10.0, *color);
                    if chosen {
                        ui.painter().circle_stroke(
                            r.center(),
                            12.5,
                            egui::Stroke::new(2.0_f32, p.ink),
                        );
                    }
                    if response
                        .on_hover_text(theme::display_color_name(label))
                        .clicked()
                    {
                        self.preferences.accent = (*id).into();
                        theme_changed = true;
                    }
                }
            });
            if theme_changed {
                theme::set_theme(&self.preferences.scheme, &self.preferences.accent);
                theme::apply(&ctx, self.preferences.dark);
                self.save_preferences();
            }
            row(ui, tr("Couleur du deck affiché"), &mut |ui| {
                let name_of = |name| match name {
                    "Noir actuel" => tr("Noir actuel"),
                    "Graphite" => tr("Graphite"),
                    "Blanc" => tr("Blanc"),
                    "Argent" => tr("Argent"),
                    "Bleu nuit" => tr("Bleu nuit"),
                    "Rouge" => tr("Rouge"),
                    "Vert" => tr("Vert"),
                    "Rose" => tr("Rose"),
                    _ => tr("Couleur libre"),
                };
                let current = crate::deck_chassis::COLORS
                    .iter()
                    .find(|(_, color)| *color == self.preferences.deck_color)
                    .map_or(tr("Couleur libre"), |(name, _)| name_of(name));
                egui::ComboBox::from_id_salt("deck_color")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for (name, color) in crate::deck_chassis::COLORS {
                            if ui
                                .selectable_label(
                                    self.preferences.deck_color == color,
                                    name_of(name),
                                )
                                .clicked()
                            {
                                self.preferences.deck_color = color;
                                self.save_preferences();
                            }
                        }
                    });
                let mut rgb = self.preferences.deck_color.unwrap_or([65, 85, 120]);
                if ui
                    .color_edit_button_srgb(&mut rgb)
                    .on_hover_text(tr("Couleur libre"))
                    .changed()
                {
                    self.preferences.deck_color = Some(rgb);
                    self.save_preferences();
                }
            });
            row(ui, tr("Style d'icônes"), &mut |ui| {
                use crate::model::IconStyle;
                let previous = self.config.icon_style;
                egui::ComboBox::from_id_salt("base_icon_style")
                    .selected_text(if previous == IconStyle::Ios {
                        tr("iOS")
                    } else {
                        tr("Monochrome")
                    })
                    .show_ui(ui, |ui| {
                        let style = &mut self.config.icon_style;
                        ui.selectable_value(style, IconStyle::Monochrome, tr("Monochrome"));
                        ui.selectable_value(style, IconStyle::Ios, tr("iOS"));
                    });
                crate::base_icons::set_style(self.config.icon_style);
                if previous != self.config.icon_style {
                    self.reload_icons();
                    self.edited();
                }
            });
        });
        group(ui, Ico::Settings, tr("Application"), &mut |ui| {
            row(ui, tr("Langue"), &mut |ui| {
                let current = crate::i18n::languages()
                    .into_iter()
                    .find(|(code, _)| *code == self.preferences.language)
                    .map_or(tr("Langue de Windows"), |(_, name)| name);
                let mut changed = false;
                egui::ComboBox::from_id_salt("settings_language")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        let language = &mut self.preferences.language;
                        changed |= ui
                            .selectable_value(language, String::new(), tr("Langue de Windows"))
                            .changed();
                        for (code, name) in crate::i18n::languages() {
                            changed |= ui
                                .selectable_value(language, code.to_owned(), name)
                                .changed();
                        }
                    });
                if changed {
                    crate::i18n::set_language(crate::i18n::resolve(&self.preferences.language));
                    self.save_preferences();
                }
                if ui
                    .link(format!("{} ↗", tr("Aider à traduire NovyDeck")))
                    .clicked()
                {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://github.com/HatiFlash/NovyDeck/blob/main/docs/TRANSLATING.md",
                    ));
                }
            });
            row(ui, tr("Assistant IA"), &mut |ui| {
                let help = tr(
                    "IA locale sur ce PC et IA connectée (Claude, ChatGPT…) se règlent au même endroit.",
                );
                if ui.button(tr("Configurer…")).on_hover_text(help).clicked() {
                    self.assistant_tab = 0;
                    self.assistant_settings = true;
                }
                let status = self.ai_status_label();
                ui.label(RichText::new(status).size(12.0).color(p.muted));
            });
            let mut check = self.preferences.update_check.unwrap_or(false);
            if theme::checkbox(ui, &mut check, tr("Vérifier les mises à jour au démarrage"))
                .changed()
            {
                self.preferences.update_check = Some(check);
                self.save_preferences();
            }
        });
        group(ui, Ico::Actions, tr("Animations"), &mut |ui| {
            let prefs = &mut self.preferences;
            let mut changed = false;
            egui::Grid::new("settings_animations")
                .num_columns(2)
                .spacing([28.0, 8.0])
                .show(ui, |ui| {
                    changed |= theme::checkbox(
                        ui,
                        &mut prefs.interface_animations,
                        tr("Animations de l'interface"),
                    )
                    .changed();
                    changed |=
                        theme::checkbox(ui, &mut prefs.reduce_motion, tr("Réduire les animations"))
                            .on_hover_text(tr(
                                "Affiche directement l'état final, sans images intermédiaires.",
                            ))
                            .changed();
                    ui.end_row();
                    changed |= theme::checkbox(
                        ui,
                        &mut prefs.boot_animation,
                        tr("Animation de démarrage"),
                    )
                    .changed();
                    changed |= theme::checkbox(ui, &mut prefs.plugin_ok_animation, tr("Signal OK"))
                        .on_hover_text(tr("Confirmation visuelle des plugins (signal OK)"))
                        .changed();
                    ui.end_row();
                });
            if changed {
                self.save_preferences();
            }
        });
    }
    fn footer(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        let validation = if !self.gate.invalid {
            self.config.binding_errors().into_iter().next()
        } else {
            None
        };
        let message = if let Some(e) = &validation {
            trf(
                "Brouillon · {error} · Les autres touches restent disponibles.",
                &[("error", &e)],
            )
        } else if self.error && self.gate.dirty {
            self.notice.clone()
        } else if self.gate.dirty {
            tr("Sauvegarde automatique…").into()
        } else if self.notice == "Tout est prêt." || self.notice == "All set." {
            tr("Tout est prêt.").into()
        } else {
            self.notice.clone()
        };
        egui::TopBottomPanel::bottom("footer")
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .stroke(egui::Stroke::new(1.0, p.hairline))
                    .inner_margin(egui::Margin::symmetric(20, 3)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Icône seulement quand il faut agir : l'état normal reste discret.
                    let state = if self.error {
                        Some(Ico::Error)
                    } else if validation.is_some() {
                        Some(Ico::Warning)
                    } else {
                        None
                    };
                    if let Some(image) = state.and_then(|ico| iconset::image(ctx, ico, 14.0)) {
                        ui.add(image);
                    }
                    ui.add_sized(
                        [(ui.available_width() - 230.0).max(80.0), 20.0],
                        egui::Label::new(RichText::new(&message).size(11.0).color(
                            if self.error || validation.is_some() {
                                Color32::from_rgb(233, 119, 109)
                            } else {
                                p.muted
                            },
                        ))
                        .truncate(),
                    )
                    .on_hover_text(&message);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                iconset::button(
                                    ctx,
                                    Ico::Log,
                                    if self.show_logs {
                                        tr("Masquer le journal")
                                    } else {
                                        tr("Journal")
                                    },
                                )
                                .small(),
                            )
                            .clicked()
                        {
                            self.show_logs = !self.show_logs;
                        }
                        ui.label(
                            RichText::new(tr("Arrêt : Ctrl + Alt + F12"))
                                .size(10.0)
                                .color(p.muted),
                        );
                    });
                });
            });
        if self.show_logs {
            let collapsed = self.preferences.activity_collapsed;
            let activity_t = ctx.animate_bool_with_time(
                egui::Id::new("activity_height"),
                !collapsed,
                if self.animations() { 0.26 } else { 0.0 },
            );
            let activity_height = 36.0 + 129.0 * motion::ease_out(activity_t);
            egui::TopBottomPanel::bottom("logs")
                .default_height(activity_height)
                .height_range(if activity_t < 1.0 || collapsed {
                    activity_height..=activity_height
                } else {
                    100.0..=320.0
                })
                .resizable(!collapsed && activity_t >= 1.0)
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(16, if collapsed { 4 } else { 12 })),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let chevron = if self.preferences.activity_collapsed {
                            "▸"
                        } else {
                            "▾"
                        };
                        if ui
                            .button(format!("{chevron} {}", tr("Activité récente")))
                            .clicked()
                        {
                            self.preferences.activity_collapsed =
                                !self.preferences.activity_collapsed;
                            self.save_preferences();
                        }
                        if self.preferences.activity_collapsed {
                            let last = self.logs.back().map(String::as_str).unwrap_or("—");
                            ui.add(
                                egui::Label::new(format!("{} · {last}", self.logs.len()))
                                    .truncate(),
                            )
                            .on_hover_text(last);
                        } else {
                            if ui.small_button(tr("Effacer")).clicked() {
                                self.logs.clear();
                            }
                            if ui
                                .small_button(tr("Ouvrir le dossier des journaux"))
                                .clicked()
                            {
                                let folder = crate::app_log::directory(&self.path);
                                if std::fs::create_dir_all(&folder).is_ok() {
                                    let _ = std::process::Command::new("explorer.exe")
                                        .arg(folder)
                                        .spawn();
                                }
                            }
                        }
                    });
                    if !self.preferences.activity_collapsed {
                        egui::ScrollArea::vertical()
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                for s in &self.logs {
                                    ui.label(
                                        RichText::new(s).monospace().size(11.0).color(p.muted),
                                    );
                                }
                            });
                    }
                });
        }
    }
    fn editor(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        if self.config.keys().get(self.selected).is_none() {
            egui::TopBottomPanel::bottom("key_inspector")
                .frame(egui::Frame::new().fill(p.surface))
                .show(ctx, |ui| {
                    ui.label(tr("Touche vide"));
                });
            return;
        }
        let running = self.engine.running.load(Ordering::SeqCst);
        egui::TopBottomPanel::bottom("key_inspector").default_height(if ctx.screen_rect().height()<700.0 {(ctx.screen_rect().height()*0.34).clamp(180.0,240.0)}else if ctx.screen_rect().height()<800.0 {(ctx.screen_rect().height()*0.40).clamp(200.0,300.0)}else if ctx.screen_rect().height()<=900.0 {320.0}else{300.0}).height_range(120.0..=(ctx.screen_rect().height()*if ctx.screen_rect().height()<600.0 {0.31} else {0.5}).max(140.0)).resizable(true).frame(egui::Frame::new().fill(p.surface).inner_margin(egui::Margin::symmetric(16, 12))).show(ctx,|ui| {
            let tab_id = egui::Id::new("inspector_tab");
            let mut tab = ui.ctx().data_mut(|d| *d.get_persisted_mut_or_default::<u8>(tab_id));
            let configured = { let k = &self.config.keys()[self.selected]; !k.steps.is_empty() || !k.long_steps.is_empty() || k.plugin.is_some() };
            let actions_width = 420.0;
            let two_rows = ui.available_width() < actions_width + 295.0;
            let actions = |app: &mut Self, ui: &mut egui::Ui, buttons: &mut Vec<egui::Rect>| {
                let response = ui.add_enabled(!running, theme::primary(tr("Simuler"))).on_hover_text(tr("Déroule les actions dans le journal, sans aucun effet sur le PC")); buttons.push(response.rect); if response.clicked() { app.preview(true); }
                let response = ui.add_enabled(!running, theme::ghost_button(tr("Tester pour de vrai"))).on_hover_text(tr("Exécute réellement les actions dans 3 s, sur la fenêtre active")); buttons.push(response.rect); if response.clicked() { app.preview(false); }
                let response = ui.add(theme::ghost_button(tr("Atelier de blocs"))); buttons.push(response.rect); if response.clicked() { app.show_workflow = true; }
                ui.menu_button("•••", |ui| {
                    if ui.button(tr("Enregistrer dans mes raccourcis enregistrés")).clicked() { app.bind_name=app.config.keys()[app.selected].label.clone();app.save_bind=true;ui.close_menu(); }
                    if ui.add_enabled(!app.config.keys()[app.selected].steps.is_empty(), theme::danger_button(tr("Vider"))).clicked() { app.assign(DragItem::Bind(Key::default()),app.selected);ui.close_menu(); }
                });
            };
            let mut buttons = Vec::new();
            let header_preview = self.presented_key(self.selected);
            let mut header_face = self.plugin_face(self.selected).cloned();
            if let Some(face) = &mut header_face {
                if self.plugin_image_bytes(self.selected, Some(face), &self.config).is_none() { face.image_bytes = None; }
            }
            let header_preview = header_face.as_ref().map_or(header_preview.clone(), |face| self.plugin_render_key(self.selected, header_preview, face, &self.config));
            let header_texture = self.key_previews.texture(ctx, self.selected, &header_preview, self.config.image_size, header_face.as_ref());
            ui.horizontal(|ui| {
                let (mini, _) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::hover());
                ui.painter().rect_filled(mini, 6.0, p.raised);
                if let Ok(texture) = &header_texture { theme::rounded_image(ui.painter(), texture.id(), mini.shrink(3.0), 4.0); }
                ui.label(RichText::new(self.input_name(self.selected)).font(theme::strong(15.0)));
                theme::status_badge(ui, if configured { tr("Action configurée") } else { tr("Touche vide") }, if configured { GREEN } else { p.text_tertiary });
                if !two_rows {
                    ui.allocate_ui_with_layout(Vec2::new(actions_width, 28.0), egui::Layout::right_to_left(egui::Align::Center), |ui| actions(self, ui, &mut buttons));
                }
            });
            if two_rows { ui.horizontal(|ui| actions(self, ui, &mut buttons)); }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mut active_tab_rect = None;
                for (i, ico, label) in [(0u8, Ico::Actions, tr("Action")), (1u8, Ico::Palette, tr("Apparence")), (2u8, Ico::Advanced, tr("Avancé"))] {
                    let button = match iconset::image(ui.ctx(), ico, 14.0) {
                        Some(image) => egui::Button::image_and_text(image, label),
                        None => egui::Button::new(label),
                    }.fill(Color32::TRANSPARENT).stroke(egui::Stroke::NONE);
                    let response = ui.add(button);
                    let clicked = response.clicked();
                    if clicked { tab = i; }
                    if tab == i { active_tab_rect = Some(response.rect); }
                    response.on_hover_text(label);
                }
                if let Some(target) = active_tab_rect {
                    let r = motion::indicator(ui.ctx(), egui::Id::new("inspector_tab_indicator"), target, self.animations());
                    ui.painter().line_segment([r.left_bottom(), r.right_bottom()], egui::Stroke::new(2.0, p.accent));
                }
                if tab == 0 {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let holds = self.can_hold(self.selected);
                        self.long_editor &= holds;
                        let long = ui
                            .add_enabled_ui(holds, |ui| theme::segmented(ui, self.long_editor, tr("Appui long")))
                            .inner
                            .on_disabled_hover_text(tr("Cette commande n’annonce que l’appui, jamais le relâchement."));
                        if long.clicked() { self.long_editor = true; }
                        let long_rect = long.rect;
                        let short = theme::segmented(ui, !self.long_editor, tr("Appui court"));
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("inspector_press_toggle"), short.rect));
                        if short.clicked() { self.long_editor = false; }
                        let target = if self.long_editor { long_rect } else { short.rect };
                        let rect = motion::indicator(ui.ctx(), egui::Id::new("inspector_press_indicator"), target, self.animations());
                        ui.painter().rect_stroke(rect, 7.0, egui::Stroke::new(1.5, p.accent), egui::StrokeKind::Inside);
                    });
                }
            });
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("inspector_button_rects"), buttons));
            ui.ctx().data_mut(|d| d.insert_persisted(tab_id, tab));
            if let Some(shortcut) = extras::discord_shortcut(&self.config.keys()[self.selected]) {
                ui.group(|ui| {
                    ui.label(tr("Discord : configure ce raccourci dans Discord → Paramètres → Raccourcis clavier"));
                    ui.horizontal(|ui| {
                        ui.label(shortcut);
                        if ui.button(tr("Copier")).clicked() { ui.ctx().copy_text(shortcut.to_owned()); }
                    });
                    ui.label(tr("État estimé : NovyDeck ne lit pas l'état réel du micro ni du casque dans Discord."));
                });
            }
            let preview_key = self.presented_key(self.selected);
            let mut preview_face = self.plugin_face(self.selected).cloned();
            if let Some(face) = &mut preview_face {
                if self.plugin_image_bytes(self.selected, Some(face), &self.config).is_none() { face.image_bytes = None; }
            }
            let preview_key = preview_face.as_ref().map_or(preview_key.clone(), |face| self.plugin_render_key(self.selected, preview_key, face, &self.config));
            let preview = self.key_previews.texture(ctx, self.selected, &preview_key, self.config.image_size, preview_face.as_ref());
            let long_editor = self.long_editor;
            let active=self.config.active; let names=self.config.profiles.iter().map(|p|p.name.clone()).collect::<Vec<_>>();
            let pages=self.config.profiles[active].pages.clone();let selected=self.selected;let page_id=self.config.page.clone();let dialog_tx=self.dialog_tx.clone();let image_size=self.config.image_size;
            let source_observation = self.plugin_states.lookup(&self.config, selected, &self.config.keys()[selected]);
            let plugin_catalog = self.plugins.as_ref().map(|m| m.catalog.as_slice());
            let inspector_enabled = self.animations();
            let key=&mut self.config.keys_mut()[selected];
            let mut removed_step=false; let mut changed=false; let mut add_kind=None; let mut record_step=None; let mut open_icons=false; let mut recrop=false; let mut state_icon=None; let mut state_file=None; let mut pick_audio=None; let mut open_workflow=false; let mut open_assistant=false; let mut open_model=false; let mut advanced: Option<u8>=None;
            if let Some(binding)=key.plugin.clone(){
                // Boutons d'abord, à droite : l'identifiant long du plugin est tronqué à gauche.
                let status=self.plugin_errors.get(&binding.plugin).cloned();
                let (plugin_name, action_name) = extras::plugin_names(&binding.plugin, &binding.action, "", self.plugins.as_ref().map(|m| m.catalog.as_slice()).unwrap_or(&[]));
                let row=ui.spacing().interact_size.y;
                ui.allocate_ui_with_layout(egui::vec2(ui.available_width(),row),egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ui.button(tr("Retirer le plugin")).clicked(){key.plugin=None;changed=true;}
                    if self.plugins.as_ref().is_some_and(|m|m.inspector_path(selected).is_some())
                        && ui.button(tr("Réglages du plugin")).clicked(){if let Some(m)=&self.plugins {m.open_inspector(selected);}}
                    let text=trf("Plugin {plugin} · {action} — {status}", &[("plugin", &plugin_name), ("action", &action_name), ("status", &status.as_deref().unwrap_or(tr("Actif")))]);
                    let color=if status.is_some(){theme::WARNING}else{ui.visuals().text_color()};
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center),|ui|{
                        ui.add(egui::Label::new(RichText::new(text).color(color)).truncate())
                            .on_hover_text(format!("{} · {}\n{}",binding.plugin,binding.action,status.as_deref().unwrap_or(tr("Actif"))));
                    });
                });
            }
            if self.flicker.as_ref().is_some_and(|session| session.active()) {self.diagnostic_inspector=Some(ui.max_rect());}
            let width=ui.available_width(); let body_height=ui.available_height().max(40.0);
            // Une seule réservation : l'UI enfant dessine dedans sans allouer une deuxième hauteur.
            let (body, _) = ui.allocate_exact_size(Vec2::new(width, body_height), egui::Sense::hover());
            let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(egui::Layout::left_to_right(egui::Align::Min)));
            let inspector_slide = motion::begin_slide(&body_ui, "inspector_body", (tab as i32) * 2 + i32::from(tab == 0 && long_editor), inspector_enabled);
            motion::fade(&mut body_ui, "inspector_body", (tab, long_editor, selected, &page_id), 0.0, inspector_enabled);
            body_ui.horizontal_top(|ui| {
                let lower = key.image.to_ascii_lowercase();
                let can_recrop = !key.image.is_empty() && !lower.ends_with(".svg") && std::path::Path::new(&key.image).is_file();
                // Hauteur réservée sous l'aperçu : nom + « Changer l'icône », et « Recadrer » quand il est proposé.
                let button_height = ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y;
                let controls = 62.0 + if can_recrop { button_height + ui.spacing().item_spacing.y + 6.0 } else { 0.0 };
                let roomy = body_height >= 150.0;
                let preview_width = (if width < 650.0 { 76.0 } else { 140.0_f32 }).min(if roomy { body_height - controls } else { body_height - 6.0 }).max(40.0);
                // La colonne garde la largeur des boutons même quand l'aperçu rétrécit : pas de libellé sur deux lignes.
                let button_width = if roomy { ui.fonts(|f| f.layout_no_wrap(tr("Changer l'icône").to_owned(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x) + 2.0 * ui.spacing().button_padding.x } else { 0.0 };
                let preview_width_column = preview_width.max(button_width);
                ui.allocate_ui_with_layout(Vec2::new(preview_width_column + 18.0, body_height), egui::Layout::top_down(egui::Align::Center), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(preview_width), egui::Sense::hover());
                    theme::key_face(ui.painter(), rect, true, false);
                    let lcd = rect.shrink(5.0);
                    match &preview {
                        Ok(texture) => theme::rounded_image(ui.painter(), texture.id(), lcd, theme::KEY_LCD_RADIUS),
                        Err(_) => { ui.painter().text(lcd.center(), egui::Align2::CENTER_CENTER, tr("Aperçu indisponible"), egui::FontId::proportional(9.0), p.muted); },
                    }
                    if roomy {
                        ui.label(RichText::new(&key.label).strong());
                        if ui.add(theme::ghost_button(tr("Changer l'icône"))).clicked() { open_icons = true; }
                        if can_recrop
                            && ui.button(tr("Recadrer")).on_hover_text(tr("Ajuster le cadrage de l'image avec aperçu avant validation")).clicked() { recrop = true; }
                    }
                });
                ui.separator();
                ui.allocate_ui_with_layout(Vec2::new((width-preview_width_column-18.0-6.0-3.0*ui.spacing().item_spacing.x).max(100.0),body_height),egui::Layout::top_down(egui::Align::Min),|ui| {
                    if tab == 2 {
                        egui::ScrollArea::vertical().id_salt("inspector_advanced").max_height(body_height).show(ui,|ui|{
                            ui.label(RichText::new(tr("Comportement")).strong());
                            ui.horizontal(|ui|{ui.label(tr("Répéter la macro"));changed|=ui.add(egui::DragValue::new(&mut key.repeat).range(1..=1000)).changed();ui.label(tr("fois à chaque appui"));});
                             ui.horizontal(|ui| {
                                 ui.label(tr("Si une macro est en cours"));
                                 egui::ComboBox::from_id_salt("key_run_mode").selected_text(match key.run_mode.unwrap_or_default() {
                                     crate::model::RunMode::Ignore => tr("Ignorer"), crate::model::RunMode::Restart => tr("Redémarrer"), crate::model::RunMode::Queue => tr("Mettre en attente"),
                                 }).show_ui(ui, |ui| {
                                     changed |= ui.selectable_value(&mut key.run_mode, None, tr("Ignorer (défaut)")).changed();
                                     changed |= ui.selectable_value(&mut key.run_mode, Some(crate::model::RunMode::Restart), tr("Redémarrer")).changed();
                                     changed |= ui.selectable_value(&mut key.run_mode, Some(crate::model::RunMode::Queue), tr("Mettre en attente (5 max)")).changed();
                                 });
                             });
                             ui.horizontal(|ui| { ui.label(tr("Anti-rebond")); changed |= ui.add(egui::DragValue::new(&mut key.debounce_ms).range(0..=60_000)).changed(); ui.label(tr("ms par touche")); });
                            ui.label(RichText::new(trf("Appui court : {short} étape(s) · Appui long : {long} étape(s)", &[("short", &key.steps.len()), ("long", &key.long_steps.len())])).color(p.muted));
                            ui.add_space(8.0);
                            ui.label(RichText::new(tr("Touche")).strong());
                            ui.horizontal(|ui|{
                                if ui.button(tr("Copier la touche")).clicked(){advanced=Some(0);}
                                if ui.button(tr("Coller ici")).clicked(){advanced=Some(1);}
                                if ui.button(tr("Dupliquer vers la touche libre suivante")).clicked(){advanced=Some(2);}
                            });
                            ui.add_space(8.0);
                            ui.label(RichText::new(tr("La simulation ne lance aucune action. Le test réel vise la fenêtre active ; « Arrêter les macros en cours » (Ctrl + Alt + F12) interrompt une exécution.")).size(11.0).color(p.muted));
                        });
                        return;
                    }
                    if tab == 1 {
                        egui::ScrollArea::vertical().id_salt("key_appearance").auto_shrink([false, false]).max_height(body_height).show(ui,|ui| {
                            if key.steps.len()==1 && matches!(key.steps[0],Step::AudioSwitch{..}) {
                                let mut state=None;
                                changed |= icon_ui::audio_options(ui,&mut key.steps[0],&self.audio,&mut state,&dialog_tx,&(active,page_id.clone(),selected,vec![0]));
                                if let Some(state)=state { pick_audio=Some((vec![0],state)); }
                            }
                            if let [Step::AudioSwitch { input, .. }] = key.steps.as_slice() {
                                let input = *input;
                                ui.collapsing(tr("Icône audio automatique"), |ui| {
                                    let mut enabled = key.audio_icon.as_ref().is_some_and(|icon| icon.variant == "switch");
                                    if theme::checkbox(ui, &mut enabled, tr("Activer l’icône audio automatique")).changed() {
                                        key.audio_icon = enabled.then(|| crate::model::AudioIcon { variant: "switch".into(), ..Default::default() });
                                        changed = true;
                                    }
                                    if let Some(icon) = key.audio_icon.as_mut().filter(|_| enabled) {
                                        let choices = if input { &["", "casque", "usb-studio"][..] } else { &["", "headphones", "speakers", "hdmi", "bluetooth", "soundbar"][..] };
                                        for (n, kind) in [("first", &mut icon.first_type), ("second", &mut icon.second_type)] {
                                            egui::ComboBox::from_id_salt(("audio_kind", n)).selected_text(audio_icon_label(kind)).show_ui(ui, |ui| {
                                                for choice in choices { changed |= ui.selectable_value(kind, (*choice).to_owned(), audio_icon_label(choice)).changed(); }
                                            });
                                        }
                                        if !input {
                                            changed |= theme::checkbox(ui, &mut icon.two_state, tr("Icône à deux états")).changed();
                                        }
                                    }
                                });
                            }
                            if let [Step::AppVolume { .. } | Step::DeviceVolume { .. }] = key.steps.as_slice() {
                                let is_app = matches!(key.steps[0], Step::AppVolume { .. });
                                let choices: &[&str] = if is_app {
                                    &["app-generic-ring", "app-generic-bar", "app-browser-ring",
                                        "app-game-ring", "app-voice-ring", "app-music-ring"]
                                } else {
                                    &["master-speaker-ring", "master-speaker-bar"]
                                };
                                ui.collapsing(tr("Icône audio automatique"), |ui| {
                                    let mut enabled = key.audio_icon.as_ref().is_some_and(|icon| choices.contains(&icon.variant.as_str()));
                                    if theme::checkbox(ui, &mut enabled, tr("Activer l’icône audio automatique")).changed() {
                                        key.audio_icon = enabled.then(|| crate::model::AudioIcon { variant: choices[0].into(), ..Default::default() });
                                        changed = true;
                                    }
                                    if let Some(icon) = key.audio_icon.as_mut().filter(|_| enabled) {
                                        egui::ComboBox::from_id_salt("audio_volume_variant")
                                            .selected_text(audio_icon_label(&icon.variant)).show_ui(ui, |ui| {
                                                for choice in choices {
                                                    changed |= ui.selectable_value(&mut icon.variant, (*choice).to_owned(), audio_icon_label(choice)).changed();
                                                }
                                            });
                                    }
                                });
                            }
                        ui.label(RichText::new(tr("Titre sur la touche")).small().color(p.muted));
                        ui.scope(|ui| {
                            // La case tient dans la hauteur du champ : rien ne descend dans l'onglet.
                            ui.spacing_mut().interact_size.y = 18.0;
                            ui.horizontal(|ui| {
                            if ui.add(egui::TextEdit::singleline(&mut key.label).desired_width(200.0).hint_text(tr("Nom de la touche"))).changed() {
                                // Un titre écrit à la main est fait pour être lu sur la touche.
                                key.show_label = (!key.label.is_empty()).then_some(true);
                                changed = true;
                            }
                            let mut shown = !key.label.is_empty() && key.title_shown();
                            let toggle = ui.add_enabled_ui(!key.label.is_empty(), |ui| theme::checkbox(ui, &mut shown, tr("Afficher"))).inner;
                            if toggle.on_hover_text(tr("Sans titre, l’icône est centrée et occupe toute la touche.")).changed() {
                                key.show_label = Some(shown);
                                changed = true;
                            }
                        });
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr("Taille du titre"));
                            changed |= ui.add(egui::Slider::new(&mut key.title_size, 10..=20).show_value(false)).changed();
                            ui.label(format!("{} px", key.title_size));
                        });
                        changed |= theme::checkbox(ui, &mut key.label_overlay, tr("Fond et ombre derrière le titre")).changed();
                        changed|=appearance::color(ui,key);
                        changed|=appearance::icon_tile(ui,key);
                        ui.add_space(10.0);
                        ui.separator();
                        ui.label(RichText::new(tr("Affichage selon l'état")).strong());
                        let mut enabled = key.state_display.is_some();
                        if theme::checkbox(ui, &mut enabled, tr("Adapter la touche à deux états")).changed() {
                            key.state_display = enabled.then(crate::model::StateDisplay::default);
                            if !enabled { key.plugin_state = None; }
                            changed = true;
                        }
                        if enabled && (key.plugin_state.is_some() || key.plugin.is_some() || !crate::plugin_state_display::block_sources(key).is_empty()) {
                            changed |= ui_plugin_state::source_ui(ui, key, source_observation, plugin_catalog);
                        }
                        let plugin_mode = key.plugin_state.is_some();
                        if let Some(display) = &mut key.state_display {
                            ui.push_id("state_display", |ui| {
                                if !plugin_mode { ui.horizontal_wrapped(|ui| {
                                    changed |= ui.radio_value(&mut display.toggle, false, tr("Selon une condition réelle")).changed();
                                    changed |= ui.radio_value(&mut display.toggle, true, tr("Interrupteur : change à chaque appui")).changed();
                                });
                                if !display.toggle { changed |= edit_condition(ui, &mut display.condition, &self.audio, 0); } }
                                let on_title = if plugin_mode || display.toggle { tr("Activé") } else { tr("Quand c'est vrai") };
                                let off_title = if plugin_mode || display.toggle { tr("Désactivé") } else { tr("Sinon") };
                                for (active, title, face) in [(true, on_title, &mut display.on), (false, off_title, &mut display.off)] {
                                    theme::card_frame(theme::palette(ui.ctx())).show(ui, |ui| {
                                        ui.label(RichText::new(title).strong());
                                        let label = face.label.get_or_insert_with(String::new);
                                        changed |= ui.add(egui::TextEdit::singleline(label).hint_text(tr("Titre (vide = aucun titre)"))).changed();
                                        ui.horizontal(|ui| {
                                            let mut color = face.color.unwrap_or(key.color);
                                            if ui.color_edit_button_srgb(&mut color).changed() { face.color = Some(color); changed = true; }
                                            if ui.small_button(tr("Couleur par défaut")).clicked() { face.color = None; changed = true; }
                                        });
                                        ui.horizontal_wrapped(|ui| {
                                            let image = face.image.as_deref().filter(|v| !v.is_empty());
                                            let image_name = image.map(|v| v.rsplit(['/', '\\']).next().unwrap_or(v)).unwrap_or(tr("Icône de la touche"));
                                            ui.add(egui::Label::new(image_name).truncate()).on_hover_text(image.unwrap_or(""));
                                            if ui.button(tr("Galerie")).clicked() { state_icon = Some(active); }
                                            if ui.button(tr("Choisir une image…")).clicked() { state_file = Some(active); }
                                            if ui.small_button(tr("Effacer")).clicked() { face.image = None; changed = true; }
                                        });
                                    });
                                }
                                if !plugin_mode && !display.toggle {
                                    ui.collapsing(tr("Options avancées"), |ui| {
                                        changed |= ui.add(egui::DragValue::new(&mut display.poll_ms).range(250..=600_000).suffix(" ms")).changed();
                                    });
                                }
                            });
                        }
                        if crate::audio::single_switch(&key.steps).is_some(){if ui.button(tr("Icônes par état →")).on_hover_text(tr("Choisir séparément les icônes des deux états audio")).clicked(){open_icons=true;}}else{
                        let actions=appearance::icons(ui,!key.image.is_empty());
                        open_icons|=actions.gallery;
                        if actions.pick_file {
                            let profile=active;let page=page_id.clone();let index=selected;
                            let tx=self.dialog_tx.clone();
                            let assets=self.path.parent().unwrap().join("assets/mes-icones");
                            let size=image_size;
                            std::thread::spawn(move || {
                                let path=rfd::FileDialog::new().add_filter(tr("Image ou vidéo"), &["png","jpg","jpeg","svg","gif","mp4","webm","mov","mkv","avi"]).pick_file();
                                if let Some(path) = path {
                                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
                                    if ext != "svg" {
                                        let _ = tx.send(Some(Box::new(move |app: &mut App| {
                                            app.open_crop_editor(profile, page, index, path, size);
                                        }) as DialogEffect));
                                        return;
                                    }
                                    let video = crate::assets::is_video(&path);
                                    let src = path.clone(); let assets_dir = assets.clone();
                                    if video { let _ = tx.send(Some(Box::new(|app: &mut App| app.log(tr("Conversion de la vidéo…").into())) as DialogEffect)); }
                                    let result = if video {
                                        crate::assets::import_video(&path, &assets, size).map_err(|e| e.to_string())
                                    } else if path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("gif")) {
                                        std::fs::read(&path).map_err(|e| e.to_string()).and_then(|bytes| {
                                            let oversized = image::image_dimensions(&path).map(|(w,h)| w > 512 || h > 512).unwrap_or(false);
                                            if oversized { let _ = tx.send(Some(Box::new(|app: &mut App| app.log(tr("GIF trop grand : réduction automatique à 256 px.").into())) as DialogEffect)); }
                                            crate::assets::import_image(&bytes, &assets, path.file_stem().and_then(|s| s.to_str()).unwrap_or("gif")).map_err(|e| e.to_string())
                                        })
                                    } else { Ok(path) };
                                    let _=tx.send(Some(Box::new(move |app: &mut App| match result {
                                        Ok(path) => {
                                            if let Some(key)=app.config.profiles.get_mut(profile).and_then(|p|p.keys_at_mut(&page)).and_then(|keys|keys.get_mut(index)) {
                                                key.image=path.to_string_lossy().into_owned();app.edited();
                                                if video { app.log(tr("Vidéo convertie en GIF animé.").into()); }
                                            }
                                        }
                                        Err(e) => {
                                            if video && e.contains(crate::assets::FFMPEG_MISSING) {
                                                app.ffmpeg_offer = Some(FfmpegOffer { video: src, assets: assets_dir, size, profile, page, index });
                                            }
                                            app.fail(trf("Import image ou vidéo impossible : {error}", &[("error", &e)]));
                                        }
                                    }) as DialogEffect));
                                }
                            });
                        }
                        if actions.clear {key.image.clear();changed=true;}
                        if let Some(Step::Launch { program, .. }) = key.steps.first() {
                            if !program.trim().is_empty() && ui.button(tr("Utiliser l'icône de l'application")).clicked() {
                                let path = std::path::PathBuf::from(program);
                                let expected = program.clone();
                                let profile = active;
                                let page = page_id.clone();
                                let index = selected;
                                let assets = self.path.parent().unwrap().join("assets/mes-icones");
                                let tx = self.dialog_tx.clone();
                                std::thread::spawn(move || {
                                    let artwork = crate::app_icon::import_key_icon(&path, &assets);
                                    let _ = tx.send(Some(Box::new(move |app: &mut App| {
                                        if let Some(key) = app.config.profiles.get_mut(profile).and_then(|p| p.keys_at_mut(&page)).and_then(|keys| keys.get_mut(index)) {
                                            if matches!(key.steps.first(), Some(Step::Launch { program, .. }) if program == &expected) && apply_app_artwork(key, artwork) {
                                                app.edited();
                                            }
                                        }
                                    }) as DialogEffect));
                                });
                            }
                        }

                        }
                        ui.horizontal(|ui| {
                        ui.label(tr("Taille de l’icône"));
                            if ui.small_button(tr("Défaut")).on_hover_text(tr("Remettre la taille de l’icône à 100 %")).clicked() && key.icon_scale != 100 {
                                key.icon_scale = 100; changed = true;
                            }
                        });
                        changed |= ui.add(egui::Slider::new(&mut key.icon_scale, 20..=200).suffix(" %")).changed();
                        });
                        return;
                    }
                    let mut enable_onoff = false;
                    if !long_editor {
                        if let Some(index) = key.steps.iter().position(|s| matches!(s, Step::Toggle { .. })) {
                            ui.label(RichText::new(tr("Basculer entre deux actions")).strong());
                            if key.steps.len() > 1 {
                                ui.label(RichText::new(tr("Étapes supplémentaires hors ON/OFF : elles s'exécutent à chaque appui.")).color(theme::WARNING));
                            }
                            let mut branch_edit = None;
                            let mut edited_branch = 0;
                            if let Step::Toggle { a, b } = &mut key.steps[index] {
                                let tab_id = ui.id().with("onoff_action_tab");
                                let selected_id = ui.id().with("onoff_selected_step");
                                let mut branch = ui.ctx().data_mut(|d| *d.get_persisted_mut_or_default::<u8>(tab_id)).min(1);
                                let mut selected_step = ui.ctx().data_mut(|d| *d.get_persisted_mut_or_default::<usize>(selected_id));
                                // Cards and the selected block editor share one scroll area so compact inspectors reach every field.
                                egui::ScrollArea::vertical().id_salt("onoff_branch_scroll")
                                    .auto_shrink([false, false]).max_height((body_height - 32.0).max(120.0)).show(ui, |ui| {
                                        let mut card_changed = false;
                                        {
                                            let mut show_card = |ui: &mut egui::Ui, choice: u8, steps: &mut Vec<Step>| {
                                                card_changed |= onoff_branch_card(ui, steps, choice, &mut branch, &mut selected_step,
                                                    &names[active], plugin_catalog.unwrap_or(&[]), &mut removed_step, &mut branch_edit);
                                            };
                                        if ui.available_width() >= 360.0 {
                                            ui.columns(2, |columns| {
                                                show_card(&mut columns[0], 0, a);
                                                show_card(&mut columns[1], 1, b);
                                            });
                                        } else {
                                            show_card(ui, 0, a);
                                            show_card(ui, 1, b);
                                        }
                                        }
                                        changed |= card_changed;
                                        ui.add_space(8.0);
                                        edited_branch = branch as usize;
                                        let steps = if branch == 0 { &mut *a } else { &mut *b };
                                        changed |= onoff_branch_ui(ui, steps, edited_branch, selected_step, index, &names, &pages,
                                            &self.audio, &dialog_tx, &(active, page_id.clone(), selected, vec![index]),
                                            &mut record_step, &mut pick_audio);
                                    });
                                ui.ctx().data_mut(|d| { d.insert_persisted(tab_id, branch); d.insert_persisted(selected_id, selected_step); });
                            }
                            if let (Some(edit), Some(crate::model::PluginStateTarget::Block { path })) = (branch_edit, &mut key.plugin_state) {
                                if path.len() >= 3 && path[0] == index && path[1] == edited_branch {
                                    let clear = match edit {
                                        OnOffBranchEdit::Remove(i) => {
                                            let selected_source = path[2] == i;
                                            if path[2] > i { path[2] -= 1; }
                                            selected_source
                                        }
                                        OnOffBranchEdit::Replace(i) => path[2] == i,
                                    };
                                    if clear { key.plugin_state = None; }
                                }
                            }
                        }
                    }
                    if !long_editor {
                        if let Some(initial_up) = crate::model::single_key_direction(key) {
                            let mut enabled = key.switch_direction_up.is_some();
                            if theme::checkbox(ui, &mut enabled, tr("Touche unique : appui court inverse le sens, maintien ajuste")) .changed() {
                                key.switch_direction_up = enabled.then_some(initial_up);
                                if enabled {
                                    match &mut key.steps[0] {
                                        Step::AppVolume { hold_accelerate, step, .. }
                                        | Step::DeviceVolume { hold_accelerate, step, .. } => {
                                            *hold_accelerate = true;
                                            *step = 1;
                                        }
                                        _ => {}
                                    }
                                }
                                changed = true;
                            }
                        }
                    }
                    if long_editor || !(key.steps.len() == 1 && matches!(key.steps[0], Step::Toggle { .. })) {
                    let has_toggle = key.steps.iter().any(|step| matches!(step, Step::Toggle { .. }));
                    let has_navigation = key.steps.iter().any(|step| matches!(step.active(),
                        Step::Page { .. } | Step::Folder { .. } | Step::Back | Step::PageNext |
                        Step::PagePrevious | Step::Profile { .. }));
                    let key_long_empty = key.long_steps.is_empty();
                    let key_repeat = key.repeat;
                    let steps = if long_editor { &mut key.long_steps } else { &mut key.steps };
                    if long_editor { ui.label(RichText::new(tr("L’atelier de blocs modifie uniquement l’appui court. Pour un fichier, renseigne son chemin dans l’action.")).small().color(p.muted)); }
                    ui.horizontal(|ui|{
                        ui.label(RichText::new(trf("Actions · {steps} étape(s)", &[("steps", &steps.len())])).strong());
                        if !long_editor {
                            if ui.add_enabled(!has_toggle && !has_navigation, egui::Button::new(tr("Actions ON/OFF")))
                                .on_hover_text(if has_navigation { tr("La navigation ne peut pas être placée dans une action ON/OFF.") } else { tr("Le premier appui lance Action 1 ; le suivant lance Action 2. Les actions existantes deviennent Action 1.") }).clicked() {
                                enable_onoff = true;
                            }
                        }
                        iconset::menu(ui, Ico::Add, tr("Ajouter"), |ui| {
                            let available = (ui.ctx().screen_rect().height() - 64.0).max(160.0);
                            egui::ScrollArea::vertical().id_salt("key_add_action_menu")
                                .auto_shrink([false, false]).max_height(available).show(ui, |ui| {
                                    for (i, label) in crate::automation::NAMES.iter().enumerate() {
                                        if ui.add_enabled(steps.len() < 256, iconset::button(ui.ctx(), iconset::for_step(&crate::automation::step(i)), tr(*label))).clicked() {
                                            add_kind = Some(i);
                                            ui.close_menu();
                                        }
                                    }
                                });
                        });
                    });
                    let mut remove=None;let mut movement=None;
                    egui::ScrollArea::vertical().id_salt("step_list").auto_shrink([false, false]).max_height((body_height-40.0).max(100.0)).show(ui,|ui| {
                        if steps.is_empty(){ui.add_space(8.0);if let Some(image)=iconset::image(ui.ctx(), Ico::Actions, 20.0){ui.add(image);}ui.label(RichText::new(tr("Glisse une action ou un raccourci sur cette touche.")).font(theme::strong(15.0)));ui.scope(|ui| {ui.set_max_width(ui.available_width().min(580.0));ui.add(egui::Label::new(RichText::new(tr("La bibliothèque à droite propose des raccourcis prêts à l’emploi. Tu peux ensuite combiner et modifier leurs actions ici.")).color(p.text_tertiary)).wrap());});ui.add_space(6.0);}
                        if steps.is_empty(){ui.horizontal_wrapped(|ui| {if ui.add(theme::ghost_button(tr("Ouvrir l’Atelier de blocs"))).clicked(){open_workflow=true;}if ui.add(theme::ghost_button(tr("Partir d’un modèle"))).clicked(){open_model=true;}if ui.add(theme::ghost_button(tr("Demander à l’IA"))).clicked(){open_assistant=true;}});}
                        let count=steps.len();
                        for(i,step) in steps.iter_mut().enumerate(){ui.push_id(i,|ui|{
                            egui::Frame::new().fill(p.raised).corner_radius(10).inner_margin(10).show(ui,|ui| {
                                ui.set_max_width(ui.available_width());
                                ui.horizontal(|ui|{
                                    egui::Frame::new().fill(p.accent_soft).corner_radius(20).inner_margin(egui::Margin::symmetric(6, 3)).show(ui, |ui| { ui.label(RichText::new(format!("{:02}",i+1)).color(p.accent).size(11.0)); });
                                    ui.label(RichText::new(tr(step.name())).font(theme::strong(12.0)));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                                        if ui.add(theme::ghost_button("×").small()).on_hover_text(tr("Supprimer cette étape")).clicked(){remove=Some(i);}
                                        if ui.add_enabled(i+1<count,theme::ghost_button("↓").small()).clicked(){movement=Some((i,i+1));}
                                        if ui.add_enabled(i>0,theme::ghost_button("↑").small()).clicked(){movement=Some((i,i-1));}
                                    });
                                });
                                if matches!(step,Step::AutoHotkey{..}) {ui.label(RichText::new(tr("Pas besoin d’écrire du code : compose tes actions dans l’Atelier de blocs")).small().color(p.muted));if ui.button(tr("Ouvrir l’Atelier de blocs")).clicked(){open_workflow=true;}}
                                let hold_eligible = !long_editor && count == 1 && key_long_empty && key_repeat == 1;
                                let mut record=false;let mut audio_icon=None;changed|=edit_step(ui,step,&names,&pages,&mut record,&self.audio,&mut audio_icon,&dialog_tx,&(active,page_id.clone(),selected,vec![i]),hold_eligible);if let Some(state)=audio_icon{pick_audio=Some((vec![i],state));}if record && !long_editor {record_step=Some(vec![i]);}
                            });
                        });}
                    });
                    if let Some(i)=remove{steps.remove(i);changed=true;removed_step=true;}if let Some((a,b))=movement{steps.swap(a,b);changed=true;}
                    }
                    if enable_onoff {
                        if let Some(binding) = key.plugin.take() {
                            key.steps.insert(0, Step::PluginAction {
                                plugin: binding.plugin,
                                action: binding.action,
                                settings: binding.settings,
                                label: String::new(),
                            });
                            if key.plugin_state == Some(crate::model::PluginStateTarget::Direct) {
                                key.plugin_state = Some(crate::model::PluginStateTarget::Block {
                                    path: vec![0],
                                });
                            }
                            key.steps.push(Step::Toggle { a: Vec::new(), b: Vec::new() });
                        } else {
                            let original = std::mem::take(&mut key.steps);
                            key.steps.push(Step::Toggle { a: original, b: Vec::new() });
                            if let Some(crate::model::PluginStateTarget::Block { path }) = &mut key.plugin_state {
                                let mut wrapped = vec![0, 0];
                                wrapped.extend(path.iter().copied());
                                *path = wrapped;
                            }
                        }
                        changed = true;
                    }
                });
            });
            motion::end_slide(&body_ui, inspector_slide);
            match advanced { Some(0)=>self.copy_key(), Some(1)=>self.paste_key(self.selected), Some(2)=>self.duplicate_key(self.selected), _=>{} }
            if open_workflow || open_model || open_assistant { self.show_workflow = true; }
            if open_assistant { self.workshop_chat.open = true; self.pending_chat_focus = true; }
            if let Some(path)=record_step {self.recording=Some((active,self.config.page.clone(),self.selected,path,self.gate.enabled));self.recording_error.clear();self.gate.enabled=false;self.pause_keys();self.refresh_hotkeys();}
            if changed {self.edited(); if removed_step {self.log(tr("Étape retirée — Ctrl+Z pour annuler").into());}}
            if open_icons{self.open_icon_gallery(None);}
            if recrop {
                let path = std::path::PathBuf::from(&self.config.keys()[selected].image);
                let page = self.config.page.clone();
                self.open_crop_editor(active, page, selected, path, self.config.image_size);
            }if let Some(target)=pick_audio{self.open_icon_gallery(Some(target));}
            if let Some(active)=state_icon { self.open_state_icon_gallery(active); }
            if let Some(active)=state_file {
                let target = icon_ui::Target { profile: self.config.active, page: self.config.page.clone(), key: selected, destination: icon_ui::Destination::State(active) };
                let tx = self.dialog_tx.clone();
                std::thread::spawn(move || {
                    let path = rfd::FileDialog::new().add_filter(tr("Image"), &["png", "jpg", "jpeg"]).pick_file();
                    if let Some(path) = path {
                        let _ = tx.send(Some(Box::new(move |app: &mut App| {
                            if let Err(error) = app.import_icon_from(&target, &path) {
                                app.fail(trf("Import impossible : {error}", &[("error", &error)]));
                            }
                        }) as DialogEffect));
                    }
                });
            }
            if let Some(i)=add_kind {if i==12{self.create_page(true);}else if long_editor {
                let action = catalog::action(i,&names[active]);
                self.config.keys_mut()[selected].long_steps.extend(action.steps);
                self.edited();
            }else{self.assign(DragItem::Action(catalog::action(i,&names[active])),self.selected);}}

        });
    }

    /// Une touche de la grille : face, aperçu LCD, repères et interactions.
    /// Commun au châssis SVG (5 × 3, `chassis` = échelle) et à l'ancien habillage (autres formats).
    #[allow(clippy::too_many_arguments)]
    fn deck_key(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        i: usize,
        r: egui::Rect,
        response: egui::Response,
        kind: Kind,
        scale: f32,
    ) {
        let p = theme::palette(ctx);

        let mut key = self.presented_key(i);
        let mut face = self.plugin_face(i).cloned();
        if let Some(value) = &mut face {
            let rendered = self.plugin_render_key(i, key, value, &self.config);
            if self
                .plugin_image_bytes(i, Some(value), &self.config)
                .is_none()
            {
                value.image_bytes = None;
            }
            key = rendered;
        }
        let selected = i == self.selected;
        let flashing = self
            .last_key
            .is_some_and(|(idx, t)| idx == i && t.elapsed() < Duration::from_millis(350));
        let hovering = response.hovered()
            || (self.drag.moving() && self.drag.position.is_some_and(|pos| r.contains(pos)));
        let enabled = self.animations();
        let hover = ctx.animate_bool_with_time(
            egui::Id::new(("deck_face_hover", r.min.x.to_bits(), r.min.y.to_bits())),
            hovering,
            if enabled { 0.12 } else { 0.0 },
        );
        let drag_over =
            enabled && self.drag.moving() && self.drag.position.is_some_and(|pos| r.contains(pos));
        let magnetic = ctx.animate_bool_with_time(
            egui::Id::new(("drag_magnet", i)),
            drag_over,
            if enabled { 0.12 } else { 0.0 },
        );
        let pop = self
            .drag_visual
            .as_ref()
            .filter(|v| v.phase == 1 && v.target.is_some_and(|(idx, _)| idx == i))
            .map_or(1.0, |v| {
                let t = ((ctx.input(|input| input.time) - v.started - 0.16) / 0.32) as f32;
                if t <= 0.0 || t >= 1.0 {
                    1.0
                } else if t < 0.38 {
                    1.0 + 0.14 * motion::ease_out(t / 0.38)
                } else if t < 0.72 {
                    1.14 - 0.17 * motion::ease_out((t - 0.38) / 0.34)
                } else {
                    0.97 + 0.03 * motion::ease_out((t - 0.72) / 0.28)
                }
            });
        let bounce_id = egui::Id::new(("deck_key_bounce", i));
        // Lire le clic AVANT data_mut : clicked() lit ctx.input, ce qui bloquerait sous le verrou.
        let clicked = response.clicked();
        let clicks = ctx.data_mut(|d| {
            let count = d.get_temp_mut_or_default::<u64>(bounce_id);
            if clicked {
                *count += 1;
            }
            *count
        });
        let phase = motion::progress(ctx, bounce_id.with("phase"), clicks, 0.26, enabled);
        let shrink = if clicks == 0 || !enabled {
            1.0
        } else {
            motion::bounce(phase)
        };
        let painted = egui::Rect::from_center_size(
            r.center() - Vec2::new(0.0, 2.0 * hover * scale),
            r.size() * shrink * (1.0 + 0.06 * magnetic) * pop,
        );
        let file_drop_hovered = ctx.input(|i| !i.raw.hovered_files.is_empty())
            && resolve_file_drop_target(
                self.file_drop_pointer(ctx),
                &self.drop_targets,
                Some(self.selected),
                self.config.keys(),
            ) == Some(i);
        if magnetic > 0.0 || file_drop_hovered {
            let glow = if file_drop_hovered { 1.0 } else { magnetic };
            ui.painter().rect_filled(
                painted.expand(5.0),
                15.0,
                p.accent.gamma_multiply(0.30 * glow),
            );
            ui.painter().rect_stroke(
                painted.expand(3.0),
                12.0,
                egui::Stroke::new(2.0, p.accent.gamma_multiply(glow)),
                egui::StrokeKind::Outside,
            );
        }
        let color = motion::deck_color(ctx, self.preferences.deck_color, enabled);
        let empty = key.steps.is_empty() && key.image.is_empty() && key.label.is_empty();
        let configured = !empty || !key.long_steps.is_empty() || face.is_some();
        let look = crate::deck_mockup::Look {
            selected,
            flashing,
            hover,
            configured,
        };
        let (lcd, lcd_radius) = match kind {
            Kind::Key => crate::deck_mockup::paint_key(ui.painter(), painted, look, color),
            Kind::Screen(_) => {
                // Comme sur le deck : la touche entière au milieu, sur la couleur de son fond.
                let [red, green, blue] = if key.background { key.color } else { [0; 3] };
                let radius = (painted.width().min(painted.height()) * 0.07).max(2.0);
                let back = Color32::from_rgb(red, green, blue);
                crate::deck_mockup::paint_screen(ui.painter(), painted, radius, back, look);
                let side = painted.width().min(painted.height());
                (
                    egui::Rect::from_center_size(painted.center(), Vec2::splat(side)),
                    radius,
                )
            }
            _ => {
                let icon =
                    crate::deck_mockup::paint_control(ui.painter(), painted, kind, look, color);
                (icon, icon.width() * 0.24)
            }
        };
        // Sur une commande, l'icône seule reste lisible ; elle a son propre cache, car
        // l'inspecteur montre la même touche avec son titre.
        let label = key.label.clone();
        let mut cache = i;
        if !kind.has_screen() {
            cache += CONTROL_PREVIEWS;
            if !key.steps.is_empty() || !key.image.is_empty() {
                key.label.clear();
            }
        }
        if lcd.width() > 1.0 {
            match self
                .key_previews
                .texture(ctx, cache, &key, self.config.image_size, face.as_ref())
            {
                Ok(texture) => theme::rounded_image(ui.painter(), texture.id(), lcd, lcd_radius),
                Err(error) => {
                    ui.painter().text(
                        lcd.center(),
                        egui::Align2::CENTER_CENTER,
                        tr("Aperçu indisponible"),
                        egui::FontId::proportional(9.0),
                        p.muted,
                    );
                    ui.painter().text(
                        lcd.left_top(),
                        egui::Align2::LEFT_TOP,
                        "!",
                        egui::FontId::proportional(12.0),
                        Color32::LIGHT_RED,
                    );
                    let _ = error;
                }
            }
        }
        // Rien par-dessus l'image : icônes et titres restent nets.
        if matches!(kind, Kind::Screen(_)) {
            crate::deck_mockup::rim(ui.painter(), painted, lcd_radius, look);
        }
        // Editing hints never alter the image sent to the LCD.
        if !key.long_steps.is_empty() && kind.has_screen() {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    lcd.right_top() - Vec2::new(17.0, 0.0),
                    Vec2::new(17.0, 16.0),
                ),
                3.0,
                p.surface,
            );
            ui.painter().text(
                lcd.right_top() + Vec2::new(-8.0, 8.0),
                egui::Align2::CENTER_CENTER,
                "L",
                egui::FontId::proportional(11.0),
                p.ink,
            );
        }
        if empty && kind.has_screen() {
            theme::symbol(
                ui.painter(),
                r.center(),
                r.width().min(r.height()) * 0.22,
                8,
                p.muted,
            );
        }
        if self.config.keys().get(i).is_some_and(|key| {
            crate::model::validate_key_in_profile(
                key,
                &self.config,
                &self.config.profiles[self.config.active],
            )
            .is_err()
        }) {
            ui.painter().circle_filled(
                r.left_top() + Vec2::new(10.0, 10.0),
                4.0,
                Color32::from_rgb(242, 126, 106),
            );
        }
        let on_light = crate::deck_chassis::light(self.preferences.deck_color);
        let badge = |at, align, size, color| {
            ui.painter().text(
                at,
                align,
                self.key_badge(i),
                egui::FontId::proportional(size),
                color,
            );
        };
        let number_room = self
            .grid()
            .mockup
            .as_ref()
            .map_or(f32::INFINITY, |mockup| mockup.row_gap() * r.height());
        let size = (10.0 * scale).clamp(5.0, 10.0).min(number_room * 0.85);
        match kind {
            // Sous la touche, dans l'écart entre deux rangées.
            // Rangées serrées (Loupedeck) : pas la place d'un numéro lisible, l'infobulle le donne.
            Kind::Key if size < 4.0 => {}
            Kind::Key => badge(
                r.right_bottom() + Vec2::new(0.0, scale),
                egui::Align2::RIGHT_TOP,
                size,
                if on_light {
                    Color32::from_rgb(32, 40, 53)
                } else {
                    p.text_tertiary
                },
            ),
            Kind::Screen(_) if empty => badge(
                r.right_bottom() - Vec2::splat(3.0),
                egui::Align2::RIGHT_BOTTOM,
                (r.height() * 0.16).clamp(5.0, 10.0),
                Color32::from_white_alpha(130),
            ),
            Kind::Knob
            | Kind::Lever
            | Kind::RoundButton
            | Kind::SquareButton
            | Kind::Pedal
            | Kind::TouchBar
                if !configured =>
            {
                let drop = match kind {
                    Kind::Knob => r.height() * 0.08,
                    Kind::Lever => r.height() * 0.20,
                    Kind::Pedal => r.height() * 0.34,
                    _ => 0.0,
                };
                badge(
                    r.center() + Vec2::new(0.0, drop),
                    egui::Align2::CENTER_CENTER,
                    (r.height().min(r.width()) * 0.30).clamp(5.0, 13.0),
                    if on_light && kind != Kind::TouchBar {
                        Color32::from_black_alpha(170)
                    } else {
                        Color32::from_white_alpha(170)
                    },
                )
            }
            _ => {}
        }
        self.drag_sources.push((
            r.intersect(ui.clip_rect()),
            DragItem::Position(self.config.active, self.config.page.clone(), i),
        ));
        self.drop_targets.push((r.intersect(ui.clip_rect()), i));
        if response.clicked() {
            self.selected = i;
            self.retarget_gallery();
        }
        response.context_menu(|ui| {
            if ui.button(tr("Copier")).clicked() {
                self.selected = i;
                self.copy_key();
                ui.close_menu();
            }
            if ui
                .add_enabled(self.clipboard.is_some(), egui::Button::new("Coller"))
                .clicked()
            {
                self.paste_key(i);
                ui.close_menu();
            }
            if ui
                .button(tr("Dupliquer vers la prochaine touche vide"))
                .clicked()
            {
                self.duplicate_key(i);
                ui.close_menu();
            }
            if ui.button(tr("Vider")).clicked() {
                self.assign(DragItem::Bind(Key::default()), i);
                ui.close_menu();
            }
        });
        if response.double_clicked() {
            if let Some(step @ Step::Folder { .. }) = key.steps.first() {
                self.navigate(step.clone());
            }
        }

        response.on_hover_text(trf("{input} · {label}\nGlisse depuis la bibliothèque pour affecter un raccourci. Glisse une touche sur une autre pour les échanger.", &[("input", &self.input_name(i)), ("label", &label)]));
    }
    fn deck(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        let grid = self.grid();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(12))
            .show(ctx, |ui| {
                if self.flicker.as_ref().is_some_and(|session| session.active()) {
                    self.diagnostic_deck = Some(ui.max_rect());
                }
                let scene = ui.max_rect().shrink(2.0);
                theme::rounded_gradient(ui.painter(), scene, 14.0, p.surface, p.raised);
                let file_drag_hover = ctx.input(|i| !i.raw.hovered_files.is_empty());
                if file_drag_hover {
                    ui.painter().rect_filled(scene, 14.0, p.accent.gamma_multiply(0.08));
                    ui.painter().rect_stroke(
                        scene,
                        14.0,
                        egui::Stroke::new(2.5, p.accent),
                        egui::StrokeKind::Inside,
                    );
                    let banner = if let Some(target) = resolve_file_drop_target(
                        self.file_drop_pointer(ctx),
                        &self.drop_targets,
                        Some(self.selected),
                        self.config.keys(),
                    ) {
                        trf(
                            "Dépose une application sur la touche {key}",
                            &[("key", &self.key_badge(target))],
                        )
                    } else {
                        tr("Dépose une application (.exe, .lnk, .url, .appref-ms)").into()
                    };
                    ui.painter().text(
                        egui::pos2(scene.center().x, scene.top() + 18.0),
                        egui::Align2::CENTER_CENTER,
                        banner,
                        egui::FontId::proportional(13.0),
                        p.accent,
                    );
                } else {
                    ui.painter().rect_stroke(scene, 14.0, egui::Stroke::new(1.0, p.hairline), egui::StrokeKind::Inside);
                }
                let in_folder = !self.config.page.is_empty()
                    && self.config.profiles[self.config.active]
                        .pages
                        .iter()
                        .any(|page| page.id == self.config.page && page.folder);
                let non_folder_pages: Vec<_> = self.config.profiles[self.config.active]
                    .pages
                    .iter()
                    .filter(|page| !page.folder)
                    .collect();
                let total_pages = 1 + non_folder_pages.len();
                let current_page_num = if self.config.page.is_empty() {
                    1
                } else {
                    non_folder_pages
                        .iter()
                        .position(|page| page.id == self.config.page)
                        .map(|idx| idx + 2)
                        .unwrap_or(1)
                };
                // En-tête de la scène : titre et aide à gauche, pagination groupée à droite,
                // le tout dans la marge intérieure de la carte (rien ne déborde du cadre).
                let show_help = ctx.screen_rect().width() >= 1200.0
                    && ctx.screen_rect().height() >= 700.0
                    && self.config.keys().iter().all(|key| key.steps.is_empty() && key.plugin.is_none());
                // Fenêtre basse : en-tête resserré pour laisser la hauteur au deck.
                let compact = ctx.screen_rect().height() < 700.0;
                egui::Frame::new()
                    .inner_margin(egui::Margin { left: 18, right: 14, top: if compact { 2 } else { 10 }, bottom: 0 })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.set_min_height(if compact { 24.0 } else { 32.0 });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if in_folder {
                                    let name = self.config.profiles[self.config.active]
                                        .pages
                                        .iter()
                                        .find(|page| page.id == self.config.page)
                                        .map(|page| page.name.clone())
                                        .unwrap_or_default();
                                    ui.label(RichText::new(name).font(theme::strong(13.0)));
                                    ui.label(RichText::new(tr("DOSSIER")).size(11.0).color(p.muted));
                                    if ui.add(theme::ghost_button(tr("← Retour"))).clicked() {
                                        self.navigate(Step::Back);
                                    }
                                } else {
                                    let several = total_pages > 1;
                                    egui::Frame::new()
                                        .fill(p.sunken)
                                        .stroke(egui::Stroke::new(1.0, p.hairline))
                                        .corner_radius(9)
                                        .inner_margin(egui::Margin::same(3))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            if theme::chevron_button(ui, false, several)
                                                .on_hover_text(tr("Page suivante"))
                                                .clicked()
                                            {
                                                self.navigate(Step::PageNext);
                                            }
                                            ui.add(egui::Label::new(
                                                RichText::new(trf(
                                                    "Page {current} / {total}",
                                                    &[("current", &current_page_num), ("total", &total_pages)],
                                                ))
                                                .size(12.0)
                                                .color(p.text_secondary),
                                            ).selectable(false));
                                            if theme::chevron_button(ui, true, several)
                                                .on_hover_text(tr("Page précédente"))
                                                .clicked()
                                            {
                                                self.navigate(Step::PagePrevious);
                                            }
                                        });
                                }
                                if !self.config.page.is_empty() {
                                    ui.menu_button(tr("Renommer"), |ui| {
                                        if let Some(page) = self.config.profiles[self.config.active]
                                            .pages
                                            .iter_mut()
                                            .find(|page| page.id == self.config.page)
                                        {
                                            if ui.text_edit_singleline(&mut page.name).changed() {
                                                self.edited();
                                            }
                                        }
                                    });
                                }
                                // Titre : prend la place restante, tronqué avec infobulle si besoin.
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    let name = self.config.profiles[self.config.active].name.clone();
                                    ui.add(egui::Label::new(RichText::new(&name).font(theme::strong(if compact { 17.0 } else { 20.0 }))).truncate())
                                        .on_hover_text(&name);
                                    if self.auto_active {
                                        ui.label(RichText::new(format!("Auto : {name}")).small().color(p.muted));
                                    }
                                });
                            });
                        });
                        if show_help {
                            ui.add(egui::Label::new(
                                RichText::new(tr("Glisse un raccourci sur une touche, puis personnalise ses actions dans l’inspecteur."))
                                    .size(12.0)
                                    .color(p.muted),
                            ).truncate());
                        }
                    });
                // Changement de page, de dossier ou de profil : les touches apparaissent en fondu.
                motion::fade(ui, "deck_page", (self.config.active, self.config.page.clone()), 0.2, self.animations());
                if !self.config.trail.is_empty() {
                    let profile = &self.config.profiles[self.config.active];
                    let path = self
                        .config
                        .trail
                        .iter()
                        .chain(std::iter::once(&self.config.page))
                        .map(|id| {
                            profile
                                .pages
                                .iter()
                                .find(|p| &p.id == id)
                                .map(|p| p.name.as_str())
                                .unwrap_or("Page 1")
                        })
                        .collect::<Vec<_>>()
                        .join("  ›  ");
                    ui.label(RichText::new(path).small().color(p.muted));
                }
                let active_keys = self.device_keys();
                if active_keys < self.config.keys().len() {
                    ui.label(RichText::new(trf("{keys} touches supplémentaires conservées, masquées sur ce périphérique", &[("keys", &(self.config.keys().len() - active_keys))])).small().color(p.muted));
                }
                ui.add_space(if ctx.screen_rect().height() < 700.0 { 2.0 } else { 4.0 });
                let page_index = self.config.profiles[self.config.active].pages.iter()
                    .position(|page| page.id == self.config.page).map_or(0, |index| index as i32 + 1);
                let deck_slide = motion::begin_slide(ui, "deck_page_grid", page_index, self.animations());
                if let Some(mockup) = &grid.mockup {
                    let mut available = ui.available_rect_before_wrap().intersect(ctx.screen_rect());
                    let hints = grid.hints();
                    if !hints.is_empty() && available.height() > 190.0 {
                        let line = egui::Rect::from_min_max(
                            egui::pos2(available.left() + 12.0, available.bottom() - 18.0),
                            egui::pos2(available.right() - 12.0, available.bottom()),
                        );
                        available.set_bottom(line.top());
                        let text = hints.join("  ·  ");
                        ui.put(
                            line,
                            egui::Label::new(RichText::new(&text).size(11.0).color(p.muted))
                                .truncate(),
                        )
                        .on_hover_text(hints.join("\n"));
                    }
                    let placed = crate::deck_mockup::Placed::fit(mockup.size, available);
                    let color =
                        motion::deck_color(ctx, self.preferences.deck_color, self.animations());
                    crate::deck_mockup::paint_body(ui.painter(), mockup, &placed, color);
                    if self.flicker.as_ref().is_some_and(|session| session.active()) {
                        self.diagnostic_key_width = placed.map(mockup.slots[0].rect).width();
                    }
                    for (i, slot) in mockup.slots.iter().enumerate() {
                        let r = placed.map(slot.rect);
                        let response = ui.interact(
                            r,
                            ui.id().with(("deck_key", i)),
                            egui::Sense::click_and_drag(),
                        );
                        let scale = r.width().min(r.height()) / crate::deck_chassis::FACE_SIZE.x;
                        self.deck_key(ctx, ui, i, r, response, slot.kind, scale);
                    }
                } else {
                    // Châssis SVG (couche 1), faces dynamiques (couche 2), aperçus LCD (couche 3).
                    // Bornée à l'écran : à la première image, la zone disponible peut être démesurée.
                    let available = ui.available_rect_before_wrap().intersect(ctx.screen_rect());
                    let chassis = crate::deck_chassis::fit(available);
                    // Ombre portée douce sous le châssis (pas de halo coloré) : couches noires
                    // décalées vers le bas, d'opacité décroissante.
                    let dark = ctx.style().visuals.dark_mode;
                    for layer in 0..10 {
                        let grow = 2.0 + layer as f32 * 3.0;
                        let alpha = if dark { 14 - layer as u8 } else { 7 - (layer as u8 / 2) };
                        ui.painter().rect_filled(
                            chassis.translate(Vec2::new(0.0, 6.0 + layer as f32 * 1.2)).expand(grow),
                            egui::CornerRadius::same((34.0 + grow).min(255.0) as u8),
                            Color32::from_black_alpha(alpha),
                        );
                    }
                    ui.allocate_rect(egui::Rect::from_min_max(available.min, egui::pos2(available.max.x, chassis.max.y)), egui::Sense::hover());
                    let s = crate::deck_chassis::scale(chassis);
                    let width = crate::deck_chassis::FACE_SIZE.x * s;
                    if self.flicker.as_ref().is_some_and(|session| session.active()) {
                        self.diagnostic_key_width = width;
                    }
                    if !crate::deck_chassis::paint(ui.painter(), chassis, motion::deck_color(ctx, self.preferences.deck_color, self.animations())) {
                        theme::device_shell(ui.painter(), chassis);
                    }
                    for i in 0..grid.keys {
                        let r = crate::deck_chassis::face(chassis, i);
                        let response = ui.interact(r, ui.id().with(("deck_key", i)), egui::Sense::click_and_drag());
                        self.deck_key(ctx, ui, i, r, response, Kind::Key, s);
                    }
                    ui.painter().text(
                        crate::deck_chassis::svg_point(chassis, egui::pos2(700.0, 802.0)),
                        egui::Align2::CENTER_CENTER,
                        "NOVYDECK",
                        egui::FontId::proportional((20.0 * s).clamp(7.0, 12.0)),
                        if crate::deck_chassis::light(self.preferences.deck_color) { Color32::from_rgb(36, 44, 58) } else { Color32::from_rgba_unmultiplied(150, 172, 204, 150) },
                    );
                }
                motion::end_slide(ui, deck_slide);
            });
    }
    /// Choix du deck dessiné sans matériel ; un deck branché s'affiche toujours lui-même.
    fn preview_deck_picker(&mut self, ui: &mut egui::Ui) {
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Deck affiché")).strong());
            if self.device_model.is_some() {
                ui.label(tr("Celui qui est branché"));
                return;
            }
            let current = self
                .preview_grid
                .as_ref()
                .map_or(crate::devices::MODELS[0].name, |grid| grid.name.as_str())
                .to_owned();
            egui::ComboBox::from_id_salt("preview_deck")
                .selected_text(&current)
                .width(260.0)
                .height(320.0)
                .show_ui(ui, |ui| {
                    let mut models: Vec<_> = crate::devices::MODELS.iter().collect();
                    models.sort_by_key(|model| (!model.is_d6(), model.name));
                    for model in models {
                        if ui
                            .selectable_label(current == model.name, model.name)
                            .clicked()
                        {
                            chosen = Some(model);
                        }
                    }
                })
                .response
                .on_hover_text(tr(
                    "Prépare les touches d’un deck avant de le brancher. Une fois branché, il s’affiche tout seul.",
                ));
        });
        if let Some(model) = chosen {
            self.preferences.preview_deck = if model.is_d6() {
                String::new()
            } else {
                model.id.into()
            };
            self.show_preview_deck();
            self.save_preferences();
        }
        ui.separator();
    }
    fn windows(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        if let Some((_, _, _, _, enabled)) = self.recording.clone() {
            let mut open = true;
            let mut cancel = false;
            theme::fixed_window(tr("Enregistrer un raccourci")).open(&mut open).collapsible(false).resizable(false).default_width(410.0).show(ctx,|ui|{
                ui.label(RichText::new(tr("Appuie sur la combinaison souhaitée")).size(20.0).strong());
                ui.label(tr("Exemple : maintiens Ctrl + Maj, puis appuie sur S."));
                ui.label(RichText::new(tr("Seules les touches reçues par cette fenêtre sont capturées. Aucun enregistrement en arrière-plan. Les raccourcis réservés à Windows peuvent quitter la fenêtre.")).small().color(p.muted));
                if !self.recording_error.is_empty(){ui.colored_label(Color32::LIGHT_RED,&self.recording_error);}
                if ui.button(tr("Annuler l’enregistrement")).clicked(){cancel=true;}
            });
            if !open || cancel {
                self.recording = None;
                self.gate.enabled = enabled;
                self.refresh_hotkeys();
            }
        }
        if self.page_manager {
            let mut open = true;
            let mut target = None;
            let mut delete = None;
            let mut changed = false;
            theme::fixed_window(tr("Pages et dossiers"))
                .open(&mut open)
                .default_width(480.0)
                .show(ctx, |ui| {
                    ui.label(tr("Renomme ou ouvre les pages et dossiers de ce profil."));
                    if ui.button("Page 1").clicked() {
                        target = Some(Step::Page { id: String::new() });
                    }
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(ui, |ui| {
                            for page in &mut self.config.profiles[self.config.active].pages {
                                ui.push_id(&page.id, |ui| {
                                    ui.horizontal(|ui| {
                                        let (r, _) = ui.allocate_exact_size(
                                            Vec2::splat(20.0),
                                            egui::Sense::hover(),
                                        );
                                        iconset::paint(
                                            ui.painter(),
                                            r.center(),
                                            18.0,
                                            if page.folder { Ico::Folder } else { Ico::Page },
                                            Family::Accent,
                                            1.0,
                                            if page.folder { 15 } else { 17 },
                                        );
                                        changed |=
                                            ui.text_edit_singleline(&mut page.name).changed();
                                        if ui.small_button("Ouvrir").clicked() {
                                            target = Some(if page.folder {
                                                Step::Folder {
                                                    id: page.id.clone(),
                                                }
                                            } else {
                                                Step::Page {
                                                    id: page.id.clone(),
                                                }
                                            });
                                        }
                                        if ui.small_button(tr("Supprimer…")).clicked() {
                                            delete = Some(page.id.clone());
                                        }
                                    });
                                });
                            }
                        });
                });
            self.page_manager = open;
            if changed {
                self.edited();
            }
            if let Some(step) = target {
                self.page_manager = false;
                self.navigate(step);
            }
            if let Some(id) = delete {
                self.delete_page = Some(id);
            }
        }
        if let Some(id) = self.delete_page.clone() {
            let mut open = true;
            let mut remove = false;
            theme::fixed_window(tr("Supprimer cette page ?")).open(&mut open).collapsible(false).resizable(false).default_width(380.0).show(ctx,|ui|{
                ui.label(tr("Son contenu et les touches qui ouvrent cette page seront retirés du profil. Les autres pages seront conservées."));
                if ui.add(iconset::button(ui.ctx(), Ico::Delete, RichText::new(tr("Supprimer la page")).color(Color32::LIGHT_RED))).clicked(){remove=true;}
            });
            if remove {
                self.remove_page(&id);
                self.delete_page = None;
            } else if !open {
                self.delete_page = None;
            }
        }
        if !self.import_reports.is_empty() {
            let mut open = true;
            let mut install = false;
            theme::fixed_window(if self.import_reports.len() > 1 {
                tr("Import Sauvegarde Stream Deck — aperçu")
            } else {
                tr("Import Stream Deck — aperçu")
            })
            .open(&mut open)
            .collapsible(false)
            .default_width(580.0)
            .show(ctx, |ui| {
                if self.import_reports.len() == 1 {
                    let report = &self.import_reports[0];
                    ui.label(RichText::new(&report.profile.name).size(22.0).strong());
                    ui.label(trf(
                        "{actions} actions converties · {pages} pages/dossiers · {icons} icônes",
                        &[("actions", &report.converted), ("pages", &(report.profile.pages.len() + 1)), ("icons", &report.icons.len())]
                    ));
                } else {
                    let total_actions: usize = self.import_reports.iter().map(|r| r.converted).sum();
                    let total_icons: usize = self.import_reports.iter().map(|r| r.icons.len()).sum();
                    ui.label(
                        RichText::new(trf(
                            "Sauvegarde complète : {profiles} profils détectés",
                            &[("profiles", &self.import_reports.len())]
                        ))
                        .size(20.0)
                        .strong(),
                    );
                    ui.label(trf("{total_actions} actions converties au total · {total_icons} icônes", &[("total_actions", &total_actions), ("total_icons", &total_icons)]));
                }
                ui.label(
                    RichText::new(
                        tr("Les nouveaux profils seront ajoutés à NovyDeck. Les actions non reconnues restent vides. Les touches restent en pause après l’import."),
                    )
                    .small()
                    .color(p.muted),
                );
                egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                    for report in &self.import_reports {
                        if self.import_reports.len() > 1 {
                            ui.add_space(4.0);
                            ui.heading(&report.profile.name);
                        }
                        for warning in &report.warnings {
                            ui.colored_label(Color32::from_rgb(222, 165, 77), warning);
                        }
                        for key in report.profile.keys.iter().filter(|k| !k.label.is_empty()) {
                            ui.label(trf("{name} · {count} action(s)", &[("name", &key.label), ("count", &key.steps.len())]));
                        }
                    }
                });
                let btn_text = if self.import_reports.len() > 1 {
                    trf("Importer tous les profils ({profiles})", &[("profiles", &self.import_reports.len())])
                } else {
                    tr("Importer ce profil").to_string()
                };
                if ui.add(theme::primary(RichText::new(btn_text).color(Color32::WHITE))).clicked() {
                    install = true;
                }
            });
            if install {
                self.apply_elgato();
            } else if !open {
                self.import_reports.clear();
            }
        }
        if let Some(mut session) = self.crop_session.take() {
            let mut open = true;
            let result = session.ui(ctx, &mut open);
            if let Some(res) = result {
                match res {
                    Ok(saved_path) => {
                        let profile = session.profile;
                        let page = session.page.clone();
                        let index = session.index;
                        let is_vid = session.is_video;
                        if let Some(key) = self
                            .config
                            .profiles
                            .get_mut(profile)
                            .and_then(|p| p.keys_at_mut(&page))
                            .and_then(|keys| keys.get_mut(index))
                        {
                            key.image = saved_path.to_string_lossy().into_owned();
                            self.edited();
                            if is_vid {
                                self.log(tr("Vidéo recadrée et convertie en GIF animé pour la touche D6.").into());
                            } else {
                                self.log(tr("Image recadrée et appliquée à la touche D6.").into());
                            }
                        }
                    }
                    Err(e) => {
                        self.fail(trf("Erreur de recadrage : {error}", &[("error", &e)]));
                    }
                }
            } else if open {
                self.crop_session = Some(session);
            }
        }
        if self.save_bind && self.config.keys().get(self.selected).is_none() {
            self.save_bind = false;
        }
        if self.save_bind {
            let mut open = true;
            let mut save = false;
            theme::fixed_window(tr("Enregistrer dans mes raccourcis enregistrés"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(380.0)
                .show(ctx, |ui| {
                    ui.label(tr(
                        "Conserve une copie de cette touche et de toutes ses actions.",
                    ));
                    ui.label(
                        RichText::new(tr(
                            "Tu pourras ensuite la glisser sur n’importe quelle touche.",
                        ))
                        .small()
                        .color(p.muted),
                    );
                    ui.text_edit_singleline(&mut self.bind_name);
                    let key = &self.config.keys()[self.selected];
                    ui.label(trf(
                        "{actions} action(s) · répétée(s) {repeat} fois",
                        &[("actions", &key.steps.len()), ("repeat", &key.repeat)],
                    ));
                    if ui
                        .add_enabled(
                            !key.steps.is_empty() && !self.bind_name.trim().is_empty(),
                            theme::primary(
                                RichText::new(tr("Enregistrer le raccourci")).color(Color32::WHITE),
                            ),
                        )
                        .clicked()
                    {
                        save = true;
                    }
                });
            if save {
                let key = self.config.keys()[self.selected].clone();
                let previous = self.preferences.library.clone();
                match self
                    .preferences
                    .library
                    .insert(&self.bind_name, key, &self.config)
                {
                    Ok(()) => {
                        if self.save_preferences() {
                            open = false;
                            self.catalog_tab = 2;
                            self.catalog_selection = Some(self.preferences.library.binds.len() - 1);
                            self.catalog_search.clear();
                            self.log(tr("Raccourci enregistré.").into());
                        } else {
                            self.preferences.library = previous;
                        }
                    }
                    Err(e) => {
                        self.fail(trf("Raccourci non enregistré : {error}", &[("error", &e)]))
                    }
                }
            }
            self.save_bind = open;
        }
        let mut update_log: Vec<String> = Vec::new();
        if let Some(rx) = &self.update_rx {
            let mut finished = false;
            while let Ok(event) = rx.try_recv() {
                match event {
                    about::UpdateEvent::Checked(result) => {
                        self.update_result = Some(result);
                        self.update_phase = None;
                        finished = true;
                    }
                    about::UpdateEvent::Verifying => self.update_phase = Some(tr("Vérification…")),
                    about::UpdateEvent::Downloaded(result) => {
                        // Keep the last reported phase so a failure marks the correct step.
                        finished = true;
                        match result {
                            Err(error) => {
                                update_log.push(format!("mise à jour : installateur non validé ou téléchargement échoué ({error})"));
                                self.update_result = Some(Err(trf(
                                    "Mise à jour impossible : {error}",
                                    &[("error", &error)],
                                )))
                            }
                            Ok(setup) => {
                                update_log.push(
                                    "mise à jour : installateur vérifié (SHA-256 + signature)"
                                        .into(),
                                );
                                self.update_phase = Some(tr("Installation…"));
                                // Failure to persist must never silently discard edits on restart.
                                if self.gate.invalid || self.config.validate_structure().is_err() {
                                    self.update_result = Some(Err(tr("Configuration invalide : enregistrez-la avant de mettre à jour").into()));
                                } else if let Err(error) = store::save(&self.path, &self.config) {
                                    self.update_result = Some(Err(trf(
                                        "Sauvegarde impossible : {error}",
                                        &[("error", &error)],
                                    )));
                                } else {
                                    self.gate.dirty = false;
                                    match crate::app_update::launch(&setup) {
                                        Ok(()) => {
                                            self.quitting = true; // évite la minimisation dans la barre système
                                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                        }
                                        Err(error) => {
                                            self.update_result = Some(Err(trf(
                                                "Démarrage de l'installateur impossible : {error}",
                                                &[("error", &error)],
                                            )))
                                        }
                                    }
                                }
                                if self.update_result.as_ref().is_some_and(Result::is_err) {
                                    let _ = std::fs::remove_file(&setup);
                                    if let Some(parent) = setup.parent() {
                                        let _ = std::fs::remove_dir(parent);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if finished {
                self.update_rx = None;
            }
        }
        for line in update_log {
            self.log(line);
        }
        if self.startup_prompts
            && !self.whats_new
            && self.preferences.update_check == Some(true)
            && !self.startup_checked
        {
            self.start_update_check(ctx, true);
        }
        let startup_result = self.startup_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(result) = startup_result {
            self.startup_rx = None;
            match result {
                Ok(crate::app_update::Status::New(latest)) => self.startup_offer = Some(latest),
                Err(error) => self.log(trf(
                    "Vérification au démarrage impossible : {error}",
                    &[("error", &error)],
                )),
                _ => {}
            }
        }
        if self.startup_prompts && !self.legacy_ha_keys.is_empty() {
            let (mut open, mut close) = (true, false);
            theme::fixed_window(tr("Conditions Home Assistant retirées"))
                .open(&mut open).collapsible(false).resizable(false).default_width(420.0)
                .show(ctx, |ui| {
                    ui.label(tr("Ces touches utilisent encore l'ancienne condition Home Assistant de la 0.19.0, qui ne fonctionne plus. Remplace-la par le plugin Home Assistant (bloc « Quand l’état du plugin change »)."));
                    for key in &self.legacy_ha_keys { ui.label(format!("• {key}")); }
                    if ui.button(tr("Fermer")).clicked() { close = true; }
                });
            if !open || close {
                self.legacy_ha_keys.clear();
                if let Err(e) =
                    std::fs::write(self.path.with_file_name("legacy-ha-notice.seen"), b"1")
                {
                    self.log(format!("legacy-ha-notice.seen : {e}"));
                }
            }
        }
        if self.startup_prompts && self.whats_new {
            if update_ui::whats_new(ctx, &self.whats_new_notes) {
                self.whats_new = false;
                self.preferences.last_seen_version = env!("CARGO_PKG_VERSION").into();
                self.save_preferences();
            }
        } else if self.startup_prompts && self.preferences.update_check.is_none() {
            let mut open = true;
            let mut choice = None;
            theme::fixed_window(tr("Mises à jour automatiques"))
                .open(&mut open).collapsible(false).resizable(false).default_width(420.0)
                .show(ctx, |ui| {
                    ui.label(tr("NovyDeck peut vérifier au démarrage si une nouvelle version est disponible. Il contacte seulement GitHub pour lire le numéro de la dernière version ; rien n'est installé sans votre accord."));
                    ui.horizontal(|ui| {
                        if ui.button(tr("Vérifier au démarrage")).clicked() { choice = Some(true); }
                        if ui.button(tr("Non merci")).clicked() { choice = Some(false); }
                    });
                });
            if let Some(enabled) = choice {
                self.preferences.update_check = Some(enabled);
                self.save_preferences();
                if enabled {
                    self.start_update_check(ctx, true);
                }
            } else if !open {
                self.preferences.update_check = Some(false);
                self.save_preferences();
            }
        }
        if let Some(latest) = self.startup_offer.clone() {
            match update_ui::offer(ctx, &latest, self.update_installed) {
                update_ui::OfferAction::None => {}
                update_ui::OfferAction::Later => self.startup_offer = None,
                update_ui::OfferAction::Install => {
                    self.update_confirm = Some(latest);
                    self.startup_offer = None;
                }
            }
        }
        if self.show_about && !self.update_installing {
            let mut open = true;
            let mut open_offer = false;
            theme::fixed_window(tr("À propos de NovyDeck"))
                .open(&mut open).collapsible(false).resizable(false).default_width(370.0)
                .show(ctx, |ui| {
                    ui.label(RichText::new("NovyDeck").size(20.0).strong());
                    let legacy_audio = {
                        let mut config = self.config.clone();
                        let mut binds = self.preferences.library.binds.clone();
                        config.migrate_focus_audio() + binds.iter_mut().map(|b| crate::model::migrate_focus_audio_key(&mut b.key)).sum::<usize>()
                    };
                    if legacy_audio > 0 {
                        ui.colored_label(egui::Color32::from_rgb(240, 180, 60), trf("{legacy_audio} action(s) utilisent l’ancien module FocusAudio.exe.", &[("legacy_audio", &legacy_audio)]));
                        if ui.button(tr("Convertir en blocs natifs « Volume d’une application »")).on_hover_text(tr("Sauvegarde config.json et preferences.json à côté avant la conversion. Titres, icônes et couleurs restent inchangés.")).clicked() {
                            self.migrate_focus_audio_now();
                        }
                        ui.separator();
                    }
                    ui.label(format!("Version : {}", env!("CARGO_PKG_VERSION")));
                    ui.label(format!("Compilation : {} ({})", about::HASH, about::DATE));
                    if ui.button(tr("Copier ces informations")).clicked() {
                        ui.ctx().copy_text(about::information());
                    }
                    if ui.button(tr("Ouvrir la page GitHub")).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/HatiFlash/NovyDeck"));
                    }
                    about::hardware_report_button(ui, self);
                    ui.separator();
                    ui.label(tr("Icônes d'interface : IconPark (ByteDance), licence Apache 2.0."));
                    egui::CollapsingHeader::new(tr("Licence IconPark (Apache 2.0)")).show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                            ui.label(RichText::new(iconset::LICENSE).monospace().size(10.0));
                        });
                    });
                    ui.separator();
                    if ui.add_enabled(self.update_rx.is_none() && self.update_confirm.is_none(), egui::Button::new(tr("Vérifier les mises à jour"))).clicked() {
                        self.start_update_check(ctx, false);
                    }
                    update_ui::status(ui, self);
                    if self.update_result.as_ref().is_some_and(Result::is_err)
                        && ui.add(theme::ghost_button(tr("Réessayer"))).clicked() {
                        self.start_update_check(ctx, false);
                    }
                    if let Some(Ok(crate::app_update::Status::New(latest))) = &self.update_result {
                        ui.label(trf("Nouvelle version {version} disponible", &[("version", &latest.version)]));
                        if ui.add(theme::primary(tr("Voir la mise à jour"))).clicked() {
                            self.startup_offer = Some(latest.clone());
                            open_offer = true;
                        }
                    }
                });
            self.show_about = open && !open_offer;
        }
        if self.update_installing {
            if update_ui::operation(ctx, self) {
                self.update_installing = false;
                self.update_phase = None;
                self.update_result = None;
                self.update_confirm = self.update_target.clone();
            }
        }
        if let Some(latest) = self.update_confirm.clone() {
            match update_ui::confirm(ctx, &latest) {
                Some(true) => {
                    self.update_confirm = None;
                    self.update_target = Some(latest.clone());
                    self.update_result = None;
                    self.update_installing = true;
                    self.update_phase = Some(tr("Téléchargement…"));
                    let (tx, rx) = mpsc::channel();
                    self.update_rx = Some(rx);
                    let context = ctx.clone();
                    std::thread::spawn(move || {
                        let signal = tx.clone();
                        let result = crate::app_update::download_with_progress(&latest, || {
                            let _ = signal.send(about::UpdateEvent::Verifying);
                            context.request_repaint();
                        })
                        .map_err(|e| e.to_string());
                        let _ = tx.send(about::UpdateEvent::Downloaded(result));
                        context.request_repaint();
                    });
                }
                Some(false) => self.update_confirm = None,
                None => {}
            }
        }
        if let Some(offer) = self.ffmpeg_offer.clone() {
            let mut open = true;
            let mut install = false;
            let installing = self.ffmpeg_installing;
            theme::fixed_window(tr("Importer une vidéo")).id(egui::Id::new("ffmpeg_offer"))
                .open(&mut open).collapsible(false).resizable(false).default_width(380.0)
                .show(ctx, |ui| {
                    ui.label(tr("Windows n’a pas réussi à convertir cette vidéo (format ou codec non pris en charge). NovyDeck peut télécharger son module vidéo FFmpeg, gratuit, une seule fois."));
                    ui.add_space(6.0);
                    if installing {
                        motion::loading(ui, tr("Téléchargement du module vidéo (≈ 110 Mo) puis conversion…"));
                    } else {
                        if ui.add(iconset::button(ui.ctx(), Ico::Video, tr("Télécharger le module vidéo et importer"))).clicked() { install = true; }
                        ui.label(RichText::new(tr("Source officielle gyan.dev, empreinte vérifiée, rangé dans les données utilisateur (NovyDeck, ou DeckForge existant)\\tools. Sans droits administrateur. Autre solution : copier ffmpeg.exe à côté de NovyDeck.exe.")).small());
                    }
                });
            if install {
                self.ffmpeg_installing = true;
                let tx = self.dialog_tx.clone();
                std::thread::spawn(move || {
                    let result = crate::assets::install_ffmpeg()
                        .and_then(|_| {
                            crate::assets::import_video(&offer.video, &offer.assets, offer.size)
                        })
                        .map_err(|e| e.to_string());
                    let _ = tx.send(Some(Box::new(move |app: &mut App| {
                        app.ffmpeg_installing = false;
                        app.ffmpeg_offer = None;
                        match result {
                            Ok(path) => {
                                if let Some(key) = app
                                    .config
                                    .profiles
                                    .get_mut(offer.profile)
                                    .and_then(|p| p.keys_at_mut(&offer.page))
                                    .and_then(|keys| keys.get_mut(offer.index))
                                {
                                    key.image = path.to_string_lossy().into_owned();
                                    app.edited();
                                }
                                app.log(
                                    tr("Module vidéo installé, vidéo convertie en GIF animé.")
                                        .into(),
                                );
                            }
                            Err(e) => {
                                app.fail(trf("Import vidéo impossible : {error}", &[("error", &e)]))
                            }
                        }
                    }) as DialogEffect));
                });
            }
            if !open && !self.ffmpeg_installing {
                self.ffmpeg_offer = None;
            }
        }
        if self.show_apps {
            let mut open = true;
            theme::fixed_window(tr("Applications associées"))
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(tr(
                        "Noms d'exécutables (ex. obs64.exe) associés à ce profil.",
                    ));
                    let apps = &mut self.config.profiles[self.config.active].apps;
                    let mut changed = false;
                    let mut remove = None;
                    for (i, name) in apps.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            changed |= ui.text_edit_singleline(name).changed();
                            if ui.small_button(tr("Supprimer")).clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove {
                        apps.remove(i);
                        changed = true;
                    }
                    if ui.button(tr("Ajouter une application")).clicked() {
                        apps.push(String::new());
                        changed = true;
                    }
                    if ui
                        .button(tr("Ajouter l'application au premier plan dans 3 s"))
                        .clicked()
                    {
                        let profile = self.config.active;
                        self.start_dialog(move || {
                            std::thread::sleep(Duration::from_secs(3));
                            let exe = crate::desktop::foreground_exe()?;
                            Some(Box::new(move |app: &mut App| {
                                if let Some(p) = app.config.profiles.get_mut(profile) {
                                    if !p.apps.iter().any(|name| name.eq_ignore_ascii_case(&exe)) {
                                        p.apps.push(exe);
                                        app.edited();
                                    }
                                }
                            }))
                        });
                    }
                    if changed {
                        self.edited();
                    }
                });
            self.show_apps = open;
        }
        if self.show_hardware_test {
            let mut open = true;
            theme::fixed_window(tr("Tester mon périphérique")).open(&mut open).default_width(540.0).resizable(true).show(ctx,|ui| {
                let p=theme::palette(ui.ctx());
                ui.label(RichText::new(self.device_label()).strong());
                theme::status_badge(ui, &self.status, if self.gate.connected { GREEN } else { theme::WARNING });
                ui.label(tr("Ce test met temporairement les touches en pause et remplace les images. À la fin du test complet, leur état initial est rétabli ; après une interruption, réactive-les au besoin avec la bascule en haut. Ferme Elgato / Stream Dock / FIFINE Control Deck avant de commencer."));
                let active=self.hardware_test.as_ref().is_some_and(|t|t.active);
                if ui.add_enabled(self.gate.connected && !active,theme::secondary_button(tr("Lancer le test"))).clicked() {
                    self.close_folder_overlay();
                    self.engine.stop();
                    self.hardware_test_prior_enabled = self.gate.enabled;
                    self.gate.enabled=false;
                    self.cancel_app_holds();
                    self.long_press.clear();
                    let grid=self.grid();
                    self.hardware_test=Some(match grid.model {
                        Some(model) => crate::devices::test_assistant::Session::for_model(model),
                        None => crate::devices::test_assistant::Session::new(grid.keys,grid.cols),
                    });
                    self.cancel_boot();
                    if self.device.send(Command::TestStart).is_err() { self.fail(tr("Service HID arrêté").into()); if let Some(t)=&mut self.hardware_test { t.active=false; } }
                }
                if active && ui.add(theme::danger_button(tr("Arrêter le test"))).clicked() {
                    let _=self.device.send(Command::TestStop);
                    if let Some(t)=&mut self.hardware_test { t.active=false; }
                }
                let expected=self.hardware_test.as_ref().and_then(|t|t.expected()).map(|index|self.input_name(index));
                if let Some(t)=&mut self.hardware_test {
                    if let Some(name)=expected.filter(|_|t.active) { ui.label(RichText::new(trf("À toi : {input}", &[("input", &name)])).size(16.0).strong()); }
                    ui.label(trf("Étape {next} / {keys} (dans l’ordre, sans action exécutée).", &[("next", &(t.next+1).min(t.keys)), ("keys", &t.keys)]));
                    ui.label(RichText::new(trf("{checked} touche(s) vérifiée(s), {errors} erreur(s)", &[("checked", &t.next), ("errors", &t.mismatches.len())])).color(p.muted));
                    ui.label(tr("Les numéros sont-ils à l’endroit ?"));
                    ui.horizontal(|ui| { ui.selectable_value(&mut t.orientation,Some(true),tr("Oui")); ui.selectable_value(&mut t.orientation,Some(false),tr("Non")); });
                    ui.label(&t.brightness);
                    if t.brightness.contains("100 %") { ui.label(tr("As-tu vu le passage à 30 %, puis à 100 % ? Indique-le dans ton retour au support.")); }
                }
                let result=self.hardware_test.as_ref().map(|t|t.result()).unwrap_or_else(||"Test non lancé.\n".into());
                let log=crate::devices::report::latest(&self.path).ok().flatten().and_then(|p|std::fs::read_to_string(p).ok()).unwrap_or_else(||"Journal périphérique indisponible\n".into());
                let text=format!("Rapport de test NovyDeck\nModèle : {}\nStatut : {}\n\nRésultat du test\n{}\nJournal périphérique\n{}",self.device_label(),self.status,result,log);
                ui.horizontal(|ui| {
                    if ui.add(theme::secondary_button(tr("Copier"))).clicked() { ui.ctx().copy_text(text.clone()); }
                    if ui.add(theme::secondary_button(tr("Enregistrer"))).clicked() {
                        if let Some(path)=rfd::FileDialog::new().add_filter("Texte", &["txt"]).set_file_name("rapport-test-deckforge.txt").save_file() {
                            if let Err(e)=std::fs::write(path.with_extension("txt"),&text) {self.fail(trf("Enregistrement impossible : {error}", &[("error", &e)]));}
                        }
                    }
                });
                egui::ScrollArea::vertical().max_height(180.0).show(ui,|ui|{ui.monospace(&text);});
            });
            if !open {
                if self.hardware_test.as_ref().is_some_and(|t| t.active) {
                    let _ = self.device.send(Command::TestStop);
                    if let Some(t) = &mut self.hardware_test {
                        t.active = false;
                    }
                }
                self.show_hardware_test = false;
            }
        }
        if self.show_device_report {
            let mut open = true;
            theme::fixed_window(tr("Rapport périphérique"))
                .open(&mut open)
                .default_width(750.0)
                .default_height(500.0)
                .resizable(true)
                .show(ctx, |ui| {
                    let folder = crate::devices::report::directory(&self.path);
                    match crate::devices::report::latest(&self.path) {
                        Ok(Some(path)) => match std::fs::read_to_string(&path) {
                            Ok(text) => {
                                ui.horizontal(|ui| {
                                    if ui.add(theme::secondary_button(tr("Copier"))).clicked() {
                                        ui.ctx().copy_text(text.clone());
                                    }
                                    if ui
                                        .add(theme::secondary_button(tr("Ouvrir le dossier")))
                                        .clicked()
                                    {
                                        if let Err(e) = std::process::Command::new("explorer.exe")
                                            .arg(&folder)
                                            .spawn()
                                        {
                                            self.fail(trf(
                                                "Dossier inaccessible : {error}",
                                                &[("error", &e)],
                                            ));
                                        }
                                    }
                                    if ui
                                        .add(theme::secondary_button(tr("Enregistrer sous…")))
                                        .clicked()
                                    {
                                        if let Some(dest) = rfd::FileDialog::new()
                                            .add_filter("Texte", &["txt"])
                                            .set_file_name("rapport-peripherique.txt")
                                            .save_file()
                                        {
                                            if let Err(e) =
                                                std::fs::write(dest.with_extension("txt"), &text)
                                            {
                                                self.fail(trf(
                                                    "Enregistrement impossible : {error}",
                                                    &[("error", &e)],
                                                ));
                                            }
                                        }
                                    }
                                });
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    ui.monospace(&text);
                                });
                            }
                            Err(e) => {
                                ui.label(trf(
                                    "Lecture du rapport impossible : {error}",
                                    &[("error", &e)],
                                ));
                            }
                        },
                        Ok(None) => {
                            ui.label(tr(
                                "Aucun rapport disponible. Lance une connexion du périphérique.",
                            ));
                        }
                        Err(e) => {
                            ui.label(trf(
                                "Recherche du rapport impossible : {error}",
                                &[("error", &e)],
                            ));
                        }
                    }
                });
            self.show_device_report = open;
        }
        let _ = motion::progress(
            ctx,
            egui::Id::new("settings_visibility"),
            self.settings,
            0.22,
            self.animations(),
        );
        if self.settings {
            let mut open = true;
            let d6 = self.is_d6();
            let title = if self.device_model.is_some() {
                trf("Réglages — {device}", &[("device", &self.device_name())])
            } else {
                tr("Réglages").to_owned()
            };
            let settings_window = theme::fixed_window(title).id(egui::Id::new("device_settings"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(560.0)
                .default_height(590.0)
                .vscroll(true)
                .show(ctx, |ui| {
                    let appear = motion::progress(ui.ctx(), egui::Id::new("settings_visibility"), self.settings, 0.22, self.animations());
                    if appear < 1.0 { ui.set_opacity(appear); }
                    // Onglets : la fenêtre reste courte et tient sur un écran de portable.
                    ui.horizontal(|ui| {
                        for (i, (ico, label)) in [(Ico::Palette, tr("Général")), (Ico::Device, tr("Périphérique")), (Ico::Diagnostic, "Diagnostic")].into_iter().enumerate() {
                            if iconset::tab(ui, self.settings_tab == i as u8, ico, RichText::new(label).size(15.0)).clicked() {
                                self.settings_tab = i as u8;
                            }
                        }
                    });
                    ui.separator();
                    let settings_slide = motion::begin_slide(ui, "settings_tabs", self.settings_tab as i32, self.animations());
                    motion::fade(ui, "settings_tab", self.settings_tab, 0.0, self.animations());
                    let help = |text: &str| RichText::new(text).size(12.0).color(p.muted);
                    match self.settings_tab {
                        0 => self.general_settings(ui),
                        1 => {
                            self.preview_deck_picker(ui);
                            iconset::heading(ui, Ico::Brightness, RichText::new(tr("Affichage")).size(17.0).strong());
                            ui.add_space(4.0);
                            let mut edited = false;
                            let mut auto_profile = false;
                            egui::Grid::new("settings_device").num_columns(2).spacing([14.0, 12.0]).show(ui, |ui| {
                                ui.label(tr("Luminosité"));
                                edited |= ui.add(egui::Slider::new(&mut self.config.brightness, 0..=100).suffix(" %")).changed();
                                ui.end_row();
                                ui.label(tr("Veille après"));
                                edited |= ui.add(egui::Slider::new(&mut self.config.sleep_after_min, 0..=240).suffix(" min")).on_hover_text(tr("0 = jamais")).changed();
                                ui.end_row();
                                ui.label(tr("Luminosité en veille"));
                                edited |= ui.add(egui::Slider::new(&mut self.config.sleep_brightness, 0..=100).suffix(" %")).changed();
                                ui.end_row();
                                ui.label(tr("Appui long"));
                                edited |= ui.add(egui::Slider::new(&mut self.config.long_press_ms, 250..=2000).suffix(" ms")).changed();
                                ui.end_row();
                                ui.label(tr("Images/s max"));
                                edited |= ui.add(egui::Slider::new(&mut self.config.animation_fps, 1..=60)).changed();
                                ui.end_row();
                            });
                            ui.label(help(tr("Veille : 0 = jamais. Une touche avec appui long attend ce délai ; sans relâchement détecté, elle lance l’action longue.")));
                            ui.add_space(6.0);
                            if theme::checkbox(ui, &mut self.config.auto_profile, tr("Changer de profil selon l'application")).changed() { edited = true; auto_profile = true; }
                            edited |= theme::checkbox(ui, &mut self.config.d6_animations, tr("Animations GIF et vidéo sur les touches")).changed();
                            ui.label(help(tr("Les GIF et les vidéos converties sont joués sur le périphérique, une image à la fois.")));
                            if edited { self.edited(); }
                            if auto_profile { self.update_auto_profile(); }
                            if d6 {
                                ui.add_space(6.0);
                                egui::CollapsingHeader::new(tr("Compatibilité avancée")).show(ui, |ui| {
                                    if theme::checkbox(ui, &mut self.config.flip_input_rows, tr("Inverser les lignes des appuis")).changed() {
                                        self.edited();
                                    }
                                    ui.horizontal(|ui| {
                                        ui.label("Images");
                                        if ui.selectable_value(&mut self.config.image_size, 126, "126 px").changed()
                                            || ui.selectable_value(&mut self.config.image_size, 112, "112 px").changed()
                                        {
                                            self.edited();
                                        }
                                    });
                                    ui.label(help(tr("Ton D6 a été validé en 126 px, sans inversion des appuis.")));
                                });
                            }
                        }
                        _ => {
                            iconset::heading(ui, Ico::Diagnostic, RichText::new(tr("Diagnostic du clignotement")).size(17.0).strong());
                            let running=self.flicker.as_ref().is_some_and(|session|session.active());
                            if ui.button(if running {tr("Arrêter le diagnostic")} else {tr("Démarrer le diagnostic (90 s max)")}).clicked() {
                                if running { if let Some(session)=&self.flicker {session.stop();} }
                                else { match crate::flicker_diagnostic::Session::start(&self.path) {
                                    Ok(session)=> {self.flicker_path=Some(session.path.clone()); self.flicker=Some(session);}
                                    Err(e)=> self.fail(trf("Diagnostic indisponible : {error}", &[("error", &e)])),
                                }}
                            }
                            ui.label(help(tr("Capture locale sans réseau, limitée à 90 s et 6 Mo. Survole l'aperçu puis les réglages avant d'arrêter.")));
                            if let Some(path)=&self.flicker_path {
                                let display=path.to_string_lossy().into_owned();
                                ui.label(trf("Fichier : {display}", &[("display", &display)]));
                                if ui.button(tr("Copier le chemin du diagnostic")).clicked() {ui.ctx().copy_text(display);}
                            }
                            if let Some(session)=&self.flicker { ui.label(trf("{state} · pertes : {losses}", &[("state", &if session.active(){tr("En cours")}else{tr("Arrêté")}), ("losses", &session.dropped())])); }
                            ui.add_space(10.0);
                            ui.separator();
                            iconset::heading(ui, Ico::Keyboard, RichText::new(tr("Diagnostic des touches")).size(17.0).strong());
                            if theme::checkbox(ui, &mut self.gate.inspect, tr("Sélectionner les touches sans exécuter d’action")).changed() {
                                self.pause_keys();
                            }
                            ui.label(help(tr("Le mode actif est indiqué dans la barre supérieure.")));
                        }
                    }
                    motion::end_slide(ui, settings_slide);
                });
            if let Some(window) = settings_window {
                let appear = motion::progress(
                    ctx,
                    egui::Id::new("settings_visibility"),
                    self.settings,
                    0.22,
                    self.animations(),
                );
                if appear < 1.0 {
                    let scale = 0.96 + 0.04 * appear;
                    let center = window.response.rect.center();
                    ctx.transform_layer_shapes(
                        window.response.layer_id,
                        egui::emath::TSTransform {
                            scaling: scale,
                            translation: center.to_vec2() * (1.0 - scale),
                        },
                    );
                }
            }
            self.settings = open;
        }
        if self.rename {
            let mut open = true;
            theme::fixed_window(tr("Ce profil"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let old = self.config.profiles[self.config.active].name.clone();
                    ui.label(tr("Nom du profil"));
                    if ui
                        .text_edit_singleline(&mut self.config.profiles[self.config.active].name)
                        .changed()
                    {
                        let new = self.config.profiles[self.config.active].name.clone();
                        for p in &mut self.config.profiles {
                            for k in std::iter::once(&mut p.keys)
                                .chain(p.pages.iter_mut().map(|page| &mut page.keys))
                                .flatten()
                            {
                                for s in &mut k.steps {
                                    if let Step::Profile { name } = s {
                                        if *name == old {
                                            *name = new.clone();
                                        }
                                    }
                                }
                            }
                        }
                        self.edited();
                    }
                    if ui
                        .add_enabled(
                            self.config.profiles.len() < 64,
                            egui::Button::new(tr("Dupliquer ce profil")),
                        )
                        .clicked()
                    {
                        self.add_profile(true);
                    }
                });
            self.rename = open;
        }
        about::hardware_report_window(ctx, self);
    }
    fn frame(&mut self, ctx: &egui::Context) {
        let mut timer = crate::frame_stats::StepTimer::new();
        // Clone coûteux : seulement si une entrée utilisateur ou un dialogue peut modifier la config.
        let history_before = history_may_change(
            ctx.input(|i| {
                !i.events.is_empty()
                    || i.pointer.any_down()
                    || i.pointer.any_released()
                    || !i.raw.dropped_files.is_empty()
            }),
            self.dialog_pending,
        )
        .then(|| self.config.clone());
        timer.step("historique-clone");
        self.replaying = false;
        self.dialog_results();
        self.management_poll(ctx);
        self.record_trigger(ctx);
        self.record_events(ctx);
        timer.step("dialogues+management+enregistrement");
        self.poll_folder_overlay();
        self.events();
        timer.step("events");
        self.plugin_events();
        timer.step("plugin_events");
        self.plugin_automation_tick();
        timer.step("plugin_automation");
        self.plugin_state_options_pending.retain(|pair, (_, at)| {
            if at.elapsed() < Duration::from_secs(10) {
                true
            } else {
                self.plugin_state_options_errors.insert(pair.clone());
                false
            }
        });
        let state_option_requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let plugin_inspector_requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        plugin_conditions::install_context(
            ctx,
            plugin_conditions::PluginStateUiContext {
                plugins: self
                    .plugins
                    .as_ref()
                    .map(|m| m.inventory())
                    .unwrap_or_else(|| std::sync::Arc::new(Vec::new())),
                registry: self.plugins.as_ref().map(|m| m.state_registry()),
                options: self.plugin_state_options.clone(),
                loading: self.plugin_state_options_pending.keys().cloned().collect(),
                errors: self.plugin_state_options_errors.clone(),
                requests: state_option_requests.clone(),
                inspector_requests: plugin_inspector_requests.clone(),
            },
        );
        timer.step("contexte-plugins");
        self.poll_folder_overlay();
        self.housekeeping();
        timer.step("housekeeping");
        self.assistant_events();
        timer.step("assistant_events");
        let management_modal = self.plugin_management.confirmation.is_some()
            || self.plugin_management.working.is_some();
        let modal = management_modal
            || self.whats_new
            || self.startup_offer.is_some()
            || self.update_confirm.is_some()
            || self.update_rx.is_some()
            || self.show_workflow
            || plugin_market_ui::is_open()
            || self.show_assets
            || self.show_desktop_settings
            || self.page_manager
            || self.delete_page.is_some()
            || self.recording.is_some()
            || !self.import_reports.is_empty()
            || self.crop_session.is_some()
            || self.settings
            || self.show_hardware_test
            || self.show_device_report
            || self.hardware_report.is_some()
            || self.show_saved_variables
            || self.show_about
            || self.rename
            || self.save_bind
            || self.assistant_settings
            || !self.proposals.pending.is_empty()
            || ctx.memory(|m| m.any_popup_open());
        let now = ctx.input(|i| i.time);
        let was_moving = self.drag.moving();
        let prior = self
            .drag
            .active
            .as_ref()
            .map(|(item, start)| (item.clone(), *start));
        let previous_pos = self.drag.position;
        let mut dropped = None;
        if modal {
            self.drag.cancel();
        } else {
            let events = ctx.input(|i| i.events.clone());
            dropped = self
                .drag
                .update(&events, &self.drag_sources, &self.drop_targets);
        }
        if let Some((item, target)) = &dropped {
            self.assign(item.clone(), *target);
        }
        let dropped_files = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped_files.is_empty() {
            if modal {
                self.fail(trf(
                    "Dépôt ignoré ({count} fichier(s)) : ferme d'abord la fenêtre ouverte.",
                    &[("count", &dropped_files.len().to_string())],
                ));
            } else {
                let pos = self.file_drop_pointer(ctx);
                let target = resolve_file_drop_target(
                    pos,
                    &self.drop_targets,
                    Some(self.selected),
                    self.config.keys(),
                );
                let paths: Vec<PathBuf> = dropped_files
                    .iter()
                    .filter_map(|file| file.path.clone())
                    .collect();
                match plan_file_drop(&paths, dropped_files.len(), target) {
                    FileDropPlan::Assign {
                        path,
                        original_path,
                        key,
                        target,
                        extension,
                        count,
                    } => {
                        let name = key.label.clone();
                        let program = path.to_string_lossy().into_owned();
                        self.assign(DragItem::Bind(key), target);
                        if let Some(orig) = original_path.as_ref() {
                            let launcher_name = path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| program.clone());
                            let original_name = orig
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| orig.to_string_lossy().into_owned());
                            self.log(trf(
                                "Lanceur détecté : {launcher} utilisé à la place de {original}.",
                                &[("launcher", &launcher_name), ("original", &original_name)],
                            ));
                        }
                        self.log(trf(
                            "Application ajoutée sur la touche {key} : {name} ({count} fichier(s), .{ext})",
                            &[
                                ("key", &format!("{:02}", target + 1)),
                                ("name", &name),
                                ("count", &count.to_string()),
                                ("ext", &extension),
                            ],
                        ));
                        if matches!(self.config.keys()[target].steps.as_slice(), [Step::Launch { program: current, .. }] if current == &program)
                        {
                            let profile = self.config.active;
                            let page = self.config.page.clone();
                            let assets = self.path.parent().unwrap().join("assets/mes-icones");
                            let tx = self.dialog_tx.clone();
                            std::thread::spawn(move || {
                                let image = crate::app_icon::import_key_icon(&path, &assets)
                                    .or_else(|| {
                                        original_path.as_deref().and_then(|orig| {
                                            crate::app_icon::import_key_icon(orig, &assets)
                                        })
                                    });
                                if let Some(image) = image {
                                    let _ = tx.send(Some(Box::new(move |app: &mut App| {
                                        if let Some(key) = app
                                            .config
                                            .profiles
                                            .get_mut(profile)
                                            .and_then(|p| p.keys_at_mut(&page))
                                            .and_then(|keys| keys.get_mut(target))
                                        {
                                            if matches!(key.steps.as_slice(), [Step::Launch { program: current, .. }] if current == &program)
                                                && apply_app_artwork(key, Some(image))
                                            {
                                                app.edited();
                                            }
                                        }
                                    }) as DialogEffect));
                                }
                            });
                        }
                    }
                    FileDropPlan::Rejected { reason, .. } => {
                        self.fail(reason);
                    }
                }
            }
        }
        let enabled = self.animations();
        if !enabled || modal {
            self.drag_visual = None;
        } else {
            if self.drag.moving() && self.drag_visual.as_ref().is_none_or(|v| v.phase != 0) {
                if let Some((item, start)) = &self.drag.active {
                    let source = self
                        .drag_sources
                        .iter()
                        .find(|(r, _)| r.contains(*start))
                        .map(|(r, _)| *r)
                        .unwrap_or_else(|| egui::Rect::from_center_size(*start, Vec2::splat(48.0)));
                    self.drag_visual = Some(DragVisual {
                        item: item.clone(),
                        source,
                        center: *start,
                        goal: self.drag.position.unwrap_or(*start),
                        target: None,
                        phase: 0,
                        started: now,
                        last: now,
                    });
                }
            }
            // A press, move and release may all arrive in a single input frame.
            if self.drag_visual.is_none() && was_moving && dropped.is_some() {
                if let Some((item, start)) = prior {
                    let source = self
                        .drag_sources
                        .iter()
                        .find(|(r, _)| r.contains(start))
                        .map(|(r, _)| *r)
                        .unwrap_or_else(|| egui::Rect::from_center_size(start, Vec2::splat(48.0)));
                    self.drag_visual = Some(DragVisual {
                        item,
                        source,
                        center: previous_pos.unwrap_or(start),
                        goal: previous_pos.unwrap_or(start),
                        target: None,
                        phase: 0,
                        started: now,
                        last: now,
                    });
                }
            }
            if let Some(v) = &mut self.drag_visual {
                if v.phase == 0 {
                    if let Some((_, target)) = &dropped {
                        v.target = self
                            .drop_targets
                            .iter()
                            .find(|(_, i)| i == target)
                            .map(|(r, i)| (*i, *r));
                        v.goal = v.target.map_or(v.goal, |(_, r)| r.center());
                        v.phase = 1;
                        v.started = now;
                    } else if !self.drag.moving() {
                        v.goal = v.source.center();
                        v.phase = 2;
                        v.started = now;
                    } else if let Some(pos) = self.drag.position {
                        v.goal = pos + Vec2::new(15.0, -18.0);
                    }
                }
                if !v.advance(now, enabled) {
                    self.drag_visual = None;
                } else {
                    ctx.request_repaint();
                }
            }
        }
        self.drag_sources.clear();
        self.drop_targets.clear();
        timer.step("drag");
        self.selected = self.selected.min(self.device_keys() - 1);
        self.shortcuts(ctx);
        timer.step("shortcuts");
        self.frames += 1;
        self.key_previews.begin_frame();
        self.screenshot(ctx);
        timer.step("screenshot");
        self.header(ctx);
        timer.step("header");
        self.footer(ctx);
        timer.step("footer");
        if self.show_workflow {
            self.workflow(ctx);
            timer.step("workflow");
        } else if plugin_market_ui::is_open() {
            // Le magasin remplace la zone centrale ; l'en-tête et le pied de page restent.
            self.plugin_market(ctx);
            timer.step("plugin_market");
        } else {
            self.sidebar(ctx);
            timer.step("sidebar");
            self.catalog(ctx);
            timer.step("catalog");
            self.editor(ctx);
            timer.step("editor");
            self.deck(ctx);
            timer.step("deck");
        }
        let logo = theme::intro_logo_texture(ctx);
        motion::intro(ctx, &logo, self.animations());
        timer.step("intro+logo");
        if let Some(v) = &self.drag_visual {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drag_source_dim"),
            ));
            if v.phase == 0 {
                painter.rect_filled(
                    v.source,
                    8.0,
                    theme::palette(ctx).surface.gamma_multiply(0.50),
                );
            }
            v.paint(ctx, now);
        }
        timer.step("drag-visuel");
        self.extras(ctx);
        timer.step("extras");
        self.windows(ctx);
        timer.step("windows");
        self.assistant_window(ctx);
        self.management_modal(ctx);
        timer.step("assistant+management");
        if let Ok(mut pending) = state_option_requests.lock() {
            for (plugin, key, force) in pending.drain(..) {
                self.request_plugin_state_options(&plugin, &key, force);
            }
        }
        if let Ok(mut pending) = plugin_inspector_requests.lock() {
            for plugin in pending.drain(..) {
                self.open_plugin_inspector(&plugin);
            }
        }
        self.key_previews.end_frame(ctx);
        timer.step("key_previews");
        if let Some(before) = history_before {
            self.record_history(before, ctx);
        }
        timer.step("historique-same_as");
        self.autosave_if_due();
        timer.step("autosave_if_due");
        timer.finish_sections();
    }
    fn diagnostic_sample(&mut self, ctx: &egui::Context, start: Instant) {
        if self.flicker.as_ref().is_some_and(|s| s.active()) {
            let screen = ctx.screen_rect();
            let (pointer, focused, ppp) = ctx.input(|i| {
                (
                    i.pointer.hover_pos(),
                    i.viewport().focused.unwrap_or(false),
                    i.pixels_per_point(),
                )
            });
            let zone = match pointer {
                Some(pos) if self.diagnostic_inspector.is_some_and(|r| r.contains(pos)) => {
                    "inspector"
                }
                Some(pos) if self.diagnostic_deck.is_some_and(|r| r.contains(pos)) => "preview",
                Some(_) => "other",
                None => "outside",
            };
            let rect = |r: Option<egui::Rect>| r.map(|r| [r.min.x, r.min.y, r.width(), r.height()]);
            let stats = self.key_previews.diagnostic_stats();
            let details = serde_json::json!({"mouse":pointer.map(|p|[p.x-screen.min.x,p.y-screen.min.y]),"viewport":[screen.width(),screen.height()],"pixels_per_point":ppp,"focused":focused,"preview_rect":rect(self.diagnostic_deck),"inspector_rect":rect(self.diagnostic_inspector),"key_width":self.diagnostic_key_width,"cache_hits":stats.0,"cache_misses":stats.1,"texture_recreates":stats.2,"animation_frames":stats.3,"repaint_animation_ms":stats.4});
            if let Some(session) = &mut self.flicker {
                session.frame(zone, details, start.elapsed().as_secs_f64() * 1000.0);
            }
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        clear_background(self.preferences.dark)
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        crate::base_icons::set_style(self.config.icon_style);
        if ctx.input(|i| i.viewport().close_requested())
            && self.preferences.close_to_tray
            && self.desktop.is_some()
            && self.tray_ready
            && !self.quitting
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if self.hide_frames > 0 && !self.open_requested {
            // eframe 0.31 rend la fenêtre visible après la première image, même avec `with_visible(false)`.
            self.hide_frames -= 1;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        let focused = ctx.input(|i| i.focused);
        if self.had_focus && !focused {
            self.cancel_app_holds();
        }
        self.had_focus = focused;
        let start = Instant::now();
        self.frame(ctx);
        self.diagnostic_sample(ctx, start);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.cancel_app_holds();
        if let Some(session) = &self.flicker {
            session.stop();
        }
        self.stop_http();
        self.plugins.take();
        if self.plugin_save_pending && !self.gate.invalid {
            self.flush_plugin_save(Instant::now(), true);
        }
        if self.gate.dirty && !self.gate.invalid {
            if let Err(e) = store::save(&self.path, &self.config) {
                let message = format!("Échec de sauvegarde à la fermeture : {e}\n");
                eprintln!("{message}");
                let log = self.path.with_file_name("deckforge-error.log");
                let _ = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(log)
                    .and_then(|mut file| std::io::Write::write_all(&mut file, message.as_bytes()));
            }
        }
        self.engine.stop();
        let _ = self.device.send(Command::Disconnect);
    }
}
/// Business events keep running even when Windows stops drawing a hidden window.
pub struct Runner {
    app: std::sync::Arc<std::sync::Mutex<App>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
/// Vrai pendant qu'une frame UI attend le verrou `App` : le tick lui laisse alors la main.
static UI_WAITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn yield_to_ui() {
    for _ in 0..20 {
        if !UI_WAITING.load(Ordering::SeqCst) {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
/// Un tick en sections critiques brèves : le verrou est relâché entre les phases et pendant
/// l'écriture disque de l'autosave (copie préparée sous verrou, résultat réappliqué sous verrou).
fn run_tick(state: &std::sync::Mutex<App>) {
    let lock = || state.lock().unwrap_or_else(|e| e.into_inner());
    {
        let mut app = lock();
        let generation = crate::app_icon::generation();
        if app.app_icon_generation != generation {
            app.app_icon_generation = generation;
            for index in 0..app.device_keys().min(app.applied.keys().len()) {
                if app.applied.keys()[index]
                    .steps
                    .iter()
                    .any(|step| matches!(step, Step::AppVolume { .. }))
                {
                    app.send_state_face(index);
                }
            }
        }
        let mut timer = crate::frame_stats::StepTimer::new();
        app.tick_phase1(&mut timer);
        timer.finish();
    }
    yield_to_ui();
    let job = {
        let mut app = lock();
        let mut timer = crate::frame_stats::StepTimer::new();
        app.tick_phase2(&mut timer);
        let job = if app.autosave_wanted() {
            app.autosave_prepare()
        } else {
            None
        };
        timer.step("phase2+prepare");
        timer.finish();
        app.report_frame_stats();
        job
    };
    if let Some((path, snapshot, stamp, ticket)) = job {
        let started = crate::frame_stats::enabled().then(Instant::now);
        let result = store::save_ticketed(&path, &snapshot, ticket, true);
        yield_to_ui();
        let mut app = lock();
        app.autosave_finish(stamp, &snapshot, result);
        if let Some(started) = started {
            crate::frame_stats::record_tick(
                0.0,
                &[(
                    "autosave-io (hors verrou)",
                    started.elapsed().as_secs_f32() * 1000.0,
                )],
            );
        }
    }
}
impl Runner {
    fn new(app: App, _ctx: egui::Context) -> Self {
        let app = std::sync::Arc::new(std::sync::Mutex::new(app));
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let state = app.clone();
        let stopped = stop.clone();
        std::thread::spawn(move || {
            while !stopped.load(Ordering::SeqCst) {
                run_tick(&state);
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        Self { app, stop }
    }
}
/// A persisted manifest icon is a fallback, not an explicit user image.
fn plugin_image_can_override(key: &Key, action: Option<&crate::plugins::Action>) -> bool {
    key.image.is_empty()
        || action.is_some_and(|action| {
            let image = std::path::Path::new(&key.image);
            action.icon.as_deref() == Some(image)
                || action
                    .states
                    .iter()
                    .flatten()
                    .any(|state| state.as_path() == image)
        })
}

fn plugin_image_for_key<'a>(
    key: &Key,
    action: Option<&crate::plugins::Action>,
    face: Option<&'a PluginFace>,
) -> Option<&'a [u8]> {
    plugin_image_can_override(key, action)
        .then_some(face?)
        .and_then(|face| face.image_bytes.as_deref())
}

#[cfg(test)]
mod plugin_image_priority_tests {
    use super::*;

    fn cpu_action() -> crate::plugins::Action {
        crate::plugins::Action {
            uuid: "com.novydeck.sysmonitor.cpu".into(),
            name: "CPU".into(),
            icon: None,
            states: vec![Some("plugins/sysmonitor/images/cpu@2x.png".into())],
            titles: vec![],
            multi_action: false,
            inspector: None,
        }
    }

    fn png() -> Vec<u8> {
        let image = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            2,
            2,
            image::Rgba([32, 128, 64, 255]),
        ));
        let mut output = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut output, image::ImageFormat::Png)
            .unwrap();
        output.into_inner()
    }

    #[test]
    fn sysmonitor_manifest_image_yields_to_set_image_png() {
        let action = cpu_action();
        let key = Key {
            image: action.states[0]
                .as_ref()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            ..Key::default()
        };
        let face = PluginFace {
            image_bytes: Some(png()),
            ..PluginFace::default()
        };
        assert_eq!(
            plugin_image_for_key(&key, Some(&action), Some(&face)),
            face.image_bytes.as_deref()
        );
        assert!(plugin_image_for_key(&key, Some(&action), None).is_none());
    }

    #[test]
    fn sysmonitor_personal_image_stays_above_set_image() {
        let action = cpu_action();
        let key = Key {
            image: "C:/Users/me/my-cpu.png".into(),
            ..Key::default()
        };
        let face = PluginFace {
            image_bytes: Some(png()),
            ..PluginFace::default()
        };
        assert!(plugin_image_for_key(&key, Some(&action), Some(&face)).is_none());
    }
}

impl App {
    fn plugin_face(&self, index: usize) -> Option<&PluginFace> {
        let manager = self.plugins.as_ref()?;
        let id = manager
            .visible()
            .values()
            .find(|v| v.index == index)?
            .context
            .as_str();
        self.plugin_faces.get(id)
    }
    fn plugin_image_bytes<'a>(
        &self,
        index: usize,
        face: Option<&'a PluginFace>,
        config: &Config,
    ) -> Option<&'a [u8]> {
        let original = config.keys().get(index)?;
        if original.plugin_state.is_some() {
            return None;
        }
        let binding = original.plugin.as_ref()?;
        self.plugins.as_ref()?.visible().values().find(|v| {
            v.index == index
                && v.plugin == binding.plugin
                && v.action == binding.action
                && v.settings == binding.settings
        })?;
        let key = self.automatic_plugin_key(
            self.state_key_in(config, index, original.clone()),
            config,
            index,
        );
        let action = self
            .plugins
            .as_ref()?
            .catalog
            .iter()
            .find(|plugin| plugin.uuid == binding.plugin)
            .and_then(|plugin| {
                plugin
                    .actions
                    .iter()
                    .find(|action| action.uuid == binding.action)
            });
        if key.display_kind.is_some()
            || self.explicit_state_face(config, index)
            || crate::key_icons::animated_default(&key).is_some()
        {
            return None;
        }
        plugin_image_for_key(&key, action, face)
    }
    fn explicit_state_face(&self, config: &Config, index: usize) -> bool {
        let Some(key) = config.keys().get(index) else {
            return false;
        };
        let Some(display) = key.state_display.as_ref() else {
            return false;
        };
        let active = if key.plugin_state.is_some() {
            self.plugin_states
                .lookup(config, index, key)
                .active()
                .unwrap_or(false)
        } else {
            self.state_values
                .get(index)
                .copied()
                .flatten()
                .unwrap_or(false)
        };
        let face = if active { &display.on } else { &display.off };
        face.image.is_some() || face.label.is_some()
    }
    /// Strip only a manifest-assigned HA image in the presentation copy, never
    /// in the saved profile. The same copy is used by the editor and the deck.
    fn automatic_plugin_key(&self, mut key: Key, config: &Config, index: usize) -> Key {
        if !self.explicit_state_face(config, index) {
            if let Some(binding) = key.plugin.as_ref() {
                if let Some(action) = self
                    .plugins
                    .as_ref()
                    .and_then(|manager| manager.catalog.iter().find(|p| p.uuid == binding.plugin))
                    .and_then(|plugin| plugin.actions.iter().find(|a| a.uuid == binding.action))
                {
                    if crate::key_icons::automatic_ha_manifest_image(&key, action) {
                        key.image.clear();
                    }
                    if key.show_label.is_none() && key.label == action.name {
                        key.show_label = Some(false);
                    }
                    // Sans nom affiché, la place revient au texte envoyé par le plugin.
                    if !key.title_shown() {
                        key.label.clear();
                        key.show_label = None;
                    }
                }
            }
        }
        if let Some(up) = ha_brightness_direction(&key) {
            if let Some(binding) = key.plugin.as_mut() {
                if !binding.settings.is_object() {
                    binding.settings = serde_json::json!({});
                }
                binding.settings["direction"] = serde_json::json!(if up { "up" } else { "down" });
            }
        }
        key
    }
    fn plugin_render_key(
        &self,
        index: usize,
        mut key: Key,
        face: &PluginFace,
        config: &Config,
    ) -> Key {
        key = self.automatic_plugin_key(key, config, index);
        if key.plugin_state.is_some() {
            return key;
        }
        let Some(binding) = config.keys().get(index).and_then(|key| key.plugin.as_ref()) else {
            return key;
        };
        let Some(v) = self.plugins.as_ref().and_then(|m| {
            m.visible().values().find(|v| {
                v.index == index
                    && v.plugin == binding.plugin
                    && v.action == binding.action
                    && v.settings == binding.settings
            })
        }) else {
            return key;
        };
        // The configured title (including a two-state face title) always wins.
        let explicit = self.explicit_state_face(config, index);
        if key.label.is_empty()
            && !explicit
            && key.image.is_empty()
            && key.display_kind.is_none()
            && !face.title.is_empty()
        {
            key.label = face.title.clone();
        }
        if !explicit
            && key.image.is_empty()
            && key.display_kind.is_none()
            && ha_brightness_switch(&key)
        {
            key.runtime_brightness = ha_brightness_from_face(face);
        }
        if !explicit
            && key.image.is_empty()
            && key.display_kind.is_none()
            && face.image_bytes.is_none()
        {
            if let Some(action) = self
                .plugins
                .as_ref()
                .and_then(|m| m.catalog.iter().find(|p| p.uuid == v.plugin))
                .and_then(|p| p.actions.iter().find(|a| a.uuid == v.action))
            {
                // Catalog animated face (Home Assistant): the manifest icon stays the
                // fallback for every other action; the default image is resolved at render.
                let animated = crate::key_icons::animated_default(&key).is_some();
                if let Some(icon) = action
                    .states
                    .get(face.state as usize)
                    .and_then(Option::as_ref)
                    .or(action.icon.as_ref())
                    .filter(|_| !animated)
                {
                    key.image = icon.to_string_lossy().into_owned();
                }
                // Le titre par défaut du manifeste ne sert qu'à une action sans aucun visuel.
                if key.label.is_empty() && key.image.is_empty() && !animated {
                    if let Some(title) = action
                        .titles
                        .get(face.state as usize)
                        .and_then(Option::as_ref)
                    {
                        key.label = title.clone();
                    }
                }
            }
        }
        key
    }
    fn send_plugin_effect(&self, index: usize, effect: crate::key_anim::Effect) {
        if self.plugin_face(index).is_some() && plugin_effect_enabled(&self.preferences, effect) {
            self.send_key_effect(index, effect);
        }
    }
    fn deck_ring_allowed(effect: crate::key_anim::Effect) -> bool {
        matches!(
            effect,
            crate::key_anim::Effect::LongPress | crate::key_anim::Effect::LongPressEnd
        )
    }
    /// Anneaux de maintien longpress ; aucun indicateur `Run` sur la face du deck.
    fn send_ring_effect(&self, index: usize, effect: crate::key_anim::Effect, value: f32) {
        if !Self::deck_ring_allowed(effect)
            || self.folder_overlay.is_some()
            || !self.wanted
            || !self.gate.connected
            || self.gate.dirty
            || self.pending.is_some()
            || self.sleep.sleeping
            || !self.applied.d6_animations
            || index >= self.device_keys()
            || index >= self.applied.keys().len()
        {
            return;
        }
        let Some((key, rest)) = self.rendered_face(index) else {
            return;
        };
        let _ = self.key_anim.send(crate::key_anim::Request {
            id: self.face_id(index),
            key,
            size: self.applied.image_size,
            value,
            reduce_motion: self.preferences.reduce_motion,
            effect: Some((effect, rest)),
            fade_from: None,
        });
    }
    fn send_default_icon_press(&self, index: usize) {
        if !self.applied.d6_animations
            || self.preferences.reduce_motion
            || !self.wanted
            || !self.gate.connected
            || self.gate.dirty
            || self.pending.is_some()
            || self.sleep.sleeping
            || self.folder_overlay.is_some()
        {
            return;
        }
        let Some((mut key, rest)) = self.rendered_face(index) else {
            return;
        };
        // A face pushed by the plugin itself is never replaced by a catalog clip.
        if key.plugin.is_some()
            && self
                .plugin_image_bytes(index, self.plugin_face(index), &self.applied)
                .is_some()
        {
            return;
        }
        let Some(icon) = crate::key_icons::animated_default(&key) else {
            return;
        };
        // A state toggle was applied before this call: the GIF starts at the old face.
        let was_on = key
            .state_display
            .as_ref()
            .is_some_and(|display| display.toggle)
            && !key.runtime_animated_on;
        let Some(gif) = icon
            .transition(
                was_on,
                self.applied.d6_animations && !self.preferences.reduce_motion,
            )
            .and_then(|file| icon.path(file))
        else {
            return;
        };
        key.image = gif.to_string_lossy().into_owned();
        let _ = self.key_anim.send(crate::key_anim::Request {
            id: self.face_id(index),
            key,
            size: self.applied.image_size,
            value: 0.0,
            reduce_motion: false,
            effect: Some((crate::key_anim::Effect::AudioGif, rest)),
            fade_from: None,
        });
    }
    fn send_key_effect(&self, index: usize, effect: crate::key_anim::Effect) {
        if self.folder_overlay.is_some()
            || !self.wanted
            || !self.gate.connected
            || self.gate.dirty
            || self.pending.is_some()
            || self.sleep.sleeping
            || !self.applied.d6_animations
            || index >= self.device_keys()
            || index >= self.applied.keys().len()
            || (effect == crate::key_anim::Effect::Confirm && self.preferences.reduce_motion)
        {
            return;
        }
        let face = self.plugin_face(index);
        let key = self.state_key_in(&self.applied, index, self.applied.keys()[index].clone());
        let key = if let Some(face) = face {
            self.plugin_render_key(index, key, face, &self.applied)
        } else {
            self.automatic_plugin_key(key, &self.applied, index)
        };
        let Ok(font) = crate::key_render::font() else {
            return;
        };
        let Ok(rest) = crate::key_render::for_plugin(
            &key,
            self.applied.image_size,
            &font,
            self.plugin_image_bytes(index, face, &self.applied),
            None,
        ) else {
            return;
        };
        let _ = self.key_anim.send(crate::key_anim::Request {
            id: crate::engine::identity(
                &self.applied.profiles[self.applied.active].name,
                &self.applied.page,
                index,
            ),
            key,
            size: self.applied.image_size,
            value: 0.0,
            reduce_motion: self.preferences.reduce_motion,
            effect: Some((effect, rest)),
            fade_from: None,
        });
    }
    fn send_plugin_face(&self, index: usize) {
        if self.folder_overlay.is_some()
            || !self.wanted
            || !self.gate.connected
            || self.gate.dirty
            || self.pending.is_some()
            || self.sleep.sleeping
            || index >= self.device_keys()
            || index >= self.applied.keys().len()
        {
            return;
        }
        let Some(face) = self.plugin_face(index) else {
            return;
        };
        if ha_brightness_switch(&self.applied.keys()[index]) {
            // Cancel an older catalog transition before sending the current live face.
            let _ = self.key_anim.send(crate::key_anim::Request {
                id: self.face_id(index),
                key: Key::default(),
                size: self.applied.image_size,
                value: 0.0,
                reduce_motion: false,
                effect: Some((crate::key_anim::Effect::AudioCancel, Vec::new())),
                fade_from: None,
            });
        }
        let key = self.state_key_in(&self.applied, index, self.applied.keys()[index].clone());
        let key = self.plugin_render_key(index, key, face, &self.applied);
        if let Ok(font) = crate::key_render::font() {
            if let Ok(jpeg) = crate::key_render::for_plugin(
                &key,
                self.applied.image_size,
                &font,
                self.plugin_image_bytes(index, Some(face), &self.applied),
                face.flash
                    .filter(|(_, when)| when.elapsed() < Duration::from_secs(1))
                    .map(|(ok, _)| ok),
            ) {
                self.face_frames
                    .borrow_mut()
                    .insert(self.face_id(index), (jpeg.clone(), Instant::now()));
                let _ = self.device.send(Command::KeyImage(index, jpeg));
            }
        }
    }
    fn plugin_events(&mut self) {
        let mut messages = Vec::new();
        if let Some(manager) = &self.plugins {
            while let Ok(message) = manager.rx.try_recv() {
                messages.push(message);
                if messages.len() >= 100 {
                    break;
                }
            }
        }
        for message in messages {
            match message {
                crate::plugin_runtime::Reply::Error(plugin, error) => {
                    self.plugin_states.clear_plugin(&plugin);
                    for index in 0..self.applied.keys().len() {
                        if self.applied.keys()[index]
                            .plugin_state
                            .as_ref()
                            .and_then(|target| {
                                crate::plugin_state_display::source(&self.applied, index, target)
                            })
                            .is_some_and(|source| source.plugin == plugin)
                        {
                            self.send_state_face(index);
                        }
                    }
                    self.plugin_errors.insert(plugin.clone(), error.clone());
                    self.log(format!("Plugin {plugin} : {error}"));
                }
                crate::plugin_runtime::Reply::Message(plugin, message) => {
                    let (accepted, log) = self
                        .plugin_rate
                        .entry(plugin.clone())
                        .or_insert_with(crate::plugin_host::RateWindow::new)
                        .check(Instant::now());
                    if log {
                        self.log(trf("Plugin {plugin} : plus de {limit} messages par seconde, messages en trop ignorés",&[("plugin",&plugin),("limit",&crate::plugin_host::RateWindow::LIMIT)]));
                    }
                    if accepted {
                        self.plugin_message(&plugin, &message);
                    }
                }
                crate::plugin_runtime::Reply::PluginOptionsRefresh(plugin) => {
                    self.invalidate_empty_plugin_state_options(&plugin);
                }
            }
        }
    }
    /// `novydeckTrigger` (plugin → hôte) : exécute la touche portant le contexte du plugin émetteur.
    /// Refusé hors contexte du plugin, en pause globale, pendant un enregistrement, et au-delà de 4/s par contexte.
    fn plugin_trigger(&mut self, plugin: &str, message: &serde_json::Value) {
        let context = message["context"].as_str().unwrap_or("");
        let action = message["action"].as_str();
        let edge = match message["payload"]["edge"].as_str() {
            Some("active") => Some(0),
            Some("inactive") => Some(1),
            _ => None,
        };
        let mut source_path = None;
        let index = if context.starts_with("novydeck-block-") {
            let Some((index, path)) =
                crate::plugin_runtime::virtual_step_path(&self.applied, context)
            else {
                return self.trigger_refused(plugin, context, "contexte inconnu");
            };
            let Some(crate::model::Step::PluginAction {
                plugin: owner,
                action: step_action,
                ..
            }) = extras::step_mut(&mut self.applied.keys_mut()[index].steps, &path)
            else {
                return self.trigger_refused(plugin, context, "contexte inconnu");
            };
            if owner != plugin || action.is_some_and(|a| a != step_action.as_str()) {
                return self.trigger_refused(plugin, context, "plugin ou action différents");
            }
            source_path = Some(path);
            index
        } else {
            let Some(v) = self
                .plugins
                .as_ref()
                .and_then(|m| m.visible().get(context))
                .cloned()
            else {
                return self.trigger_refused(plugin, context, "contexte inconnu");
            };
            if v.plugin != plugin || action.is_some_and(|a| a != v.action) {
                return self.trigger_refused(plugin, context, "plugin ou action différents");
            }
            v.index
        };
        if !self.gate.enabled {
            return self.trigger_refused(plugin, context, "pause globale");
        }
        if self.gate.invalid || self.gate.dirty {
            return self.trigger_refused(plugin, context, "édition en cours");
        }
        if self.trigger_recording || self.recording.is_some() {
            return self.trigger_refused(plugin, context, "enregistrement en cours");
        }
        if index >= self.applied.keys().len() || index >= self.device_keys() {
            return self.trigger_refused(plugin, context, "index hors limites");
        }
        let sensor_toggle =
            edge.is_some() && crate::engine::contains_toggle(&self.applied.keys()[index].steps);
        let now = Instant::now();
        // Anti-boucle classique conservée ; les transitions du capteur ne doivent pas attendre 2 s.
        if let Some(at) = self.plugin_trigger_running.get(&index).copied() {
            if (now.duration_since(at) < Duration::from_secs(2) && !sensor_toggle)
                || self.engine.running.load(Ordering::SeqCst)
            {
                return self.trigger_refused(plugin, context, "boucle détectée");
            }
            self.plugin_trigger_running.remove(&index);
        }
        let log = self
            .plugin_trigger_log
            .entry(context.to_owned())
            .or_default();
        while log
            .front()
            .is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(1))
        {
            log.pop_front();
        }
        if log.len() >= 4 {
            return self.trigger_refused(plugin, context, "limite de 4 par seconde dépassée");
        }
        log.push_back(now);
        self.plugin_trigger_running.insert(index, now);
        let c = self.applied.clone();
        let mut key = c.keys()[index].clone();
        let identity = crate::engine::identity(&c.profiles[c.active].name, &c.page, index);
        key.runtime_id = Some(identity.clone());
        if sensor_toggle {
            if let Some(path) = source_path {
                if let Some(step) = extras::step_mut(&mut key.steps, &path) {
                    // The sensor's event is not a manual press of its own action.
                    *step = Step::Disabled {
                        step: Box::new(step.clone()),
                    };
                }
            }
            crate::engine::select_toggle_branches(&key.steps, &identity, edge.unwrap());
            if c.keys()[index].plugin_state.is_none()
                && c.keys()[index]
                    .state_display
                    .as_ref()
                    .is_some_and(|display| display.toggle)
            {
                let active = edge == Some(0);
                self.state_values[index] = Some(active);
                self.toggle_faces.insert(identity.clone(), active);
                self.send_state_face(index);
            }
        }
        self.execute_key(key, false, false, &c);
    }
    /// Journalise un refus de `novydeckTrigger` (au plus une ligne par contexte et par raison toutes les 5 s).
    fn trigger_refused(&mut self, plugin: &str, context: &str, reason: &'static str) {
        let context: String = context.chars().take(60).collect();
        self.throttled_log(
            &context,
            reason,
            format!("Plugin {plugin} : novydeckTrigger refusé ({reason}) — contexte {context}"),
        );
    }
    /// Une ligne de journal au plus par contexte et par raison toutes les 5 s (anti-bruit partagé par F-04/F-06).
    fn throttled_log(&mut self, context: &str, reason: &'static str, line: String) {
        let now = Instant::now();
        if self
            .plugin_trigger_refusals
            .get(&(context.to_owned(), reason))
            .is_some_and(|at| now.duration_since(*at) < Duration::from_secs(5))
        {
            return;
        }
        if self.plugin_trigger_refusals.len() >= 256 {
            self.plugin_trigger_refusals
                .retain(|_, at| now.duration_since(*at) < Duration::from_secs(5));
        }
        self.plugin_trigger_refusals
            .insert((context.to_owned(), reason), now);
        self.log(line);
    }
    /// F-01 : écrit la configuration si une sauvegarde plugin est en attente et que 500 ms se sont écoulées (ou `force`).
    /// Ne sauvegarde pas par-dessus une modification utilisateur non validée : `save()` s'en charge alors.
    fn flush_plugin_save(&mut self, now: Instant, force: bool) {
        if !self.plugin_save_pending || (self.gate.dirty && !force) || self.gate.invalid {
            return;
        }
        if !force
            && self
                .plugin_save_at
                .is_some_and(|at| now.saturating_duration_since(at) < Duration::from_millis(500))
        {
            return;
        }
        self.plugin_save_pending = false;
        self.plugin_save_at = Some(now);
        self.plugin_saves += 1;
        if let Err(e) = store::save_light(&self.path, &self.config) {
            self.fail(trf(
                "Réglages du plugin non sauvegardés : {error}",
                &[("error", &e)],
            ));
        }
    }
    /// F-04 : met en file un setSettings reçu pendant une modification en cours ou sur une autre page ; rejoué par `replay_plugin_settings`.
    fn defer_plugin_settings(
        &mut self,
        plugin: &str,
        message: &serde_json::Value,
        reason: &'static str,
    ) {
        let context: String = message["context"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(60)
            .collect();
        let entry = (
            plugin.to_owned(),
            message.clone(),
            self.applied.active,
            self.applied.page.clone(),
        );
        if let Some(slot) = self
            .plugin_settings_deferred
            .iter_mut()
            .find(|(p, m, ..)| p == plugin && m["context"] == message["context"])
        {
            *slot = entry;
        } else if self.plugin_settings_deferred.len() < 32 {
            self.plugin_settings_deferred.push(entry);
        } else {
            return self.throttled_log(
                &context,
                "file pleine",
                format!("Plugin {plugin} : setSettings ignoré : file d'attente pleine"),
            );
        }
        self.throttled_log(
            &context,
            reason,
            format!("Plugin {plugin} : setSettings mis en attente ({reason}) — contexte {context}"),
        );
    }
    /// F-04 : applique les setSettings en attente dès que la configuration est de nouveau cohérente avec l'état appliqué.
    fn replay_plugin_settings(&mut self) {
        if self.plugin_settings_deferred.is_empty()
            || self.gate.dirty
            || self.gate.invalid
            || self.config.active != self.applied.active
            || self.config.page != self.applied.page
        {
            return;
        }
        for (plugin, message, active, page) in std::mem::take(&mut self.plugin_settings_deferred) {
            if active == self.applied.active && page == self.applied.page {
                self.plugin_message(&plugin, &message);
            } else {
                self.log(format!(
                    "Plugin {plugin} : setSettings ignoré : profil ou page changés entre-temps"
                ));
            }
        }
    }
    fn request_plugin_state_options(&mut self, plugin: &str, key: &str, force: bool) {
        let pair = (plugin.to_owned(), key.to_owned());
        if !force && self.plugin_state_options_errors.contains(&pair) {
            return;
        }
        if !force
            && self
                .plugin_state_options_pending
                .get(&pair)
                .is_some_and(|(_, at)| at.elapsed() < Duration::from_secs(5))
        {
            return;
        }
        let Some(manager) = self.plugins.as_ref() else {
            return;
        };
        self.plugin_state_options_nonce = self.plugin_state_options_nonce.wrapping_add(1);
        let request_id = format!("opt-{}", self.plugin_state_options_nonce);
        self.plugin_state_options_errors.remove(&pair);
        self.plugin_state_options_pending
            .insert(pair, (request_id.clone(), Instant::now()));
        manager.request_state_options(
            plugin,
            key,
            crate::plugin_states::state_options_request_event(key, &request_id),
        );
    }
    fn invalidate_empty_plugin_state_options(&mut self, plugin: &str) {
        self.plugin_state_options
            .retain(|(p, _), opts| p != plugin || !opts.is_empty());
        self.plugin_state_options_errors
            .retain(|(p, _)| p != plugin);
    }
    fn open_plugin_inspector(&mut self, plugin: &str) {
        self.invalidate_empty_plugin_state_options(plugin);
        if let Some(manager) = &self.plugins {
            if let Err(error) = manager.open_plugin_inspector(plugin) {
                self.fail(error);
            }
        }
    }
    fn plugin_message(&mut self, plugin: &str, message: &serde_json::Value) {
        if self.block_inspector_message(plugin, message) {
            return;
        }
        let name = message["event"].as_str().unwrap_or("");
        if name == "novydeckTrigger" {
            self.plugin_trigger(plugin, message);
            return;
        }
        if name == "novydeckStateOptions" {
            let key_hint = message["payload"]["key"].as_str().unwrap_or("").trim();
            let expected_id = self
                .plugin_state_options_pending
                .get(&(plugin.to_owned(), key_hint.to_owned()))
                .map(|(id, _)| id.as_str());
            if let (Some(expected_id), Some(manager)) = (expected_id, self.plugins.as_ref()) {
                let parsed =
                    manager.state_registry().lock().ok().and_then(|registry| {
                        registry.parse_state_options_response(plugin, message)
                    });
                if let Some(resp) = parsed.filter(|resp| resp.request_id == expected_id) {
                    let pair = (resp.plugin, resp.key);
                    self.plugin_state_options_pending.remove(&pair);
                    self.plugin_state_options.insert(pair, resp.options);
                }
            }
            return;
        }
        let state_message = matches!(name, "setState" | "novydeckStateUnknown");
        if state_message {
            if let Some((index, _)) = self.plugin_states.observe(&self.applied, plugin, message) {
                self.send_state_face(index);
            }
        }
        use serde_json::json;
        let context = message["context"].as_str().unwrap_or("");
        let visible = self
            .plugins
            .as_ref()
            .and_then(|m| m.visible().get(context))
            .filter(|v| v.plugin == plugin)
            .cloned();
        if context.starts_with("novydeck-block-")
            && matches!(
                name,
                "setTitle"
                    | "setImage"
                    | "setState"
                    | "showOk"
                    | "showAlert"
                    | "setSettings"
                    | "getSettings"
            )
        {
            let Some((index, path)) =
                crate::plugin_runtime::virtual_step_path(&self.applied, context)
            else {
                return;
            };
            let Some(crate::model::Step::PluginAction {
                plugin: owner,
                action,
                settings,
                ..
            }) = extras::step_mut(&mut self.applied.keys_mut()[index].steps, &path)
            else {
                return;
            };
            // setSettings/getSettings du SDK ne portent pas le champ `action` : le contexte virtuel suffit.
            if owner != plugin
                || message["action"]
                    .as_str()
                    .is_some_and(|a| a != action.as_str())
            {
                return;
            }
            if name == "getSettings" {
                let v = crate::plugin_runtime::Visible {
                    context: context.into(),
                    plugin: owner.clone(),
                    action: action.clone(),
                    index: 0,
                    settings: settings.clone(),
                    state: 0,
                };
                if let Some(manager) = &self.plugins {
                    manager.send(
                        plugin,
                        app_settings_event(
                            &v,
                            &crate::plugin_runtime::Device::virtual_device(),
                            settings,
                            None,
                        ),
                    );
                }
            } else if name == "setSettings" {
                if let Some(new) = message["payload"].as_object() {
                    let new = serde_json::Value::Object(new.clone());
                    *settings = new.clone();
                    if self.config.active == self.applied.active
                        && self.config.page == self.applied.page
                        && !self.gate.dirty
                    {
                        if let Some(crate::model::Step::PluginAction { settings, .. }) =
                            extras::step_mut(&mut self.config.keys_mut()[index].steps, &path)
                        {
                            *settings = new.clone();
                            self.plugin_save_pending = true;
                            self.flush_plugin_save(Instant::now(), false);
                            if let Some(manager) = &self.plugins {
                                manager.virtual_settings(context, new);
                            }
                        }
                    } else {
                        self.defer_plugin_settings(
                            plugin,
                            message,
                            if self.gate.dirty {
                                "modification en cours"
                            } else {
                                "page affichée différente"
                            },
                        );
                    }
                }
            }
            return;
        }
        let pi = message["__pi"].as_str();
        let sdk_device = self.sdk_device();
        match name {
            "registerPlugin" => {}
            "logMessage" => {
                if let Some(text) = message["payload"]["message"].as_str() {
                    self.log(format!(
                        "Plugin {plugin} : {}",
                        text.chars().take(500).collect::<String>()
                    ));
                }
            }
            "setTitle" | "setFeedback" | "setState" | "setImage" | "showOk" | "showAlert" => {
                if visible.is_none() {
                    return;
                }
                let face = self.plugin_faces.entry(context.to_owned()).or_default();
                let previous = face.clone();
                match name {
                    "setTitle" => {
                        if let Some(title) = message["payload"]["title"].as_str() {
                            face.title = title.chars().take(100).collect();
                        }
                    }
                    "setFeedback" => {
                        if let Some(brightness) =
                            crate::plugin_runtime::feedback_brightness_update(&message["payload"])
                        {
                            face.brightness = brightness
                                .map_or(FeedbackBrightness::Unavailable, FeedbackBrightness::Level);
                        }
                    }
                    "setState" => {
                        if let Some(state) = message["payload"]["state"].as_u64() {
                            face.state = state.min(255) as u8;
                        }
                    }
                    // Conserver l'état du signal d'alerte pour les consommateurs de la face
                    // plugin (dont le banc virtuel), même si le rendu animé est délégué.
                    "showOk" => {}
                    "showAlert" => face.flash = Some((false, Instant::now())),

                    "setImage" => {
                        if let Some(value) = message["payload"]["image"].as_str() {
                            if let Ok(image) = decode_plugin_image(value) {
                                face.image_bytes = image;
                            }
                        } else if message["payload"]["image"].is_null() {
                            face.image_bytes = None;
                        }
                    }
                    _ => {}
                }
                if face.title != previous.title
                    || face.image_bytes != previous.image_bytes
                    || face.state != previous.state
                    || face.brightness != previous.brightness
                    || face.flash.is_some()
                {
                    face.version = face.version.wrapping_add(1);
                    if let Some(ref v) = visible {
                        self.send_plugin_face(v.index);
                    }
                }
                if matches!(name, "showOk" | "showAlert") {
                    if let Some(v) = visible {
                        self.send_plugin_effect(
                            v.index,
                            if name == "showOk" {
                                crate::key_anim::Effect::Confirm
                            } else {
                                crate::key_anim::Effect::Error
                            },
                        );
                    }
                }
            }
            "setSettings" => {
                if let (Some(v), Some(settings)) = (visible, message["payload"].as_object()) {
                    if self.config.active == self.applied.active
                        && self.config.page == self.applied.page
                        && !self.gate.dirty
                    {
                        if let Some(binding) = self.config.keys_mut()[v.index].plugin.as_mut() {
                            if binding.settings != json!(settings) {
                                self.journal
                                    .plugin_settings(self.started.elapsed().as_secs_f32(), plugin);
                            }
                            binding.settings = json!(settings);
                        }
                        if let Some(binding) = self.applied.keys_mut()[v.index].plugin.as_mut() {
                            binding.settings = json!(settings);
                        }
                        self.plugin_save_pending = true;
                        self.flush_plugin_save(Instant::now(), false);
                        if let Some(manager) = &mut self.plugins {
                            manager.sync_settings(&self.applied, &v.context, pi.is_some());
                        }
                    } else {
                        self.defer_plugin_settings(
                            plugin,
                            message,
                            if self.gate.dirty {
                                "modification en cours"
                            } else {
                                "page affichée différente"
                            },
                        );
                    }
                }
            }
            "getSettings" => {
                if let (Some(v), Some(manager)) = (visible, &self.plugins) {
                    manager.send(plugin, app_settings_event(&v, &sdk_device, &v.settings, pi));
                }
            }
            "setGlobalSettings" => {
                let settings = &message["payload"];
                if settings.is_object() {
                    match store::set_plugin_settings(
                        &self.path.with_file_name("plugin-settings.json"),
                        plugin,
                        settings,
                    ) {
                        Err(e) => self.fail(trf(
                            "Réglages globaux non sauvegardés : {error}",
                            &[("error", &e)],
                        )),
                        Ok(()) => {
                            self.invalidate_empty_plugin_state_options(plugin);
                            if let Some(manager) = &self.plugins {
                                manager.send(plugin,json!({"event":"didReceiveGlobalSettings","payload":{"settings":settings},"__pi":"*"}));
                                if pi.is_some() {
                                    manager.send(plugin,json!({"event":"didReceiveGlobalSettings","payload":{"settings":settings}}));
                                }
                            }
                        }
                    }
                }
            }
            "getGlobalSettings" => {
                let all =
                    store::read_json_object(&self.path.with_file_name("plugin-settings.json"))
                        .unwrap_or_else(|e| {
                            self.fail(trf(
                                "Réglages globaux illisibles : {error}",
                                &[("error", &e)],
                            ));
                            json!({})
                        });
                if let Some(manager) = &self.plugins {
                    manager.send(plugin,json!({"event":"didReceiveGlobalSettings","payload":{"settings":all.get(plugin).cloned().unwrap_or_else(||json!({}))},"__pi":pi}));
                }
            }
            "openUrl" => {
                if let Some(url) = message["payload"]["url"]
                    .as_str()
                    .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
                {
                    if let Some(effects) = &mut self.plugin_external_effects {
                        effects.push(format!("openUrl: {url}"));
                    } else {
                        let _ = std::process::Command::new("rundll32.exe")
                            .arg("url.dll,FileProtocolHandler")
                            .arg(url)
                            .spawn();
                    }
                }
            }
            _ => {}
        }
    }
    fn plugin_automation_tick(&mut self) {
        let Some(manager) = &self.plugins else { return };
        if !crate::plugin_state_triggers::automation_allowed(
            self.gate.enabled,
            self.gate.invalid,
            self.gate.dirty,
            self.pending.is_some(),
            self.gate.connected,
        ) {
            // Suspended only: keep last_path, retry counters and in_flight (no new run while
            // an action is in flight; the ACK/timeout releases it). No reset here.
            return;
        }
        // Without a device the apply never completes: the saved config is the source.
        let offline = !self.gate.connected;
        let now = Instant::now();
        let registry = manager.state_registry();
        let mut missing_branches = Vec::new();
        let mut live = Vec::new();
        let actions = {
            let source = if offline { &self.config } else { &self.applied };
            let states = registry.lock().unwrap_or_else(|e| e.into_inner());
            crate::plugin_state_triggers::Evaluator::effective_triggers(
                &self.preferences.triggers,
                &source.profiles,
            )
            .iter()
            .filter_map(|trigger| {
                let key = source
                    .profiles
                    .iter()
                    .find(|p| p.name == trigger.profile)?
                    .keys_at(&trigger.page)?
                    .get(trigger.key)?;
                live.push((trigger.profile.clone(), trigger.page.clone(), trigger.key));
                let on = self
                    .plugin_state_triggers
                    .tick(trigger, key, &states, now)?;
                let Some(mut action) = crate::plugin_state_triggers::Evaluator::branch(key, on)
                else {
                    missing_branches.push((
                        trigger.profile.clone(),
                        trigger.page.clone(),
                        trigger.key,
                        on,
                    ));
                    return None;
                };
                action.runtime_auto = Some((
                    trigger.profile.clone(),
                    trigger.page.clone(),
                    trigger.key,
                    on,
                ));
                action.runtime_run =
                    self.plugin_state_triggers
                        .run_id(&trigger.profile, &trigger.page, trigger.key);
                action.runtime_id = Some(crate::plugin_runtime::automatic_identity(
                    &crate::engine::identity(&trigger.profile, &trigger.page, trigger.key),
                    on,
                ));
                Some(action)
            })
            .collect::<Vec<_>>()
        };
        if self.plugin_state_triggers.retain_live(&live) {
            // Automatic contexts (`\0auto\0on/off`) of a removed trigger only receive
            // willDisappear on a Sync: force one.
            if let Some(plugins) = &mut self.plugins {
                plugins.force_sync(&self.applied);
            }
        }
        for (profile, page, index, on) in missing_branches {
            self.plugin_state_triggers
                .rejected(&profile, &page, index, on);
        }
        for note in self.plugin_state_triggers.drain_notes() {
            self.journal
                .event(self.started.elapsed().as_secs_f32(), &note);
        }
        for action in actions {
            if let Some((profile, page, index, on)) = &action.runtime_auto {
                let line = format!(
                    "exécution chemin automatique : profil {profile}, page {page:?}, touche {index}, branche {}",
                    if *on { "alors" } else { "sinon" }
                );
                self.journal
                    .event(self.started.elapsed().as_secs_f32(), &line);
            }
            let config = if offline {
                self.config.clone()
            } else {
                self.applied.clone()
            };
            self.execute_key(action, false, false, &config);
        }
    }
    fn background_tick(&mut self) {
        let mut timer = crate::frame_stats::StepTimer::new();
        self.tick_phase1(&mut timer);
        self.tick_phase2(&mut timer);
        self.retry_page_repaint();
        if self.autosave_wanted() {
            self.autosave_if_due();
        }
        timer.step("autosave");
        timer.finish();
        self.report_frame_stats();
    }
    fn autosave_wanted(&self) -> bool {
        self.gate.dirty
            && !self.gate.invalid
            && self.last_edit.elapsed() > Duration::from_millis(800)
    }
    fn report_frame_stats(&mut self) {
        if crate::frame_stats::enabled() {
            if let Some(line) = crate::frame_stats::take_report() {
                self.journal
                    .event(self.started.elapsed().as_secs_f32(), &line);
            }
        }
    }
    /// Phase 1 du tick : plugins (réglages, sauvegarde groupée), OBS (+ upload si changement),
    /// synchronisation des plugins/conditions et visages initiaux.
    fn tick_phase1(&mut self, timer: &mut crate::frame_stats::StepTimer) {
        self.replay_plugin_settings();
        self.flush_plugin_save(Instant::now(), false);
        timer.step("replay+flush");
        crate::obs_monitor::update(&self.config.obs, false);
        let obs_state = crate::obs_monitor::snapshot();
        if obs_state != self.obs_state {
            self.obs_state = obs_state;
            if self.wanted && !self.gate.dirty && !self.gate.invalid {
                self.upload(false);
            }
        }
        timer.step("obs+upload");
        let expired = self
            .plugin_faces
            .iter_mut()
            .filter_map(|(context, face)| {
                if face
                    .flash
                    .is_some_and(|(_, at)| at.elapsed() >= Duration::from_secs(1))
                {
                    face.flash = None;
                    face.version = face.version.wrapping_add(1);
                    Some(context.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for context in expired {
            if let Some(index) = self
                .plugins
                .as_ref()
                .and_then(|m| m.visible().get(&context))
                .map(|v| v.index)
            {
                self.send_plugin_face(index);
            }
        }
        if let Some(plugins) = &mut self.plugins {
            if !self.gate.dirty && self.pending.is_none() {
                plugins.sync(&self.applied);
            }
            timer.step("plugins.sync");
            plugins.sync_conditions(&self.config);
            timer.step("conditions");
        }
        let initial = self
            .plugins
            .as_ref()
            .map(|m| {
                m.visible()
                    .values()
                    .filter(|v| !self.plugin_faces.contains_key(&v.context))
                    .map(|v| (v.context.clone(), v.index, v.state))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        for (context, index, state) in initial {
            self.plugin_faces.insert(
                context,
                PluginFace {
                    state,
                    ..Default::default()
                },
            );
            self.send_plugin_face(index);
        }
        timer.step("faces");
    }
    /// Phase 2 du tick : événements, automatisations, entretien, avertissement « dirty ».
    fn tick_phase2(&mut self, timer: &mut crate::frame_stats::StepTimer) {
        self.poll_folder_overlay();
        self.events();
        let ready: Vec<_> = self
            .switch_presses
            .iter()
            .filter(|(index, at)| {
                self.physical_down[**index] && at.elapsed() >= crate::volume_hold::SWITCH_THRESHOLD
            })
            .map(|(&index, _)| index)
            .collect();
        for index in ready {
            self.switch_presses.remove(&index);
            if ha_brightness_switch(&self.applied.keys()[index]) {
                self.start_ha_brightness_hold(index);
            } else {
                self.execute_physical(index, false);
            }
        }
        let now = Instant::now();
        for (&index, (hold, started)) in &mut self.brightness_holds {
            if let Some(direction) = hold.tick(now) {
                if let Some(Step::D6Brightness { value, .. }) = self
                    .applied
                    .keys()
                    .get(index)
                    .and_then(|key| key.steps.first())
                {
                    let elapsed = now.saturating_duration_since(*started);
                    let amount = value.saturating_mul(crate::volume_hold::repeat_count(elapsed));
                    let mode = if direction == crate::volume_hold::Direction::Up {
                        "up"
                    } else {
                        "down"
                    };
                    let _ = self
                        .hold_events
                        .send(Event::D6Brightness(mode.into(), amount));
                }
            }
        }
        self.plugin_events();
        self.plugin_automation_tick();
        self.poll_folder_overlay();
        self.housekeeping();
        let due = self
            .long_press
            .due(Instant::now(), self.applied.long_press_ms);
        for index in due {
            self.execute_physical(index, true);
        }
        self.assistant_events();
        timer.step("events");
        if self.gate.dirty
            && !self.dirty_warning
            && self
                .dirty_since
                .is_some_and(|at| at.elapsed() > Duration::from_secs(30))
            && self.last_ui_edit.elapsed() > Duration::from_secs(30)
        {
            self.dirty_warning = true;
            self.journal.event(
                self.started.elapsed().as_secs_f32(),
                "Avertissement : dirty depuis plus de 30s sans édition UI",
            );
        }
    }
}
fn ha_brightness_direction(key: &Key) -> Option<bool> {
    crate::model::ha_brightness_direction(key)
}
fn ha_brightness_switch(key: &Key) -> bool {
    ha_brightness_direction(key).is_some()
}
fn active_switch_direction(key: &Key) -> Option<bool> {
    key.switch_direction_up
        .filter(|_| crate::model::single_key_direction(key).is_some())
}

// Reverse only matching live keys; stale navigation or removed keys are ignored.
fn reverse_single_key(config: &mut Config, applied: &mut Config, index: usize) -> bool {
    let (Some(source), Some(target)) = (
        config.profiles.get(config.active),
        applied.profiles.get(applied.active),
    ) else {
        return false;
    };
    if source.name != target.name || config.page != applied.page {
        return false;
    }
    let (Some(source_key), Some(target_key)) = (
        source
            .keys_at(&config.page)
            .and_then(|keys| keys.get(index)),
        target
            .keys_at(&applied.page)
            .and_then(|keys| keys.get(index)),
    ) else {
        return false;
    };
    if let Some(up) = ha_brightness_direction(source_key) {
        if source_key.plugin == target_key.plugin && ha_brightness_direction(target_key) == Some(up)
        {
            let new_direction = !up;
            config.profiles[config.active]
                .keys_at_mut(&config.page)
                .unwrap()[index]
                .switch_direction_up = Some(new_direction);
            applied.profiles[applied.active]
                .keys_at_mut(&applied.page)
                .unwrap()[index]
                .switch_direction_up = Some(new_direction);
            return true;
        }
        return false;
    }
    if crate::model::single_key_direction(source_key).is_none()
        || crate::model::single_key_direction(target_key).is_none()
        || source_key.switch_direction_up.is_none()
        || source_key.switch_direction_up != target_key.switch_direction_up
    {
        return false;
    }
    let new_direction = !source_key.switch_direction_up.unwrap();
    let (Some(source_key), Some(target_key)) = (
        config.profiles[config.active]
            .keys_at_mut(&config.page)
            .and_then(|keys| keys.get_mut(index)),
        applied.profiles[applied.active]
            .keys_at_mut(&applied.page)
            .and_then(|keys| keys.get_mut(index)),
    ) else {
        return false;
    };
    source_key.switch_direction_up = Some(new_direction);
    target_key.switch_direction_up = Some(new_direction);
    true
}

#[cfg(test)]
mod switch_direction_regression_tests {
    use super::*;

    fn relative_config() -> Config {
        let mut config = Config::default();
        config.keys_mut()[0] = Key {
            steps: vec![Step::D6Brightness {
                mode: "up".into(),
                value: 10,
            }],
            switch_direction_up: Some(true),
            ..Default::default()
        };
        config
    }

    #[test]
    fn tap_then_immediate_hold_keeps_gate_open_without_full_update() {
        let mut config = relative_config();
        let mut applied = config.clone();
        let mut gate = InputGate::default();
        gate.connected = true;
        let revision = gate.request_apply();
        assert!(gate.applied(revision));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        assert_eq!(
            crate::volume_hold::switch_release(Duration::from_millis(100)),
            crate::volume_hold::SwitchRelease::Reverse
        );
        assert!(reverse_single_key(&mut config, &mut applied, 0));
        store::save_light(&path, &config).unwrap();
        assert_eq!(gate.decision(), Decision::Execute);
        assert!(!gate.pending());
        assert_eq!(applied.keys()[0].switch_direction_up, Some(false));
        let stored = store::load(&path).unwrap();
        assert_eq!(stored.keys()[0].switch_direction_up, Some(false));
        let mut hold = crate::volume_hold::VolumeHold::default();
        let pressed = Instant::now();
        hold.down(pressed, crate::volume_hold::Direction::Down);
        assert_eq!(
            hold.tick(pressed + Duration::from_millis(400)),
            Some(crate::volume_hold::Direction::Down)
        );
        assert_eq!(
            crate::volume_hold::switch_release(Duration::from_millis(350)),
            crate::volume_hold::SwitchRelease::Adjust
        );
    }

    #[test]
    fn stale_or_missing_key_is_ignored() {
        let mut config = relative_config();
        let mut applied = config.clone();
        config.keys_mut().remove(0);
        assert!(!reverse_single_key(&mut config, &mut applied, 14));
        assert!(!reverse_single_key(&mut config, &mut applied, 0));
        assert_eq!(applied.keys()[0].switch_direction_up, Some(true));
        config.keys_mut()[0] = applied.keys()[0].clone();
        config.keys_mut()[0].steps.clear();
        assert_eq!(active_switch_direction(&config.keys()[0]), None);
        assert!(!reverse_single_key(&mut config, &mut applied, 0));
    }
}

// Réponse App à setSettings/getSettings ; même contrat que les événements du runtime.
fn app_settings_event(
    v: &crate::plugin_runtime::Visible,
    device: &crate::plugin_runtime::Device,
    settings: &serde_json::Value,
    pi: Option<&str>,
) -> serde_json::Value {
    let mut current = v.clone();
    current.settings = settings.clone();
    let mut message = crate::plugin_runtime::event("didReceiveSettings", &current, device);
    if let Some(id) = pi {
        message["__pi"] = serde_json::json!(id);
    }
    message
}
#[cfg(test)]
#[test]
fn app_did_receive_settings_contract() {
    use serde_json::json;
    let v = crate::plugin_runtime::Visible {
        context: "ctx".into(),
        plugin: "p".into(),
        action: "a".into(),
        index: 7,
        settings: json!({"old":true}),
        state: 1,
    };
    let device = crate::plugin_runtime::Device::virtual_device();
    let set = app_settings_event(&v, &device, &json!({"new":true}), None);
    assert_eq!(set["payload"]["settings"], json!({"new":true}));
    assert_eq!(set["payload"]["resources"], json!({}));
    assert_eq!(set["payload"]["controller"], "Keypad");
    assert!(set.get("__pi").is_none());
    let get = app_settings_event(&v, &device, &v.settings, Some("inspector"));
    assert_eq!(get["payload"]["settings"], json!({"old":true}));
    assert_eq!(get["payload"]["resources"], json!({}));
    assert_eq!(get["payload"]["coordinates"], json!({"column":2,"row":1}));
    assert_eq!(get["__pi"], "inspector");
}
/// L'historique d'annulation ne peut changer que sur une frame avec entrée utilisateur
/// (clavier, souris, dépôt de fichier) ou pendant qu'un dialogue natif peut rendre son résultat.
fn history_may_change(has_input: bool, dialog_pending: bool) -> bool {
    has_input || dialog_pending
}
#[cfg(test)]
#[test]
fn history_snapshot_is_skipped_only_on_idle_frames() {
    assert!(!history_may_change(false, false));
    assert!(history_may_change(true, false));
    assert!(history_may_change(false, true));
}
fn clear_background(dark: bool) -> [f32; 4] {
    let c = if dark { [24, 26, 31] } else { [237, 240, 245] };
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
        1.0,
    ]
}
impl eframe::App for Runner {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        clear_background(
            self.app
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .preferences
                .dark,
        )
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !crate::frame_stats::enabled() {
            UI_WAITING.store(true, Ordering::SeqCst);
            let mut app = self.app.lock().unwrap_or_else(|e| e.into_inner());
            UI_WAITING.store(false, Ordering::SeqCst);
            eframe::App::update(&mut *app, ctx, frame);
            return;
        }
        let started = Instant::now();
        crate::frame_stats::record_paint(ctx.repaint_causes().into_iter().map(|c| {
            format!(
                "{}:{}",
                c.file.rsplit(['/', '\\']).next().unwrap_or(c.file),
                c.line
            )
        }));
        UI_WAITING.store(true, Ordering::SeqCst);
        let mut app = self.app.lock().unwrap_or_else(|e| e.into_inner());
        UI_WAITING.store(false, Ordering::SeqCst);
        let locked = Instant::now();
        eframe::App::update(&mut *app, ctx, frame);
        drop(app);
        crate::frame_stats::record_frame(started, locked, Instant::now());
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.stop.store(true, Ordering::SeqCst);
        eframe::App::on_exit(&mut *self.app.lock().unwrap_or_else(|e| e.into_inner()), gl);
    }
}
impl Drop for Runner {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}
fn edit_condition(
    ui: &mut egui::Ui,
    condition: &mut crate::conditions::Condition,
    audio: &crate::audio::Snapshot,
    depth: usize,
) -> bool {
    use crate::conditions::Condition as C;
    let mut changed = false;
    let variants = [
        ("foreground_app", tr("Application au premier plan")),
        (
            "app_running",
            tr("Application ouverte (arrière-plan inclus)"),
        ),
        ("window_open", tr("Fenêtre ouverte")),
        ("app_audio_playing", tr("Session audio active")),
        ("app_muted", tr("Application muette")),
        ("app_volume_compare", tr("Volume d’application")),
        ("device_muted", tr("Périphérique muet")),
        ("device_volume_compare", tr("Volume du périphérique")),
        ("audio_device_present", tr("Périphérique audio actif")),
        ("default_output_is", tr("Sortie par défaut")),
        ("variable_compare", tr("Variable")),
        ("plugin_state", tr("État d'un plugin")),
        ("not", tr("NON")),
        ("all", tr("Toutes (ET)")),
        ("any", tr("Au moins une (OU)")),
    ];
    let mut selected = condition.kind().to_owned();
    egui::ComboBox::from_id_salt(("condition_kind", depth))
        .selected_text(
            variants
                .iter()
                .find(|(id, _)| *id == condition.kind())
                .map(|(_, label)| *label)
                .unwrap_or(condition.label()),
        )
        .show_ui(ui, |ui| {
            for (id, label) in variants {
                if depth < 8 || !["not", "all", "any"].contains(&id) {
                    changed |= ui
                        .selectable_value(&mut selected, id.into(), label)
                        .changed();
                }
            }
        });
    if selected != condition.kind() {
        *condition = match selected.as_str() {
            "foreground_app" => C::ForegroundApp {
                exe: "explorer.exe".into(),
            },
            "app_running" => C::AppRunning {
                exe: "explorer.exe".into(),
            },
            "window_open" => C::WindowOpen {
                title: "Chrome".into(),
            },
            "app_audio_playing" => C::AppAudioPlaying {
                exe: "foreground".into(),
            },
            "app_muted" => C::AppMuted {
                exe: "foreground".into(),
            },
            "app_volume_compare" => C::AppVolumeCompare {
                exe: "foreground".into(),
                op: "above".into(),
                value: 50,
            },
            "device_muted" => C::DeviceMuted {
                input: false,
                device: "default".into(),
            },
            "device_volume_compare" => C::DeviceVolumeCompare {
                input: false,
                device: "default".into(),
                op: "above".into(),
                value: 50,
            },
            "audio_device_present" => C::AudioDevicePresent {
                name_contains: "Casque".into(),
                input: false,
            },
            "default_output_is" => C::DefaultOutputIs {
                name_contains: "Casque".into(),
            },
            "variable_compare" => C::VariableCompare {
                name: "mode".into(),
                op: "equals".into(),
                value: String::new(),
            },
            "plugin_state" => plugin_conditions::default_condition(ui.ctx()),
            "not" => C::Not {
                condition: Box::new(C::default()),
            },
            "all" => C::All {
                conditions: vec![C::default()],
            },
            "any" => C::Any {
                conditions: vec![C::default()],
            },
            _ => unreachable!(),
        };
    }
    match condition {
        C::ForegroundApp { exe } | C::AppRunning { exe } => {
            ui.label(tr("Nom d’exécutable (.exe) :"));
            changed |= condition_exe(ui, exe);
        }
        C::WindowOpen { title } => {
            ui.label(tr("Le titre contient :"));
            changed |= ui.text_edit_singleline(title).changed();
        }
        C::AppAudioPlaying { exe } | C::AppMuted { exe } => {
            changed |= condition_audio_exe(ui, exe);
        }
        C::AppVolumeCompare { exe, op, value } => {
            changed |= condition_audio_exe(ui, exe);
            changed |= condition_operator(ui, op);
            changed |= ui
                .add(egui::Slider::new(value, 0..=100).text("%"))
                .changed();
        }
        C::DeviceMuted { input, device } | C::DeviceVolumeCompare { input, device, .. } => {
            changed |= theme::checkbox(ui, input, tr("Microphone (sinon sortie)")).changed();
            egui::ComboBox::from_id_salt("condition_device")
                .selected_text(if device == "default" {
                    tr("Par défaut")
                } else {
                    device.as_str()
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(device, "default".into(), tr("Par défaut"))
                        .changed();
                    for endpoint in audio.devices.iter().filter(|d| d.input == *input) {
                        changed |= ui
                            .selectable_value(device, endpoint.id.clone(), &endpoint.name)
                            .changed();
                    }
                });
            egui::CollapsingHeader::new(tr("Options avancées"))
                .id_salt("condition_device_id")
                .show(ui, |ui| {
                    changed |= ui.text_edit_singleline(device).changed();
                });
        }
        C::AudioDevicePresent {
            name_contains,
            input,
        } => {
            changed |= theme::checkbox(ui, input, tr("Microphone (sinon sortie)")).changed();
            let options: Vec<_> = audio.devices.iter().filter(|d| d.input == *input).collect();
            egui::ComboBox::from_id_salt("condition_device_name")
                .selected_text(name_contains.as_str())
                .show_ui(ui, |ui| {
                    for endpoint in options {
                        changed |= ui
                            .selectable_value(name_contains, endpoint.name.clone(), &endpoint.name)
                            .changed();
                    }
                });
            ui.label(tr("Le nom contient :"));
            changed |= ui.text_edit_singleline(name_contains).changed();
        }
        C::DefaultOutputIs { name_contains } => {
            egui::ComboBox::from_id_salt("condition_default_output")
                .selected_text(name_contains.as_str())
                .show_ui(ui, |ui| {
                    for endpoint in audio.devices.iter().filter(|d| !d.input) {
                        changed |= ui
                            .selectable_value(name_contains, endpoint.name.clone(), &endpoint.name)
                            .changed();
                    }
                });
            ui.label(tr("Le nom contient :"));
            changed |= ui.text_edit_singleline(name_contains).changed();
        }
        C::VariableCompare { name, op, value } => {
            ui.label(tr("Nom de variable"));
            changed |= ui.text_edit_singleline(name).changed();
            egui::ComboBox::from_id_salt("variable_operator")
                .selected_text(match op.as_str() {
                    "equals" => tr("Égale"),
                    "not_equals" => tr("Différente"),
                    "contains" => tr("Contient"),
                    "greater" => tr("Supérieure"),
                    "less" => tr("Inférieure"),
                    _ => op.as_str(),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("equals", tr("Égale")),
                        ("not_equals", tr("Différente")),
                        ("contains", tr("Contient")),
                        ("greater", tr("Supérieure")),
                        ("less", tr("Inférieure")),
                    ] {
                        changed |= ui.selectable_value(op, id.into(), label).changed();
                    }
                });
            ui.label(tr("Valeur"));
            changed |= ui.text_edit_singleline(value).changed();
        }
        C::HomeAssistantState { .. } => {
            ui.colored_label(egui::Color32::from_rgb(220, 150, 40), tr("Condition Home Assistant retirée : utilise le plugin Home Assistant (bloc « Quand l’état du plugin change »)."));
        }
        C::PluginState {
            plugin,
            key,
            instance,
            op,
            value,
            for_seconds,
        } => {
            changed |= plugin_conditions::edit_plugin_state_condition(
                ui,
                plugin,
                key,
                instance,
                op,
                value,
                for_seconds,
                depth,
            );
        }
        C::Not { condition } => {
            ui.indent("not_condition", |ui| {
                changed |= edit_condition(ui, condition, audio, depth + 1);
            });
        }
        C::All { conditions } | C::Any { conditions } => {
            let mut remove = None;
            for (i, child) in conditions.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(trf("Condition {number}", &[("number", &(i + 1))]));
                        if ui.small_button(tr("Retirer")).clicked() {
                            remove = Some(i);
                        }
                    });
                    ui.indent(i, |ui| {
                        changed |= edit_condition(ui, child, audio, depth + 1);
                    });
                });
            }
            if let Some(i) = remove {
                if conditions.len() > 1 {
                    conditions.remove(i);
                    changed = true;
                }
            }
            if depth < 8
                && conditions.len() < 32
                && ui.button(tr("+ Ajouter une condition")).clicked()
            {
                conditions.push(C::default());
                changed = true;
            }
        }
    }
    if let C::DeviceVolumeCompare { op, value, .. } = condition {
        changed |= condition_operator(ui, op);
        changed |= ui
            .add(egui::Slider::new(value, 0..=100).text("%"))
            .changed();
    }
    changed
}
fn condition_exe(ui: &mut egui::Ui, exe: &mut String) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("exe_suggestions")
        .selected_text(exe.as_str())
        .show_ui(ui, |ui| {
            for name in crate::conditions::running_exes() {
                changed |= ui.selectable_value(exe, name.clone(), name).changed();
            }
        });
    changed | ui.text_edit_singleline(exe).changed()
}
fn condition_audio_exe(ui: &mut egui::Ui, exe: &mut String) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("condition_audio_exe")
        .selected_text(if exe == "foreground" {
            tr("Application au premier plan")
        } else {
            exe.as_str()
        })
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(exe, "foreground".into(), tr("Application au premier plan"))
                .changed();
            for name in crate::conditions::running_exes() {
                changed |= ui.selectable_value(exe, name.clone(), name).changed();
            }
        });
    ui.label(tr("Ou saisir un exécutable (.exe) :"));
    changed | ui.text_edit_singleline(exe).changed()
}
fn condition_operator(ui: &mut egui::Ui, op: &mut String) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("volume_operator")
        .selected_text(if op == "above" {
            tr("Au-dessus de")
        } else {
            tr("En dessous de")
        })
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(op, "above".into(), tr("Au-dessus de"))
                .changed();
            changed |= ui
                .selectable_value(op, "below".into(), tr("En dessous de"))
                .changed();
        });
    changed
}
// This editor changes only the selected branch; other root steps and the other branch stay intact.
enum OnOffBranchEdit {
    Remove(usize),
    Replace(usize),
}
fn onoff_branch_card(
    ui: &mut egui::Ui,
    steps: &mut Vec<Step>,
    choice: u8,
    branch: &mut u8,
    selected: &mut usize,
    profile: &str,
    plugins: &[crate::plugins::Plugin],
    removed: &mut bool,
    branch_edit: &mut Option<OnOffBranchEdit>,
) -> bool {
    let mut changed = false;
    let title = if choice == 0 {
        tr("1er appui")
    } else {
        tr("2e appui")
    };
    let mut addition = None;
    let mut replacement = None;
    let mut removal = None;
    let palette = theme::palette(ui.ctx());
    let stroke = if *branch == choice {
        egui::Stroke::new(2.0, palette.accent)
    } else {
        egui::Stroke::new(1.0, palette.border)
    };
    egui::Frame::new()
        .fill(palette.raised)
        .stroke(stroke)
        .corner_radius(8)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            if ui
                .selectable_label(*branch == choice, RichText::new(title).strong())
                .clicked()
            {
                *branch = choice;
                *selected = 0;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.menu_button(tr("Ajouter"), |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            for (kind, label) in crate::automation::NAMES.iter().enumerate() {
                                if (7..=12).contains(&kind) || kind == 36 {
                                    continue;
                                }
                                if ui
                                    .add_enabled(
                                        steps.len() < 256,
                                        iconset::button(
                                            ui.ctx(),
                                            iconset::for_step(
                                                &catalog::action(kind, profile).steps[0],
                                            ),
                                            tr(*label),
                                        ),
                                    )
                                    .clicked()
                                {
                                    addition = Some(kind);
                                    ui.close_menu();
                                }
                            }
                        });
                });
                if ui
                    .add_enabled(!steps.is_empty(), egui::Button::new(tr("Modifier")))
                    .clicked()
                {
                    *branch = choice;
                    *selected = (*selected).min(steps.len() - 1);
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui
                    .add_enabled(!steps.is_empty(), egui::Button::new(tr("Retirer")))
                    .clicked()
                {
                    removal = Some((*selected).min(steps.len() - 1));
                    *branch = choice;
                }
                ui.add_enabled_ui(!steps.is_empty(), |ui| {
                    ui.menu_button(tr("Remplacer"), |ui| {
                        for (kind, label) in crate::automation::NAMES.iter().enumerate() {
                            if (7..=12).contains(&kind) || kind == 36 {
                                continue;
                            }
                            if ui.button(tr(*label)).clicked() {
                                replacement = Some(((*selected).min(steps.len() - 1), kind));
                                ui.close_menu();
                            }
                        }
                    });
                });
            });
            ui.add_space(4.0);
            for (i, step) in steps.iter().enumerate() {
                let summary = match step {
                    Step::Hotkey { keys } => format!("{} : {}", tr(step.name()), keys),
                    Step::PluginAction {
                        plugin,
                        action,
                        settings,
                        label,
                    } => {
                        let (_, name) = extras::plugin_names(plugin, action, label, plugins);
                        match settings["mode"].as_str() {
                            Some(mode) if !mode.is_empty() => format!("{name} · {mode}"),
                            _ => name,
                        }
                    }
                    _ => tr(step.name()).to_owned(),
                };
                if ui
                    .selectable_label(*branch == choice && *selected == i, summary)
                    .clicked()
                {
                    *branch = choice;
                    *selected = i;
                }
            }
        });
    if let Some(i) = removal {
        steps.remove(i);
        *selected = (*selected).min(steps.len().saturating_sub(1));
        *branch_edit = Some(OnOffBranchEdit::Remove(i));
        *removed = true;
        changed = true;
    }
    if let Some((i, kind)) = replacement {
        steps.splice(i..=i, catalog::action(kind, profile).steps);
        *branch = choice;
        *branch_edit = Some(OnOffBranchEdit::Replace(i));
        changed = true;
    }
    if let Some(kind) = addition {
        *selected = steps.len();
        steps.extend(catalog::action(kind, profile).steps);
        *branch = choice;
        changed = true;
    }
    changed
}

#[allow(clippy::too_many_arguments)]
fn onoff_branch_ui(
    ui: &mut egui::Ui,
    steps: &mut [Step],
    branch: usize,
    selected: usize,
    root: usize,
    profiles: &[String],
    pages: &[crate::model::Page],
    audio: &crate::audio::Snapshot,
    tx: &Sender<Option<DialogEffect>>,
    target: &StepTarget,
    record_step: &mut Option<Vec<usize>>,
    pick_audio: &mut Option<(Vec<usize>, usize)>,
) -> bool {
    let Some((i, step)) = steps.iter_mut().enumerate().nth(selected) else {
        return false;
    };
    let mut record = false;
    let mut audio_icon = None;
    let path = vec![root, branch, i];
    ui.separator();
    let changed = ui
        .push_id((branch, i), |ui| {
            edit_step(
                ui,
                step,
                profiles,
                pages,
                &mut record,
                audio,
                &mut audio_icon,
                tx,
                &(target.0, target.1.clone(), target.2, path.clone()),
                false,
            )
        })
        .inner;
    if record {
        *record_step = Some(path.clone());
    }
    if let Some(icon) = audio_icon {
        *pick_audio = Some((path, icon));
    }
    changed
}

#[allow(clippy::too_many_arguments)] // UI editor must carry the stable dialog destination through nested steps.
fn edit_step(
    ui: &mut egui::Ui,
    step: &mut Step,
    profiles: &[String],
    pages: &[crate::model::Page],
    record: &mut bool,
    audio: &crate::audio::Snapshot,
    pick_audio_icon: &mut Option<usize>,
    tx: &Sender<Option<DialogEffect>>,
    target: &StepTarget,
    allow_hold_accelerate: bool,
) -> bool {
    let mut changed = false;
    match step {
        Step::Disabled { .. } => unreachable!("atelier passe une étape active"),
        Step::PluginAction { .. } => {
            ui.label(tr("Action fournie par un plugin installé."));
        }
        Step::KeyHold {
            keys,
            action,
            hold_ms,
        } => {
            ui.label(tr("Touches (ex. CTRL+SHIFT+A)"));
            changed |= ui.text_edit_singleline(keys).changed();
            egui::ComboBox::from_id_salt("key_hold_action")
                .selected_text(if action == "up" {
                    tr("Relâcher")
                } else {
                    tr("Maintenir")
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(action, "down".into(), tr("Maintenir"))
                        .changed();
                    changed |= ui
                        .selectable_value(action, "up".into(), tr("Relâcher"))
                        .changed();
                });
            if action == "down" {
                ui.collapsing(tr("Options avancées"), |ui| {
                    ui.label(tr(
                        "Durée (ms) : 0 = jusqu’au bloc Relâcher ou fin de macro",
                    ));
                    changed |= ui
                        .add(egui::DragValue::new(hold_ms).range(0..=3_600_000))
                        .changed();
                });
            } else if *hold_ms != 0 {
                *hold_ms = 0;
                changed = true;
            }
        }
        Step::MouseClick {
            button,
            double,
            x,
            y,
            relative_to,
        } => {
            egui::ComboBox::from_id_salt("mouse_button")
                .selected_text(match button.as_str() {
                    "left" => tr("Gauche"),
                    "right" => tr("Droit"),
                    _ => tr("Milieu"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("left", tr("Gauche")),
                        ("right", tr("Droit")),
                        ("middle", tr("Milieu")),
                    ] {
                        changed |= ui.selectable_value(button, id.into(), label).changed();
                    }
                });
            changed |= theme::checkbox(ui, double, tr("Double clic")).changed();
            ui.collapsing(tr("Options avancées"), |ui| {
                let mut positioned = x.is_some();
                if theme::checkbox(ui, &mut positioned, tr("Déplacer avant de cliquer")).changed()
                {
                    *x = positioned.then_some(0);
                    *y = positioned.then_some(0);
                    changed = true;
                }
                if positioned {
                    mouse_origin_editor(ui, relative_to, &mut changed);
                    ui.horizontal(|ui| {
                        ui.label("X");
                        changed |= ui
                            .add(egui::DragValue::new(x.as_mut().unwrap()).range(-32768..=32767))
                            .changed();
                        ui.label("Y");
                        changed |= ui
                            .add(egui::DragValue::new(y.as_mut().unwrap()).range(-32768..=32767))
                            .changed();
                    });
                }
            });
        }
        Step::MouseMove {
            x,
            y,
            relative,
            relative_to,
        } => {
            ui.horizontal(|ui| {
                ui.label("X");
                changed |= ui
                    .add(egui::DragValue::new(x).range(-32768..=32767))
                    .changed();
                ui.label("Y");
                changed |= ui
                    .add(egui::DragValue::new(y).range(-32768..=32767))
                    .changed();
            });
            ui.collapsing(tr("Options avancées"), |ui| {
                if *relative {
                    *relative_to = "cursor".into();
                    *relative = false;
                    changed = true;
                }
                mouse_origin_editor(ui, relative_to, &mut changed);
            });
        }
        Step::MouseScroll { amount, horizontal } => {
            ui.label(tr("Défilement (crans)"));
            changed |= ui
                .add(egui::DragValue::new(amount).range(-100..=100))
                .changed();
            ui.collapsing(tr("Options avancées"), |ui| {
                changed |= theme::checkbox(ui, horizontal, tr("Horizontal")).changed();
            });
        }
        Step::PlaySound { path, volume } => {
            ui.label(tr("Fichier WAV ou MP3"));
            changed |= ui.text_edit_singleline(path).changed();
            ui.label(tr("Volume"));
            changed |= ui.add(egui::Slider::new(volume, 0..=100)).changed();
        }
        Step::StopSounds => {
            ui.label(tr("Arrête tous les sons lancés par NovyDeck."));
        }
        Step::Toggle { .. } => {
            ui.label(tr(
                "Alterne les états 1 et 2 à chaque appui. Modifie leurs blocs dans l’Atelier.",
            ));
        }
        Step::UdpSend { host, port, text } => {
            ui.label(tr(
                "Message : accepte {nom}, {date}, {heure}, {horodatage}, {presse_papiers}.",
            ));
            ui.label(tr("Hôte UDP"));
            changed |= ui.text_edit_singleline(host).changed();
            ui.label(tr("Port"));
            changed |= ui
                .add(egui::DragValue::new(port).range(1..=65535))
                .changed();
            ui.label(tr("Message"));
            changed |= ui.text_edit_multiline(text).changed();
        }
        Step::HttpRequest {
            method,
            url,
            body,
            content_type,
        } => {
            ui.label(tr(
                "Adresse et corps : {nom}, {date}, {heure}, {horodatage}, {presse_papiers}.",
            ));
            ui.label(tr("Méthode"));
            egui::ComboBox::from_id_salt("http_method")
                .selected_text(method.as_str())
                .show_ui(ui, |ui| {
                    for choice in ["GET", "POST", "PUT"] {
                        changed |= ui.selectable_value(method, choice.into(), choice).changed();
                    }
                });
            ui.label(tr("Adresse HTTP (sans HTTPS)"));
            changed |= ui.text_edit_singleline(url).changed();
            ui.label(tr("Corps"));
            changed |= ui.text_edit_multiline(body).changed();
            ui.label(tr("Type de contenu"));
            changed |= ui.text_edit_singleline(content_type).changed();
        }
        Step::D6Brightness { mode, value } => {
            ui.label(tr("Luminosité du périphérique"));
            egui::ComboBox::from_id_salt("d6_brightness_mode")
                .selected_text(match mode.as_str() {
                    "up" => tr("Augmenter"),
                    "down" => tr("Diminuer"),
                    _ => tr("Régler à"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("set", tr("Régler à")),
                        ("up", tr("Augmenter")),
                        ("down", tr("Diminuer")),
                    ] {
                        changed |= ui.selectable_value(mode, id.into(), label).changed();
                    }
                });
            changed |= ui
                .add(egui::Slider::new(value, 0..=100).text("%"))
                .changed();
        }
        Step::DeviceVolume {
            input,
            device,
            action,
            step,
            level,
            ..
        } => {
            ui.label(tr("Volume du périphérique (pas celui d'une application)"));
            changed |= theme::checkbox(ui, input, tr("Microphone (sinon sortie)")).changed();
            let options: Vec<_> = audio.devices.iter().filter(|d| d.input == *input).collect();
            let selected = if device == "default" {
                tr("Par défaut").to_string()
            } else {
                options
                    .iter()
                    .find(|d| d.id == *device)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| device.clone())
            };
            egui::ComboBox::from_id_salt("device_volume_target")
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(device, "default".into(), tr("Par défaut"))
                        .changed();
                    for endpoint in &options {
                        changed |= ui
                            .selectable_value(device, endpoint.id.clone(), &endpoint.name)
                            .changed();
                    }
                });
            ui.label(tr("Action"));
            egui::ComboBox::from_id_salt("device_volume_action")
                .selected_text(match action.as_str() {
                    "up" => tr("Augmenter"),
                    "down" => tr("Diminuer"),
                    "set" => tr("Régler à"),
                    "mute" => tr("Couper"),
                    "unmute" => tr("Rétablir"),
                    _ => tr("Basculer muet"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("up", tr("Augmenter")),
                        ("down", tr("Diminuer")),
                        ("set", tr("Régler à")),
                        ("mute", tr("Couper")),
                        ("unmute", tr("Rétablir")),
                        ("toggle_mute", tr("Basculer muet")),
                    ] {
                        changed |= ui.selectable_value(action, id.into(), label).changed();
                    }
                });
            if action == "up" || action == "down" {
                changed |= ui
                    .add(egui::Slider::new(step, 1..=100).text(tr("Pas (points)")))
                    .changed();
            }
            if action == "set" {
                changed |= ui
                    .add(egui::Slider::new(level, 0..=100).text(tr("Niveau (%)")))
                    .changed();
            }
            egui::CollapsingHeader::new(tr("Options avancées"))
                .id_salt("device_volume_advanced")
                .show(ui, |ui| {
                    ui.label(tr("ID du périphérique (ou default) :"));
                    changed |= ui.text_edit_singleline(device).changed();
                });
        }
        Step::Clipboard { op, value, name } => {
            ui.label(tr("Action sur le presse-papiers"));
            egui::ComboBox::from_id_salt("clipboard_op")
                .selected_text(match op.as_str() {
                    "copy_text" => tr("Copier du texte"),
                    "read_to_variable" => tr("Lire dans une variable"),
                    "clear" => tr("Vider"),
                    "save" => tr("Sauvegarder le texte"),
                    _ => tr("Restaurer le texte"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("copy_text", tr("Copier du texte")),
                        ("read_to_variable", tr("Lire dans une variable")),
                        ("clear", "Vider"),
                        ("save", tr("Sauvegarder le texte")),
                        ("restore", tr("Restaurer le texte")),
                    ] {
                        changed |= ui.selectable_value(op, id.into(), label).changed();
                    }
                });
            if op == "copy_text" {
                ui.label(tr("Texte (accepte {nom})"));
                changed |= ui.text_edit_multiline(value).changed();
            }
            if op == "read_to_variable" {
                ui.label(tr("Nom de la variable"));
                changed |= ui.text_edit_singleline(name).changed();
            }
            egui::CollapsingHeader::new(tr("Options avancées")).id_salt("clipboard_advanced").show(ui, |ui| {
                ui.label(tr("Sauvegarder et restaurer conservent le texte uniquement pendant cette exécution ; les autres formats ne sont pas restaurés."));
                if op != "copy_text" { ui.label(tr("Valeur enregistrée (utilisée seulement par Copier du texte)")); changed |= ui.text_edit_multiline(value).changed(); }
                if op != "read_to_variable" { ui.label(tr("Nom de variable (utilisé seulement par Lire)")); changed |= ui.text_edit_singleline(name).changed(); }
            });
        }
        Step::WindowOp {
            target,
            value,
            op,
            x,
            y,
            w,
            h,
            monitor,
        } => {
            ui.label(tr("Fenêtre ciblée"));
            egui::ComboBox::from_id_salt("window_op_target")
                .selected_text(match target.as_str() {
                    "title" => tr("Titre"),
                    "exe" => tr("Exécutable"),
                    _ => tr("Fenêtre active"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("foreground", tr("Fenêtre active")),
                        ("title", tr("Titre")),
                        ("exe", tr("Exécutable")),
                    ] {
                        changed |= ui.selectable_value(target, id.into(), label).changed();
                    }
                });
            if target != "foreground" {
                ui.label(if target == "title" {
                    tr("Titre contenant")
                } else {
                    tr("Nom .exe")
                });
                changed |= ui.text_edit_singleline(value).changed();
            }
            ui.label(tr("Action"));
            egui::ComboBox::from_id_salt("window_op_action")
                .selected_text(match op.as_str() {
                    "activate" => tr("Activer"),
                    "minimize" => tr("Réduire"),
                    "maximize" => tr("Maximiser"),
                    "restore" => tr("Restaurer"),
                    "move" => tr("Déplacer"),
                    "resize" => tr("Redimensionner"),
                    "move_to_monitor" => tr("Changer d’écran"),
                    "toggle_always_on_top" => tr("Basculer toujours au premier plan"),
                    "always_on_top_on" => tr("Toujours au premier plan"),
                    "close_others" => tr("Fermer les autres fenêtres"),
                    "minimize_others" => tr("Réduire les autres fenêtres"),
                    _ => tr("Retirer du premier plan permanent"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("activate", tr("Activer")),
                        ("minimize", tr("Réduire")),
                        ("maximize", tr("Maximiser")),
                        ("restore", tr("Restaurer")),
                        ("move", tr("Déplacer")),
                        ("resize", tr("Redimensionner")),
                        ("move_to_monitor", tr("Changer d’écran")),
                        (
                            "toggle_always_on_top",
                            tr("Basculer toujours au premier plan"),
                        ),
                        ("always_on_top_on", tr("Toujours au premier plan")),
                        ("always_on_top_off", tr("Retirer du premier plan permanent")),
                        ("close_others", tr("Fermer les autres fenêtres")),
                        ("minimize_others", tr("Réduire les autres fenêtres")),
                    ] {
                        changed |= ui.selectable_value(op, id.into(), label).changed();
                    }
                });
            if op == "move_to_monitor" {
                changed |= ui
                    .add(
                        egui::DragValue::new(monitor)
                            .range(1..=16)
                            .prefix(tr("Écran ")),
                    )
                    .changed();
            }
            egui::CollapsingHeader::new(tr("Options avancées")).id_salt("window_op_advanced").show(ui, |ui| {
                if op == "move" { changed |= ui.add(egui::DragValue::new(x).range(-32768..=32767).prefix("X ")).changed(); changed |= ui.add(egui::DragValue::new(y).range(-32768..=32767).prefix("Y ")).changed(); }
                if op == "resize" { changed |= ui.add(egui::DragValue::new(w).range(1..=32767).prefix(tr("Largeur "))).changed(); changed |= ui.add(egui::DragValue::new(h).range(1..=32767).prefix(tr("Hauteur "))).changed(); }
                ui.label(tr("Écran 1 = écran principal ; autres écrans triés de gauche à droite, puis de haut en bas."));
            });
        }
        Step::AppVolume {
            target,
            action,
            step,
            level,
            include_children,
            hold_accelerate,
        } => {
            ui.label(tr("Cible"));
            let mut foreground = target == "foreground";
            egui::ComboBox::from_id_salt("app_volume_target")
                .selected_text(if foreground {
                    tr("Application au premier plan")
                } else {
                    tr("Application précise")
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut foreground, true, tr("Application au premier plan"))
                        .changed();
                    changed |= ui
                        .selectable_value(&mut foreground, false, tr("Application précise"))
                        .changed();
                });
            if foreground {
                if target != "foreground" {
                    *target = "foreground".into();
                    changed = true;
                }
            } else {
                if target == "foreground" {
                    *target = "chrome.exe".into();
                    changed = true;
                }
                ui.label(tr("Nom du programme (ex. chrome.exe)"));
                changed |= ui.text_edit_singleline(target).changed();
            }
            ui.label(tr("Action"));
            egui::ComboBox::from_id_salt("app_volume_action")
                .selected_text(match action.as_str() {
                    "up" => tr("Augmenter"),
                    "down" => tr("Diminuer"),
                    "set" => tr("Régler à"),
                    "mute" => tr("Couper"),
                    "unmute" => tr("Rétablir"),
                    _ => tr("Basculer muet"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("up", tr("Augmenter")),
                        ("down", tr("Diminuer")),
                        ("set", tr("Régler à")),
                        ("mute", tr("Couper")),
                        ("unmute", tr("Rétablir")),
                        ("toggle_mute", tr("Basculer muet")),
                    ] {
                        changed |= ui.selectable_value(action, id.into(), label).changed();
                    }
                });
            let relative = action == "up" || action == "down";
            if !relative && *hold_accelerate {
                *hold_accelerate = false;
                changed = true;
            }
            if relative {
                if allow_hold_accelerate || *hold_accelerate {
                    let mut hold = *hold_accelerate;
                    if theme::checkbox(ui, &mut hold, tr("Maintenir pour ajuster progressivement"))
                        .changed()
                    {
                        *hold_accelerate = hold;
                        if *hold_accelerate {
                            *step = 1;
                        }
                        changed = true;
                    }
                }
                if *hold_accelerate {
                    if *step != 1 {
                        *step = 1;
                        changed = true;
                    }
                    ui.label(
                        RichText::new(tr(
                            "Clic : 1 % · Maintien : accélération progressive · Relâchement : arrêt immédiat",
                        ))
                        .small()
                        .color(theme::palette(ui.ctx()).muted),
                    );
                } else {
                    changed |= ui
                        .add(egui::Slider::new(step, 1..=100).text(tr("Pas (points)")))
                        .changed();
                }
            }
            if action == "set" {
                changed |= ui
                    .add(egui::Slider::new(level, 0..=100).text(tr("Niveau (%)")))
                    .changed();
            }
            egui::CollapsingHeader::new(tr("Options avancées"))
                .id_salt("app_volume_advanced")
                .show(ui, |ui| {
                    changed |=
                        theme::checkbox(ui, include_children, tr("Inclure les processus enfants"))
                            .changed();
                });
        }
        Step::D6Sleep => {
            ui.label(tr("Met le périphérique en veille maintenant. Un appui le réveille sans lancer la macro."));
        }
        Step::CloseWindow => {
            ui.label(tr("Ferme la fenêtre active (jamais NovyDeck)."));
        }
        Step::ObsScene { name } => {
            ui.label(tr("Scène OBS"));
            changed |= obs_entry(ui, name, &crate::obs_monitor::snapshot().scenes);
        }
        Step::ObsMute { input, mode } => {
            ui.label(tr("Entrée audio OBS"));
            changed |= obs_entry(ui, input, &crate::obs_monitor::snapshot().inputs);
            obs_choice(ui, mode, &["toggle", "mute", "unmute"], &mut changed);
        }
        Step::ObsSourceVisibility {
            scene,
            source,
            mode,
        } => {
            ui.label(tr("Scène puis source OBS"));
            changed |= obs_entry(ui, scene, &crate::obs_monitor::snapshot().scenes);
            changed |= obs_entry(
                ui,
                source,
                crate::obs_monitor::snapshot()
                    .scene_items
                    .get(scene)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            );
            obs_choice(ui, mode, &["toggle", "show", "hide"], &mut changed);
        }
        Step::ObsRecord { mode } => obs_choice(
            ui,
            mode,
            &["toggle", "start", "stop", "pause"],
            &mut changed,
        ),
        Step::ObsStream { mode } | Step::ObsVirtualCam { mode } => {
            obs_choice(ui, mode, &["toggle", "start", "stop"], &mut changed)
        }
        Step::ObsReplay { mode } => {
            obs_choice(ui, mode, &["toggle", "start", "stop", "save"], &mut changed)
        }
        Step::Delay { ms } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(ms).range(0..=3_600_000).speed(50))
                    .changed();
                ui.label("ms");
            });
        }
        Step::Hotkey { keys } => {
            ui.horizontal(|ui| {
                // Le champ laisse la place au bouton : panneau de propriétés étroit compris.
                let button = ui.fonts(|f| {
                    f.layout_no_wrap(
                        tr("Enregistrer…").into(),
                        egui::TextStyle::Button.resolve(ui.style()),
                        Color32::WHITE,
                    )
                    .size()
                    .x
                }) + ui.spacing().button_padding.x * 2.0;
                let width = (ui.available_width() - button - ui.spacing().item_spacing.x).max(60.0);
                changed |= ui
                    .add(egui::TextEdit::singleline(keys).desired_width(width))
                    .changed();
                if ui.button(tr("Enregistrer…")).clicked() {
                    *record = true;
                }
            });
            ui.label(RichText::new("Ex. CTRL+SHIFT+S · ALT+TAB · F13").small());
        }
        Step::Text { text } => {
            ui.label(tr("Gabarit : {nom}, {date}, {heure}, {horodatage}, {presse_papiers} ; {{ pour une accolade."));
            changed |= ui
                .add(
                    egui::TextEdit::multiline(text)
                        .desired_rows(2)
                        .desired_width(ui.available_width()),
                )
                .changed();
        }
        Step::Launch {
            program,
            args,
            focus_if_running,
            hide_console,
        } => {
            ui.label(tr(
                "Arguments : {nom}, {date}, {heure}, {horodatage}, {presse_papiers}.",
            ));
            ui.horizontal(|ui| {
                changed |= ui.text_edit_singleline(program).changed();
                if ui.small_button("…").clicked() {
                    choose_step_file(tx.clone(), target.clone(), false);
                }
            });
            if ui
                .add_enabled(
                    !program.trim().is_empty(),
                    egui::Button::new(tr("Utiliser l'icône de l'application")),
                )
                .clicked()
            {
                apply_launch_icon_from_path(tx.clone(), target.clone(), program.clone());
            }
            changed |= theme::checkbox(
                ui,
                focus_if_running,
                tr("Si déjà ouverte, activer au lieu de relancer"),
            )
            .changed();
            if is_console_program_cached(program) {
                changed |= theme::checkbox(ui, hide_console, tr("Masquer la fenêtre de console"))
                    .on_hover_text(tr(
                        "Activé par défaut pour un .exe console déposé sans lanceur graphique ; décochez pour afficher la console. Pour les scripts, activez cette option si nécessaire.",
                    ))
                    .changed();
            }
            ui.label(
                RichText::new(tr("Arguments : un par ligne, sans guillemets ajoutés")).small(),
            );
            let mut text = args.join("\n");
            if ui
                .add(
                    egui::TextEdit::multiline(&mut text)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                *args = if text.is_empty() {
                    vec![]
                } else {
                    text.split('\n').map(str::to_string).collect()
                };
                changed = true;
            }
        }
        Step::Url { url } => {
            ui.label(tr(
                "Adresse : accepte {nom}, {date}, {heure}, {horodatage}, {presse_papiers}.",
            ));
            changed |= ui.text_edit_singleline(url).changed();
        }
        Step::WaitWindow {
            title,
            timeout_ms,
            focus,
        } => {
            ui.label(tr(
                "Le titre contient (sans distinction majuscule/minuscule)",
            ));
            changed |= ui.text_edit_singleline(title).changed();
            ui.horizontal(|ui| {
                ui.label(tr("Délai max."));
                changed |= ui
                    .add(
                        egui::DragValue::new(timeout_ms)
                            .range(100..=3_600_000)
                            .speed(100),
                    )
                    .changed();
                ui.label("ms");
            });
            changed |=
                theme::checkbox(ui, focus, tr("Mettre cette fenêtre au premier plan")).changed();
        }
        Step::Media { command } => {
            let items = [
                ("play_pause", tr("Lecture / pause")),
                ("next", tr("Piste suivante")),
                ("previous", tr("Piste précédente")),
                ("stop", tr("Arrêter")),
                ("mute", tr("Muet")),
                ("volume_up", "Volume +"),
                ("volume_down", "Volume −"),
            ];
            let label = items
                .iter()
                .find(|(id, _)| *id == command)
                .map(|(_, label)| *label)
                .unwrap_or(tr("Choisir"));
            egui::ComboBox::from_id_salt("media")
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for (id, label) in items {
                        changed |= ui.selectable_value(command, id.into(), label).changed();
                    }
                });
        }
        Step::Folder { .. } | Step::Page { .. } => {
            let folder = matches!(step, Step::Folder { .. });
            let id = match step {
                Step::Folder { id } | Step::Page { id } => id,
                _ => unreachable!(),
            };
            egui::ComboBox::from_id_salt("navigation_target")
                .selected_text(
                    pages
                        .iter()
                        .find(|p| p.id == *id)
                        .map(|p| p.name.as_str())
                        .unwrap_or("Page 1"),
                )
                .show_ui(ui, |ui| {
                    if !folder {
                        changed |= ui.selectable_value(id, String::new(), "Page 1").changed();
                    }
                    for page in pages.iter().filter(|p| p.folder == folder) {
                        changed |= ui
                            .selectable_value(id, page.id.clone(), &page.name)
                            .changed();
                    }
                });
        }
        step @ Step::AudioSwitch { .. } => {
            changed |= icon_ui::audio_options(ui, step, audio, pick_audio_icon, tx, target);
        }
        Step::TextOp {
            name,
            op,
            value,
            find,
            persistent,
        } => {
            ui.label(tr("Variable texte"));
            changed |= ui.text_edit_singleline(name).changed();
            let choices = [
                ("set", tr("Définir")),
                ("append", tr("Ajouter à la fin")),
                ("prepend", tr("Ajouter au début")),
                ("upper", tr("Mettre en majuscules")),
                ("lower", tr("Mettre en minuscules")),
                ("trim", tr("Supprimer les espaces")),
                ("replace", tr("Remplacer")),
                ("length", tr("Compter les caractères")),
            ];
            let selected = choices
                .iter()
                .find(|(id, _)| *id == op)
                .map(|(_, label)| *label)
                .unwrap_or(tr("Opération inconnue"));
            egui::ComboBox::from_id_salt("text_op_choice")
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for (id, label) in choices {
                        changed |= ui.selectable_value(op, id.into(), label).changed();
                    }
                });
            if ["set", "append", "prepend", "replace"].contains(&op.as_str()) {
                ui.label(tr("Valeur (accepte {variable})"));
                changed |= ui.text_edit_multiline(value).changed();
            }
            egui::CollapsingHeader::new(tr("Options avancées")).id_salt("text_op_advanced").show(ui, |ui| {
                if op == "replace" { ui.label(tr("Texte recherché (accepte {variable}, non vide après interpolation)")); changed |= ui.text_edit_singleline(find).changed(); }
                else { ui.label(tr("Remplacer : sélectionner l’opération pour préciser le texte recherché.")); }
                ui.label(tr("Longueur : nombre de caractères Unicode ; le résultat est stocké dans la même variable."));
                changed |= theme::checkbox(ui, persistent, tr("Conserver entre les macros")).changed();
            });
        }
        Step::Notify { title, message } => {
            ui.label(tr("Titre"));
            changed |= ui.text_edit_singleline(title).changed();
            ui.label(tr("Message (variables : {nom} ; {{ pour une accolade)"));
            changed |= ui.text_edit_multiline(message).changed();
        }
        Step::WaitUntil {
            condition,
            timeout_ms,
            poll_ms,
        } => {
            changed |= edit_condition(ui, condition, audio, 0);
            egui::CollapsingHeader::new(tr("Options avancées"))
                .id_salt("wait_until_advanced")
                .show(ui, |ui| {
                    ui.label(tr("Délai maximal (ms)"));
                    changed |= ui
                        .add(egui::DragValue::new(timeout_ms).range(50..=600_000))
                        .changed();
                    ui.label(tr("Intervalle de vérification (ms)"));
                    changed |= ui
                        .add(egui::DragValue::new(poll_ms).range(50..=600_000))
                        .changed();
                });
        }
        Step::IfCondition { condition, .. } => {
            changed |= edit_condition(ui, condition, audio, 0);
            ui.label(tr("Configure ALORS et SINON dans l’Atelier blocs."));
        }
        Step::IfWindow { title, .. } => {
            ui.label(tr("Le titre de la fenêtre contient"));
            changed |= ui.text_edit_singleline(title).changed();
            ui.label(tr("Configure ALORS et SINON dans l’Atelier blocs."));
        }
        Step::Repeat { count, .. } => {
            ui.horizontal(|ui| {
                ui.label(tr("Répéter"));
                changed |= ui.add(egui::DragValue::new(count).range(1..=100)).changed();
                ui.label(tr("fois les blocs de l’Atelier"));
            });
        }
        Step::Math {
            name,
            op,
            value,
            min,
            max,
            persistent,
        } => {
            ui.label(tr("Variable numérique"));
            changed |= ui.text_edit_singleline(name).changed();
            ui.label(tr("Opération"));
            egui::ComboBox::from_id_salt("math_op")
                .selected_text(match op.as_str() {
                    "set" => tr("Définir"),
                    "add" => tr("Ajouter"),
                    "subtract" => tr("Soustraire"),
                    "multiply" => tr("Multiplier"),
                    "divide" => tr("Diviser"),
                    "modulo" => tr("Modulo"),
                    "min" => tr("Minimum"),
                    "max" => tr("Maximum"),
                    _ => tr("Aléatoire"),
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("set", tr("Définir")),
                        ("add", tr("Ajouter")),
                        ("subtract", tr("Soustraire")),
                        ("multiply", tr("Multiplier")),
                        ("divide", tr("Diviser")),
                        ("modulo", tr("Modulo")),
                        ("min", "Minimum"),
                        ("max", "Maximum"),
                        ("random", tr("Aléatoire")),
                    ] {
                        changed |= ui.selectable_value(op, id.into(), label).changed();
                    }
                });
            if op != "random" {
                ui.label(tr("Valeur (nombre ou {variable})"));
                changed |= ui.text_edit_singleline(value).changed();
            }
            egui::CollapsingHeader::new(tr("Options avancées"))
                .id_salt("math_advanced")
                .show(ui, |ui| {
                    if op == "random" {
                        ui.label(tr("Minimum"));
                        changed |= ui.add(egui::DragValue::new(min)).changed();
                        ui.label(tr("Maximum"));
                        changed |= ui.add(egui::DragValue::new(max)).changed();
                    }
                    changed |=
                        theme::checkbox(ui, persistent, tr("Conserver entre les macros")).changed();
                });
        }
        Step::SetVariable {
            name,
            value,
            persistent,
        } => {
            ui.label(tr("Variable"));
            changed |= ui.text_edit_singleline(name).changed();
            ui.label(tr("Valeur (accepte {variable})"));
            changed |= ui.text_edit_singleline(value).changed();
            egui::CollapsingHeader::new(tr("Options avancées"))
                .id_salt("set_variable_advanced")
                .show(ui, |ui| {
                    changed |=
                        theme::checkbox(ui, persistent, tr("Conserver entre les macros")).changed();
                });
        }
        Step::IfVariable { name, value, .. } => {
            ui.horizontal(|ui| {
                ui.label(tr("Variable"));
                changed |= ui.text_edit_singleline(name).changed();
            });
            ui.horizontal(|ui| {
                ui.label(tr("Valeur"));
                changed |= ui.text_edit_singleline(value).changed();
            });
        }
        Step::AutoHotkey {
            executable,
            script,
            args,
        } => {
            ui.horizontal(|ui| {
                ui.label(tr("AutoHotkey v2"));
                changed |= ui.text_edit_singleline(executable).changed();
                if ui.button("Parcourir…").clicked() {
                    choose_step_file(tx.clone(), target.clone(), true);
                }
            });
            changed |= ui
                .add(
                    egui::TextEdit::multiline(script)
                        .code_editor()
                        .desired_rows(8)
                        .desired_width(ui.available_width()),
                )
                .changed();
            let mut text = args.join("\n");
            ui.label(tr("Arguments : un par ligne"));
            if ui.text_edit_multiline(&mut text).changed() {
                *args = text.lines().map(String::from).collect();
                changed = true;
            }
            ui.label(RichText::new(tr("Le script agit sur ton PC lors de l’exécution. Arrêter la macro termine le processus AutoHotkey lancé par NovyDeck.")).small());
        }
        Step::Back | Step::PageNext | Step::PagePrevious => {
            ui.label(tr(
                "Navigation dans ce profil, aussi disponible depuis les touches du périphérique.",
            ));
        }
        Step::Profile { name } => {
            egui::ComboBox::from_id_salt("profile_action")
                .selected_text(&*name)
                .show_ui(ui, |ui| {
                    for p in profiles {
                        changed |= ui.selectable_value(name, p.clone(), p).changed();
                    }
                });
        }
    }
    changed
}

fn mouse_origin_editor(ui: &mut egui::Ui, origin: &mut String, changed: &mut bool) {
    egui::ComboBox::from_id_salt("mouse_origin")
        .selected_text(match origin.as_str() {
            "window" => tr("Fenêtre (zone client)"),
            "cursor" => tr("Curseur"),
            _ => tr("Écran"),
        })
        .show_ui(ui, |ui| {
            for (id, label) in [
                ("screen", tr("Écran")),
                ("window", tr("Fenêtre (zone client)")),
                ("cursor", tr("Curseur")),
            ] {
                *changed |= ui.selectable_value(origin, id.into(), label).changed();
            }
        });
}
fn step_summary(step: &Step) -> String {
    match step {
        Step::Hotkey { keys } => keys.clone(),
        Step::KeyHold { .. } => step.key_hold_summary().unwrap_or_default(),
        Step::Delay { ms } => trf("Attendre {ms} ms", &[("ms", &ms)]),
        Step::MouseClick {
            button,
            double,
            x,
            y,
            relative_to,
        } => trf(
            "Clic {button}{double}{position}",
            &[
                ("button", &button),
                ("double", &if *double { tr(" double") } else { "" }),
                (
                    "position",
                    &x.zip(*y)
                        .map(|(x, y)| {
                            trf(
                                " à {x}, {y} ({relative_to})",
                                &[("x", &x), ("y", &y), ("relative_to", &relative_to)],
                            )
                        })
                        .unwrap_or_default(),
                ),
            ],
        ),
        Step::MouseMove {
            x,
            y,
            relative,
            relative_to,
        } => trf(
            "Souris {x}, {y} ({origin})",
            &[
                ("x", &x),
                ("y", &y),
                ("origin", &if *relative { "cursor" } else { relative_to }),
            ],
        ),
        Step::MouseScroll { amount, horizontal } => trf(
            "Défiler de {amount} crans {direction}",
            &[
                ("amount", &amount),
                (
                    "direction",
                    &if *horizontal {
                        tr("horizontalement")
                    } else {
                        tr("verticalement")
                    },
                ),
            ],
        ),
        Step::PlaySound { path, volume } => trf(
            "Son : {path} ({volume} %)",
            &[("path", &path), ("volume", &volume)],
        ),
        Step::IfCondition { condition, .. } => {
            trf("Si {condition}", &[("condition", &condition.summary())])
        }
        Step::WaitUntil {
            condition,
            timeout_ms,
            ..
        } => trf(
            "Attendre que {condition} ({timeout} ms max)",
            &[
                ("condition", &condition.summary()),
                ("timeout", &timeout_ms),
            ],
        ),
        Step::Notify { title, message } => trf(
            "Notification « {title} » : {message}",
            &[
                ("title", &title),
                ("message", &message.chars().take(50).collect::<String>()),
            ],
        ),
        Step::Math { .. } => step.math_summary().unwrap_or_default(),
        Step::TextOp { .. } => step.text_op_summary().unwrap_or_default(),
        Step::SetVariable {
            name, persistent, ..
        } => trf(
            "Définir {name}{persistent}",
            &[
                ("name", &name),
                (
                    "persistent",
                    &if *persistent {
                        tr(" (enregistrée)")
                    } else {
                        ""
                    },
                ),
            ],
        ),
        Step::Clipboard { .. } => step.clipboard_summary().unwrap_or_default(),
        Step::WindowOp { .. } => step.window_op_summary().unwrap_or_default(),
        Step::AppVolume { .. } => step.app_volume_summary().unwrap_or_default(),
        Step::DeviceVolume { .. } => step.device_volume_summary().unwrap_or_default(),
        Step::StopSounds => tr("Arrêter les sons").into(),
        Step::Toggle { a, b } => trf(
            "Basculer 1 / 2 ({a} / {b} blocs)",
            &[("a", &a.len()), ("b", &b.len())],
        ),
        Step::UdpSend { host, port, .. } => format!("UDP : {host}:{port}"),
        Step::HttpRequest { method, url, .. } => format!("HTTP {method} : {url}"),
        Step::D6Brightness { mode, value } => trf(
            "Luminosité : {mode} {value} %",
            &[("mode", &mode), ("value", &value)],
        ),
        Step::D6Sleep => tr("Veille du périphérique").into(),
        Step::CloseWindow => tr("Fermer la fenêtre active").into(),
        Step::Media { command } => trf("Média : {command}", &[("command", &command)]),
        Step::Url { url } => url.clone(),
        Step::Text { .. } => tr("Texte").into(),
        Step::Launch { program, .. } => trf("Lancer {program}", &[("program", &program)]),
        Step::WaitWindow { title, .. } => trf("Attendre {title}", &[("title", &title)]),
        Step::Profile { name } => trf("Profil {name}", &[("name", &name)]),
        Step::Folder { id } => trf("Dossier {id}", &[("id", &id)]),
        Step::Page { id } => trf("Page {id}", &[("id", &id)]),
        Step::Back => tr("Retour").into(),
        Step::PageNext => tr("Page suivante").into(),
        Step::PagePrevious => tr("Page précédente").into(),
        _ => step.name().into(),
    }
}

#[cfg(test)]
mod transition_repaint_tests {
    use super::*;

    #[test]
    fn final_overlay_exit_repaints_volume_and_animated_gauge_not_plain_keys() {
        let plain = Key::default();
        assert!(!App::needs_final_applied_face(&plain, false));
        assert!(App::needs_final_applied_face(&plain, true));

        let mut gauge = Key {
            anim: Some(crate::key_anim::KeyAnim::default()),
            ..Key::default()
        };
        assert!(App::needs_final_applied_face(&gauge, false));
        gauge.anim = None;
        gauge.audio_icon = Some(crate::model::AudioIcon {
            variant: "master-speaker-ring".into(),
            ..Default::default()
        });
        gauge.steps = vec![Step::DeviceVolume {
            input: false,
            device: String::new(),
            action: "up".into(),
            step: 10,
            level: 50,
            hold_accelerate: false,
        }];
        assert!(App::needs_final_applied_face(&gauge, false));
    }

    #[test]
    fn page_abort_repaint_waits_for_clean_applied_awake_device() {
        assert!(App::page_repaint_ready(true, true, false, false, false));
        for (wanted, connected, dirty, pending, sleeping) in [
            (false, true, false, false, false),
            (true, false, false, false, false),
            (true, true, true, false, false),
            (true, true, false, true, false),
            (true, true, false, false, true),
        ] {
            assert!(!App::page_repaint_ready(
                wanted, connected, dirty, pending, sleeping
            ));
        }
    }
}

#[cfg(test)]
#[path = "ui_tests.rs"]
mod tests;

#[cfg(test)]
mod disk_journal_tests {
    use super::*;

    #[test]
    fn log_trigger_refused_and_dirty_source_reach_disk() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::init(
            &egui::Context::default(),
            Some(dir.path().join("config.json")),
        );
        app.log("diagnostic utile".into());
        app.trigger_refused("uuid", "ctx", "édition en cours");
        app.edited_from("historique");
        let path = dir.path().join("logs/novydeck.log");
        for _ in 0..100 {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.contains("diagnostic utile")
                && text.contains("novydeckTrigger refusé")
                && text.contains("dirty : historique/annuler")
            {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!(
            "journal incomplet : {}",
            std::fs::read_to_string(path).unwrap_or_default()
        );
    }
}

#[path = "ui_extras.rs"]
mod extras;

#[path = "ui_icons.rs"]
mod icon_ui;

#[cfg(test)]
mod dialog_tests {
    use super::*;
    #[test]
    fn dialog_worker_result_applies_on_the_next_ui_tick_without_native_window() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::init(
            &egui::Context::default(),
            Some(dir.path().join("config.json")),
        );
        app.start_dialog(|| Some(Box::new(|app: &mut App| app.config.brightness = 17)));
        assert!(app.dialog_pending);
        let result = app.dialog_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        app.dialog_tx.send(result).unwrap();
        app.dialog_results();
        assert!(!app.dialog_pending);
        assert_eq!(app.config.brightness, 17);
    }
}

#[cfg(test)]
mod automatic_profile_sleep_tests {
    use super::*;
    #[test]
    fn legacy_config_defaults_and_new_fields_round_trip() {
        let old = serde_json::to_value(Config::default()).unwrap();
        let mut old = old;
        for field in ["auto_profile", "sleep_after_min", "sleep_brightness"] {
            old.as_object_mut().unwrap().remove(field);
        }
        old["profiles"][0].as_object_mut().unwrap().remove("apps");
        let mut loaded: Config = serde_json::from_value(old).unwrap();
        assert!(!loaded.auto_profile);
        assert_eq!(loaded.sleep_after_min, 0);
        assert_eq!(loaded.sleep_brightness, 0);
        assert!(loaded.profiles[0].apps.is_empty());
        loaded.profiles[0].apps.push("OBS64.EXE".into());
        loaded.auto_profile = true;
        loaded.sleep_after_min = 15;
        assert_eq!(
            serde_json::from_str::<Config>(&serde_json::to_string(&loaded).unwrap())
                .unwrap()
                .profiles[0]
                .apps,
            vec!["OBS64.EXE"]
        );
        loaded.sleep_after_min = 241;
        assert!(loaded.validate().is_err());
    }
    #[test]
    fn matching_and_base_fallback() {
        let mut c = Config::default();
        c.profiles.push(Profile::new("OBS".into()));
        c.profiles[1].apps.push("obs64.exe".into());
        c.auto_profile = true;
        assert_eq!(choose_profile(&c, Some("OBS64.EXE"), 0), 1);
        assert_eq!(choose_profile(&c, Some("other.exe"), 0), 0);
        assert_eq!(choose_profile(&c, None, 0), 0);
        c.auto_profile = false;
        assert_eq!(choose_profile(&c, Some("obs64.exe"), 0), 0);
    }
    #[test]
    fn macro_blocks_auto_switch_until_finished() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::init(
            &egui::Context::default(),
            Some(dir.path().join("config.json")),
        );
        app.config.profiles.push(Profile::new("OBS".into()));
        app.config.profiles[1].apps.push("obs64.exe".into());
        app.config.auto_profile = true;
        app.foreground = Some("obs64.exe".into());
        app.engine.running.store(true, Ordering::SeqCst);
        app.update_auto_profile();
        assert_eq!(app.config.active, 0);
        app.engine.running.store(false, Ordering::SeqCst);
        app.update_auto_profile();
        assert_eq!(app.config.active, 1);
        app.foreground = Some("other.exe".into());
        app.update_auto_profile();
        assert_eq!(app.config.active, 0);
    }
    #[test]
    fn deck_run_ring_is_disabled_but_long_press_remains() {
        use crate::key_anim::Effect;
        assert!(!App::deck_ring_allowed(Effect::Run));
        assert!(!App::deck_ring_allowed(Effect::RunEnd));
        assert!(App::deck_ring_allowed(Effect::LongPress));
        assert!(App::deck_ring_allowed(Effect::LongPressEnd));
    }
    #[test]
    fn sleep_timer_and_first_press_is_swallowed() {
        let now = Instant::now();
        let mut sleep = SleepState::new(now);
        assert!(!sleep.due(now + Duration::from_secs(59), 1));
        assert!(sleep.due(now + Duration::from_secs(60), 1));
        assert!(!sleep.due(now + Duration::from_secs(61), 1));
        assert!(sleep.press(now + Duration::from_secs(62)));
        assert!(!sleep.press(now + Duration::from_secs(63)));
        assert!(!sleep.due(now + Duration::from_secs(999), 0));
    }
}

fn obs_choice(ui: &mut egui::Ui, mode: &mut String, options: &[&str], changed: &mut bool) {
    egui::ComboBox::from_id_salt(ui.next_auto_id())
        .selected_text(mode.as_str())
        .show_ui(ui, |ui| {
            for option in options {
                *changed |= ui
                    .selectable_value(mode, (*option).to_owned(), *option)
                    .changed();
            }
        });
}

fn obs_entry(ui: &mut egui::Ui, value: &mut String, options: &[String]) -> bool {
    let mut changed = ui.text_edit_singleline(value).changed();
    if !options.is_empty() {
        egui::ComboBox::from_id_salt(ui.next_auto_id())
            .selected_text(tr("Choisir…"))
            .show_ui(ui, |ui| {
                for item in options {
                    if ui.selectable_label(value == item, item).clicked() {
                        *value = item.clone();
                        changed = true;
                    }
                }
            });
    }
    changed
}
