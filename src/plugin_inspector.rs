//! Isolated PI WebView2 process. The parent supplies a single URL on stdin, never argv.
//! Untrusted local markup is denied network resources before its first navigation.
use raw_window_handle::HasWindowHandle;
use std::io::Read;
use std::time::{Duration, Instant};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_22, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
};
use webview2_com::{CoTaskMemPWSTR, WebResourceRequestedEventHandler};
use windows62::{
    core::{Interface, HSTRING, PWSTR},
    Win32::System::Com::IStream,
};
use wry::{
    NewWindowResponse, PageLoadEvent, PermissionResponse, WebViewBuilder, WebViewBuilderExtWindows,
    WebViewExtWindows,
};

/// Accept only an exact, canonical loopback URL. The UUID is a manifest identifier, not a
/// hexadecimal GUID; the remaining path is a real, segment-encoded relative resource name.
pub(crate) fn allowed_initial(raw: &str) -> bool {
    if raw.len() > 2048 || !raw.is_ascii() || raw.bytes().any(|b| b.is_ascii_control()) {
        return false;
    }
    let Some(rest) = raw.strip_prefix("http://127.0.0.1:") else {
        return false;
    };
    let Some((port, resource)) = rest.split_once('/') else {
        return false;
    };
    if port.is_empty()
        || port.starts_with('0')
        || port.parse::<u16>().ok().filter(|p| *p > 0).is_none()
        || port
            .parse::<u16>()
            .ok()
            .is_none_or(|p| p.to_string() != port)
    {
        return false;
    }
    let Some((path, nonce)) = resource.split_once("?pi=") else {
        return false;
    };
    if nonce.len() != 32 || !nonce.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    let mut segments = path.split('/');
    let Some(uuid) = segments.next() else {
        return false;
    };
    if uuid.is_empty()
        || uuid.len() > 128
        || !uuid
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        || uuid == "."
        || uuid == ".."
    {
        return false;
    }
    let mut count = 0;
    for segment in segments {
        count += 1;
        if count > 32 || segment.is_empty() || segment == "." || segment == ".." {
            return false;
        }
        let mut decoded = Vec::new();
        let bytes = segment.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' {
                let Some(hex) = bytes
                    .get(i + 1..i + 3)
                    .and_then(|s| std::str::from_utf8(s).ok())
                else {
                    return false;
                };
                let Ok(b) = u8::from_str_radix(hex, 16) else {
                    return false;
                };
                // Only spaces may be percent-escaped; reject double encoding, slashes,
                // encoded dots and ambiguous aliases accepted differently by URL/WebView2/HTTP.
                if b != b' ' || hex != "20" {
                    return false;
                }
                decoded.push(b);
                i += 3;
            } else {
                if !bytes[i].is_ascii_alphanumeric()
                    && !matches!(bytes[i], b'.' | b'-' | b'_' | b' ')
                {
                    return false;
                }
                // Spaces must be encoded in a URL.
                if bytes[i] == b' ' {
                    return false;
                }
                decoded.push(bytes[i]);
                i += 1;
            }
        }
        if decoded == b"."
            || decoded == b".."
            || decoded.last() == Some(&b'.')
            || decoded.last() == Some(&b' ')
        {
            return false;
        }
    }
    if count == 0 {
        return false;
    }
    let Ok(url) = url::Url::parse(raw) else {
        return false;
    };
    url.scheme() == "http"
        && url.host_str() == Some("127.0.0.1")
        && url.port().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && url.as_str() == raw
}

/// The WebView2 resource event is the enforcement boundary; CSP and navigation are extra layers.
/// A PI may only talk to the loopback server that created its session (including SDK WebSocket).
/// Read-only BarRaider EasyPI files on jsDelivr, the most common remote PI dependency. It has no
/// licence allowing redistribution, so NovyDeck cannot bundle it; only these exact library
/// paths may be fetched by the page, never another CDN path, host or API.
pub(crate) fn allowed_cdn_library(raw: &str) -> bool {
    let Ok(u) = url::Url::parse(raw) else {
        return false;
    };
    let path = u.path().to_ascii_lowercase();
    u.scheme() == "https"
        && u.host_str() == Some("cdn.jsdelivr.net")
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && u.query().is_none()
        && u.fragment().is_none()
        && (path.starts_with("/gh/barraider/streamdeck-easypi@")
            || path.starts_with("/gh/barraider/streamdeck-easypi-v2@"))
        && !path.contains("..")
        && (path.ends_with(".js")
            || path.ends_with(".css")
            || path.ends_with(".svg")
            || path.ends_with(".png"))
}

