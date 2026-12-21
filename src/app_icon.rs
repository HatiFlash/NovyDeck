//! Executable artwork for opt-in application-volume keys. No process or shell call runs on the UI thread.
use image::RgbaImage;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

type Icon = Arc<RgbaImage>;

#[derive(Default)]
struct Cache {
    // Foreground can change: resolve it again periodically, never permanently cache by "foreground".
    targets: HashMap<String, (Instant, Option<String>)>,
    paths: HashMap<String, Option<Icon>>,
    pending: std::collections::HashSet<String>,
    generation: u64,
}
static CACHE: OnceLock<Arc<Mutex<Cache>>> = OnceLock::new();
fn cache() -> &'static Arc<Mutex<Cache>> {
    CACHE.get_or_init(|| Arc::new(Mutex::new(Cache::default())))
}

// A panicking worker must not leave the target permanently marked as in flight.
struct PendingLookup {
    shared: Arc<Mutex<Cache>>,
    id: String,
}
impl Drop for PendingLookup {
    fn drop(&mut self) {
        let mut state = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        state.pending.remove(&self.id);
    }
}

fn path_identity(path: &std::path::Path) -> String {
    let mut id = path.to_string_lossy().to_lowercase();
    if let Ok(metadata) = path.metadata() {
        use std::time::UNIX_EPOCH;
        let stamp = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        id.push_str(&format!("\0{}\0{stamp:?}", metadata.len()));
    }
    id
}

/// Returns only completed, memory-cached artwork. Misses schedule one background lookup.
pub fn get(target: &str, include_children: bool) -> Option<Icon> {
    let id = format!("{target}\0{include_children}");
    let shared = cache().clone();
    let mut state = shared.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = state
        .targets
        .get(&id)
        .is_some_and(|(at, _)| at.elapsed() < Duration::from_secs(2));
    if !fresh && state.pending.insert(id.clone()) {
        let shared = shared.clone();
        let lookup = id.clone();
        let target = target.to_owned();
        std::thread::spawn(move || {
            let _pending = PendingLookup {
                shared: shared.clone(),
                id: lookup.clone(),
            };
            let path = resolve(&target, include_children);
            let path_key = path.as_ref().map(|p| path_identity(p));
            // Avoid holding the lock during shell access, disk IO or image decoding.
            let already = path_key
                .as_ref()
                .and_then(|p| shared.lock().ok()?.paths.get(p).cloned());
            let icon = if let Some(icon) = already {
                icon
            } else {
                path.as_ref().and_then(|p| load_or_extract(p))
            };
            if let Ok(mut state) = shared.lock() {
                let changed = state
                    .targets
                    .get(&lookup)
                    .is_none_or(|(_, previous)| previous != &path_key);
                if let Some(key) = &path_key {
                    let first_load = !state.paths.contains_key(key);
                    state.paths.insert(key.clone(), icon);
                    if state.paths.len() > 64 {
                        if let Some(old) = state.paths.keys().find(|old| *old != key).cloned() {
                            state.paths.remove(&old);
                        }
                    }
                    if changed || first_load {
                        state.generation = state.generation.wrapping_add(1);
                    }
                } else if changed {
                    state.generation = state.generation.wrapping_add(1);
                }
                state
                    .targets
                    .insert(lookup.clone(), (Instant::now(), path_key));
                if state.targets.len() > 64 {
                    if let Some(old) = state.targets.keys().find(|old| *old != &lookup).cloned() {
                        state.targets.remove(&old);
                    }
                }
                state.pending.remove(&lookup);
            }
        });
    }
    let path = state.targets.get(&id)?.1.as_ref()?;
    state.paths.get(path)?.clone()
}

pub fn generation() -> u64 {
    cache().lock().unwrap_or_else(|e| e.into_inner()).generation
}

/// Import application artwork as a personal key image; a failed extraction leaves the key unchanged.
pub fn import_key_icon(path: &std::path::Path, assets: &std::path::Path) -> Option<String> {
    #[cfg(windows)]
    let source = extract(path)?;
    #[cfg(not(windows))]
    let source: RgbaImage = {
        let _ = (path, assets);
        return None;
    };
    #[allow(unreachable_code)]
    {
        let resized =
            image::imageops::resize(&source, 144, 144, image::imageops::FilterType::Lanczos3);
        let mut canvas = RgbaImage::new(144, 144);
        image::imageops::overlay(&mut canvas, &resized, 0, 0);
        std::fs::create_dir_all(assets).ok()?;
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        hash.update(path_identity(path).as_bytes());
        let file = assets.join(format!("application-{:x}.png", hash.finalize()));
        canvas
            .save_with_format(&file, image::ImageFormat::Png)
            .ok()?;
        Some(file.to_string_lossy().into_owned())
    }
}

