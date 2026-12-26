//! Canonical LCD rendering. The editor previews the actual JPEG, in upright orientation.
use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use anyhow::{Context, Result};
use image::{AnimationDecoder, Rgb, RgbImage};
use std::io::Cursor;
use std::sync::OnceLock;

pub fn font() -> Result<FontArc> {
    static FONT: OnceLock<std::result::Result<FontArc, String>> = OnceLock::new();
    FONT.get_or_init(|| {
        let fontpath = std::path::PathBuf::from(
            std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()),
        )
        .join("Fonts/segoeui.ttf");
        let bytes =
            std::fs::read(fontpath).map_err(|e| format!("Police Windows indisponible : {e}"))?;
        FontArc::try_from_vec(bytes).map_err(|_| "Police Windows illisible".to_string())
    })
    .clone()
    .map_err(anyhow::Error::msg)
}

pub fn preview(key: &crate::model::Key, size: u32) -> Result<RgbImage> {
    let (bytes, _) = for_device(key, size, &font()?)?;
    // USB expects a 180-degree rotation. Undo only that transport transform;
    // the preview retains the exact pixels/colors/text decoded by the device.
    Ok(image::imageops::rotate180(
        &image::load_from_memory(&bytes)?.into_rgb8(),
    ))
}

fn label_lines<F: Font>(
    label: &str,
    font: &impl ScaleFont<F>,
    width: f32,
    rows: usize,
) -> Vec<String> {
    let measure = |text: &str| {
        text.chars()
            .map(|c| font.h_advance(font.glyph_id(c)))
            .sum::<f32>()
    };
    let text = label.chars().take(48).collect::<String>();
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let joined = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if measure(&joined) <= width {
            line = joined;
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        for ch in word.chars() {
            let next = format!("{line}{ch}");
            if !line.is_empty() && measure(&next) > width {
                lines.push(std::mem::take(&mut line));
            }
            line.push(ch);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if lines.len() > rows {
        lines.truncate(rows);
        if let Some(last) = lines.last_mut() {
            while !last.is_empty() && measure(&format!("{last}…")) > width {
                last.pop();
            }
            last.push('…');
        }
    }
    lines
}

pub fn for_device(
    k: &crate::model::Key,
    size: u32,
    font: &FontArc,
) -> Result<(Vec<u8>, Option<String>)> {
    match jpeg(k, size, font) {
        Ok(data) => Ok((data, None)),
        Err(e) => {
            let mut fallback = k.clone();
            fallback.image.clear();
            Ok((
                jpeg(&fallback, size, font)?,
                Some(format!(
                    "Icône de « {} » indisponible : {e}. Icône intégrée utilisée.",
                    k.label
                )),
            ))
        }
    }
}
pub fn for_plugin(
    k: &crate::model::Key,
    size: u32,
    font: &FontArc,
    bytes: Option<&[u8]>,
    flash: Option<bool>,
) -> Result<Vec<u8>> {
    let mut key = k.clone();
    let source = bytes
        .map(|data| crate::assets::decode_at_most(data, 512))
        .transpose()?;
    if source.is_some() {
        key.image = "<plugin-runtime>".into();
    }
    jpeg_with_options(&key, size, font, source.as_ref(), flash)
}
/// Fondu entre deux faces rendues avec la même orientation que les JPEG du deck.
/// La dernière image est le JPEG cible original, sans réencodage.
pub fn state_fade_frame(from: &[u8], to: &[u8], progress: f32) -> Result<Vec<u8>> {
    if progress >= 1.0 {
        return Ok(to.to_vec());
    }
    let from = image::load_from_memory(from)?.to_rgb8();
    let mut target = image::load_from_memory(to)?.to_rgb8();
    anyhow::ensure!(
        from.dimensions() == target.dimensions(),
        "Faces de tailles différentes"
    );
    for (a, b) in from.pixels().zip(target.pixels_mut()) {
        for (old, new) in a.0.iter().zip(b.0.iter_mut()) {
            *new = (*old as f32 * (1.0 - progress) + *new as f32 * progress).round() as u8;
        }
    }
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        &target,
        target.width(),
        target.height(),
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

/// Effet dessiné sur la face JPEG réellement envoyée au deck ; fin sans réencodage.
pub fn plugin_effect_frame(
    rest: &[u8],
    effect: crate::key_anim::Effect,
    progress: f32,
) -> Result<Vec<u8>> {
    if progress <= 0.0 {
        return Ok(rest.to_vec());
    }
    let source = image::load_from_memory(rest)?.to_rgb8();
    let (width, height) = source.dimensions();
    let side = width.min(height) as f32;
    let mut image = source.clone();
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let coverage = match effect {
            crate::key_anim::Effect::Confirm => {
                let dx = x as f32 + 0.5 - width as f32 / 2.0;
                let dy = y as f32 + 0.5 - height as f32 / 2.0;
                let radius = (dx * dx + dy * dy).sqrt();
                let ring_radius = (0.62 + 0.33 * progress) * side / 2.0;
                ((side * 0.035 / 2.0 + 0.5 - (radius - ring_radius).abs()).clamp(0.0, 1.0)
                    * 0.6
                    * progress)
                    .clamp(0.0, 1.0)
            }
            crate::key_anim::Effect::Error => {
                let offset = (side
                    * 0.024
                    * (1.0 - progress)
                    * (std::f32::consts::TAU * 2.0 * progress).sin())
                .round() as i32;
                *pixel =
                    *source.get_pixel((x as i32 + offset).clamp(0, width as i32 - 1) as u32, y);
                0.5 * progress
            }
            _ => 0.0,
        };
        let color = match effect {
            crate::key_anim::Effect::Confirm => [47, 123, 255],
            crate::key_anim::Effect::Error => [217, 54, 62],
            _ => [0, 0, 0],
        };
        for (channel, target) in pixel.0.iter_mut().zip(color) {
            *channel =
                (*channel as f32 * (1.0 - coverage) + target as f32 * coverage).round() as u8;
        }
    }
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        &image,
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

/// Glissement de navigation et roulement de titre entre deux faces JPEG ; p=1 ≈ nouvelle face.
pub fn transition_frame(
    from: &[u8],
    to: &[u8],
    effect: crate::key_anim::Effect,
    p: f32,
) -> Result<Vec<u8>> {
    use crate::key_anim::Effect;
    let old = image::load_from_memory(from)?.to_rgb8();
    let new = image::load_from_memory(to)?.to_rgb8();
    let (width, height) = new.dimensions();
    let (w, h, p) = (width as f32, height as f32, p.clamp(0.0, 1.0));
    // (décalage ancien, décalage nouveau, opacité ancien, opacité nouveau)
    let (old_off, new_off, old_alpha, new_alpha) = match effect {
        Effect::NavNext | Effect::NavBack => {
            let dir = if effect == Effect::NavNext { -1.0 } else { 1.0 };
            (
                (dir * p * w, 0.0),
                (0.0, 0.0),
                1.0 - (p / 0.6).min(1.0),
                ((p - 0.4) / 0.6).clamp(0.0, 1.0),
            )
        }
        Effect::TitleRoll => (
            (0.0, -p * h * 0.35),
            (0.0, (1.0 - p) * h * 0.35),
            1.0 - p,
            p,
        ),
        _ => return Ok(to.to_vec()),
    };
    let sample = |img: &RgbImage, x: u32, y: u32, off: (f32, f32)| -> [f32; 3] {
        let sx = x as i32 - off.0.round() as i32;
        let sy = y as i32 - off.1.round() as i32;
        if sx < 0 || sy < 0 || sx >= img.width() as i32 || sy >= img.height() as i32 {
            [0.0; 3]
        } else {
            let pixel = img.get_pixel(sx as u32, sy as u32);
            [pixel[0] as f32, pixel[1] as f32, pixel[2] as f32]
        }
    };
    let mut out = RgbImage::new(width, height);
    for (x, y, pixel) in out.enumerate_pixels_mut() {
        let a = sample(&old, x, y, old_off);
        let b = sample(&new, x, y, new_off);
        for channel in 0..3 {
            pixel.0[channel] = (a[channel] * old_alpha + b[channel] * new_alpha)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        &out,
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

/// Zoom de navigation sur fond noir ; la face est décodée une seule fois par transition.
pub(crate) fn pop_scale(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    let q = p - 1.0;
    let back = 1.0 + 2.70158 * q.powi(3) + 1.70158 * q.powi(2);
    0.4 + 0.6 * back + 0.07 * (std::f32::consts::PI * p).sin()
}

pub(crate) fn pop_frame(face: &RgbImage, progress: f32) -> Result<Vec<u8>> {
    let (width, height) = face.dimensions();
    let scale = pop_scale(progress);
    let w = (width as f32 * scale).round().max(1.0) as u32;
    let h = (height as f32 * scale).round().max(1.0) as u32;
    let resized = image::imageops::resize(face, w, h, image::imageops::FilterType::Triangle);
    let mut out = RgbImage::new(width, height);
    let left = (width as i32 - w as i32) / 2;
    let top = (height as i32 - h as i32) / 2;
    for (x, y, pixel) in resized.enumerate_pixels() {
        let (dx, dy) = (left + x as i32, top + y as i32);
        if dx >= 0 && dy >= 0 && dx < width as i32 && dy < height as i32 {
            out.put_pixel(dx as u32, dy as u32, *pixel);
        }
    }
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        &out,
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

/// Anneau fin (arc accent sur piste) dessiné sur la face de repos ; angles en degrés, sens horaire.
pub fn ring_frame(rest: &[u8], start: f32, sweep: f32, alpha: f32, track: f32) -> Result<Vec<u8>> {
    if alpha <= 0.0 {
        return Ok(rest.to_vec());
    }
    let mut image = image::load_from_memory(rest)?.to_rgb8();
    let (width, height) = image.dimensions();
    let ring_radius = width.min(height) as f32 / 2.0 - 4.0;
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let dx = x as f32 + 0.5 - width as f32 / 2.0;
        let dy = y as f32 + 0.5 - height as f32 / 2.0;
        let radius = (dx * dx + dy * dy).sqrt();
        let coverage = (2.5 - (radius - ring_radius).abs()).clamp(0.0, 1.0);
        if coverage <= 0.0 {
            continue;
        }
        let angle = (dy.atan2(dx).to_degrees() - start).rem_euclid(360.0);
        let (color, strength) = if angle <= sweep {
            ([47.0, 123.0, 255.0], coverage * alpha)
        } else {
            ([58.0, 62.0, 70.0], coverage * track * alpha)
        };
        for (channel, target) in pixel.0.iter_mut().zip(color) {
            *channel = (*channel as f32 * (1.0 - strength) + target * strength).round() as u8;
        }
    }
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        &image,
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

/// Only generated, single-action icons receive a direction badge.
fn step_badge(steps: &[crate::model::Step]) -> Option<char> {
    use crate::model::Step;
    let action = match steps {
        [Step::AppVolume { action, .. } | Step::DeviceVolume { action, .. }] => action.as_str(),
        [Step::D6Brightness { mode, .. }] => mode.as_str(),
        [Step::Media { command }] => match command.as_str() {
            "volume_up" => "up",
            "volume_down" => "down",
            _ => return None,
        },
        _ => return None,
    };
    match action {
        "up" => Some('+'),
        "down" => Some('−'),
        _ => None,
    }
}

fn key_step_badge(key: &crate::model::Key) -> Option<char> {
    key.switch_direction_up
        .filter(|_| crate::model::single_key_direction(key).is_some())
        .or_else(|| crate::model::ha_brightness_direction(key))
        .map(|up| if up { '+' } else { '−' })
        .or_else(|| step_badge(&key.steps))
}

#[cfg(test)]
mod single_key_badge_tests {
    use super::*;

    #[test]
    fn badge_tracks_persisted_direction_instead_of_original_action() {
        let step =
            serde_json::from_value(serde_json::json!({"type":"device_volume", "action":"up"}))
                .unwrap();
        let mut key = crate::model::Key {
            steps: vec![step],
            switch_direction_up: Some(false),
            ..Default::default()
        };
        assert_eq!(key_step_badge(&key), Some('−'));
        key.switch_direction_up = Some(true);
        assert_eq!(key_step_badge(&key), Some('+'));
        key.switch_direction_up = None;
        assert_eq!(key_step_badge(&key), Some('+'));
    }

    #[test]
    fn stale_direction_does_not_override_non_relative_action() {
        let mut key = crate::model::Key {
            switch_direction_up: Some(false),
            ..Default::default()
        };
        assert_eq!(key_step_badge(&key), None);
        key.steps = vec![serde_json::from_value(serde_json::json!({
            "type": "media", "command": "volume_up"
        }))
        .unwrap()];
        assert_eq!(key_step_badge(&key), Some('+'));
    }
}

/// The full square (including opaque executable-icon backgrounds) must fit inside
/// the gauge's inner radius, not merely inside its outer bounding square.
fn app_icon_box(size: u32) -> (u32, u32) {
    let s = size as f32;
    let inner_radius = s * 0.32 - (s * 0.07).max(3.0) / 2.0;
    let margin = (s * 0.04).max(3.0);
    let side = ((inner_radius - margin) * std::f32::consts::SQRT_2)
        .floor()
        .max(1.0) as u32;
    (side, (size - side) / 2)
}

/// Remove only the baked generic application pictogram, never the outer gauge.
/// The square is inside the gauge's inner radius at both supported LCD sizes.
fn clear_app_pictogram(image: &mut RgbImage) {
    clear_app_pictogram_on(image, [0, 0, 0]);
}

fn clear_app_pictogram_on(image: &mut RgbImage, background: [u8; 3]) {
    let size = image.width();
    let side = ((size as f32 * 0.32).round() as u32).max(app_icon_box(size).0 + 2);
    let offset = (size - side) / 2;
    for y in offset..offset + side {
        for x in offset..offset + side {
            image.put_pixel(x, y, Rgb(background));
        }
    }
}

/// Repaint the catalog ring's dark circular disk (window pictogram included)
/// so a detected application logo sits on a clean dark disc instead of a
/// coloured square. The blue ring starts at ~0.40 of the side, outside it.
fn clear_app_disk(image: &mut RgbImage, background: [u8; 3]) {
    let size = image.width();
    let center = size as f32 / 2.0;
    let radius = size as f32 * 0.36;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            if dx * dx + dy * dy <= radius * radius {
                image.put_pixel(x, y, Rgb(background));
            }
        }
    }
}

/// Nom de la jauge de volume du catalogue à laquelle appartient cette image (repos ou GIF).
/// Ces dessins gardent leur fond noir : la couleur de la touche n'y transparaît jamais.
fn volume_gauge_art(source_path: &str) -> Option<String> {
    let root = crate::assets::animated::installed_root().ok()?;
    let inside = std::path::Path::new(source_path)
        .strip_prefix(root.join("audio"))
        .ok()?;
    let icon = inside.iter().next()?.to_str()?;
    (icon.ends_with("-ring") || icon.ends_with("-bar")).then(|| icon.to_owned())
}

fn should_clear_app_pictogram(k: &crate::model::Key, source_path: &str) -> bool {
    if source_path.is_empty() || k.display_kind.is_some() {
        return false;
    }
    let ring = |icon: &str| {
        k.audio_icon
            .as_ref()
            .is_none_or(|chosen| chosen.variant == icon)
    };
    // Les images de l'animation suivent la même règle que la face de repos.
    if let Some(icon) = volume_gauge_art(source_path) {
        if source_path.to_ascii_lowercase().ends_with(".gif")
            && matches!(k.steps.as_slice(), [crate::model::Step::AppVolume { .. }])
            && icon.starts_with("app-")
            && ring(&icon)
        {
            return k.runtime_app_icon.is_some() || icon == "app-generic-ring";
        }
    }
    let generic_ring = crate::key_icons::progressive_app_face(k)
        && ring("app-generic-ring")
        && crate::key_icons::automatic_app_image(source_path);
    let detected_catalog_face = k.runtime_app_icon.is_some()
        && k.audio_icon.as_ref().is_some_and(|icon| {
            icon.variant.starts_with("app-")
                && crate::assets::animated::installed_root().is_ok_and(|root| {
                    crate::key_icons::automatic_volume_image(source_path, &root, &icon.variant)
                })
        });
    generic_ring || detected_catalog_face
}

/// Une ligne centrée en `middle`, posée sur `baseline`, réduite si elle dépasse la touche.
fn draw_line(
    image: &mut RgbImage,
    font: &FontArc,
    text: &str,
    wanted: f32,
    baseline: f32,
    ink: [u8; 3],
) {
    let side = image.width() as f32;
    let width = |px: f32| -> f32 {
        let scaled = font.as_scaled(PxScale::from(px));
        text.chars()
            .map(|c| scaled.h_advance(scaled.glyph_id(c)))
            .sum()
    };
    let px = wanted * (side * 0.92 / width(wanted).max(1.0)).min(1.0);
    let scaled = font.as_scaled(PxScale::from(px));
    let mut x = (side - width(px)) / 2.0;
    for c in text.chars() {
        let id = scaled.glyph_id(c);
        let glyph = id.with_scale_and_position(scaled.scale(), ab_glyph::point(x, baseline));
        if let Some(outline) = font.outline_glyph(glyph) {
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, coverage| {
                let px = bounds.min.x as i64 + i64::from(gx);
                let py = bounds.min.y as i64 + i64::from(gy);
                if px >= 0 && py >= 0 && px < side as i64 && py < i64::from(image.height()) {
                    blend(image.get_pixel_mut(px as u32, py as u32), ink, coverage);
                }
            });
        }
        x += scaled.h_advance(id);
    }
}
fn blend(pixel: &mut Rgb<u8>, ink: [u8; 3], coverage: f32) {
    let coverage = coverage.clamp(0.0, 1.0);
    for (channel, ink) in pixel.0.iter_mut().zip(ink) {
        *channel = (f32::from(*channel) * (1.0 - coverage) + f32::from(ink) * coverage) as u8;
    }
}
/// Heure, date ou jauge en direct. Un titre choisi par l'utilisateur remplace la légende.
fn draw_widget(
    image: &mut RgbImage,
    reading: &crate::widgets::Reading,
    title: &str,
    font: &FontArc,
) {
    const MUTED: [u8; 3] = [158, 172, 196];
    let side = image.width() as f32;
    let caption = if title.is_empty() {
        &reading.caption
    } else {
        title
    };
    let Some(level) = reading.level else {
        // L'heure tient sur la largeur ; un numéro de jour, plus court, est plus grand.
        let big = if reading.text.contains(':') {
            0.42
        } else {
            0.62
        };
        draw_line(
            image,
            font,
            &reading.text,
            side * big,
            side * 0.60,
            [255; 3],
        );
        draw_line(
            image,
            font,
            caption,
            side * 0.17,
            side * 0.83,
            [90, 170, 255],
        );
        return;
    };
    let colour = if reading.alert {
        [255, 110, 84]
    } else {
        [72, 175, 255]
    };
    // Un arc de 270 degrés, ouvert vers le bas pour laisser sa place à la légende.
    let (centre, radius, half) = (
        (side / 2.0, side * 0.45),
        side * 0.355,
        (side * 0.042).max(1.5),
    );
    let filled = 270.0 * f32::from(level.min(100)) / 100.0;
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let (dx, dy) = (x as f32 + 0.5 - centre.0, y as f32 + 0.5 - centre.1);
        let edge = half + 0.5 - (dx.hypot(dy) - radius).abs();
        // Degrés parcourus depuis le bas à gauche, dans le sens des aiguilles d'une montre.
        let turned = (dy.atan2(dx).to_degrees() - 135.0).rem_euclid(360.0);
        if edge > 0.0 && turned <= 270.0 {
            blend(pixel, [44, 52, 68], edge);
            if turned <= filled {
                blend(pixel, colour, edge);
            }
        }
    }
    draw_line(
        image,
        font,
        &reading.text,
        side * 0.27,
        side * 0.54,
        [255; 3],
    );
    draw_line(image, font, caption, side * 0.155, side * 0.93, MUTED);
}

/// Compose a decoded executable icon beneath the existing direction badge.
/// The same pixels are used by both LCD sizes; resizing always starts from the original icon.
fn draw_app_icon(image: &mut RgbImage, icon: &image::RgbaImage) {
    let size = image.width();
    let (side, offset) = app_icon_box(size);
    let scaled = image::imageops::resize(icon, side, side, image::imageops::FilterType::Lanczos3);
    for (x, y, source) in scaled.enumerate_pixels() {
        let target = image.get_pixel_mut(x + offset, y + offset);
        let alpha = source[3] as u32;
        for channel in 0..3 {
            target[channel] =
                ((source[channel] as u32 * alpha + target[channel] as u32 * (255 - alpha) + 127)
                    / 255) as u8;
        }
    }
}

#[cfg(test)]
mod app_icon_composition_tests {
    use super::*;

    #[test]
    fn opaque_executable_icon_box_cannot_reach_ring_at_either_lcd_size() {
        for size in [85, 126] {
            let (side, offset) = app_icon_box(size);
            let inner = size as f32 * 0.32 - (size as f32 * 0.07).max(3.0) / 2.0;
            let center = size as f32 / 2.0;
            for x in offset..offset + side {
                for y in offset..offset + side {
                    let dx = x as f32 + 0.5 - center;
                    let dy = y as f32 + 0.5 - center;
                    assert!(
                        (dx * dx + dy * dy).sqrt() < inner - 2.0,
                        "icon overlaps the gauge at {size}px: ({x}, {y})"
                    );
                }
            }
            let mut face = RgbImage::from_pixel(size, size, Rgb([10, 20, 30]));
            let icon = image::RgbaImage::from_pixel(256, 256, image::Rgba([250, 80, 40, 255]));
            draw_app_icon(&mut face, &icon);
            assert_eq!(face.get_pixel(size / 2, size / 2).0, [250, 80, 40]);
            assert_eq!(face.get_pixel(offset - 1, offset - 1).0, [10, 20, 30]);
        }
    }
    #[test]
    fn executable_artwork_composes_alpha_at_both_device_sizes() {
        for size in [85, 126] {
            let mut face = RgbImage::from_pixel(size, size, Rgb([10, 20, 30]));
            let icon = image::RgbaImage::from_pixel(256, 256, image::Rgba([250, 80, 40, 255]));
            draw_app_icon(&mut face, &icon);
            assert_eq!(face.get_pixel(size / 2, size / 2).0, [250, 80, 40]);
            assert_eq!(face.get_pixel(0, 0).0, [10, 20, 30]);
            let mut badge = face.clone();
            draw_step_badge(&mut badge, '+');
            assert_ne!(badge, face);
            assert_eq!(
                badge.get_pixel(size / 2, size / 2),
                face.get_pixel(size / 2, size / 2)
            );
        }
    }
    #[test]
    fn automatic_app_face_has_empty_center_until_detection_and_keeps_gauge_and_badge() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("res/animated-icons/audio/app-generic-ring/rest-50.png");
        let original = image::open(root).unwrap().to_rgb8();
        for size in [85, 126] {
            let mut face = image::imageops::resize(
                &original,
                size,
                size,
                image::imageops::FilterType::Lanczos3,
            );
            let ring_x = size * 30 / 100;
            let outer = *face.get_pixel(ring_x, size / 2);
            assert_ne!(outer.0, [0, 0, 0]);
            clear_app_pictogram(&mut face);
            assert_eq!(face.get_pixel(size / 2, size / 2).0, [0, 0, 0]);
            assert_eq!(*face.get_pixel(ring_x, size / 2), outer);
            let mut empty = face.clone();
            draw_step_badge(&mut empty, '+');
            assert_ne!(empty, face);
            assert_eq!(empty.get_pixel(size / 2, size / 2).0, [0, 0, 0]);
            let icon = image::RgbaImage::from_pixel(256, 256, image::Rgba([250, 80, 40, 255]));
            draw_app_icon(&mut face, &icon);
            draw_step_badge(&mut face, '+');
            assert_eq!(face.get_pixel(size / 2, size / 2).0, [250, 80, 40]);
            let (side, offset) = app_icon_box(size);
            assert_eq!(
                face.get_pixel(offset - 1, offset - 1),
                empty.get_pixel(offset - 1, offset - 1)
            );
            assert_eq!(*face.get_pixel(ring_x, size / 2), outer);
            assert_ne!(face, empty);
            assert!(side < size / 2);
        }
    }

    #[test]
    fn real_progressive_app_volume_face_has_a_dark_empty_disk_behind_the_logo() {
        // Profile "Bureau", key 1 on 0.22.6; unrelated profile data omitted.
        let mut key: crate::model::Key = serde_json::from_value(serde_json::json!({
            "label": "Volume application + (progressif)",
            "color": [76, 166, 137], "background": true, "image": "", "repeat": 1,
            "steps": [{"type": "app_volume", "target": "foreground", "action": "up",
                "step": 1, "level": 0, "include_children": true, "hold_accelerate": true}],
            "switch_direction_up": false,
            "audio_icon": {"variant": "app-generic-ring", "first_type": "",
                "second_type": "", "two_state": false}
        }))
        .unwrap();
        assert!(crate::key_icons::progressive_app_face(&key));
        let font = font().unwrap();
        let size = 126;
        let (side, offset) = app_icon_box(size);
        for detected in [false, true] {
            if detected {
                key.runtime_app_icon = Some(std::sync::Arc::new(image::RgbaImage::from_pixel(
                    64,
                    64,
                    image::Rgba([230, 70, 40, 255]),
                )));
            }
            let jpeg = jpeg(&key, size, &font).unwrap();
            let face =
                image::imageops::rotate180(&image::load_from_memory(&jpeg).unwrap().to_rgb8());
            assert_eq!(face.width(), size);
            for y in 0..size {
                for x in 0..size {
                    let dx = x as f32 + 0.5 - size as f32 / 2.0;
                    let dy = y as f32 + 0.5 - size as f32 / 2.0;
                    if y >= size / 2 - 3
                        || (dx * dx + dy * dy).sqrt() >= size as f32 * 0.30
                        || detected
                            && x >= offset - 3
                            && x < offset + side + 3
                            && y >= offset - 3
                            && y < offset + side + 3
                    {
                        continue;
                    }
                    let pixel = face.get_pixel(x, y).0;
                    assert!(
                        pixel.iter().all(|c| *c < 35),
                        "catalog window or profile background at ({x},{y}): {pixel:?}"
                    );
                }
            }
            if detected {
                assert!(face.get_pixel(size / 2, size / 2)[0] > 170);
            } else {
                assert!(face.get_pixel(size / 2, size / 2).0.iter().all(|c| *c < 35));
            }
        }
    }

    fn catalog_app_key(variant: &str, image: &str, detected: bool) -> crate::model::Key {
        let mut key: crate::model::Key = serde_json::from_value(serde_json::json!({
            "label": "", "color": [76, 166, 137], "background": true, "image": image,
            "repeat": 1,
            "steps": [{"type": "app_volume", "target": "foreground", "hold_accelerate": true}],
            "audio_icon": {"variant": variant, "first_type": "", "second_type": "",
                "two_state": false}
        }))
        .unwrap();
        if detected {
            key.runtime_app_icon = Some(std::sync::Arc::new(image::RgbaImage::from_pixel(
                64,
                64,
                image::Rgba([230, 70, 40, 255]),
            )));
        }
        key
    }

    fn catalog_face(key: &crate::model::Key, size: u32) -> RgbImage {
        let jpeg = jpeg(key, size, &font().unwrap()).unwrap();
        image::imageops::rotate180(&image::load_from_memory(&jpeg).unwrap().to_rgb8())
    }

    #[test]
    fn detected_logo_replaces_every_catalog_variant_pictogram_with_a_dark_disk() {
        for variant in [
            "app-browser-ring",
            "app-game-ring",
            "app-voice-ring",
            "app-music-ring",
        ] {
            let image = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("res/animated-icons/audio")
                .join(variant)
                .join("rest-50.png");
            let image = image.to_str().unwrap();
            for size in [85, 126] {
                let (side, offset) = app_icon_box(size);
                let face = catalog_face(&catalog_app_key(variant, image, true), size);
                assert!(
                    face.get_pixel(size / 2, size / 2)[0] > 170,
                    "{variant} {size}"
                );
                for y in 0..size {
                    for x in 0..size {
                        let dx = x as f32 + 0.5 - size as f32 / 2.0;
                        let dy = y as f32 + 0.5 - size as f32 / 2.0;
                        if (dx * dx + dy * dy).sqrt() >= size as f32 * 0.30
                            || (x >= offset - 3
                                && x < offset + side + 3
                                && y >= offset - 3
                                && y < offset + side + 3)
                        {
                            continue;
                        }
                        let pixel = face.get_pixel(x, y).0;
                        assert!(
                            pixel.iter().all(|c| *c < 35),
                            "{variant} {size}px pictogram/profile colour at ({x},{y}): {pixel:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn catalog_variants_keep_their_own_pictogram_until_an_app_is_detected() {
        for variant in [
            "app-browser-ring",
            "app-game-ring",
            "app-voice-ring",
            "app-music-ring",
        ] {
            let image = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("res/animated-icons/audio")
                .join(variant)
                .join("rest-50.png");
            let image = image.to_str().unwrap();
            for size in [85, 126] {
                let face = catalog_face(&catalog_app_key(variant, image, false), size);
                let mut white = 0;
                for y in size / 4..size * 3 / 4 {
                    for x in size / 4..size * 3 / 4 {
                        if face.get_pixel(x, y).0.iter().all(|c| *c > 200) {
                            white += 1;
                        }
                    }
                }
                assert!(
                    white >= 8,
                    "{variant} {size}px lost its pictogram ({white})"
                );
            }
        }
    }

    #[test]
    fn personal_image_is_never_rewritten_by_app_logo_detection() {
        let image = "user-selected.png";
        for variant in ["app-browser-ring", "app-game-ring", "app-generic-ring"] {
            let key = catalog_app_key(variant, image, true);
            assert!(!should_clear_app_pictogram(&key, image));
        }
    }

    #[test]
    fn explicit_app_artwork_is_not_an_automatic_face() {
        let step = serde_json::from_value(serde_json::json!({
            "type": "app_volume", "target": "foreground", "hold_accelerate": true
        }))
        .unwrap();
        let mut key = crate::model::Key {
            steps: vec![step],
            ..Default::default()
        };
        assert!(crate::key_icons::progressive_app_face(&key));
        key.image = "user-selected.png".into();
        assert!(!crate::key_icons::progressive_app_face(&key));
        assert!(crate::key_icons::for_key(&key).is_none());
    }
    #[test]
    fn pictogram_removal_is_only_for_automatic_generic_ring_and_keeps_profile_background() {
        let step = serde_json::from_value(serde_json::json!({
            "type": "app_volume", "target": "foreground", "hold_accelerate": true
        }))
        .unwrap();
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons/audio");
        let mut key = crate::model::Key {
            steps: vec![step],
            background: true,
            color: [15, 50, 90],
            ..Default::default()
        };
        let ring = root.join("app-generic-ring/rest-50.png");
        assert!(should_clear_app_pictogram(&key, ring.to_str().unwrap()));
        for variant in [
            "app-browser-ring",
            "app-game-ring",
            "app-voice-ring",
            "app-music-ring",
            "app-generic-bar",
        ] {
            key.audio_icon = Some(crate::model::AudioIcon {
                variant: variant.into(),
                ..Default::default()
            });
            let face = root.join(variant).join("rest-50.png");
            assert!(!should_clear_app_pictogram(&key, face.to_str().unwrap()));
        }
        key.audio_icon = None;
        for size in [85, 126] {
            let mut image = RgbImage::from_pixel(size, size, Rgb([0, 0, 0]));
            clear_app_pictogram_on(&mut image, key.color);
            assert_eq!(image.get_pixel(size / 2, size / 2).0, key.color);
            assert_eq!(image.get_pixel(0, 0).0, [0, 0, 0]);
        }
    }
}

/// Petit vide noir autour du signe : il se détache de l'anneau au lieu de s'y mélanger.
fn clear_step_badge(image: &mut RgbImage) {
    let size = image.width();
    let side = (size / 5).max(15);
    let gap = (size / 18).max(2);
    let center = (
        (size - gap - side + side / 2) as f32,
        (gap + side / 2) as f32,
    );
    let radius = side as f32 / 2.0 + (size as f32 / 36.0).max(2.0);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        if (x as f32 - center.0).hypot(y as f32 - center.1) <= radius {
            *pixel = Rgb([0, 0, 0]);
        }
    }
}

fn draw_step_badge(image: &mut RgbImage, sign: char) {
    let size = image.width();
    let side = (size / 5).max(15);
    let left = size - side - (size / 18).max(2);
    let top = (size / 18).max(2);
    let center_x = left + side / 2;
    let center_y = top + side / 2;
    let stroke = (size / 48).max(2);
    for y in top..top + side {
        for x in left..left + side {
            let dx = x as i32 - center_x as i32;
            let dy = y as i32 - center_y as i32;
            let radius = side as i32 / 2;
            if dx * dx + dy * dy <= radius * radius {
                let white = dy.abs() <= stroke as i32 / 2 && dx.abs() <= side as i32 / 3
                    || sign == '+' && dx.abs() <= stroke as i32 / 2 && dy.abs() <= side as i32 / 3;
                image.put_pixel(
                    x,
                    y,
                    Rgb(if white { [255, 255, 255] } else { [20, 32, 54] }),
                );
            }
        }
    }
}

#[cfg(test)]
mod direction_badge_tests {
    use super::*;

    #[test]
    fn badges_are_directional_and_readable_at_both_device_sizes() {
        for (action, expected) in [("up", '+'), ("down", '−')] {
            let step =
                serde_json::from_value(serde_json::json!({"type":"app_volume", "action":action}))
                    .unwrap();
            assert_eq!(step_badge(&[step]), Some(expected));
            for size in [85, 126] {
                let mut image = RgbImage::new(size, size);
                draw_step_badge(&mut image, expected);
                let white = image
                    .pixels()
                    .filter(|pixel| pixel.0 == [255, 255, 255])
                    .count();
                assert!(white >= 10, "badge too small at {size}px");
            }
        }
        let step = serde_json::from_value(serde_json::json!({"type":"app_volume", "action":"set"}))
            .unwrap();
        assert_eq!(step_badge(&[step]), None);
    }
}

/// Exemple de widget pour la bibliothèque ; noir si la police de Windows manque.
pub fn widget_sample(widget: &str, size: u32) -> RgbImage {
    let mut image = RgbImage::new(size, size);
    if let Ok(font) = font() {
        draw_widget(&mut image, &crate::widgets::sample(widget), "", &font);
    }
    image
}
pub fn jpeg(k: &crate::model::Key, size: u32, font: &FontArc) -> Result<Vec<u8>> {
    jpeg_with_options(k, size, font, None, None)
}

fn jpeg_with_options(
    k: &crate::model::Key,
    size: u32,
    font: &FontArc,
    frame: Option<&image::DynamicImage>,
    flash: Option<bool>,
) -> Result<Vec<u8>> {
    jpeg_with_overlay_frame(k, size, font, frame, flash, None)
}

/// Le même JPEG orienté deck sert au transfert et à l'aperçu (rotation inverse).
pub fn jpeg_with_overlay(
    k: &crate::model::Key,
    size: u32,
    font: &FontArc,
    value: f32,
) -> Result<Vec<u8>> {
    let overlay = &k
        .anim
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Animation absente"))?
        .overlay;
    jpeg_with_overlay_frame(k, size, font, None, None, Some((overlay, value, 1.0)))
}

/// Rendu cadencé de la jauge ; p=0 produit exactement l'image de repos persistante.
pub fn jpeg_gauge(
    k: &crate::model::Key,
    size: u32,
    font: &FontArc,
    value: f32,
    p: f32,
) -> Result<Vec<u8>> {
    let overlay = &k
        .anim
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Animation absente"))?
        .overlay;
    let mut rendered = k.clone();
    if matches!(
        overlay.style,
        crate::key_anim::GaugeStyle::Ring | crate::key_anim::GaugeStyle::Arc
    ) && p > 0.0
    {
        rendered.icon_scale = (k.icon_scale as f32 * (1.0 - 0.4 * p.clamp(0.0, 1.0))).round() as u8;
    }
    jpeg_with_overlay_frame(&rendered, size, font, None, None, Some((overlay, value, p)))
}

fn jpeg_with_overlay_frame(
    k: &crate::model::Key,
    size: u32,
    font: &FontArc,
    frame: Option<&image::DynamicImage>,
    flash: Option<bool>,
    overlay: Option<(&crate::key_anim::ValueOverlay, f32, f32)>,
) -> Result<Vec<u8>> {
    anyhow::ensure!((32..=512).contains(&size), "Taille LCD invalide");
    let app_gauge = crate::key_icons::progressive_app_face(k);
    let title = k.title();
    let background = if k.background { k.color } else { [0, 0, 0] };
    let mut image = RgbImage::from_pixel(size, size, Rgb(background));
    let widget = crate::widgets::of(k).filter(|_| frame.is_none());
    if let Some(widget) = widget {
        draw_widget(&mut image, &crate::widgets::reading(widget), title, font);
    }
    let title = if widget.is_some() { "" } else { title };
    let brightness_bulb = if frame.is_none() && k.image.is_empty() && k.display_kind.is_none() {
        k.runtime_brightness
            .map(|level| k.runtime_level.unwrap_or(f32::from(level)))
    } else {
        None
    };
    // The catalog is only an automatic default, never a persisted user image.
    let default_image = if brightness_bulb.is_some() {
        None
    } else {
        crate::key_icons::animated_default(k)
            .and_then(|icon| icon.path(icon.rest(k.runtime_animated_on)))
            .or_else(|| {
                if !app_gauge || !k.image.is_empty() {
                    return None;
                }
                let root = crate::assets::animated::installed_root().ok()?;
                let icon = match k.audio_icon.as_ref().map(|icon| icon.variant.as_str()) {
                    Some("app-generic-bar") => "app-generic-bar",
                    _ => "app-generic-ring",
                };
                crate::assets::animated::volume_face_state(&root, icon, None, 50.0, None, true)
                    .map(|(rest, _)| rest)
            })
    };
    let curated = if k.image.is_empty()
        && k.display_kind.is_none()
        && !app_gauge
        && brightness_bulb.is_none()
        && default_image.is_none()
    {
        crate::key_icons::logical_for_key(k)
            .and_then(|logical| crate::base_icons::path(logical, crate::base_icons::style()))
    } else if k.image.is_empty() {
        k.display_kind.and_then(crate::key_icons::audio_symbol)
    } else {
        crate::base_icons::image_path(&k.image, crate::base_icons::style())
    };
    let source_path = curated
        .as_ref()
        .or(default_image.as_ref())
        .and_then(|path| path.to_str())
        .unwrap_or(&k.image);
    let gauge_icon = brightness_bulb
        .is_none()
        .then(|| volume_gauge_art(source_path))
        .flatten();
    let gauge_art = gauge_icon.is_some();
    let background = if gauge_art { [0, 0, 0] } else { background };
    if gauge_art {
        image = RgbImage::from_pixel(size, size, Rgb(background));
    }
    if let Some(level) = brightness_bulb {
        let bulb = draw_brightness_bulb_at(level, size);
        if k.icon_scale == 100 && !title.is_empty() {
            // Le pourcentage a sa place sous l'anneau, au lieu de passer dessus.
            let line = font
                .as_scaled(PxScale::from(size as f32 * k.title_size as f32 / 100.0))
                .height();
            let side = (size as f32 - line - 2.0).clamp(size as f32 * 0.6, size as f32) as u32;
            let resized =
                image::imageops::resize(&bulb, side, side, image::imageops::FilterType::Lanczos3);
            image = RgbImage::new(size, size);
            image::imageops::overlay(&mut image, &resized, (size as i64 - side as i64) / 2, 0);
        } else if k.icon_scale == 100 {
            image = bulb;
        } else {
            let side =
                ((size as f32 * k.icon_scale.clamp(20, 200) as f32 / 100.0).round() as u32).max(1);
            let resized =
                image::imageops::resize(&bulb, side, side, image::imageops::FilterType::Lanczos3);
            image::imageops::overlay(
                &mut image,
                &resized,
                (size as i64 - side as i64) / 2,
                (size as i64 - side as i64) / 2,
            );
        }
    } else if !source_path.is_empty() {
        if frame.is_none() {
            anyhow::ensure!(
                std::fs::metadata(source_path)?.len()
                    <= if source_path.to_ascii_lowercase().ends_with(".gif") {
                        20_000_000
                    } else {
                        8_000_000
                    },
                "Image supérieure à 8 Mo"
            );
        }
        let source = match frame {
            Some(frame) => frame.clone(),
            // Les jauges ont déjà la bonne taille : passer par 512 px les décalait d'un demi-pixel.
            None if gauge_art => image::load_from_memory(&std::fs::read(source_path)?)?,
            // Une couleur de tuile iOS se peint sur la grande image, pour des bords nets.
            None if k.icon_tile.is_some() => {
                crate::assets::decode_image(&std::fs::read(source_path)?, 512)
                    .with_context(|| format!("Image invalide pour {}", k.label))?
            }
            None => crate::assets::decode_at_most(&std::fs::read(source_path)?, 512)
                .with_context(|| format!("Image invalide pour {}", k.label))?,
        };
        // Une image fournie par un plugin ou un GIF arrive ici déjà prête.
        let source = match k.icon_tile.filter(|_| frame.is_none()) {
            Some(color) => {
                let mut tile = source.into_rgba8();
                crate::ios_tile::Painter::new(color)
                    .always_on(
                        source_path.ends_with("obs.png") || source_path.ends_with("steam.png"),
                    )
                    .paint(&mut tile);
                image::DynamicImage::ImageRgba8(tile)
            }
            None => source,
        };
        let icon = fill_square(&source, size).into_rgba8();
        // Automatic catalog icons are artwork, not a replacement for the user's LCD color.
        // Their black margin is cut out, so the pictogram sits directly on that color.
        // Animated catalog faces share that rule, and so do the frames played on a press.
        let catalogue = if gauge_art {
            false
        } else if k.image.is_empty() || curated.is_some() {
            !app_gauge
        } else {
            k.audio_icon.is_none()
                && crate::assets::animated::installed_root()
                    .is_ok_and(|root| std::path::Path::new(source_path).starts_with(root))
        };
        let scaled = if catalogue && k.background {
            let (center, side) = crate::key_icons::layout(size, k.icon_scale, !title.is_empty());
            let icon = crate::base_icons::cut_out(icon, crate::base_icons::style());
            let resized = image::imageops::resize(
                &icon,
                side.max(1),
                side.max(1),
                image::imageops::FilterType::Lanczos3,
            );
            let mut canvas = image::RgbaImage::new(size, size);
            image::imageops::overlay(
                &mut canvas,
                &resized,
                (center.0 - side as f32 / 2.0).round() as i64,
                (center.1 - side as f32 / 2.0).round() as i64,
            );
            canvas
        } else if k.icon_scale == 100 {
            icon
        } else {
            let side =
                ((size as f32 * k.icon_scale.clamp(20, 200) as f32 / 100.0).round() as u32).max(1);
            let resized =
                image::imageops::resize(&icon, side, side, image::imageops::FilterType::Lanczos3);
            let mut canvas = image::RgbaImage::new(size, size);
            image::imageops::overlay(
                &mut canvas,
                &resized,
                (size as i64 - side as i64) / 2,
                (size as i64 - side as i64) / 2,
            );
            canvas
        };
        for (target, source) in image.pixels_mut().zip(scaled.pixels()) {
            let alpha = source[3] as u32;
            for ch in 0..3 {
                target[ch] =
                    ((source[ch] as u32 * alpha + background[ch] as u32 * (255 - alpha) + 127)
                        / 255) as u8;
            }
        }
    }
    let has_artwork = !source_path.is_empty() || brightness_bulb.is_some();
    let has_icon = !has_artwork && !k.steps.is_empty() && !app_gauge && widget.is_none();
    if has_icon {
        if let Some(ico) = crate::key_icons::for_key(k) {
            // Icône par défaut IconPark (aucun visuel choisi) ; pastille seulement sur fond noir.
            let (center, side) = crate::key_icons::layout(size, k.icon_scale, !title.is_empty());
            crate::key_icons::draw(&mut image, ico, center, side, background == [0, 0, 0]);
        } else if k.icon_scale == 100 {
            crate::icons::draw(&mut image, crate::icons::kind(k));
        } else {
            let side =
                ((size as f32 * k.icon_scale.clamp(20, 200) as f32 / 100.0).round() as u32).max(32);
            let mut overlay = RgbImage::from_pixel(side, side, Rgb(background));
            crate::icons::draw(&mut overlay, crate::icons::kind(k));
            let x0 = (size as i64 - side as i64) / 2;
            let y0 = ((size as f32 * 0.29 - side as f32 * 0.29).round()) as i64;
            for y in 0..size {
                for x in 0..size {
                    let sx = x as i64 - x0;
                    let sy = y as i64 - y0;
                    if sx >= 0 && sy >= 0 && sx < side as i64 && sy < side as i64 {
                        let src = overlay.get_pixel(sx as u32, sy as u32);
                        if src.0 != background {
                            image.put_pixel(x, y, *src);
                        }
                    }
                }
            }
        }
    }
    // Erase catalog artwork only: the center of the gauge is dark even when
    // the rest of the key uses the profile background. Personal images are untouched.
    if should_clear_app_pictogram(k, source_path) {
        if background == [0, 0, 0] {
            clear_app_pictogram(&mut image);
        } else {
            clear_app_pictogram_on(&mut image, background);
        }
        clear_app_disk(&mut image, [0, 0, 0]);
    }
    // Les images du catalogue s'arrêtent à 0, 25, 50, 75 et 100 % : le niveau exact les complète.
    if let (Some(icon), Some(level)) = (&gauge_icon, k.runtime_level) {
        if exact_gauge_style() && k.icon_tile.is_none() {
            let art = size as f32 * k.icon_scale.clamp(20, 200) as f32 / 100.0;
            draw_volume_level(&mut image, icon.ends_with("-bar"), level, art);
        }
    }
    if let Some(icon) = &k.runtime_app_icon {
        draw_app_icon(&mut image, icon);
    }
    // Audio gauge faces are generated from the built-in catalog; unlike user images,
    // they may also carry a direction badge after their current frame is drawn.
    // An automatic gauge has no `audio_icon`: its direction stays visible too.
    let generated_audio = gauge_art
        || k.audio_icon.is_some()
            && crate::assets::animated::installed_root()
                .is_ok_and(|root| std::path::Path::new(&k.image).starts_with(root));
    if k.display_kind.is_none() && (k.image.is_empty() || generated_audio) {
        if let Some(sign) = key_step_badge(k) {
            if gauge_art || brightness_bulb.is_some() {
                clear_step_badge(&mut image);
            }
            draw_step_badge(&mut image, sign);
        }
    }
    if !title.is_empty() {
        let scaled = font.as_scaled(PxScale::from(size as f32 * k.title_size as f32 / 100.0));
        let lines = label_lines(
            title,
            &scaled,
            size as f32 - 12.0,
            if has_icon { 2 } else { 3 },
        );
        let height = scaled.height();
        let y0 = if has_icon {
            size as f32 * 0.59
        } else if !has_artwork {
            (size as f32 - height * lines.len() as f32) / 2.0
        } else {
            size as f32 - height * lines.len() as f32 - 4.0
        };
        if has_artwork && k.label_overlay {
            // Dégradé sous le titre, si demandé.
            let ramp = (height * 0.8).max(4.0);
            let start = (y0 - ramp).max(0.0);
            for y in (start as u32)..size {
                let t = ((y as f32 - start) / ramp).clamp(0.0, 1.0);
                let factor = 1.0 - 0.6 * t;
                for x in 0..size {
                    let pixel = image.get_pixel_mut(x, y);
                    for ch in &mut pixel.0 {
                        *ch = (*ch as f32 * factor) as u8;
                    }
                }
            }
        }
        let shadow = !source_path.is_empty() && k.label_overlay;
        for (line_idx, line) in lines.iter().enumerate() {
            let width: f32 = line
                .chars()
                .map(|c| scaled.h_advance(scaled.glyph_id(c)))
                .sum();
            let x_start = (size as f32 - width) / 2.0;
            let y = y0 + line_idx as f32 * height + scaled.ascent();
            // Ombre (1 px) puis texte blanc, seulement sur une image de fond.
            let passes: &[(f32, f32)] = if shadow {
                &[(1.0, 0.0), (0.0, 255.0)]
            } else {
                &[(0.0, 255.0)]
            };
            for &(offset, ink) in passes {
                let mut x = x_start + offset;
                for c in line.chars() {
                    let id = scaled.glyph_id(c);
                    let glyph =
                        id.with_scale_and_position(scaled.scale(), ab_glyph::point(x, y + offset));
                    if let Some(outline) = font.outline_glyph(glyph) {
                        let bounds = outline.px_bounds();
                        outline.draw(|gx, gy, coverage| {
                            let px = bounds.min.x as i32 + gx as i32;
                            let py = bounds.min.y as i32 + gy as i32;
                            if px >= 0 && py >= 0 && px < size as i32 && py < size as i32 {
                                let p = image.get_pixel_mut(px as u32, py as u32);
                                for channel in &mut p.0 {
                                    *channel =
                                        (*channel as f32 * (1.0 - coverage) + ink * coverage) as u8;
                                }
                            }
                        });
                    }
                    x += scaled.h_advance(id);
                }
            }
        }
    }
    if let Some(badge) = &k.runtime_badge {
        // Device pixels are composed here, before the transport rotation; preview uses this JPEG.
        let red = !matches!(badge.as_str(), "SCÈNE" | "×");
        let color = if red {
            Rgb([220, 40, 53])
        } else {
            Rgb([40, 146, 192])
        };
        let radius = (size / 13).max(4) as i32;
        let cx = size as i32 - radius - 6;
        let cy = radius + 6;
        for y in (cy - radius).max(0)..(cy + radius).min(size as i32) {
            for x in (cx - radius).max(0)..(cx + radius).min(size as i32) {
                if (x - cx).pow(2) + (y - cy).pow(2) <= radius.pow(2) {
                    image.put_pixel(x as u32, y as u32, color);
                }
            }
        }
        let text = if badge == "SCÈNE" {
            "SCENE"
        } else {
            badge.as_str()
        };
        let scaled = font.as_scaled(PxScale::from((size as f32 * 0.12).max(9.0)));
        let mut x = 6.0;
        let y = 5.0 + scaled.ascent();
        for c in text.chars() {
            let id = scaled.glyph_id(c);
            let glyph = id.with_scale_and_position(scaled.scale(), ab_glyph::point(x, y));
            if let Some(outline) = font.outline_glyph(glyph) {
                let bounds = outline.px_bounds();
                outline.draw(|gx, gy, coverage| {
                    let px = bounds.min.x as i32 + gx as i32;
                    let py = bounds.min.y as i32 + gy as i32;
                    if px >= 0 && py >= 0 && px < size as i32 && py < size as i32 {
                        let p = image.get_pixel_mut(px as u32, py as u32);
                        for ch in &mut p.0 {
                            *ch = (*ch as f32 * (1.0 - coverage) + 255.0 * coverage) as u8;
                        }
                    }
                });
            }
            x += scaled.h_advance(id);
        }
    }
    if let Some((settings, value, progress)) = overlay {
        draw_overlay_progress(&mut image, settings, value, progress);
        if matches!(
            settings.style,
            crate::key_anim::GaugeStyle::Ring | crate::key_anim::GaugeStyle::Arc
        ) && progress > 0.0
        {
            let text = format!("{}", (value.clamp(0.0, 1.0) * 100.0).round() as u8);
            let scaled = font.as_scaled(PxScale::from(size as f32 * 0.153));
            let width: f32 = text
                .chars()
                .map(|ch| scaled.h_advance(scaled.glyph_id(ch)))
                .sum();
            let mut cursor = (size as f32 - width) / 2.0;
            for ch in text.chars() {
                let id = scaled.glyph_id(ch);
                let glyph = id.with_scale_and_position(
                    scaled.scale(),
                    ab_glyph::point(cursor, size as f32 * 0.65 + scaled.ascent() / 2.0),
                );
                if let Some(outline) = font.outline_glyph(glyph) {
                    let bounds = outline.px_bounds();
                    outline.draw(|gx, gy, coverage| {
                        let x = bounds.min.x as i32 + gx as i32;
                        let y = bounds.min.y as i32 + gy as i32;
                        if x >= 0 && y >= 0 && x < size as i32 && y < size as i32 {
                            let pixel = image.get_pixel_mut(x as u32, y as u32);
                            for channel in &mut pixel.0 {
                                *channel = (*channel as f32 * (1.0 - coverage * progress)
                                    + 255.0 * coverage * progress)
                                    as u8;
                            }
                        }
                    });
                }
                cursor += scaled.h_advance(id);
            }
        }
    }
    if let Some(ok) = flash {
        let center = size as i32 / 2;
        let radius = size as i32 / 6;
        for y in -radius..=radius {
            for x in -radius..=radius {
                if x * x + y * y <= radius * radius {
                    image.put_pixel(
                        (center + x) as u32,
                        (center + y) as u32,
                        Rgb(if ok { [25, 165, 73] } else { [240, 142, 25] }),
                    );
                }
            }
        }
        let mark = if ok { '✓' } else { '!' };
        let scaled = font.as_scaled(PxScale::from(size as f32 * 0.28));
        let id = scaled.glyph_id(mark);
        let glyph = id.with_scale_and_position(
            scaled.scale(),
            ab_glyph::point(
                center as f32 - scaled.h_advance(id) / 2.0,
                center as f32 + scaled.ascent() / 2.0,
            ),
        );
        if let Some(outline) = font.outline_glyph(glyph) {
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, coverage| {
                let x = bounds.min.x as i32 + gx as i32;
                let y = bounds.min.y as i32 + gy as i32;
                if x >= 0 && y >= 0 && x < size as i32 && y < size as i32 {
                    let p = image.get_pixel_mut(x as u32, y as u32);
                    for c in &mut p.0 {
                        *c = (*c as f32 * (1.0 - coverage) + 255.0 * coverage) as u8;
                    }
                }
            });
        }
    }
    let image = image::imageops::rotate180(&image);
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        &image,
        size,
        size,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

fn brightness_bulb_assets() -> (&'static RgbImage, &'static RgbImage) {
    static ASSETS: std::sync::OnceLock<(RgbImage, RgbImage)> = std::sync::OnceLock::new();
    let (off, on) = ASSETS.get_or_init(|| {
        let on = image::load_from_memory(include_bytes!(
            "../res/animated-icons/lights/ampoule/rest-chaud-100.png"
        ))
        .expect("embedded rest-chaud-100.png must decode")
        .to_rgb8();
        // L'ampoule éteinte est la même, sans lumière. Le dessin « éteinte » du catalogue est
        // plus grand : le mélanger avec celui-ci montrait deux ampoules superposées.
        let mut off = on.clone();
        for pixel in off.pixels_mut() {
            let [r, g, b] = pixel.0.map(f32::from);
            let light = r.max(g).max(b);
            // 0 pour le contour blanc, 1 pour le verre coloré.
            let glass = ((light - r.min(g).min(b)) / light.max(1.0)).clamp(0.0, 1.0);
            let gray = light * (0.62 * (1.0 - glass) + 0.16 * glass);
            *pixel = Rgb([gray.round() as u8; 3]);
        }
        (off, on)
    });
    (off, on)
}

const BRIGHTNESS_BULB_CACHE_CAPACITY: usize = 4;
type BrightnessBulbCache = std::collections::HashMap<u32, std::sync::Arc<(RgbImage, RgbImage)>>;

fn brightness_bulb_cache() -> &'static std::sync::Mutex<BrightnessBulbCache> {
    static CACHE: OnceLock<std::sync::Mutex<BrightnessBulbCache>> = OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn brightness_bulb_assets_for_size(size: u32) -> std::sync::Arc<(RgbImage, RgbImage)> {
    let mut guard = brightness_bulb_cache()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    if let Some(entry) = guard.get(&size) {
        return std::sync::Arc::clone(entry);
    }
    let (off_src, on_src) = brightness_bulb_assets();
    let off = if off_src.width() == size && off_src.height() == size {
        off_src.clone()
    } else {
        image::imageops::resize(off_src, size, size, image::imageops::FilterType::Lanczos3)
    };
    let on = if on_src.width() == size && on_src.height() == size {
        on_src.clone()
    } else {
        image::imageops::resize(on_src, size, size, image::imageops::FilterType::Lanczos3)
    };
    let entry = std::sync::Arc::new((off, on));
    if guard.len() >= BRIGHTNESS_BULB_CACHE_CAPACITY {
        // Bounded even if callers request arbitrary sizes; keep the usual deck sizes
        // (85 and 126 px) ahead of incidental sizes when choosing a victim.
        if let Some(victim) = guard
            .keys()
            .copied()
            .filter(|&key| key != 85 && key != 126)
            .min()
            .or_else(|| guard.keys().copied().min())
        {
            guard.remove(&victim);
        }
    }
    guard.insert(size, std::sync::Arc::clone(&entry));
    entry
}

/// Le style iOS peint ses jauges sur une tuile colorée : ses images gardent leurs paliers.
pub(crate) fn exact_gauge_style() -> bool {
    crate::base_icons::style() != crate::model::IconStyle::Ios
}

/// Redessine l'anneau (ou la barre) d'une jauge de volume du catalogue au niveau exact.
/// `art` est la taille du dessin, centré sur la touche ; sa géométrie d'origine fait 85 px.
fn draw_volume_level(image: &mut RgbImage, bar: bool, level: f32, art: f32) {
    const BASE: [f32; 3] = [8.0, 8.0, 9.0];
    const TRACK: [f32; 3] = [44.0, 48.0, 56.0];
    let size = image.width();
    let unit = art / 85.0;
    let center = size as f32 / 2.0;
    let level = (level / 100.0).clamp(0.0, 1.0);
    let at = |x: f32, y: f32| (center + (x - 42.5) * unit, center + (y - 42.5) * unit);
    // Blanc d'habitude, gris quand le son est coupé : la couleur déjà dessinée fait foi.
    let probe = if bar { at(15.5, 71.2) } else { at(49.8, 8.3) };
    let fill = image
        .get_pixel_checked(probe.0 as u32, probe.1 as u32)
        .filter(|pixel| pixel.0.iter().any(|c| *c > 100))
        .map_or([247.0, 249.0, 251.0], |pixel| pixel.0.map(f32::from));
    let radius = 35.0 * unit;
    let half = 2.28 * unit;
    let sweep = level * std::f32::consts::TAU;
    let tip = (center + radius * sweep.sin(), center - radius * sweep.cos());
    let (left, top) = at(12.0, 67.65);
    let (length, thick) = (61.0 * unit, 7.07 * unit);
    // Distance signée à une barre arrondie de longueur `width`.
    let pill = |x: f32, y: f32, width: f32| {
        let r = thick / 2.0;
        let nearest = x.clamp(left + r, left + width - r);
        (x - nearest).hypot(y - top - r) - r
    };
    let coverage = |distance: f32| (0.5 - distance).clamp(0.0, 1.0);
    for (px, py, pixel) in image.enumerate_pixels_mut() {
        let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
        let (dx, dy) = (x - center, y - center);
        let (track, filled) = if bar {
            (pill(x, y, length), pill(x, y, (length * level).max(thick)))
        } else {
            let ring = (dx.hypot(dy) - radius).abs() - half;
            let angle = dx.atan2(-dy).rem_euclid(std::f32::consts::TAU);
            let arc = if level >= 0.999 || angle <= sweep {
                ring
            } else {
                // Bouts arrondis, au départ et à la pointe.
                (x - tip.0).hypot(y - tip.1).min(dx.hypot(dy + radius)) - half
            };
            (ring, arc)
        };
        if track > 1.5 {
            continue;
        }
        let filled = if level > 0.004 { coverage(filled) } else { 0.0 };
        let track = coverage(track);
        *pixel = Rgb(std::array::from_fn(|i| {
            let under = BASE[i] + (TRACK[i] - BASE[i]) * track;
            (under + (fill[i] - under) * filled).round() as u8
        }));
    }
}

/// Procedural bulb face driven by exact brightness (0..=100):
/// central bulb interpolated between the unlit and lit versions of the same drawing,
/// surrounded by a 0..360 deg clockwise amber progress ring starting at top.
#[cfg(test)]
pub(crate) fn draw_brightness_bulb_face(level: u8, size: u32) -> RgbImage {
    draw_brightness_bulb_at(f32::from(level), size)
}

/// Même face pour un niveau intermédiaire : la pointe de l'anneau avance de moins d'un pixel.
fn draw_brightness_bulb_at(level: f32, size: u32) -> RgbImage {
    let t = (level / 100.0).clamp(0.0, 1.0);
    let assets = brightness_bulb_assets_for_size(size);
    let (off, on) = (&assets.0, &assets.1);

    let s = size as f32;
    let center = s * 0.5;
    let bulb_radius = s * 0.31;
    let ring_radius = s * 0.405;
    let ring_half_thickness = (s * 0.068).max(4.0) * 0.5;
    let track = [38u8, 42, 48];
    let amber = [255u8, 190, 92];

    let mut img = RgbImage::from_pixel(size, size, Rgb([0, 0, 0]));
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let dx = x as f32 + 0.5 - center;
        let dy = y as f32 + 0.5 - center;
        let distance = (dx * dx + dy * dy).sqrt();
        if distance <= bulb_radius {
            let a = off.get_pixel(x, y).0;
            let b = on.get_pixel(x, y).0;
            *pixel = Rgb(std::array::from_fn(|i| {
                (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8
            }));
        } else {
            let ring = (ring_half_thickness + 0.5 - (distance - ring_radius).abs()).clamp(0.0, 1.0);
            if ring <= 0.0 {
                continue;
            }
            let turn = dx.atan2(-dy).rem_euclid(std::f32::consts::TAU);
            let ahead = (t * std::f32::consts::TAU - turn) * ring_radius;
            let filled = if t <= 0.0 {
                0.0
            } else if t >= 1.0 {
                1.0
            } else {
                (ahead + 0.5).clamp(0.0, 1.0)
            };
            *pixel = Rgb(std::array::from_fn(|i| {
                let color = track[i] as f32 + (amber[i] as f32 - track[i] as f32) * filled;
                (color * ring).round() as u8
            }));
        }
    }
    img
}

#[cfg(test)]
mod brightness_bulb_face_tests {
    use super::*;

    #[test]
    fn brightness_bulb_ring_and_center_luminance_grow_monotonically_at_both_sizes() {
        let amber = [255u8, 190, 92];
        let track = [38u8, 42, 48];
        for size in [85u32, 126] {
            let s = size as f32;
            let center = s * 0.5;
            let ring_radius = s * 0.405;
            let ring_half = (s * 0.068).max(4.0) * 0.5;
            let mut amber_counts = Vec::new();
            let mut center_lumas = Vec::new();
            for level in [0u8, 25, 50, 100] {
                let face = draw_brightness_bulb_face(level, size);
                assert_eq!((face.width(), face.height()), (size, size));
                let mut amber_count = 0usize;
                let mut track_count = 0usize;
                let mut luma = 0u64;
                for (x, y, pixel) in face.enumerate_pixels() {
                    let dx = x as f32 + 0.5 - center;
                    let dy = y as f32 + 0.5 - center;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist <= s * 0.20 {
                        luma += pixel.0[0] as u64 + pixel.0[1] as u64 + pixel.0[2] as u64;
                    } else if (dist - ring_radius).abs() <= ring_half {
                        if pixel.0 == amber {
                            amber_count += 1;
                        } else if pixel.0 == track {
                            track_count += 1;
                        }
                    }
                }
                if level == 0 {
                    assert_eq!(amber_count, 0, "0% should have no amber ring at {size}px");
                    assert!(
                        track_count > 0,
                        "0% should still draw dark track at {size}px"
                    );
                } else if level == 100 {
                    assert_eq!(track_count, 0, "100% should fill full ring at {size}px");
                    assert!(amber_count > 0);
                }
                if level == 25 {
                    let q1_x = (center + ring_radius * 0.707) as u32;
                    let q1_y = (center - ring_radius * 0.707) as u32;
                    let q4_x = (center - ring_radius * 0.707) as u32;
                    let q4_y = (center - ring_radius * 0.707) as u32;
                    assert_eq!(face.get_pixel(q1_x, q1_y).0, amber);
                    assert_eq!(face.get_pixel(q4_x, q4_y).0, track);
                }
                amber_counts.push(amber_count);
                center_lumas.push(luma);
            }
            assert!(
                amber_counts.windows(2).all(|w| w[0] < w[1]),
                "ring amber count not strictly monotonic at {size}px: {amber_counts:?}"
            );
            assert!(
                center_lumas.windows(2).all(|w| w[0] < w[1]),
                "center bulb luminance not strictly monotonic at {size}px: {center_lumas:?}"
            );
        }
    }

    #[test]
    fn ha_brightness_direction_badge_renders_top_right_on_bulb_face() {
        let font = font().unwrap();
        let mut key = crate::model::Key {
            plugin: Some(crate::model::PluginBinding {
                plugin: "com.novydeck.homeassistant".into(),
                action: "com.novydeck.homeassistant.brightness".into(),
                settings: serde_json::json!({"entity": "light.bureau", "direction": "up"}),
                state: 0,
            }),
            runtime_brightness: Some(50),
            ..Default::default()
        };
        assert_eq!(key_step_badge(&key), Some('+'));
        key.switch_direction_up = Some(false);
        assert_eq!(key_step_badge(&key), Some('−'));
        key.switch_direction_up = Some(true);
        assert_eq!(key_step_badge(&key), Some('+'));

        for size in [85u32, 126] {
            let side = (size / 5).max(15);
            let left = size - side - (size / 18).max(2);
            let top = (size / 18).max(2);
            let cx = left + side / 2;
            let cy = top + side / 2;

            key.switch_direction_up = Some(true);
            let plus_jpg = jpeg(&key, size, &font).unwrap();
            let plus =
                image::imageops::rotate180(&image::load_from_memory(&plus_jpg).unwrap().to_rgb8());

            key.switch_direction_up = Some(false);
            let minus_jpg = jpeg(&key, size, &font).unwrap();
            let minus =
                image::imageops::rotate180(&image::load_from_memory(&minus_jpg).unwrap().to_rgb8());

            for (label, face) in [("+", &plus), ("-", &minus)] {
                let mut bright = 0usize;
                for y in top..top + side {
                    for x in left..left + side {
                        let p = face.get_pixel(x, y).0;
                        if p[0] > 160 && p[1] > 160 && p[2] > 160 {
                            bright += 1;
                        }
                    }
                }
                assert!(
                    bright >= 6,
                    "missing top-right '{label}' badge at {size}px (bright={bright})"
                );
            }
            // The vertical arm of '+' is bright above/below center while '−' stays dark navy.
            let arm_offset = (side / 4).max(2);
            let plus_arm = plus.get_pixel(cx, cy - arm_offset).0;
            let minus_arm = minus.get_pixel(cx, cy - arm_offset).0;
            assert!(
                plus_arm[0] > minus_arm[0] + 80,
                "expected '+' vertical stroke brighter than '−' at {size}px: plus={plus_arm:?} minus={minus_arm:?}"
            );
        }
    }

    #[test]
    fn brightness_bulb_cache_is_bounded_for_arbitrary_sizes() {
        for size in 32u32..40 {
            let assets = brightness_bulb_assets_for_size(size);
            assert_eq!(assets.0.width(), size);
            let cache = brightness_bulb_cache()
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            assert!(cache.len() <= BRIGHTNESS_BULB_CACHE_CAPACITY);
        }
    }

    #[test]
    fn brightness_bulb_face_cached_renders_are_byte_identical() {
        for size in [85u32, 126] {
            for level in [0u8, 42, 100] {
                let first = draw_brightness_bulb_face(level, size);
                let second = draw_brightness_bulb_face(level, size);
                assert_eq!(
                    first.as_raw(),
                    second.as_raw(),
                    "successive renders must be byte-identical at {size}px level={level}"
                );
            }
        }
    }
}

/// Dessin pixel par pixel à la taille native ; pas d'allocations par pixel.
pub fn draw_overlay(img: &mut RgbImage, overlay: &crate::key_anim::ValueOverlay, value: f32) {
    draw_overlay_progress(img, overlay, value, 1.0);
}

fn draw_overlay_progress(
    img: &mut RgbImage,
    overlay: &crate::key_anim::ValueOverlay,
    value: f32,
    p: f32,
) {
    if matches!(
        overlay.style,
        crate::key_anim::GaugeStyle::Ring | crate::key_anim::GaugeStyle::Arc
    ) {
        if !value.is_finite() {
            return;
        }
        let s = img.width().min(img.height()) as f32;
        let p = p.clamp(0.0, 1.0);
        let center = s * 0.5;
        let radius = s * (0.5 - 0.06) - s * (0.047 + 0.023 * p) / 2.0;
        let thickness = s * (0.047 + 0.023 * p);
        let rest: [f32; 3] = [29.0, 76.0, 158.0];
        let accent: [f32; 3] = [47.0, 123.0, 255.0];
        let track_rest: [f32; 3] = [34.0, 37.0, 43.0];
        let track_active: [f32; 3] = [58.0, 62.0, 70.0];
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let distance = (dx * dx + dy * dy).sqrt();
            if (distance - radius).abs() > thickness / 2.0 {
                continue;
            }
            let angle = (dy.atan2(dx).to_degrees() - 135.0).rem_euclid(360.0);
            if angle > 270.0 {
                continue;
            }
            let filled = value.clamp(0.0, 1.0) > 0.004 && angle / 270.0 <= value.clamp(0.0, 1.0);
            let color = if filled {
                std::array::from_fn(|i| (rest[i] + (accent[i] - rest[i]) * p).round() as u8)
            } else {
                std::array::from_fn(|i| {
                    (track_rest[i] + (track_active[i] - track_rest[i]) * p).round() as u8
                })
            };
            *pixel = Rgb(color);
        }
        return;
    }
    if p <= 0.0 {
        return;
    }
    if !value.is_finite() {
        return;
    }
    let s = img.width().min(img.height()) as f32;
    let v = value.clamp(0.0, 1.0);
    let center = s * 0.5;
    let cy = match overlay.position {
        crate::key_anim::GaugePosition::Bottom => s * 0.82,
        crate::key_anim::GaugePosition::Center => center,
    };
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let xf = x as f32 + 0.5;
        let yf = y as f32 + 0.5;
        let progress = match overlay.style {
            crate::key_anim::GaugeStyle::Bar => {
                let left = s * 0.12;
                let right = s * 0.88;
                let half_height = (s * 0.05).max(2.5);
                if xf < left || xf > right || (yf - cy).abs() > half_height {
                    continue;
                }
                Some((xf - left) / (right - left))
            }
            crate::key_anim::GaugeStyle::Ring | crate::key_anim::GaugeStyle::Arc => {
                let dx = xf - center;
                let dy = yf - center;
                let radius = (dx * dx + dy * dy).sqrt();
                let thickness = (s * 0.07).max(3.0);
                if (radius - s * 0.32).abs() > thickness / 2.0 {
                    continue;
                }
                let angle = (dx.atan2(-dy) / std::f32::consts::TAU + 1.0) % 1.0;
                if overlay.style == crate::key_anim::GaugeStyle::Arc {
                    let arc = (angle + 0.375) % 1.0;
                    if arc > 0.75 {
                        continue;
                    }
                    Some(arc / 0.75)
                } else {
                    Some(angle)
                }
            }
        };
        if let Some(position) = progress {
            // La piste reste lisible sur images claires et sombres ; liseré et remplissage cyan.
            let base = pixel.0;
            let track = [
                ((base[0] as u16 * 45 + 10 * 55) / 100) as u8,
                ((base[1] as u16 * 45 + 10 * 55) / 100) as u8,
                ((base[2] as u16 * 45 + 10 * 55) / 100) as u8,
            ];
            *pixel = Rgb(if position <= v { [60, 220, 244] } else { track });
        }
    }
}

/// Remplit le carré de la touche. Une image en portrait est cadrée vers le haut (visages, sujets)
/// au lieu du centre, qui coupait le haut ; carré et paysage gardent le cadrage centré d'origine.
/// L'éditeur de recadrage reste disponible pour un cadrage précis.
fn fill_square(source: &image::DynamicImage, size: u32) -> image::DynamicImage {
    use image::GenericImageView;
    let (w, h) = source.dimensions();
    if w == 0 || h <= w {
        return source.resize_to_fill(size, size, image::imageops::FilterType::Lanczos3);
    }
    let scaled_h = ((h as f64 * size as f64 / w as f64).round() as u32).max(size);
    let resized = source.resize_exact(size, scaled_h, image::imageops::FilterType::Lanczos3);
    let top = ((scaled_h - size) as f32 * 0.2).round() as u32;
    resized.crop_imm(0, top, size, size)
}

/// Écart minimal entre deux images gardées d'un GIF, dont les durées vont par pas de 10 ms.
const MIN_FRAME_MS: u32 = 30;
/// Durée lue d'un GIF ; la suite n'est pas jouée.
pub(crate) const MAX_GIF_MS: u32 = 10_000;
/// The same canonical JPEG path is used for the still preview, D6 upload and animation.
pub struct AnimatedFrame {
    pub jpeg: Vec<u8>,
    pub delay: std::time::Duration,
}
pub fn animated(key: &crate::model::Key, size: u32, font: &FontArc) -> Result<Vec<AnimatedFrame>> {
    if !key.image.to_ascii_lowercase().ends_with(".gif") {
        return Ok(vec![]);
    }
    let bytes = std::fs::read(&key.image)?;
    anyhow::ensure!(bytes.len() <= 20_000_000, "GIF supérieur à 20 Mo");
    let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(bytes))?;
    let (width, height) = image::ImageDecoder::dimensions(&decoder);
    anyhow::ensure!(
        width <= 2048 && height <= 2048,
        "GIF trop grand : réimporter pour réduire à 256 px"
    );
    // Une image dure au moins 20 ms ; les très grands GIF gardent la limite de 150 images.
    let budget = 150 * 2048 * 2048 / (u64::from(width) * u64::from(height)).max(1);
    let most = budget.min(u64::from(MAX_GIF_MS / 20)) as usize;
    let mut frames: Vec<AnimatedFrame> = Vec::new();
    let mut elapsed = 0u32;
    let mut kept = 0u32;
    let held = |from: u32, to: u32| std::time::Duration::from_millis(u64::from(to - from));
    let mut painter = key.icon_tile.map(crate::ios_tile::Painter::new);
    for (index, frame) in decoder.into_frames().enumerate() {
        if elapsed >= MAX_GIF_MS {
            break;
        }
        let frame = frame?;
        anyhow::ensure!(index < most, "GIF supérieur à {most} images");
        let (num, den) = frame.delay().numer_denom_ms();
        let duration = num.checked_div(den).unwrap_or(100).max(20);
        let start = elapsed;
        elapsed = elapsed.saturating_add(duration);
        if frames.is_empty() || start - kept >= MIN_FRAME_MS {
            // L'image précédente tient aussi le temps de celles qui ont été passées.
            if let Some(last) = frames.last_mut() {
                last.delay = held(kept, start);
            }
            kept = start;
            let mut face = frame.into_buffer();
            if let Some(painter) = &mut painter {
                painter.paint(&mut face);
            }
            frames.push(AnimatedFrame {
                jpeg: jpeg_with_options(
                    key,
                    size,
                    font,
                    Some(&image::DynamicImage::ImageRgba8(face)),
                    None,
                )?,
                delay: std::time::Duration::ZERO,
            });
        }
    }
    if let Some(last) = frames.last_mut() {
        last.delay = held(kept, elapsed).max(held(0, MIN_FRAME_MS));
    }
    if frames.len() < 2 {
        frames.clear();
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pop_starts_small_overshoots_and_respects_both_image_sizes() {
        assert!((pop_scale(0.0) - 0.4).abs() < 0.001);
        assert!(pop_scale(0.5) > 1.1);
        assert!((pop_scale(1.0) - 1.0).abs() < 0.001);
        for size in [85, 126] {
            let face = RgbImage::from_pixel(size, size, Rgb([220, 180, 90]));
            let start = image::load_from_memory(&pop_frame(&face, 0.0).unwrap())
                .unwrap()
                .to_rgb8();
            assert_eq!(start.dimensions(), (size, size));
            assert!(start
                .get_pixel(0, 0)
                .0
                .iter()
                .all(|&component| component < 5));
            assert!(start.get_pixel(size / 2, size / 2).0[0] > 170);
            let end = image::load_from_memory(&pop_frame(&face, 1.0).unwrap())
                .unwrap()
                .to_rgb8();
            assert!(end.get_pixel(0, 0).0[0] > 170);
        }
    }
    use crate::model::{Key, Step};
    #[test]
    fn overlay_headless_sizes_and_progress() {
        for size in [60, 72, 85, 126] {
            for background in [[8, 12, 18], [230, 235, 240]] {
                for style in [
                    crate::key_anim::GaugeStyle::Bar,
                    crate::key_anim::GaugeStyle::Ring,
                    crate::key_anim::GaugeStyle::Arc,
                ] {
                    let mut previous = 0;
                    for (step, value) in [0.0, 0.5, 1.0].into_iter().enumerate() {
                        let mut image = RgbImage::from_pixel(size, size, Rgb(background));
                        draw_overlay(
                            &mut image,
                            &crate::key_anim::ValueOverlay {
                                style,
                                ..Default::default()
                            },
                            value,
                        );
                        let fill_color = match style {
                            crate::key_anim::GaugeStyle::Bar => [60, 220, 244],
                            crate::key_anim::GaugeStyle::Ring
                            | crate::key_anim::GaugeStyle::Arc => [47, 123, 255],
                        };
                        let filled = image
                            .pixels()
                            .filter(|pixel| **pixel == Rgb(fill_color))
                            .count();
                        assert!(filled >= previous, "{size} {style:?} {step}");
                        previous = filled;
                        let mut png = Vec::new();
                        image::DynamicImage::ImageRgb8(image.clone())
                            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
                            .unwrap();
                        assert_eq!(image::load_from_memory(&png).unwrap().into_rgb8(), image);
                    }
                    assert!(previous > 0);
                }
            }
        }
    }
    #[test]
    fn animated_gif_uses_the_canonical_jpeg_and_bounded_frames() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("two.gif");
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            encoder
                .set_repeat(image::codecs::gif::Repeat::Infinite)
                .unwrap();
            for color in [image::Rgba([255, 0, 0, 255]), image::Rgba([0, 255, 0, 255])] {
                encoder
                    .encode_frame(image::Frame::from_parts(
                        image::RgbaImage::from_pixel(16, 16, color),
                        0,
                        0,
                        image::Delay::from_numer_denom_ms(100, 1),
                    ))
                    .unwrap();
            }
        }
        std::fs::write(&path, &bytes).unwrap();
        let key = Key {
            image: path.to_string_lossy().into_owned(),
            icon_scale: 60,
            label: "GIF".into(),
            ..Key::default()
        };
        let frames = animated(&key, 126, &font().unwrap()).unwrap();
        assert_eq!(frames.len(), 2);
        assert_ne!(frames[0].jpeg, frames[1].jpeg);
        assert_eq!(frames[0].jpeg, jpeg(&key, 126, &font().unwrap()).unwrap());
        let imported = crate::assets::import_image(&bytes, dir.path(), "two").unwrap();
        assert_eq!(imported.extension().unwrap(), "gif");
        assert_eq!(std::fs::read(imported).unwrap(), bytes);
    }

    #[test]
    fn a_fast_gif_keeps_its_length_and_stays_fluid() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rapide.gif");
        // 200 images de 20 ms : 4 secondes, comme les icônes animées d'Elgato.
        let mut encoder =
            image::codecs::gif::GifEncoder::new(std::fs::File::create(&path).unwrap());
        for n in 0..200u8 {
            encoder
                .encode_frame(image::Frame::from_parts(
                    image::RgbaImage::from_pixel(16, 16, image::Rgba([n, 0, 0, 255])),
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(20, 1),
                ))
                .unwrap();
        }
        drop(encoder);
        let key = Key {
            image: path.to_string_lossy().into_owned(),
            ..Key::default()
        };
        let frames = animated(&key, 72, &font().unwrap()).unwrap();
        assert_eq!(frames.len(), 100, "25 images par seconde");
        let total: std::time::Duration = frames.iter().map(|frame| frame.delay).sum();
        assert_eq!(total.as_millis(), 4000);
    }
    #[test]
    fn icon_scale_preserves_legacy_pixels_and_changes_image_and_symbol() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("icon.png");
        let mut img = image::RgbaImage::from_pixel(32, 32, image::Rgba([255, 0, 0, 255]));
        img.put_pixel(0, 0, image::Rgba([0, 255, 0, 255]));
        img.save(&path).unwrap();
        let mut key = Key {
            image: path.to_string_lossy().into_owned(),
            ..Key::default()
        };
        let legacy: Key = serde_json::from_value(serde_json::to_value(&key).unwrap()).unwrap();
        assert_eq!(legacy.icon_scale, 100);
        let original = jpeg(&key, 126, &font().unwrap()).unwrap();
        assert_eq!(original, jpeg(&legacy, 126, &font().unwrap()).unwrap());
        key.icon_scale = 50;
        assert_ne!(original, jpeg(&key, 126, &font().unwrap()).unwrap());
        key.image.clear();
        key.steps = vec![Step::Delay { ms: 1 }];
        let small = jpeg(&key, 126, &font().unwrap()).unwrap();
        key.icon_scale = 100;
        assert_ne!(small, jpeg(&key, 126, &font().unwrap()).unwrap());
        key.icon_scale = 19;
        assert!(crate::model::Config::default().validate().is_ok());
    }

    #[test]
    fn plugin_effects_finish_on_exact_rest() {
        let font = font().unwrap();
        let key = crate::model::Key::default();
        let rest = for_plugin(&key, 126, &font, None, None).unwrap();
        for effect in [
            crate::key_anim::Effect::Confirm,
            crate::key_anim::Effect::Error,
        ] {
            assert_ne!(rest, plugin_effect_frame(&rest, effect, 1.0).unwrap());
            assert_eq!(rest, plugin_effect_frame(&rest, effect, 0.0).unwrap());
        }
    }

    #[test]
    fn plugin_image_flash_and_canonical_orientation() {
        let key = Key {
            label: "Plugin".into(),
            ..Key::default()
        };
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            16,
            16,
            image::Rgba([240, 20, 10, 255]),
        ))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
        let font = font().unwrap();
        let normal = for_plugin(&key, 126, &font, Some(&png), None).unwrap();
        assert_ne!(normal, for_device(&key, 126, &font).unwrap().0);
        let flash = for_plugin(&key, 126, &font, Some(&png), Some(true)).unwrap();
        assert_ne!(normal, flash);
        assert_ne!(
            flash,
            for_plugin(&key, 126, &font, Some(&png), Some(false)).unwrap()
        );
        let upright =
            image::imageops::rotate180(&image::load_from_memory(&normal).unwrap().into_rgb8());
        assert_eq!(upright.dimensions(), (126, 126));
    }

    #[test]
    fn automatic_names_leave_the_whole_key_to_a_centred_icon() {
        for preset in crate::catalog::presets() {
            if crate::key_icons::progressive_app_face(&preset.key) {
                continue; // Anneau de volume : le centre attend le logo de l'application.
            }
            let key = Key {
                color: [0, 0, 0],
                ..preset.key
            };
            assert_eq!(key.title(), "", "{}", key.label);
            let face = preview(&key, 126).unwrap();
            let unnamed = Key {
                label: String::new(),
                ..key.clone()
            };
            assert_eq!(face, preview(&unnamed, 126).unwrap(), "{}", key.label);
            let lit: Vec<_> = face
                .enumerate_pixels()
                .filter(|(_, _, p)| p.0.iter().any(|c| *c > 60))
                .map(|(x, y, _)| (x as f32, y as f32))
                .collect();
            let bounds = |axis: fn(&(f32, f32)) -> f32| {
                let values = lit.iter().map(axis);
                (
                    values.clone().fold(f32::MAX, f32::min),
                    values.fold(0.0, f32::max),
                )
            };
            let ((left, right), (top, bottom)) = (bounds(|p| p.0), bounds(|p| p.1));
            assert!(
                left > 1.0 && top > 1.0 && right < 124.0 && bottom < 124.0,
                "{} déborde : {left} {top} {right} {bottom}",
                key.label
            );
            assert!(
                (right - left).max(bottom - top) > 75.0,
                "{} trop petite : {left} {top} {right} {bottom}",
                key.label
            );
            assert!(
                ((left + right) / 2.0 - 62.5).abs() < 11.0
                    && ((top + bottom) / 2.0 - 62.5).abs() < 11.0,
                "{} décentrée : {left} {top} {right} {bottom}",
                key.label
            );
        }
    }

    #[test]
    fn written_titles_stay_and_automatic_names_can_be_shown() {
        let mut key = crate::catalog::action(4, "Bureau");
        let icon_only = preview(&key, 126).unwrap();
        let saved = serde_json::to_value(&key).unwrap();
        assert!(saved.get("show_label").is_none());
        key.show_label = Some(true);
        assert_ne!(icon_only, preview(&key, 126).unwrap());
        let restored: Key = serde_json::from_value(serde_json::to_value(&key).unwrap()).unwrap();
        assert_eq!(restored.title(), key.label);
        // Un titre personnel d'un ancien profil reste affiché, sauf demande contraire.
        key.show_label = None;
        key.label = "Ma playlist".into();
        assert_eq!(key.title(), "Ma playlist");
        assert_ne!(icon_only, preview(&key, 126).unwrap());
        key.show_label = Some(false);
        assert_eq!(icon_only, preview(&key, 126).unwrap());
    }

    #[test]
    fn title_size_changes_canonical_jpeg_and_legacy_keeps_normal() {
        let mut key = Key {
            label: "Titre D6".into(),
            ..Key::default()
        };
        let legacy = serde_json::to_value(&key).unwrap();
        assert!(legacy.get("title_size").is_none());
        let loaded: Key = serde_json::from_value(legacy).unwrap();
        assert_eq!(loaded.title_size, 14);
        let normal = jpeg(&key, 126, &font().unwrap()).unwrap();
        assert_eq!(normal, jpeg(&loaded, 126, &font().unwrap()).unwrap());
        key.title_size = 20;
        assert_ne!(normal, jpeg(&key, 126, &font().unwrap()).unwrap());
        assert_eq!(
            preview(&key, 126).unwrap(),
            image::imageops::rotate180(
                &image::load_from_memory(&jpeg(&key, 126, &font().unwrap()).unwrap())
                    .unwrap()
                    .into_rgb8()
            )
        );
    }

    #[test]
    fn label_overlay_can_be_disabled_without_removing_image_or_state_title() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cinema.png");
        image::RgbImage::from_pixel(126, 126, image::Rgb([180, 140, 90]))
            .save(&path)
            .unwrap();
        let mut key = Key {
            label: "Cinema OFF".into(),
            image: path.to_string_lossy().into_owned(),
            ..Key::default()
        };
        let legacy = serde_json::to_value(&key).unwrap();
        assert!(legacy.get("label_overlay").is_none());
        let restored: Key = serde_json::from_value(legacy.clone()).unwrap();
        assert_eq!(
            preview(&restored, 126).unwrap(),
            preview(&key, 126).unwrap()
        );
        let shaded = preview(&key, 126).unwrap();
        let mut opt_out = legacy;
        opt_out["label_overlay"] = serde_json::json!(false);
        key = serde_json::from_value(opt_out).unwrap();
        let plain = preview(&key, 126).unwrap();
        assert!(plain.get_pixel(4, 120)[0] > shaded.get_pixel(4, 120)[0] + 60);
        assert!(plain.pixels().any(|p| p[0] > 160), "custom image retained");
        assert_ne!(
            plain,
            preview(
                &Key {
                    label: String::new(),
                    ..key.clone()
                },
                126
            )
            .unwrap(),
            "text retained"
        );
        let saved = serde_json::to_value(&key).unwrap();
        assert_eq!(saved["label_overlay"], false);
        assert_eq!(
            serde_json::to_value(serde_json::from_value::<Key>(saved.clone()).unwrap()).unwrap()
                ["label_overlay"],
            false
        );
        assert_eq!(
            plain,
            image::imageops::rotate180(
                &image::load_from_memory(&for_device(&key, 126, &font().unwrap()).unwrap().0)
                    .unwrap()
                    .into_rgb8()
            )
        );
    }

    #[test]
    fn black_background_and_transparent_images_use_the_saved_background_choice() {
        let dir = tempfile::tempdir().unwrap();
        let mut key = Key {
            color: [160, 80, 40],
            background: false,
            ..Key::default()
        };
        let black = preview(&key, 126).unwrap();
        assert!(black.pixels().all(|p| p.0 == [0, 0, 0]));
        key.background = true;
        let colored = preview(&key, 126).unwrap();
        for (actual, expected) in colored.get_pixel(0, 0).0.into_iter().zip(key.color) {
            assert!(actual.abs_diff(expected) <= 3);
        }
        let image = dir.path().join("transparent.png");
        image::RgbaImage::from_pixel(32, 32, image::Rgba([240, 0, 0, 0]))
            .save(&image)
            .unwrap();
        key.image = image.to_string_lossy().into_owned();
        let colored = preview(&key, 126).unwrap();
        for (actual, expected) in colored.get_pixel(0, 0).0.into_iter().zip(key.color) {
            assert!(actual.abs_diff(expected) <= 3);
        }
        key.background = false;
        assert!(preview(&key, 126)
            .unwrap()
            .pixels()
            .all(|p| p.0 == [0, 0, 0]));
        image::RgbaImage::from_pixel(32, 32, image::Rgba([240, 50, 10, 128]))
            .save(&image)
            .unwrap();
        let blended = preview(&key, 126).unwrap();
        for (actual, expected) in blended.get_pixel(0, 0).0.into_iter().zip([120u8, 25, 5]) {
            assert!(actual.abs_diff(expected) <= 3);
        }
    }

    #[test]
    fn portrait_images_keep_their_top_and_label_band_keeps_the_image_visible() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("portrait.png");
        // 100x200 : 30 px rouges en haut, puis bleu. Un cadrage centré (y=50..150) perdait le rouge.
        let mut img = image::RgbImage::from_pixel(100, 200, image::Rgb([20, 40, 230]));
        for y in 0..30 {
            for x in 0..100 {
                img.put_pixel(x, y, image::Rgb([230, 20, 20]));
            }
        }
        img.save(&path).unwrap();
        let mut key = Key {
            image: path.to_string_lossy().into_owned(),
            ..Key::default()
        };
        let top = preview(&key, 126).unwrap();
        let p = top.get_pixel(63, 2).0;
        assert!(p[0] > 150 && p[2] < 100, "haut de l'image conservé : {p:?}");
        key.label = "Volume +".into();
        let labelled = preview(&key, 126).unwrap();
        // Sous le titre, le bleu reste perceptible (avant : assombri à 25 %).
        let below = labelled.get_pixel(3, 124).0;
        assert!(below[2] >= 80, "image visible sous le titre : {below:?}");
    }

    #[test]
    fn preview_is_the_exact_upright_device_jpeg_for_every_builtin_icon() {
        let font = font().unwrap();
        for size in [112, 126] {
            for kind in 0..=30 {
                let key = Key {
                    label: "Page précédente".into(),
                    color: [63, 103, 181],
                    steps: vec![Step::Delay { ms: 1 }],
                    display_kind: Some(kind),
                    ..Key::default()
                };
                let (bytes, warning) = for_device(&key, size, &font).unwrap();
                assert!(warning.is_none());
                let actual = image::load_from_memory(&bytes).unwrap().into_rgb8();
                assert_eq!(
                    preview(&key, size).unwrap(),
                    image::imageops::rotate180(&actual)
                );
            }
        }
    }

    #[test]
    fn labels_wrap_at_words_and_truncate_long_titles_with_an_ellipsis() {
        let font = font().unwrap();
        let scaled = font.as_scaled(PxScale::from(126.0 * 0.14));
        let lines = label_lines("Page précédente", &scaled, 114.0, 2);
        assert_eq!(lines.join(" "), "Page précédente");
        assert!(lines.len() <= 2);
        let lines = label_lines("Exemple macro", &scaled, 114.0, 2);
        assert_eq!(lines.join(" "), "Exemple macro");
        let lines = label_lines(
            "Une automatisation avec beaucoup de mots à lire",
            &scaled,
            114.0,
            2,
        );
        assert_eq!(lines.len(), 2);
        assert!(lines.last().unwrap().ends_with('…'));
        for line in lines {
            let width: f32 = line
                .chars()
                .map(|c| scaled.h_advance(scaled.glyph_id(c)))
                .sum();
            assert!(width <= 114.0);
        }
    }
}

#[cfg(test)]
mod merged_face_tests {
    use super::*;
    use crate::model::{Key, Step};
    #[test]
    fn plugin_pixels_override_builtin_face_but_preserve_native_badge() {
        let font = font().unwrap();
        let key = Key {
            label: "Studio".into(),
            steps: vec![Step::Delay { ms: 1 }],
            runtime_badge: Some("REC".into()),
            ..Key::default()
        };
        let plain = for_device(&key, 126, &font).unwrap().0;
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(RgbImage::from_pixel(32, 32, Rgb([30, 210, 60])))
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let face = for_plugin(&key, 126, &font, Some(&png), None).unwrap();
        assert_ne!(plain, face);
        let without_badge = for_plugin(
            &Key {
                runtime_badge: None,
                ..key
            },
            126,
            &font,
            Some(&png),
            None,
        )
        .unwrap();
        assert_ne!(face, without_badge);
        let image = image::load_from_memory(&face).unwrap().to_rgb8();
        let center = image.get_pixel(63, 63).0;
        assert!(center[1] > center[0] && center[1] > center[2]);
    }
}

#[cfg(test)]
#[path = "key_render_faces_tests.rs"]
mod faces_tests;