fn allowed_resource(raw: &str, initial: &str, ws_port: u16) -> bool {
    if raw == "about:blank" || raw.starts_with("data:") || allowed_cdn_library(raw) {
        return true;
    }
    let (Ok(target), Ok(origin)) = (url::Url::parse(raw), url::Url::parse(initial)) else {
        return false;
    };
    ((target.scheme() == "http" && target.port() == origin.port())
        || (target.scheme() == "ws" && target.port() == Some(ws_port)))
        && target.host_str() == Some("127.0.0.1")
        && target.username().is_empty()
        && target.password().is_none()
        && target.fragment().is_none()
        && target.as_str() == raw
}

/// HTML plugin backends may use the network like Node/native plugins, but never local files.
fn allowed_runtime_resource(raw: &str) -> bool {
    url::Url::parse(raw).is_ok_and(|u| {
        matches!(
            u.scheme(),
            "http" | "https" | "ws" | "wss" | "data" | "blob" | "about"
        )
    })
}

pub(crate) fn clean_title(title: &str) -> String {
    title
        .chars()
        .filter(|c| !c.is_control())
        .take(180)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Thème de NovyDeck transmis à la fenêtre isolée : barre de titre et fond de la même couleur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Look {
    dark: bool,
    bg: [u8; 3],
    ink: [u8; 3],
}
impl Look {
    pub(crate) fn current() -> Self {
        let (dark, colors) = crate::theme::page_colors();
        let find = |name| {
            colors
                .iter()
                .find(|(n, _)| *n == name)
                .and_then(|(_, value)| Self::color(value))
        };
        Self {
            dark,
            bg: find("bg").unwrap_or([17, 23, 35]),
            ink: find("ink").unwrap_or([239, 243, 249]),
        }
    }
    fn color(raw: &str) -> Option<[u8; 3]> {
        let hex = raw
            .strip_prefix('#')
            .filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
        let n = u32::from_str_radix(hex, 16).ok()?;
        Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
    }
    fn parse(line: &str) -> Option<Self> {
        let mut parts = line.split(' ');
        let look = Self {
            dark: match parts.next()? {
                "dark" => true,
                "light" => false,
                _ => return None,
            },
            bg: Self::color(parts.next()?)?,
            ink: Self::color(parts.next()?)?,
        };
        parts.next().is_none().then_some(look)
    }
    /// Couleur de la barre de titre (Windows 11 ; ignoré avant, où seul clair/sombre compte).
    fn dress(&self, window: &tao::window::Window) {
        use windows_sys::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
        };
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let raw_window_handle::RawWindowHandle::Win32(raw) = handle.as_raw() else {
            return;
        };
        let colorref = |c: [u8; 3]| u32::from_le_bytes([c[0], c[1], c[2], 0]);
        for (attribute, value) in [
            (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(self.dark)),
            (DWMWA_CAPTION_COLOR, colorref(self.bg)),
            (DWMWA_TEXT_COLOR, colorref(self.ink)),
        ] {
            unsafe {
                DwmSetWindowAttribute(
                    raw.hwnd.get() as _,
                    attribute as u32,
                    (&value as *const u32).cast(),
                    4,
                );
            }
        }
    }
}
impl std::fmt::Display for Look {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ([a, b, c], [x, y, z]) = (self.bg, self.ink);
        write!(
            f,
            "{} #{a:02x}{b:02x}{c:02x} #{x:02x}{y:02x}{z:02x}",
            if self.dark { "dark" } else { "light" }
        )
    }
}