#[cfg(windows)]
fn resolve(target: &str, include_children: bool) -> Option<std::path::PathBuf> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    let captured = crate::app_audio::capture(target, include_children).ok()?;
    let (_, _, pid) = crate::app_audio::read_state_with_pid(&captured)?;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buffer = [0u16; 32768];
        let mut length = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length) != 0;
        CloseHandle(process);
        ok.then(|| std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..length as usize])))
    }
}
#[cfg(not(windows))]
fn resolve(_: &str, _: bool) -> Option<std::path::PathBuf> {
    None
}

#[derive(Debug, PartialEq, Eq)]
enum IconSource {
    Resource(String, i32),
    Shell(String),
}

// Keep source selection independent of COM so shortcuts and Internet shortcuts are testable.
fn icon_sources(
    extension: &str,
    shortcut_icon: Option<(String, i32)>,
    target: Option<String>,
    shell_id: Option<String>,
    original: &str,
) -> Vec<IconSource> {
    let mut sources = Vec::new();
    if let Some((file, index)) = shortcut_icon.filter(|(file, _)| !file.trim().is_empty()) {
        sources.push(IconSource::Resource(file, index));
    }
    if extension.eq_ignore_ascii_case("lnk") {
        if let Some(target) = target.filter(|target| !target.trim().is_empty()) {
            sources.push(IconSource::Resource(target.clone(), 0));
            sources.push(IconSource::Shell(target));
        }
        if let Some(id) = shell_id.filter(|id| !id.trim().is_empty()) {
            sources.push(IconSource::Shell(id));
        }
        sources.push(IconSource::Shell(original.to_owned()));
    } else if extension.eq_ignore_ascii_case("url") || extension.eq_ignore_ascii_case("appref-ms") {
        sources.push(IconSource::Shell(original.to_owned()));
    } else {
        sources.push(IconSource::Resource(original.to_owned(), 0));
        sources.push(IconSource::Shell(original.to_owned()));
    }
    sources
}

fn expand_icon_environment(input: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut result = String::new();
    let mut remaining = input;
    while let Some(start) = remaining.find('%') {
        result.push_str(&remaining[..start]);
        let rest = &remaining[start + 1..];
        if let Some(end) = rest.find('%') {
            let name = &rest[..end];
            if !name.is_empty() {
                if let Some(value) = lookup(name) {
                    result.push_str(&value);
                    remaining = &rest[end + 1..];
                    continue;
                }
            }
        }
        result.push('%');
        remaining = rest;
    }
    result.push_str(remaining);
    result
}

fn parse_url_icon(contents: &str) -> Option<(String, i32)> {
    let mut section = false;
    let mut file = None;
    let mut index = 0;
    for line in contents.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line.eq_ignore_ascii_case("[InternetShortcut]");
        } else if section {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim().eq_ignore_ascii_case("IconFile") {
                    file = Some(value.trim().trim_matches('"').to_owned());
                } else if key.trim().eq_ignore_ascii_case("IconIndex") {
                    index = value.trim().parse().unwrap_or(0);
                }
            }
        }
    }
    file.filter(|file| !file.is_empty())
        .map(|file| (file, index))
}

