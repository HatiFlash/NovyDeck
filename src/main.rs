#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app_audio;
mod app_icon;
mod app_log;
mod app_update;
mod assets;
mod assistant;
mod audio;
mod automation;
mod base_icons;
mod boot_anim;
mod catalog;
mod community_plugins;
mod conditions;
mod control;
mod deck;
mod deck_chassis;
mod deck_mockup;
mod demo_profile;
mod desktop;
mod device;
mod devices;
mod dialog;
mod elgato;
mod engine;
mod flicker_diagnostic;
mod frame_stats;
mod gesture;
mod hardware_report;
mod https_get;
mod i18n;
mod icons;
mod iconset;
mod import_actions;
mod ios_tile;
mod key_anim;
mod key_icons;
mod key_render;
mod level_anim;
#[allow(dead_code)]
mod local_assistant;
mod local_llm;
mod mcp_connect;
#[allow(dead_code)]
mod mcp_protocol;
mod mcp_server;
mod media_crop;
mod model;
mod motion;
mod network_actions;
mod obs;
mod obs_monitor;
mod pace;
mod page_anim;
mod persistent_variables;
mod plugin_catalog;
#[allow(dead_code)]
mod plugin_host;
mod plugin_http;
#[allow(dead_code)]
mod plugin_import;
mod plugin_inspector;
mod plugin_inspector_proxy;
mod plugin_management;
#[allow(dead_code)]
mod plugin_requests;
mod plugin_runtime;
mod plugin_state_display;
mod plugin_state_triggers;
#[allow(dead_code)]
mod plugin_states;
mod plugin_validation;
#[cfg(test)]
#[allow(dead_code)]
mod plugin_validation_proxy;
#[allow(dead_code)]
mod plugins;
mod recorder;
mod relief;
mod secrets;
mod serial;
mod setup_deck;
mod setup_ui;
mod signing;
mod soundboard;
mod state_display;
mod store;
mod theme;
mod title_bar;
mod token_equal;
mod ui;
mod ui_media_crop;
mod video_mf;
#[allow(dead_code)] // Cadence opt-in : branchement HID/audio dans la tranche suivante.
mod volume_hold;
mod widgets;
#[cfg(windows)]
mod window_drag;
mod window_fit;
mod workshop_journal;
mod workshop_ops;

#[derive(Debug)]
pub enum Event {
    Log(String),
    Notification(String, String),
    Audio(audio::Snapshot),
    InitialVolume {
        revision: u64,
        key: String,
        level: f32,
        muted: Option<bool>,
    },
    ValueChanged {
        key: String,
        source: key_anim::ValueSource,
        level: f32,
        muted: Option<bool>,
    },
    AnimFrame {
        key: String,
        jpeg: Vec<u8>,
        effect: Option<key_anim::Effect>,
    },
    AnimRest(String),
    /// Image d'un anneau de niveau en mouvement ; `done` : le niveau exact est affiché.
    LevelFrame {
        key: String,
        generation: u64,
        jpeg: Vec<u8>,
        done: bool,
    },
    BootFrame {
        index: usize,
        frame: usize,
        jpeg: Vec<u8>,
        final_frame: bool,
    },
    BootBatchSent(u64, usize),
    BootBatchFailed(u64),
    PageBatchSent(u64, usize),
    BootIntroFailed,
    Block(Vec<usize>),
    WorkshopStep {
        path: Vec<usize>,
        name: String,
        elapsed: Option<std::time::Duration>,
    },
    WorkshopFinished {
        ok: bool,
        elapsed: std::time::Duration,
        message: String,
    },
    PluginAutomationFinished {
        profile: String,
        page: String,
        index: usize,
        on: bool,
        ok: bool,
        run: u64,
    },
    D6Brightness(String, u8),
    D6Sleep,
    /// La valeur d'au moins un widget affiché a changé.
    Widgets,
    ToggleVisual,
    StateDisplay(u64, usize, bool),
    Open,
    /// Clic sur la notification d'un plugin sorti : identifiant et nom.
    Released(String, String),
    TrayReady(bool),
    Toggle,
    Quit,
    Hotkey(usize, std::time::Instant),
    Automatic(desktop::Trigger, std::time::Instant),
    Key(usize, std::time::Instant),
    KeyRelease(usize, std::time::Instant),
    Device(bool, String),
    HardwareTestPress(String, usize),
    HardwareTestStatus(String),
    /// Ce que le deck dit de lui-même.
    HardwareTestIdentity(Vec<String>),
    HardwareTestSpeed(devices::checkup::Speed),
    /// Rapport brut et entrées reconnues.
    HardwareTestInput(Vec<u8>, Vec<devices::InputEvent>),
    /// Rapport que le pilote ne sait pas lire, reçu pendant le test.
    HardwareTestUnknown(Vec<u8>),
    /// Identifiants USB du deck ouvert, annoncés avant son modèle.
    DeviceUsb(u16, u16),
    DeviceModel {
        name: String,
        keys: u8,
        rows: u8,
        cols: u8,
        experimental: bool,
    },
    Applied(u64),
    Profile(String),
    Foreground(Option<String>),
    Navigate(model::Step),
}