/// Ce que la fenêtre apprend de sa page : « chargée », sa hauteur, et la hauteur déjà dessinée.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Signal {
    Loaded,
    Height(u32),
    Painted(u32),
}
/// La page dit quelle hauteur elle vient de dessiner : deux images après chaque changement de taille.
const PAINTED: &str = r#"(function(){if(window.top!==window)return;var n=0,p=function(){var id=++n;requestAnimationFrame(function(){requestAnimationFrame(function(){if(id===n)try{window.ipc.postMessage('novydeck:painted:'+Math.round(window.innerHeight));}catch(e){}});});};window.addEventListener('load',p);window.addEventListener('resize',p);})();"#;
const WIDTH: f64 = 520.0;
const MIN_HEIGHT: f64 = 360.0;
/// Au-delà, la page défile : une fenêtre plus haute sortirait des petits écrans.
const MAX_HEIGHT: f64 = 860.0;
/// La page n'est pas de confiance : seul un nombre borné est accepté.
fn page_signal(message: &str) -> Option<Signal> {
    let (kind, n) = message.strip_prefix("novydeck:")?.split_once(':')?;
    if !(1..=6).contains(&n.len()) || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = n.parse().ok()?;
    match kind {
        "height" => Some(Signal::Height(n)),
        "painted" => Some(Signal::Painted(n)),
        _ => None,
    }
}
/// Hauteur de fenêtre (points logiques) pour une page donnée, sans dépasser 85 % de l'écran.
fn window_height(page: u32, screen: Option<f64>) -> f64 {
    let max = screen
        .map_or(MAX_HEIGHT, |h| MAX_HEIGHT.min(h * 0.85))
        .max(MIN_HEIGHT);
    f64::from(page).clamp(MIN_HEIGHT, max)
}
/// Décide quand montrer la fenêtre : page chargée, dessinée à la taille actuelle, et taille stable.
struct Reveal {
    /// Une page muette ou sans fin est montrée quand même à cet instant.
    late: Instant,
    loaded: bool,
    sized: bool,
    painted: Option<u32>,
    /// Dernier signe que la page bougeait encore.
    moved: Instant,
}
impl Reveal {
    const SILENT: Duration = Duration::from_millis(1500);
    const LOADED: Duration = Duration::from_millis(700);
    const QUIET: Duration = Duration::from_millis(140);
    fn new(now: Instant) -> Self {
        Self {
            late: now + Self::SILENT,
            loaded: false,
            sized: false,
            painted: None,
            moved: now,
        }
    }
    fn hear(&mut self, signal: Signal, now: Instant) {
        match signal {
            Signal::Loaded if !self.loaded => {
                self.loaded = true;
                self.late = now + Self::LOADED;
            }
            Signal::Loaded => return,
            Signal::Height(_) => self.sized = true,
            // Dessinée ne veut pas dire affichée : l'image met encore un instant à arriver.
            Signal::Painted(height) => self.painted = Some(height),
        }
        self.moved = now;
    }
    /// Instant où montrer la fenêtre, si rien ne change d'ici là. `inner` : hauteur en points.
    fn at(&self, inner: u32) -> Instant {
        let drawn = self.painted.is_some_and(|p| p.abs_diff(inner) <= 1);
        if self.loaded && self.sized && drawn {
            self.late.min(self.moved + Self::QUIET)
        } else {
            self.late
        }
    }
}
fn hwnd(window: &tao::window::Window) -> Option<windows_sys::Win32::Foundation::HWND> {
    match window.window_handle().ok()?.as_raw() {
        raw_window_handle::RawWindowHandle::Win32(raw) => Some(raw.hwnd.get() as _),
        _ => None,
    }
}
/// Ouvre la fenêtre transparente plutôt que cachée ou masquée par DWM : le moteur web ralentit une
/// fenêtre qu'il croit invisible, et la montrerait d'abord avec une image périmée.
fn open_see_through(window: &tao::window::Window) {
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_CLOAK};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED,
    };
    let Some(hwnd) = hwnd(window) else {
        window.set_visible(true);
        return;
    };
    // tao réécrit les styles en montrant la fenêtre : elle reste masquée le temps de la rendre
    // transparente.
    let cloak = |on: i32| unsafe {
        DwmSetWindowAttribute(hwnd, DWMWA_CLOAK as u32, (&on as *const i32).cast(), 4);
    };
    cloak(1);
    window.set_visible(true);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as isize);
    }
    // Pas 0 : Windows ne composerait plus la fenêtre et la montrerait avec une vieille image.
    set_alpha(window, 1);
    cloak(0);
}
fn set_alpha(window: &tao::window::Window, alpha: u8) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetLayeredWindowAttributes, LWA_ALPHA};
    if let Some(hwnd) = hwnd(window) {
        unsafe {
            SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        }
    }
}
/// Suit la hauteur de la page tant que l'utilisateur n'a pas choisi la sienne.
struct Follow {
    asked: Option<u32>,
    manual: bool,
}
impl Follow {
    fn page(&mut self, window: &tao::window::Window, page: u32) {
        if self.manual {
            return;
        }
        let scale = window.scale_factor();
        let monitor = window.current_monitor();
        let screen = monitor.as_ref().map(|m| f64::from(m.size().height) / scale);
        let height = (window_height(page, screen) * scale).round() as u32;
        let now = window.inner_size();
        self.asked = Some(height);
        if now.height.abs_diff(height) <= 1 {
            return;
        }
        window.set_inner_size(tao::dpi::PhysicalSize::new(now.width, height));
        let (Some(monitor), Ok(at)) = (monitor, window.outer_position()) else {
            return;
        };
        // Une fenêtre centrée grandit des deux côtés, sans sortir de l'écran.
        let area = (monitor.position().y, monitor.size().height as i32);
        let outer = window.outer_size().height as i32;
        let y = at.y - (height as i32 - now.height as i32) / 2;
        let margin = (56.0 * scale) as i32;
        let y = y.min(area.0 + area.1 - outer - margin).max(area.0);
        window.set_outer_position(tao::dpi::PhysicalPosition::new(at.x, y));
    }
    fn resized(&mut self, height: u32) {
        if height > 0 && self.asked.is_some_and(|asked| asked.abs_diff(height) > 2) {
            self.manual = true;
        }
    }
}

