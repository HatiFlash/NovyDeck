//! Faces vues sur un vrai FIFINE D6 : volume d'application et luminosité Home Assistant.
use super::*;

const SIZES: [u32; 2] = [85, 126];

fn upright(jpeg: &[u8]) -> RgbImage {
    image::imageops::rotate180(&image::load_from_memory(jpeg).unwrap().to_rgb8())
}
fn save(name: &str, face: &RgbImage) {
    if let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT") {
        let _ = face.save(std::path::Path::new(&dir).join(format!("face-{name}.png")));
    }
}
fn audio(file: &str) -> String {
    crate::assets::animated::installed_root()
        .unwrap()
        .join("audio/app-generic-ring")
        .join(file)
        .to_string_lossy()
        .into_owned()
}
/// La touche du modèle « Volume application » : fond vert enregistré, logo détecté.
fn app_volume(image: &str) -> crate::model::Key {
    let mut key: crate::model::Key = serde_json::from_value(serde_json::json!({
        "label": "", "color": [76, 166, 137], "background": true, "image": image, "repeat": 1,
        "steps": [{"type": "app_volume", "target": "foreground", "action": "up",
            "step": 1, "level": 0, "include_children": true, "hold_accelerate": true}]
    }))
    .unwrap();
    key.runtime_app_icon = Some(std::sync::Arc::new(image::RgbaImage::from_pixel(
        64,
        64,
        image::Rgba([230, 70, 40, 255]),
    )));
    key
}
fn brightness(level: u8, label: &str) -> crate::model::Key {
    crate::model::Key {
        label: label.into(),
        plugin: Some(crate::model::PluginBinding {
            plugin: "com.novydeck.homeassistant".into(),
            action: "com.novydeck.homeassistant.brightness".into(),
            settings: serde_json::json!({"entity": "light.bureau", "direction": "up"}),
            state: 0,
        }),
        runtime_brightness: Some(level),
        ..Default::default()
    }
}
fn dark(pixel: &Rgb<u8>) -> bool {
    pixel.0.iter().all(|c| *c < 45)
}

/// Avant la première lecture du volume, au repos et pendant l'animation : le fond reste noir.
#[test]
fn app_volume_never_flashes_its_saved_colour() {
    let font = font().unwrap();
    for size in SIZES {
        let mut faces = vec![(
            "attente".to_string(),
            jpeg(&app_volume(""), size, &font).unwrap(),
        )];
        faces.push((
            "repos".into(),
            jpeg(&app_volume(&audio("rest-50.png")), size, &font).unwrap(),
        ));
        let clip = animated(&app_volume(&audio("raise.gif")), size, &font).unwrap();
        assert!(clip.len() > 2);
        faces.extend(
            clip.into_iter()
                .enumerate()
                .map(|(i, frame)| (format!("appui{i:02}"), frame.jpeg)),
        );
        for (name, jpeg) in faces {
            let face = upright(&jpeg);
            save(&format!("volume-{size}-{name}"), &face);
            for (x, y) in [(1, 1), (size - 2, size - 2), (1, size - 2), (size / 2, 1)] {
                assert!(
                    dark(face.get_pixel(x, y)),
                    "{name} {size}px : fond coloré en ({x},{y}) {:?}",
                    face.get_pixel(x, y)
                );
            }
            // Le logo est seul au centre : aucun pictogramme ne dépasse derrière lui.
            let (side, offset) = app_icon_box(size);
            for y in 0..size {
                for x in 0..size {
                    let (dx, dy) = (
                        x as f32 + 0.5 - size as f32 / 2.0,
                        y as f32 + 0.5 - size as f32 / 2.0,
                    );
                    let logo = x + 3 >= offset
                        && x < offset + side + 3
                        && y + 3 >= offset
                        && y < offset + side + 3;
                    if !logo && dx.hypot(dy) < size as f32 * 0.31 {
                        assert!(
                            dark(face.get_pixel(x, y)),
                            "{name} {size}px : pictogramme derrière le logo en ({x},{y})"
                        );
                    }
                }
            }
            // Le sens + reste affiché dans tous les états.
            let badge = (size / 5).max(15);
            let bright = (size - badge - 5..size - 2)
                .flat_map(|x| (2..badge + 4).map(move |y| (x, y)))
                .filter(|&(x, y)| face.get_pixel(x, y).0.iter().all(|c| *c > 200))
                .count();
            assert!(bright >= 8, "{name} {size}px : badge + absent");
        }
    }
}

/// Une seule ampoule à toutes les intensités : son dessin ne change que de lumière.
#[test]
fn brightness_shows_a_single_bulb_at_every_level() {
    for size in SIZES {
        let full = draw_brightness_bulb_face(100, size);
        for level in [0u8, 10, 25, 47, 80, 100] {
            let face = draw_brightness_bulb_face(level, size);
            save(&format!("ampoule-{size}-{level:03}"), &face);
            let center = size as f32 / 2.0;
            for (x, y, pixel) in face.enumerate_pixels() {
                let radius = (x as f32 + 0.5 - center).hypot(y as f32 + 0.5 - center);
                if radius <= size as f32 * 0.30 && full.get_pixel(x, y).0.iter().all(|c| *c < 20) {
                    assert!(
                        dark(pixel),
                        "{level} % {size}px : deuxième ampoule en ({x},{y}) {pixel:?}"
                    );
                }
            }
        }
    }
}

