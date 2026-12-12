//! Convergence artwork from the approved mock-up; the last frame is always the live JPEG.
use image::{imageops, RgbImage};
use std::sync::OnceLock;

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

/// The grid in the mock-up is 5×3; other grids fall back to the normal faces.
pub fn supported(cols: usize, rows: usize, keys: usize, size: u32) -> bool {
    cols == 5 && rows == 3 && keys == 15 && size == 85
}

/// Return intermediate JPEGs in transport orientation, followed by the unmodified live face.
pub fn frames(rest: &[u8], index: usize) -> anyhow::Result<Vec<Vec<u8>>> {
    static ATLAS: OnceLock<anyhow::Result<RgbImage, String>> = OnceLock::new();
    let atlas = ATLAS.get_or_init(|| {
        image::load_from_memory(include_bytes!("../res/branding/boot-convergence.png"))
            .map(|im| im.to_rgb8())
            .map_err(|e| e.to_string())
    });
    let atlas = atlas
        .as_ref()
        .map_err(|e| anyhow::anyhow!("Logo de démarrage : {e}"))?;
    anyhow::ensure!(
        atlas.dimensions() == (497, 6693),
        "Atlas de taille différente"
    );
    anyhow::ensure!(index < 15, "Index hors grille");
    let target = image::load_from_memory(rest)?.to_rgb8();
    anyhow::ensure!(target.dimensions() == (85, 85), "Face de taille différente");
    let col = index % 5;
    let row = index / 5;
    let cx = 85.0_f32 * 0.5 + col as f32 * 103.0;
    let cy = 85.0_f32 * 0.5 + row as f32 * 103.0;
    let radius = ((cx - 248.5).powi(2) + (cy - 145.5).powi(2)).sqrt()
        / (248.5_f32.powi(2) + 145.5_f32.powi(2)).sqrt();
    let mut result = Vec::with_capacity(FRAMES);
    for i in 0..FRAMES - 1 {
        let t = i as f32 / (FRAMES - 1) as f32;
        let u = ((t - 0.64 - radius * 0.18) / 0.18).clamp(0.0, 1.0);
        let blend = if u < 0.5 {
            4.0 * u.powi(3)
        } else {
            1.0 - (-2.0 * u + 2.0).powi(3) / 2.0
        };
        let tile = imageops::crop_imm(
            atlas,
            (col * 103) as u32,
            (i * 291 + row * 103) as u32,
            85,
            85,
        )
        .to_image();
        let mut tile = imageops::rotate180(&tile);
        for (pixel, dest) in tile.pixels_mut().zip(target.pixels()) {
            for (a, b) in pixel.0.iter_mut().zip(dest.0) {
                *a = (*a as f32 * (1.0 - blend) + b as f32 * blend).round() as u8;
            }
        }
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85).encode(
            &tile,
            85,
            85,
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