/// Associate the isolated window with NovyDeck before showing it. Never trust a stale HWND.
fn attach_owner(window: &tao::window::Window, owner: isize, parent_pid: u32) {
    use windows_sys::Win32::{
        Foundation::{HWND, RECT},
        UI::WindowsAndMessaging::{
            GetWindowRect, GetWindowThreadProcessId, IsWindow, SetWindowLongPtrW, GWLP_HWNDPARENT,
        },
    };
    let hwnd = owner as HWND;
    if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
        return;
    }
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    if pid == 0 || pid != parent_pid {
        return;
    }
    if let Ok(handle) = window.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(raw) = handle.as_raw() {
            unsafe {
                SetWindowLongPtrW(raw.hwnd.get() as HWND, GWLP_HWNDPARENT, owner);
            }
        }
    }
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetWindowRect(hwnd, &mut rect) } != 0 {
        let size = window.outer_size();
        window.set_outer_position(tao::dpi::PhysicalPosition::new(
            rect.left + (rect.right - rect.left - size.width as i32) / 2,
            rect.top + (rect.bottom - rect.top - size.height as i32) / 2,
        ));
    }
}

pub fn run() -> anyhow::Result<()> {
    // One line only, bounded; parent closes the pipe after writing. Never echo nonce or URL.
    let mut input = String::new();
    std::io::stdin().take(4097).read_to_string(&mut input)?;
    let lines: Vec<&str> = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    anyhow::ensure!(
        lines.len() == 6 || (lines.len() == 3 && lines[2] == "runtime"),
        "invalid isolated inspector input"
    );
    // "runtime": hidden backend page of an HTML plugin (same network trust as Node/native plugins).
    let runtime = lines.len() == 3;
    let url = lines[0];
    let ws = lines[1];
    anyhow::ensure!(
        input.len() <= 4096
            && allowed_initial(url)
            && ws.parse::<u16>().ok().filter(|port| *port > 0).is_some()
            && ws.parse::<u16>().unwrap().to_string() == ws,
        "invalid isolated inspector URL"
    );
    let ws_port = ws.parse::<u16>()?;
    let url = url.to_owned();
    let title = if runtime {
        "NovyDeck HTML plugin".to_owned()
    } else {
        clean_title(lines[2])
    };
    anyhow::ensure!(
        runtime || (!title.is_empty() && title == lines[2] && title.chars().count() <= 180),
        "invalid inspector title"
    );
    let owner = if runtime {
        0
    } else {
        lines[3].parse::<isize>()?
    };
    let parent_pid = if runtime { 0 } else { lines[4].parse::<u32>()? };
    let look = if runtime {
        None
    } else {
        Some(Look::parse(lines[5]).ok_or_else(|| anyhow::anyhow!("invalid inspector look"))?)
    };
    let event_loop = EventLoopBuilder::<Signal>::with_user_event().build();
    let icon =
        image::load_from_memory(include_bytes!("../res/branding/novydeck-32.png"))?.into_rgba8();
    let window_icon = tao::window::Icon::from_rgba(icon.into_raw(), 32, 32)?;
    let window = WindowBuilder::new();
    // Ce que la page ne couvre pas encore a sa couleur, au lieu de rester noir.
    let window = match &look {
        Some(Look { bg: [r, g, b], .. }) => window.with_background_color((*r, *g, *b, 255)),
        None => window,
    };
    let window = window
        .with_title(title)
        .with_visible(false)
        .with_window_icon(Some(window_icon))
        .with_inner_size(tao::dpi::LogicalSize::new(WIDTH, 560.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(420.0, MIN_HEIGHT))
        .build(&event_loop)?;
    if !runtime {
        attach_owner(&window, owner, parent_pid);
    }
    if let Some(look) = &look {
        look.dress(&window);
    }
    let expected = url.clone();
    let proxy = if runtime {
        None
    } else {
        Some(crate::plugin_inspector_proxy::LocalProxy::start(
            &url, ws_port,
        )?)
    };
    // Each isolated WebView2 process gets its own user-data directory so multiple instances
    // (e.g. a hidden HTML plugin runtime + an open PI with its own proxy) never collide on
    // CoreWebView2EnvironmentOptions.
    let data_dir = tempfile::Builder::new().prefix("novydeck-wv2-").tempdir()?;
    let mut web_context = wry::WebContext::new(Some(data_dir.path().to_path_buf()));
    // Build a blank view: no untrusted script runs before the native WebResourceRequested
    // filter is in place. A navigation handler alone can fire AFTER a network connection.
    let builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_incognito(true)
        .with_navigation_handler(move |target| target == expected)
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_permission_handler(|_| PermissionResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_drag_drop_handler(|_| true)
        .with_devtools(false)
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false);
    // Chromium's implicit loopback bypass must be disabled. The only proxy destination
    // allowed by LocalProxy is this PI's own HTTP server or its SDK WebSocket port.
    let builder=match &proxy {
        Some(proxy)=>builder.with_additional_browser_args(format!(
            "--proxy-server=http://127.0.0.1:{} --proxy-bypass-list=<-loopback> --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection",proxy.port)),
        None=>builder,
    };
    // Fond de la page déjà à la bonne couleur, et fenêtre montrée une fois la page prête :
    // plus d'éclair blanc à l'ouverture.
    let builder = match &look {
        Some(look) => {
            let (loaded, sized) = (event_loop.create_proxy(), event_loop.create_proxy());
            let [r, g, b] = look.bg;
            builder
                .with_background_color((r, g, b, 255))
                .with_on_page_load_handler(move |event, _| {
                    if matches!(event, PageLoadEvent::Finished) {
                        let _ = loaded.send_event(Signal::Loaded);
                    }
                })
                .with_initialization_script(PAINTED)
                .with_ipc_handler(move |request| {
                    if let Some(signal) = page_signal(request.body()) {
                        let _ = sized.send_event(signal);
                    }
                })
        }
        None => builder,
    };
    let webview = builder.build(&window)?;
    let core = webview.webview();
    let core22: ICoreWebView2_22 = core.cast()?;
    unsafe {
        core22.AddWebResourceRequestedFilterWithRequestSourceKinds(
            &HSTRING::from("*"),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        )?;
        let environment = webview.environment();
        let expected = url.clone();
        let mut token = 0i64;
        core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let request = args.Request()?;
                let mut ptr = PWSTR::null();
                request.Uri(&mut ptr)?;
                let request_url = CoTaskMemPWSTR::from(ptr).to_string();
                let allowed = if runtime {
                    allowed_runtime_resource(&request_url)
                } else {
                    allowed_resource(&request_url, &expected, ws_port)
                };
                if !allowed {
                    // Return a local 403; do not let WebView2 contact the denied origin.
                    let response = environment.CreateWebResourceResponse(
                        None::<&IStream>,
                        403,
                        &HSTRING::from("Forbidden"),
                        &HSTRING::from("Cache-Control: no-store"),
                    )?;
                    args.SetResponse(&response)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
    }
    webview.load_url(&url)?;
    // Never print the URL or session key, including on error.
    println!("INSPECTOR_WEBVIEW_READY pid={}", std::process::id());
    // Ouverte transparente, puis montrée d'un coup, dessinée et à la bonne taille.
    let mut hidden = !runtime;
    if hidden {
        open_see_through(&window);
    }
    let mut reveal = Reveal::new(Instant::now());
    let mut follow = Follow {
        asked: None,
        manual: false,
    };
    event_loop.run(move |event, _, flow| {
        let _ = (&data_dir, &proxy);
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *flow = ControlFlow::Exit;
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } if !hidden => follow.resized(size.height),
            Event::UserEvent(signal) => {
                if let Signal::Height(height) = signal {
                    follow.page(&window, height);
                }
                reveal.hear(signal, Instant::now());
            }
            _ => {}
        }
        *flow = ControlFlow::Wait;
        if hidden {
            let inner = f64::from(window.inner_size().height) / window.scale_factor();
            let at = reveal.at(inner.round() as u32);
            if Instant::now() >= at {
                hidden = false;
                set_alpha(&window, 255);
                window.set_focus();
            } else {
                *flow = ControlFlow::WaitUntil(at);
            }
        }
    });
}

