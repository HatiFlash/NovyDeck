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
        let mut canvas = RgbaImage::from_pixel(144, 144, image::Rgba([0, 0, 0, 255]));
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

#[cfg(windows)]
fn extract(path: &std::path::Path) -> Option<RgbaImage> {
    use std::{os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe {
        for side in [256i32, 128, 64, 32] {
            let mut handle = ptr::null_mut();
            let count = PrivateExtractIconsW(
                wide.as_ptr(),
                0,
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
        use windows_sys::Win32::UI::Shell::{
            SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
        };
        let mut info: SHFILEINFOW = std::mem::zeroed();
        let ok = SHGetFileInfoW(
            wide.as_ptr(),
            0,
            &mut info,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if ok != 0 && !info.hIcon.is_null() {
            let image = draw_icon(info.hIcon, 48);
            DestroyIcon(info.hIcon);
            return image;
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
