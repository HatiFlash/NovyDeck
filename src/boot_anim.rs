//! Convergence artwork from the approved mock-up; the last frame is always the live JPEG.
use image::{imageops, RgbImage};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

pub const FRAMES: usize = 24;
pub const INTERVAL_MS: u64 = 80;

/// Once a worker misses an entire frame interval, keep only odd intermediate
/// indices for the rest of the intro. Never drop the real final face.
pub fn thin_frame(index: usize, late_ms: u64, already_thin: bool) -> (bool, bool) {
    let thin = already_thin || late_ms >= INTERVAL_MS;
    let send = !thin || index % 2 == 1 || index == FRAMES - 1;
    (thin, send)
}

pub fn should_cancel_on_press(active: bool, already_down: bool) -> bool {
    active && !already_down
}

pub fn should_start(used: bool, enabled: bool, reduced: bool, supported: bool) -> bool {
    !used && enabled && !reduced && supported
}

/// Deck grids have at most 32 keys; one-dimensional layouts cannot show the logo legibly.
pub fn supported(cols: usize, rows: usize, keys: usize, size: u32) -> bool {
    cols >= 2
        && rows >= 2
        && keys <= 32
        && cols.checked_mul(rows) == Some(keys)
        && size > 0
        && size <= 512
}

/// Only render keys actually present on the active page. Sparse pages remain safe.
pub fn available_faces<T>(
    keys: usize,
    page_len: usize,
    mut render: impl FnMut(usize) -> Option<T>,
) -> Vec<(usize, T)> {
    (0..keys.min(page_len))
        .filter_map(|index| render(index).map(|face| (index, face)))
        .collect()
}

/// Stable diagnostic reason, also used to decide whether to start the intro.
pub fn skip_reason(
    used: bool,
    enabled: bool,
    reduced: bool,
    cols: usize,
    rows: usize,
    keys: usize,
    size: u32,
    d6_animations: bool,
    connected: bool,
    overlay: bool,
    sleeping: bool,
) -> Option<&'static str> {
    if !connected {
        Some("périphérique déconnecté")
    } else if used {
        Some("intro déjà utilisée")
    } else if !enabled {
        Some("préférence désactivée")
    } else if reduced {
        Some("mode réduit")
    } else if !d6_animations {
        Some("animations D6 désactivées")
    } else if size == 0 || size > 512 {
        Some("taille d'image invalide")
    } else if cols < 2 || rows < 2 {
        Some("grille non compatible")
    } else if !supported(cols, rows, keys, size) {
        Some("grille non compatible")
    } else if overlay {
        Some("dossier ouvert")
    } else if sleeping {
        Some("veille active")
    } else {
        None
    }
}

/// Each atlas slice is a complete 5×3 deck, not an individual key. Fit its logo
/// into the physical grid before cutting keys; cache the whole layout per launch.
fn grid_tiles(cols: usize, rows: usize, size: u32) -> anyhow::Result<Arc<Vec<Vec<RgbImage>>>> {
    anyhow::ensure!(
        supported(cols, rows, cols.saturating_mul(rows), size),
        "Grille non compatible"
    );
    type Tiles = Arc<Vec<Vec<RgbImage>>>;
    static TILES: OnceLock<Mutex<HashMap<(usize, usize, u32), Tiles>>> = OnceLock::new();
    let cache = TILES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(tiles) = cache.get(&(cols, rows, size)) {
        return Ok(tiles.clone());
    }
    let atlas =
        image::load_from_memory(include_bytes!("../res/branding/boot-convergence.png"))?.to_rgb8();
    anyhow::ensure!(
        atlas.dimensions() == (497, 6693),
        "Atlas de taille différente"
    );
    let gap = (size as u64 * 18 + 42) / 85;
    let step = u64::from(size) + gap;
    let width = (cols as u64 - 1) * step + u64::from(size);
    let height = (rows as u64 - 1) * step + u64::from(size);
    let (width, height) = (u32::try_from(width)?, u32::try_from(height)?);
    // The visible mark lies within x=66..427 and y=10..283 on each 497×291 slice.
    // Retain a small border so antialiasing and the expanding first frames survive.
    const LOGO: (u32, u32, u32, u32) = (60, 6, 373, 279);
    let scale = (width as f64 / LOGO.2 as f64).min(height as f64 / LOGO.3 as f64);
    let fitted_width = (LOGO.2 as f64 * scale).floor().max(1.0) as u32;
    let fitted_height = (LOGO.3 as f64 * scale).floor().max(1.0) as u32;
    let tiles: Vec<Vec<RgbImage>> = (0..FRAMES - 1)
        .map(|frame| {
            let logo =
                imageops::crop_imm(&atlas, LOGO.0, frame as u32 * 291 + LOGO.1, LOGO.2, LOGO.3)
                    .to_image();
            let resized = imageops::resize(
                &logo,
                fitted_width,
                fitted_height,
                imageops::FilterType::Lanczos3,
            );
            let mut canvas = RgbImage::new(width, height);
            imageops::replace(
                &mut canvas,
                &resized,
                i64::from((width - fitted_width) / 2),
                i64::from((height - fitted_height) / 2),
            );
            (0..rows)
                .flat_map(|row| {
                    let canvas = &canvas;
                    (0..cols).map(move |col| {
                        let x = (col as u64 * step) as u32;
                        let y = (row as u64 * step) as u32;
                        imageops::rotate180(
                            &imageops::crop_imm(canvas, x, y, size, size).to_image(),
                        )
                    })
                })
                .collect()
        })
        .collect();
    let tiles = Arc::new(tiles);
    cache.insert((cols, rows, size), tiles.clone());
    Ok(tiles)
}