#[cfg(test)]
mod cdn_tests {
    use super::*;
    #[test]
    fn only_easypi_library_files_are_allowed() {
        assert!(allowed_cdn_library("https://cdn.jsdelivr.net/gh/barraider/streamdeck-easypi-v2@latest/src/sdtools.common.js"));
        assert!(allowed_cdn_library(
            "https://cdn.jsdelivr.net/gh/BarRaider/streamdeck-easypi@latest/src/sdpi.css"
        ));
        assert!(
            allowed_runtime_resource("https://pi.hole/admin/api.php")
                && !allowed_runtime_resource("file:///C:/Windows/win.ini")
        );
        for bad in [
            "https://cdn.jsdelivr.net/gh/evil/x@1/a.js",
            "https://cdn.jsdelivr.net/npm/x/a.js",
            "http://cdn.jsdelivr.net/gh/barraider/streamdeck-easypi@latest/src/a.js",
            "https://cdn.jsdelivr.net/gh/barraider/streamdeck-easypi@latest/src/a.js?x=1",
            "https://evil.test/gh/barraider/streamdeck-easypi@latest/a.js",
            "https://cdn.jsdelivr.net/gh/barraider/streamdeck-easypi@latest/src/data.json",
            "https://user@cdn.jsdelivr.net/gh/barraider/streamdeck-easypi@latest/a.js",
        ] {
            assert!(!allowed_cdn_library(bad), "{bad}");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::allowed_initial;
    const VALID: &str = "http://127.0.0.1:45678/com.elgato.counter/property%20inspector/index.html?pi=0123456789abcdef0123456789abcdef";
    #[test]
    fn clean_title_removes_controls_and_caps_length() {
        assert_eq!(super::clean_title(" Écran\r\n Titre\t"), "Écran Titre");
        assert_eq!(super::clean_title(&"A".repeat(400)).chars().count(), 180);
    }
    #[test]
    fn page_only_tells_a_bounded_height() {
        use super::{page_signal, window_height, Signal};
        assert_eq!(
            page_signal("novydeck:height:640"),
            Some(Signal::Height(640))
        );
        assert_eq!(
            page_signal("novydeck:painted:640"),
            Some(Signal::Painted(640))
        );
        for bad in [
            "",
            "640",
            "novydeck:height:",
            "novydeck:height:-5",
            "novydeck:height:+5",
            "novydeck:height:1e3",
            "novydeck:height:1234567",
            "novydeck:height:640\nexit",
            "novydeck:open:1",
            "novydeck:painted:",
            "novydeck:painted:-1",
        ] {
            assert_eq!(page_signal(bad), None, "{bad}");
        }
        assert_eq!(window_height(10, None), 360.0);
        assert_eq!(window_height(640, Some(1080.0)), 640.0);
        assert_eq!(window_height(5000, Some(1080.0)), 860.0);
        assert_eq!(window_height(5000, Some(800.0)), 680.0);
        assert_eq!(window_height(5000, Some(300.0)), 360.0);
    }
    #[test]
    fn window_waits_for_a_drawn_and_steady_page() {
        use super::{Reveal, Signal};
        use std::time::{Duration, Instant};
        let start = Instant::now();
        let ms = |n| start + Duration::from_millis(n);
        let mut reveal = Reveal::new(start);
        assert_eq!(reveal.at(560), ms(1500), "page muette");
        reveal.hear(Signal::Loaded, ms(100));
        reveal.hear(Signal::Height(620), ms(110));
        assert_eq!(reveal.at(620), ms(800), "chargée mais pas dessinée");
        reveal.hear(Signal::Painted(560), ms(120));
        assert_eq!(reveal.at(620), ms(800), "dessinée à l'ancienne taille");
        reveal.hear(Signal::Painted(620), ms(130));
        assert_eq!(reveal.at(620), ms(270), "prête, puis un court calme");
        reveal.hear(Signal::Height(860), ms(150));
        assert_eq!(reveal.at(860), ms(800), "elle grandit encore");
        reveal.hear(Signal::Painted(860), ms(170));
        assert_eq!(reveal.at(860), ms(310));
        reveal.hear(Signal::Height(860), ms(790));
        assert_eq!(reveal.at(860), ms(800), "jamais au-delà du délai");
    }
    #[test]
    fn chosen_size_stops_following_the_page() {
        let mut follow = super::Follow {
            asked: None,
            manual: false,
        };
        follow.resized(560);
        assert!(!follow.manual, "la taille d'ouverture n'est pas un choix");
        follow.asked = Some(700);
        follow.resized(701);
        assert!(!follow.manual);
        follow.resized(520);
        assert!(follow.manual);
    }
    #[test]
    fn look_survives_the_pipe_and_rejects_anything_else() {
        use super::Look;
        let look = Look::current();
        assert_eq!(Look::parse(&look.to_string()), Some(look));
        for bad in [
            "",
            "dark",
            "dark #111723",
            "blue #111723 #ffffff",
            "dark #11172 #ffffff",
            "dark #11172g #ffffff",
            "dark #111723 #ffffff x",
        ] {
            assert_eq!(Look::parse(bad), None, "{bad}");
        }
    }
    #[test]
    fn pi_url_allowlist() {
        assert!(allowed_initial(VALID));
        for candidate in [
            "https://127.0.0.1:45678/com.elgato.counter/property%20inspector/index.html?pi=0123456789abcdef0123456789abcdef",
            "http://localhost:45678/com.elgato.counter/property%20inspector/index.html?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.2:45678/com.elgato.counter/property%20inspector/index.html?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1/com.elgato.counter/property%20inspector/index.html?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1:45678/com.elgato.counter/path?pi=short",
            "http://127.0.0.1:45678/com.elgato.counter/path?pi=0123456789abcdef0123456789abcdef&x=1",
            "http://127.0.0.1:45678/com.elgato.counter/path?pi=0123456789abcdef0123456789abcdef#frag",
            "http://evil@127.0.0.1:45678/com.elgato.counter/path?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1:45678/com.elgato.counter/../path?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1:45678/com.elgato.counter/%2e%2e/path?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1:45678/com.elgato.counter/%252e%252e/path?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1:45678/com.elgato.counter/a%2fb?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1:45678/com.elgato.counter/a\\b?pi=0123456789abcdef0123456789abcdef",
            "http://127.0.0.1:45678/com.elgato.counter/a%20b%20?pi=0123456789abcdef0123456789abcdef",
            "file:///C:/secret",
        ] { assert!(!allowed_initial(candidate), "accepted {candidate}"); }
    }
}