fn main() -> eframe::Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--isolated-inspector")) {
        if let Err(e) = plugin_inspector::run() {
            eprintln!("isolated inspector failed: {e:#}");
        }
        return Ok(());
    }
    if std::env::args().any(|a| a == "--audio-roundtrip") {
        if let Some(p) = std::env::args()
            .skip_while(|a| a != "--audio-roundtrip")
            .nth(1)
        {
            let result = audio::verify_roundtrip().map_err(|e| e.to_string());
            let _ = std::fs::write(p, serde_json::to_vec_pretty(&result).unwrap());
        }
        return Ok(());
    }
    if std::env::args().any(|a| a == "--audio-diagnostic") {
        if let Some(p) = std::env::args()
            .skip_while(|a| a != "--audio-diagnostic")
            .nth(1)
        {
            let data = audio::snapshot().map_err(|e| e.to_string());
            let _ = std::fs::write(p, serde_json::to_vec_pretty(&data).unwrap());
        }
        return Ok(());
    }
    if std::env::args().any(|a| a == "--diagnostic") {
        device::diagnostic();
        return Ok(());
    }
    if let Some(order) = setup_ui::Order::parse(std::env::args_os().skip(1)) {
        std::process::exit(setup_ui::run(order));
    }
    // One device owner per Windows session, including copies in other folders.
    // Nom gardé d'une version à l'autre : une mise à jour doit voir l'ancienne application ouverte.
    let name = "Local\\DeckForgeD6\0".encode_utf16().collect::<Vec<_>>();
    let handle = unsafe {
        windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, name.as_ptr())
    };
    if handle.is_null() {
        return Ok(());
    }
    struct Instance(windows_sys::Win32::Foundation::HANDLE);
    impl Drop for Instance {
        fn drop(&mut self) {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.0);
            }
        }
    }
    let _instance = Instance(handle);
    if unsafe { windows_sys::Win32::Foundation::GetLastError() }
        == windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS
    {
        if desktop::show_existing() {
            return Ok(());
        }
        message_box("NovyDeck est déjà ouvert dans cette session.");
        return Ok(());
    }
    if std::env::args().any(|a| a == "--hardware-test") {
        device::hardware_test();
        return Ok(());
    }
    if frame_stats::enabled() {
        eframe::egui_wgpu::paint_stats::enable();
    }
    let size = if std::env::args().any(|a| a == "--small") {
        [1060.0, 720.0]
    } else {
        [1380.0, 900.0]
    };
    let present_mode =
        present_mode_from_env(std::env::var("NOVYDECK_PRESENT_MODE").ok().as_deref());
    let _ = PRESENT_MODE_LABEL.set(present_mode.1.clone());
    let options = eframe::NativeOptions {
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            present_mode: present_mode.0,
            ..Default::default()
        },
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("NovyDeck")
            .with_icon(theme::window_icon())
            .with_visible(!std::env::args().any(|a| a == "--background"))
            .with_drag_and_drop(true)
            .with_inner_size(size)
            .with_min_inner_size([1000.0, 700.0]),
        // wgpu (DirectX 12/Vulkan) : presentation en mode flip, sans images vides au survol.
        renderer: if std::env::args().any(|a| a == "--glow") {
            eframe::Renderer::Glow
        } else {
            eframe::Renderer::Wgpu
        },
        ..Default::default()
    };
    let result = eframe::run_native(
        "NovyDeck",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    );
    // Sans console, une fenêtre impossible à créer refermait l'application sans aucune explication.
    if let Err(error) = &result {
        i18n::set_language(i18n::resolve(""));
        message_box(&i18n::trf(
            "NovyDeck n’a pas pu ouvrir sa fenêtre. Installe ou mets à jour le pilote de ta carte graphique, puis relance NovyDeck.\n\nDétail : {error}",
            &[("error", error)],
        ));
    }
    result
}