#[cfg(windows)]
fn extract(path: &std::path::Path) -> Option<RgbaImage> {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    let status = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    // RPC_E_CHANGED_MODE means this thread already belongs to a different apartment.
    let initialized = status.is_ok();
    if !initialized && status.0 != 0x80010106u32 as i32 {
        eprintln!(
            "app icon: COM unavailable for {} ({status:?})",
            path.display()
        );
        return None;
    }
    let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");
    let (shortcut_icon, target, shell_id) = if extension.eq_ignore_ascii_case("lnk") {
        shortcut_details(path).unwrap_or_default()
    } else if extension.eq_ignore_ascii_case("url") {
        (
            std::fs::read_to_string(path)
                .ok()
                .and_then(|text| parse_url_icon(&text)),
            None,
            None,
        )
    } else {
        (None, None, None)
    };
    let original = path.to_string_lossy();
    let sources = icon_sources(extension, shortcut_icon, target, shell_id, &original);
    let image = sources.into_iter().find_map(|source| match source {
        IconSource::Resource(file, index) => {
            let file = expand_icon_environment(&file, |key| std::env::var(key).ok());
            extract_resource(&file, index)
        }
        IconSource::Shell(name) => {
            let name = expand_icon_environment(&name, |key| std::env::var(key).ok());
            shell_image(&name)
        }
    });
    if initialized {
        unsafe { CoUninitialize() };
    }
    if image.is_none() {
        eprintln!(
            "app icon: no usable icon for {} ({}); keeping current artwork",
            path.display(),
            extension
        );
    }
    image
}

#[cfg(windows)]
fn shortcut_details(
    path: &std::path::Path,
) -> Option<(Option<(String, i32)>, Option<String>, Option<String>)> {
    use std::ptr;
    use windows::{
        core::HSTRING,
        Win32::{
            System::Com::{
                CoCreateInstance, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ,
            },
            UI::Shell::{
                IShellLinkW, SHGetNameFromIDList, ShellLink, SIGDN_DESKTOPABSOLUTEPARSING,
            },
        },
    };
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let persist: IPersistFile = windows::core::Interface::cast(&link).ok()?;
        persist
            .Load(&HSTRING::from(path.to_string_lossy().as_ref()), STGM_READ)
            .ok()?;
        let mut icon_path = [0u16; 32768];
        let mut index = 0;
        let icon = link
            .GetIconLocation(&mut icon_path, &mut index)
            .ok()
            .and_then(|_| {
                let file = String::from_utf16_lossy(
                    &icon_path[..icon_path
                        .iter()
                        .position(|&x| x == 0)
                        .unwrap_or(icon_path.len())],
                );
                (!file.is_empty()).then_some((file, index))
            });
        let mut target_path = [0u16; 32768];
        let target = link
            .GetPath(&mut target_path, ptr::null_mut(), 0)
            .ok()
            .and_then(|_| {
                let file = String::from_utf16_lossy(
                    &target_path[..target_path
                        .iter()
                        .position(|&x| x == 0)
                        .unwrap_or(target_path.len())],
                );
                (!file.is_empty()).then_some(file)
            });
        let shell_id = link.GetIDList().ok().and_then(|pidl| {
            if pidl.is_null() {
                return None;
            }
            let name = SHGetNameFromIDList(pidl, SIGDN_DESKTOPABSOLUTEPARSING)
                .ok()
                .map(|wide| {
                    let mut len = 0;
                    while *wide.0.add(len) != 0 {
                        len += 1;
                    }
                    let result = String::from_utf16_lossy(std::slice::from_raw_parts(wide.0, len));
                    CoTaskMemFree(Some(wide.0 as *const _));
                    result
                });
            CoTaskMemFree(Some(pidl as *const _));
            name
        });
        Some((icon, target, shell_id))
    }
}

#[cfg(windows)]
fn shell_image(name: &str) -> Option<RgbaImage> {
    use windows::{
        core::HSTRING,
        Win32::{
            Foundation::SIZE,
            UI::Shell::{
                IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF, SIIGBF_BIGGERSIZEOK,
                SIIGBF_ICONONLY,
            },
        },
    };
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe {
        let item: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(name), None).ok()?;
        let bitmap = item
            .GetImage(
                SIZE { cx: 256, cy: 256 },
                SIIGBF(SIIGBF_ICONONLY.0 | SIIGBF_BIGGERSIZEOK.0),
            )
            .ok()?;
        if bitmap.0.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let image = if dc.is_null() {
            None
        } else {
            let mut object: BITMAP = std::mem::zeroed();
            let size = GetObjectW(
                bitmap.0,
                std::mem::size_of::<BITMAP>() as i32,
                &mut object as *mut _ as *mut _,
            );
            let width = object.bmWidth;
            let height = object.bmHeight;
            if size == 0 || width <= 0 || height <= 0 || width > 1024 || height > 1024 {
                None
            } else {
                let mut info: BITMAPINFO = std::mem::zeroed();
                info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = width;
                info.bmiHeader.biHeight = -height; // top-down 32-bpp BGRA
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                info.bmiHeader.biCompression = BI_RGB;
                let mut pixels = vec![0u8; width as usize * height as usize * 4];
                let lines = GetDIBits(
                    dc,
                    bitmap.0,
                    0,
                    height as u32,
                    pixels.as_mut_ptr() as *mut _,
                    &mut info,
                    DIB_RGB_COLORS,
                );
                if lines == height {
                    for pixel in pixels.chunks_exact_mut(4) {
                        pixel.swap(0, 2);
                    }
                    normalize_draw_icon_pixels(&mut pixels);
                    RgbaImage::from_raw(width as u32, height as u32, pixels)
                } else {
                    None
                }
            }
        };
        if !dc.is_null() {
            DeleteDC(dc);
        }
        DeleteObject(bitmap.0);
        image
    }
}