/// Le pourcentage a sa propre place sous l'anneau.
#[test]
fn brightness_percentage_never_covers_the_ring() {
    let font = font().unwrap();
    for size in SIZES {
        let with = upright(&jpeg(&brightness(47, "47 %"), size, &font).unwrap());
        save(&format!("lumiere-{size}-047"), &with);
        let line = font
            .as_scaled(PxScale::from(size as f32 * 0.15))
            .height()
            .floor() as u32;
        let mut text = 0;
        for y in size - line..size {
            for x in 0..size {
                let [r, g, b] = with.get_pixel(x, y).0;
                assert!(
                    !(r > 120 && r > b.saturating_add(60)),
                    "{size}px : anneau sous le texte en ({x},{y})"
                );
                text += usize::from(r > 130 && g > 130 && b > 130);
            }
        }
        assert!(text > 10, "{size}px : pourcentage absent");
    }
}

/// Entre deux images du catalogue (25 et 50 %), l'anneau et la barre montrent le niveau exact.
#[test]
fn volume_gauges_show_every_level_and_keep_the_catalogue_look() {
    let font = font().unwrap();
    let face = |variant: &str, stop: &str, level: Option<f32>, size: u32| {
        let mut key = app_volume("");
        key.runtime_app_icon = None;
        key.switch_direction_up = None;
        key.steps = vec![serde_json::from_value(serde_json::json!({
            "type": "app_volume", "target": "foreground", "action": "set", "level": 50
        }))
        .unwrap()];
        key.audio_icon = Some(crate::model::AudioIcon {
            variant: variant.into(),
            ..Default::default()
        });
        key.image = crate::assets::animated::installed_root()
            .unwrap()
            .join("audio")
            .join(variant)
            .join(format!("rest-{stop}.png"))
            .to_string_lossy()
            .into_owned();
        key.runtime_level = level;
        upright(&jpeg(&key, size, &font).unwrap())
    };
    let lit = |image: &RgbImage| {
        image
            .pixels()
            .map(|p| u64::from(p.0[1].saturating_sub(60)))
            .sum::<u64>()
    };
    for size in SIZES {
        for variant in ["app-generic-ring", "app-generic-bar"] {
            // Aux paliers, le dessin exact se confond avec celui du catalogue.
            for (stop, level) in [
                ("0", 0.0),
                ("25", 25.0),
                ("50", 50.0),
                ("100", 100.0),
                ("muet", 50.0),
            ] {
                let catalogue = face(variant, stop, None, size);
                let exact = face(variant, stop, Some(level), size);
                // Seul le lissage des bords diffère ; à 126 px, l'agrandissement du dessin de
                // 85 px les adoucit davantage. Un anneau décalé d'un pixel donnerait 240.
                let edge = if size == 85 { 70 } else { 110 };
                let worst = catalogue
                    .pixels()
                    .zip(exact.pixels())
                    .map(|(a, b)| a.0[1].abs_diff(b.0[1]))
                    .max()
                    .unwrap();
                assert!(worst < edge, "{variant} {stop} {size}px : écart {worst}");
            }
            // Chaque pourcentage ajoute de la lumière.
            let mut previous = lit(&face(variant, "50", Some(38.0), size));
            for level in 39..=62 {
                let image = face(variant, "50", Some(level as f32), size);
                if level % 6 == 0 {
                    save(&format!("exact-{variant}-{size}-{level}"), &image);
                }
                let now = lit(&image);
                assert!(now > previous, "{variant} {size}px figé à {level} %");
                previous = now;
            }
        }
    }
}

/// Lampe : un demi-point de pourcentage déplace déjà la pointe de l'anneau.
#[test]
fn brightness_ring_moves_between_whole_percents() {
    for size in SIZES {
        let mut previous = draw_brightness_bulb_at(40.0, size);
        for half in 81..=100 {
            let next = draw_brightness_bulb_at(half as f32 / 2.0, size);
            assert_ne!(previous, next, "{size}px figé à {} %", half as f32 / 2.0);
            previous = next;
        }
    }
}

/// Un widget occupe toute la touche : aucun pictogramme, aucun fond coloré par-dessus.
#[test]
fn a_widget_key_shows_only_its_widget() {
    let font = font().unwrap();
    for (n, widget) in crate::widgets::KINDS.into_iter().enumerate() {
        let key = crate::catalog::library_action(crate::automation::FIRST_WIDGET + n, "Bureau");
        let shown = image::load_from_memory(&jpeg(&key, 96, &font).unwrap())
            .unwrap()
            .into_rgb8();
        // L'image part vers le deck tête en bas.
        let shown = image::imageops::rotate180(&shown);
        let expected = widget_sample(widget, 96);
        save(&format!("widget-{widget}"), &shown);
        let far = shown
            .pixels()
            .zip(expected.pixels())
            .filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 70))
            .count();
        assert!(far < 60, "{widget} : {far} pixels étrangers");
    }
}