/// Un NovyDeck est-il ouvert dans cette session ?
pub fn is_running() -> bool {
    let name = "Local\\DeckForgeD6\0".encode_utf16().collect::<Vec<_>>();
    // SAFETY : nom terminé par zéro ; la poignée obtenue est rendue aussitôt.
    unsafe {
        let mutex =
            windows_sys::Win32::System::Threading::OpenMutexW(0x0010_0000, 0, name.as_ptr());
        !mutex.is_null() && windows_sys::Win32::Foundation::CloseHandle(mutex) != 0
    }
}

fn message_box(message: &str) {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<_>>();
    let (message, title) = (wide(message), wide("NovyDeck"));
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            0,
        );
    }
}

/// Libellé du mode de présentation effectif, journalisé au démarrage par l'application.
pub static PRESENT_MODE_LABEL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Mode de présentation wgpu demandé par `NOVYDECK_PRESENT_MODE` (`fifo|mailbox|immediate|autonovsync`).
/// Valeur absente ou invalide : défaut `AutoVsync` (la valeur invalide est signalée). Renvoie aussi
/// le libellé journalisé au démarrage.
fn present_mode_from_env(value: Option<&str>) -> (eframe::wgpu::PresentMode, String) {
    use eframe::wgpu::PresentMode;
    let Some(raw) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return (PresentMode::AutoVsync, "AutoVsync (défaut)".into());
    };
    match raw.to_ascii_lowercase().as_str() {
        "fifo" => (PresentMode::Fifo, "Fifo".into()),
        "mailbox" => (PresentMode::Mailbox, "Mailbox".into()),
        "immediate" => (PresentMode::Immediate, "Immediate".into()),
        "autonovsync" => (PresentMode::AutoNoVsync, "AutoNoVsync".into()),
        "autovsync" => (PresentMode::AutoVsync, "AutoVsync".into()),
        _ => (
            PresentMode::AutoVsync,
            format!("AutoVsync (NOVYDECK_PRESENT_MODE={raw:?} invalide, attendu fifo|mailbox|immediate|autonovsync)"),
        ),
    }
}

#[cfg(test)]
mod present_mode_tests {
    use super::*;
    use eframe::wgpu::PresentMode;

    #[test]
    fn present_mode_env_is_parsed_with_safe_default() {
        assert_eq!(present_mode_from_env(None).0, PresentMode::AutoVsync);
        assert_eq!(present_mode_from_env(Some("")).0, PresentMode::AutoVsync);
        assert_eq!(
            present_mode_from_env(Some("Mailbox")).0,
            PresentMode::Mailbox
        );
        assert_eq!(present_mode_from_env(Some("fifo")).0, PresentMode::Fifo);
        assert_eq!(
            present_mode_from_env(Some("immediate")).0,
            PresentMode::Immediate
        );
        assert_eq!(
            present_mode_from_env(Some("autonovsync")).0,
            PresentMode::AutoNoVsync
        );
        let (mode, label) = present_mode_from_env(Some("zzz"));
        assert_eq!(mode, PresentMode::AutoVsync);
        assert!(label.contains("invalide"));
    }
}