#[cfg(windows)]
fn extract_resource(file: &str, index: i32) -> Option<RgbaImage> {
    use std::{os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let wide: Vec<u16> = std::ffi::OsStr::new(file)
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        for side in [256i32, 128, 64, 32] {
            let mut handle = ptr::null_mut();
            let count = PrivateExtractIconsW(
                wide.as_ptr(),
                index,
                side,
                side,
                &mut handle,
                ptr::null_mut(),
                1,
                0,
            );
            if count == 0 || count == u32::MAX || handle.is_null() {
                continue;
            }
            if let Some(image) = draw_icon(handle, side) {
                DestroyIcon(handle);
                return Some(image);
            }
            DestroyIcon(handle);
        }
    }
    None
}

#[cfg(windows)]
unsafe fn draw_icon(
    handle: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
    side: i32,
) -> Option<RgbaImage> {
    use std::ptr;
    use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};
    let dc = CreateCompatibleDC(ptr::null_mut());
    if dc.is_null() {
        return None;
    }
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = side;
    info.bmiHeader.biHeight = -side; // top-down BGRA
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    let mut bits = ptr::null_mut();
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
    if bitmap.is_null() || bits.is_null() {
        if !bitmap.is_null() {
            DeleteObject(bitmap);
        }
        DeleteDC(dc);
        return None;
    }
    let old = SelectObject(dc, bitmap);
    let drawn = DrawIconEx(dc, 0, 0, handle, side, side, 0, ptr::null_mut(), DI_NORMAL) != 0;
    let pixels = std::slice::from_raw_parts(bits as *const u8, (side * side * 4) as usize);
    let mut rgba = pixels.to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    normalize_draw_icon_pixels(&mut rgba);
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
    if drawn && rgba.chunks_exact(4).any(|p| p[3] != 0) {
        return RgbaImage::from_raw(side as u32, side as u32, rgba);
    }
    None
}