/// Return intermediate JPEGs in transport orientation, followed by the unmodified live face.
pub fn frames(rest: &[u8], index: usize) -> anyhow::Result<Vec<Vec<u8>>> {
    frames_for_grid(rest, index, 5, 3)
}

pub fn frames_for_grid(
    rest: &[u8],
    index: usize,
    cols: usize,
    rows: usize,
) -> anyhow::Result<Vec<Vec<u8>>> {
    anyhow::ensure!(
        index < cols.checked_mul(rows).unwrap_or(0),
        "Index hors grille"
    );
    let target = image::load_from_memory(rest)?.to_rgb8();
    let (size, height) = target.dimensions();
    anyhow::ensure!(
        size > 0 && size == height && supported(cols, rows, cols.saturating_mul(rows), size),
        "Face de taille différente"
    );
    let tiles = grid_tiles(cols, rows, size)?;
    let col = index % cols;
    let row = index / cols;
    let cx = size as f32 * 0.5 + col as f32 * (size as f32 * 103.0 / 85.0);
    let cy = size as f32 * 0.5 + row as f32 * (size as f32 * 103.0 / 85.0);
    let center_x = (cols as f32 - 1.0) * (size as f32 * 103.0 / 85.0) * 0.5 + size as f32 * 0.5;
    let center_y = (rows as f32 - 1.0) * (size as f32 * 103.0 / 85.0) * 0.5 + size as f32 * 0.5;
    let radius = ((cx - center_x).powi(2) + (cy - center_y).powi(2)).sqrt()
        / (center_x.powi(2) + center_y.powi(2)).sqrt();
    let mut result = Vec::with_capacity(FRAMES);
    for i in 0..FRAMES - 1 {
        let t = i as f32 / (FRAMES - 1) as f32;
        let u = ((t - 0.64 - radius * 0.18) / 0.18).clamp(0.0, 1.0);
        let blend = if u < 0.5 {
            4.0 * u.powi(3)
        } else {
            1.0 - (-2.0 * u + 2.0).powi(3) / 2.0
        };
        let mut tile = tiles[i][index].clone();
        for (pixel, dest) in tile.pixels_mut().zip(target.pixels()) {
            for (a, b) in pixel.0.iter_mut().zip(dest.0) {
                *a = (*a as f32 * (1.0 - blend) + b as f32 * blend).round() as u8;
            }
        }
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 88).encode(
            &tile,
            size,
            size,
            image::ExtendedColorType::Rgb8,
        )?;
        result.push(jpeg);
    }
    result.push(rest.to_vec());
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_atlas_tiles_and_real_final_faces() {
        for (cols, rows) in [(5, 3), (3, 2), (4, 2), (8, 4)] {
            for size in [72, 85, 96, 126] {
                assert!(supported(cols, rows, cols * rows, size));
                let tiles = grid_tiles(cols, rows, size).unwrap();
                assert_eq!(tiles.len(), FRAMES - 1);
                for frame in tiles.iter() {
                    assert_eq!(frame.len(), cols * rows);
                    assert!(frame.iter().all(|tile| tile.dimensions() == (size, size)));
                }
                let mut face = Vec::new();
                image::codecs::jpeg::JpegEncoder::new(&mut face)
                    .encode(
                        &RgbImage::new(size, size),
                        size,
                        size,
                        image::ExtendedColorType::Rgb8,
                    )
                    .unwrap();
                for index in [0, cols * rows - 1] {
                    let rendered = frames_for_grid(&face, index, cols, rows).unwrap();
                    assert_eq!(rendered.len(), FRAMES);
                    assert_eq!(rendered.last(), Some(&face));
                    assert!(rendered[..FRAMES - 1]
                        .iter()
                        .all(|jpeg| image::load_from_memory(jpeg)
                            .unwrap()
                            .to_rgb8()
                            .dimensions()
                            == (size, size)));
                }
            }
        }
        assert!(!supported(1, 1, 1, 85));
        assert_eq!(
            skip_reason(false, true, false, 1, 1, 1, 85, true, true, false, false),
            Some("grille non compatible")
        );
    }

    #[test]
    fn missing_key_is_rejected_without_panicking() {
        assert!(frames_for_grid(&[], 6, 3, 2).is_err());
        assert!(frames_for_grid(&[], usize::MAX, usize::MAX, usize::MAX).is_err());
    }

    #[test]
    fn boot_frames_match_live_face_at_supported_sizes() {
        for size in [72, 85, 96, 112, 126] {
            let mut face = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut face, 88)
                .encode(
                    &RgbImage::new(size, size),
                    size,
                    size,
                    image::ExtendedColorType::Rgb8,
                )
                .unwrap();
            for index in [0, 7, 14] {
                let rendered = frames(&face, index).unwrap();
                assert_eq!(rendered.len(), FRAMES);
                assert_eq!(rendered.last(), Some(&face));
                for jpeg in rendered {
                    assert_eq!(
                        image::load_from_memory(&jpeg)
                            .unwrap()
                            .to_rgb8()
                            .dimensions(),
                        (size, size),
                        "size={size}, key={index}"
                    );
                }
            }
            assert!(supported(5, 3, 15, size));
        }
    }

    #[test]
    fn boot_skip_reasons_identify_preferences_motion_grid_and_size() {
        let reason = |used, enabled, reduced, cols, rows, keys, size| {
            skip_reason(
                used, enabled, reduced, cols, rows, keys, size, true, true, false, false,
            )
        };
        assert_eq!(reason(false, true, false, 5, 3, 15, 126), None);
        assert_eq!(
            reason(false, false, false, 5, 3, 15, 126),
            Some("préférence désactivée")
        );
        assert_eq!(
            reason(false, true, true, 5, 3, 15, 126),
            Some("mode réduit")
        );
        assert_eq!(
            reason(false, true, false, 3, 1, 3, 126),
            Some("grille non compatible")
        );
        assert_eq!(
            reason(false, true, false, 5, 3, 15, 0),
            Some("taille d'image invalide")
        );
        assert_eq!(
            reason(true, true, false, 5, 3, 15, 85),
            Some("intro déjà utilisée")
        );
    }

    #[test]
    fn late_worker_thins_remaining_frames_but_preserves_final_face() {
        let mut thin = false;
        let mut sent = Vec::new();
        for index in 0..FRAMES {
            let (next, send) = thin_frame(index, if index == 4 { INTERVAL_MS } else { 0 }, thin);
            thin = next;
            if send {
                sent.push(index);
            }
        }
        assert_eq!(sent, vec![0, 1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23]);
        assert!(thin);
        assert_eq!(thin_frame(0, INTERVAL_MS - 1, false), (false, true));
        assert_eq!(thin_frame(FRAMES - 1, INTERVAL_MS, false), (true, true));
    }

    #[test]
    fn key_press_interrupts_only_an_active_intro() {
        assert!(should_cancel_on_press(true, false));
        assert!(!should_cancel_on_press(false, false));
        assert!(!should_cancel_on_press(true, true));
    }

    #[test]
    fn short_page_and_nonstandard_grid_are_rejected_without_panicking() {
        assert!(!supported(3, 1, 3, 85));
        assert!(!supported(4, 3, 12, 85));
        assert!(!should_start(false, true, false, supported(3, 1, 3, 85)));
    }

    #[test]
    fn timing_grid_and_final_face() {
        assert!(should_start(false, true, false, true));
        assert!(!should_start(false, false, false, true));
        assert!(!should_start(false, true, true, true));
        assert!(!should_start(true, true, false, true)); // reconnect
        assert!(!should_start(false, true, false, false)); // unsupported grid
        assert!(FRAMES <= 24);
        assert!((1600..=2400).contains(&((FRAMES as u64 - 1) * INTERVAL_MS)));
        assert!(supported(5, 3, 15, 85));
        assert!(!supported(3, 1, 3, 85));
        assert!(!supported(4, 3, 12, 85));
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
            .encode(
                &RgbImage::new(85, 85),
                85,
                85,
                image::ExtendedColorType::Rgb8,
            )
            .unwrap();
        for index in [0, 7, 14] {
            let frames = frames(&jpeg, index).unwrap();
            assert_eq!(frames.len(), FRAMES);
            assert_eq!(frames.last(), Some(&jpeg));
            assert!(frames[0] != jpeg);
        }
    }
}