/// DrawIconEx writes premultiplied BGRA into the DIB; the renderer expects straight RGBA.
fn normalize_draw_icon_pixels(rgba: &mut [u8]) {
    let no_alpha = rgba.chunks_exact(4).all(|pixel| pixel[3] == 0);
    if no_alpha
        && rgba
            .chunks_exact(4)
            .any(|pixel| pixel[..3].iter().any(|&v| v != 0))
    {
        // Legacy icons have no alpha channel; keep their painted pixels visible.
        for pixel in rgba.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
        return;
    }
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        if alpha > 0 && alpha < 255 {
            for channel in &mut pixel[..3] {
                *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod icon_source_tests {
    use super::{expand_icon_environment, icon_sources, parse_url_icon, IconSource};

    #[test]
    fn shortcut_prefers_explicit_icon_and_target_before_shell_item() {
        assert_eq!(
            icon_sources(
                "LNK",
                Some(("%WINDIR%\\icons.dll".into(), -3)),
                Some("C:\\app.exe".into()),
                None,
                "C:\\app.lnk"
            ),
            vec![
                IconSource::Resource("%WINDIR%\\icons.dll".into(), -3),
                IconSource::Resource("C:\\app.exe".into(), 0),
                IconSource::Shell("C:\\app.exe".into()),
                IconSource::Shell("C:\\app.lnk".into()),
            ]
        );
    }

    #[test]
    fn store_shortcut_without_target_uses_shell_id_before_shortcut() {
        assert_eq!(
            icon_sources(
                "lnk",
                None,
                Some(String::new()),
                Some("shell:AppsFolder\\Vendor.App_123!App".into()),
                "store.lnk"
            ),
            vec![
                IconSource::Shell("shell:AppsFolder\\Vendor.App_123!App".into()),
                IconSource::Shell("store.lnk".into()),
            ]
        );
        assert_eq!(
            icon_sources("appref-ms", None, None, None, "click.appref-ms"),
            vec![IconSource::Shell("click.appref-ms".into())]
        );
        assert_eq!(
            icon_sources("exe", None, None, None, "app.exe"),
            vec![
                IconSource::Resource("app.exe".into(), 0),
                IconSource::Shell("app.exe".into())
            ]
        );
    }

    #[test]
    fn environment_expansion_preserves_unknown_and_unclosed_tokens() {
        assert_eq!(
            expand_icon_environment("%ProgramFiles%\\App\\%UNKNOWN%\\%open", |key| key
                .eq_ignore_ascii_case("ProgramFiles")
                .then(|| "C:\\Program Files".into())),
            "C:\\Program Files\\App\\%UNKNOWN%\\%open"
        );
    }

    #[test]
    fn url_icon_fields_are_confined_to_internet_shortcut_section() {
        assert_eq!(parse_url_icon("\u{feff}[Other]\nIconFile=bad.ico\n[InternetShortcut]\r\nURL=https://example.com\r\nIconIndex=-2\r\nIconFile=\"%SystemRoot%\\app.dll\"\r\n"), Some(("%SystemRoot%\\app.dll".into(), -2)));
        assert_eq!(
            parse_url_icon("[InternetShortcut]\nURL=https://example.com\n"),
            None
        );
    }
}

#[cfg(test)]
mod icon_pixel_conversion_tests {
    use super::normalize_draw_icon_pixels;

    #[test]
    fn premultiplied_edge_becomes_straight_alpha() {
        let mut pixels = [100, 25, 0, 128, 40, 50, 60, 255, 0, 0, 0, 0];
        normalize_draw_icon_pixels(&mut pixels);
        assert_eq!(pixels, [199, 50, 0, 128, 40, 50, 60, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn legacy_icon_without_alpha_is_visible() {
        let mut pixels = [90, 45, 10, 0, 0, 0, 0, 0];
        normalize_draw_icon_pixels(&mut pixels);
        assert_eq!(pixels, [90, 45, 10, 255, 0, 0, 0, 255]);
    }
}

fn load_or_extract(path: &std::path::Path) -> Option<Icon> {
    use sha2::{Digest, Sha256};
    let cache_dir = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .map(|dir| dir.join("NovyDeck/app-icons"));
    let mut hasher = Sha256::new();
    hasher.update(path_identity(path).as_bytes());
    let file = cache_dir
        .as_ref()
        .map(|dir| dir.join(format!("{:x}.png", hasher.finalize())));
    if let Some(image) = file.as_ref().and_then(|file| image::open(file).ok()) {
        return Some(Arc::new(image.into_rgba8()));
    }
    #[cfg(windows)]
    {
        let image = extract(path)?;
        if let (Some(cache_dir), Some(file)) = (&cache_dir, &file) {
            if std::fs::create_dir_all(cache_dir).is_ok() {
                let temp = file.with_extension("part");
                if image
                    .save_with_format(&temp, image::ImageFormat::Png)
                    .is_ok()
                {
                    let _ = std::fs::rename(&temp, file);
                }
            }
        }
        Some(Arc::new(image))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cached_artwork_and_missing_target_use_correct_fallback() {
        let mut state = Cache::default();
        let artwork = Arc::new(RgbaImage::from_pixel(256, 256, image::Rgba([1, 2, 3, 255])));
        state
            .paths
            .insert("c:\\app.exe".into(), Some(artwork.clone()));
        state.targets.insert(
            "app\0true".into(),
            (Instant::now(), Some("c:\\app.exe".into())),
        );
        assert_eq!(
            state
                .paths
                .get(state.targets["app\0true"].1.as_ref().unwrap())
                .unwrap()
                .as_ref()
                .unwrap()
                .as_raw(),
            artwork.as_raw()
        );
        state
            .targets
            .insert("none\0true".into(), (Instant::now(), None));
        assert!(state.targets["none\0true"].1.is_none());
        state.paths.insert("bad.exe".into(), None);
        assert!(state.paths["bad.exe"].is_none());
    }
}
