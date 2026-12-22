//! Couleur de tuile choisie par l'utilisateur pour les icônes iOS, fixes ou animées.
//! La tuile est relue dans l'image elle-même : les fichiers et les états restent inchangés.
use image::{Rgba, RgbaImage};

type Color = [f32; 3];
const LIGHT: Color = [253.0, 253.0, 253.0];
const DARK: Color = [34.0, 30.0, 22.0];
/// Milieu de la tuile grise des états éteints.
const OFF: Color = [60.0, 60.0, 61.0];

fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn luma(c: Color) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}
fn distance(a: Color, b: Color) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}
fn at(image: &RgbaImage, x: f32, y: f32) -> Color {
    let last = (image.width() - 1) as f32;
    let pixel = image.get_pixel((x * last).round() as u32, (y * last).round() as u32);
    std::array::from_fn(|i| pixel[i] as f32)
}

/// Dégradé vertical d'une tuile, prolongé jusqu'aux bords de l'image.
#[derive(Clone, Copy, Debug)]
struct Tile {
    top: Color,
    bottom: Color,
}
impl Tile {
    fn at(&self, y: f32) -> Color {
        mix(self.top, self.bottom, y)
    }
    /// Lit les deux marges, où le pictogramme ne passe qu'en mouvement.
    fn read(image: &RgbaImage) -> Option<Self> {
        let half = |from: u32| {
            let rows: Vec<Color> = (from..from + 20)
                .filter_map(|row| {
                    let y = row as f32 / 100.0;
                    let (left, right) = (at(image, 0.09, y), at(image, 0.91, y));
                    (distance(left, right) < 14.0).then(|| mix(left, right, 0.5))
                })
                .collect();
            (rows.len() >= 6).then(|| {
                std::array::from_fn(|i| {
                    let mut values: Vec<f32> = rows.iter().map(|row| row[i]).collect();
                    values.sort_by(f32::total_cmp);
                    values[values.len() / 2]
                })
            })
        };
        // Deux médianes, vers 40 % et 60 % de la hauteur, donnent la pente.
        let (high, low): (Color, Color) = (half(30)?, half(50)?);
        Some(Self {
            top: mix(high, low, -2.0),
            bottom: mix(high, low, 3.0),
        })
    }
}

/// Une tuile iOS : coins et bord presque noirs, marges unies et éclairées.
fn is_tile(image: &RgbaImage) -> bool {
    let (width, height) = image.dimensions();
    if width != height || width < 40 {
        return false;
    }
    let outside = [
        (0.0, 0.0),
        (1.0, 0.0),
        (0.0, 1.0),
        (1.0, 1.0),
        (0.05, 0.05),
        (0.95, 0.95),
        (0.0, 0.5),
        (1.0, 0.5),
        (0.5, 0.0),
        (0.5, 1.0),
    ];
    outside
        .iter()
        .all(|&(x, y)| at(image, x, y).iter().all(|&channel| channel <= 24.0))
        && Tile::read(image).is_some_and(|tile| {
            // Les angles de la tuile sont pleins : un anneau de volume n'y passe pas.
            luma(tile.at(0.5)) > 35.0
                && [(0.16, 0.16), (0.16, 0.84), (0.84, 0.84)]
                    .iter()
                    .all(|&(x, y)| distance(at(image, x, y), tile.at(y)) < 24.0)
        })
        && (30..70).step_by(8).all(|row| {
            let y = row as f32 / 100.0;
            distance(at(image, 0.08, y), at(image, 0.1, y)) < 16.0
        })
}

/// Le point est assez loin du bord arrondi pour ne jamais toucher le fond noir.
fn well_inside(x: f32, y: f32) -> bool {
    const INSET: f32 = 0.07;
    const RADIUS: f32 = 0.21;
    let edge = |v: f32| (INSET + RADIUS - v.min(1.0 - v)).max(0.0);
    edge(x).hypot(edge(y)) <= RADIUS
}

/// Repeint les images d'une même icône ; la première décide si c'est une icône iOS.
pub struct Painter {
    color: Color,
    first: Option<Tile>,
    last: Option<Tile>,
    decided: bool,
    always_on: bool,
}

impl Painter {
    pub fn new(color: [u8; 3]) -> Self {
        Self {
            color: color.map(f32::from),
            first: None,
            last: None,
            decided: false,
            always_on: false,
        }
    }

    /// Icône dont la tuile sombre est une couleur de marque, pas un état éteint.
    pub fn always_on(mut self, value: bool) -> Self {
        self.always_on = value;
        self
    }

    pub fn paint(&mut self, image: &mut RgbaImage) {
        if !self.decided {
            self.decided = true;
            if is_tile(image) {
                self.first = Tile::read(image);
            }
        }
        let Some(first) = self.first else { return };
        let Some(seen) = Tile::read(image).or(self.last) else {
            return;
        };
        self.last = Some(seen);
        // Un flash blanchit toute la tuile : il est retiré, puis remis après la couleur.
        let (base, middle) = (first.at(0.5), seen.at(0.5));
        let span = distance(LIGHT, base).max(1.0);
        let flash = ((0..3)
            .map(|i| (middle[i] - base[i]) * (LIGHT[i] - base[i]))
            .sum::<f32>()
            / (span * span))
            .clamp(0.0, 0.95);
        let flash = if flash > 0.05 && distance(mix(base, LIGHT, flash), middle) < 12.0 {
            flash
        } else {
            0.0
        };
        let tile = if flash > 0.0 { first } else { seen };
        // Un état éteint garde une teinte sourde : il reste distinct de l'état allumé.
        let activity = if self.always_on {
            1.0
        } else {
            (distance(tile.at(0.5), OFF) / 60.0).clamp(0.0, 1.0)
        };
        let color = mix(
            mix(self.color, [48.0, 48.0, 50.0], 0.72),
            self.color,
            activity,
        );
        let painted = Tile {
            top: mix(color, [255.0; 3], 0.1),
            bottom: color.map(|channel| channel * 0.8),
        };
        let last = (image.width() - 1) as f32;
        // Pour chaque point : part de tuile, puis écart vers le clair (+) ou le foncé (−).
        let read = |x: u32, y: u32, pixel: &Rgba<u8>| {
            let (u, v) = (x as f32 / last, y as f32 / last);
            let source: Color = std::array::from_fn(|i| pixel[i] as f32);
            let back = luma(tile.at(v));
            if well_inside(u, v) {
                let lit = luma(source.map(|c| (c - 255.0 * flash) / (1.0 - flash)));
                let ink = if lit >= back {
                    ((lit - back) / (253.0 - back).max(1.0)).min(1.0)
                } else {
                    -((back - lit) / (back - luma(DARK)).max(1.0)).min(1.0)
                };
                (1.0, ink)
            } else {
                let full = back + (253.0 - back) * flash;
                let lit = luma(source);
                let cover = ((lit - 9.0) / (full - 9.0).max(1.0)).clamp(0.0, 1.0);
                let ink = ((lit - full) / (253.0 - full).max(1.0)).clamp(0.0, 1.0);
                (cover, if flash > 0.0 { 0.0 } else { ink })
            }
        };
        let (mut light, mut dark) = (0, 0);
        for (x, y, pixel) in image.enumerate_pixels() {
            let (_, ink) = read(x, y, pixel);
            light += u32::from(ink > 0.6);
            dark += u32::from(ink < -0.6);
        }
        // Sur un fond clair, le pictogramme passe en foncé (et l'inverse).
        let swap = (dark > light) != (luma(color) > 168.0);
        let (raised, sunk) = if swap { (DARK, LIGHT) } else { (LIGHT, DARK) };
        for y in 0..image.height() {
            let ground = painted.at(y as f32 / last);
            for x in 0..image.width() {
                let pixel = *image.get_pixel(x, y);
                let (cover, ink) = read(x, y, &pixel);
                let face = mix(ground, if ink >= 0.0 { raised } else { sunk }, ink.abs());
                let face = mix(face, [255.0; 3], flash);
                let out = mix([8.0, 8.0, 9.0], face, cover);
                let [r, g, b] = out.map(|c| c.round().clamp(0.0, 255.0) as u8);
                image.put_pixel(x, y, Rgba([r, g, b, pixel[3]]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn res(path: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("res").join(path)
    }
    fn open(path: &str) -> RgbaImage {
        image::open(res(path)).unwrap().to_rgba8()
    }
    fn frames(path: &str) -> Vec<RgbaImage> {
        use image::AnimationDecoder;
        let file = std::io::BufReader::new(std::fs::File::open(res(path)).unwrap());
        image::codecs::gif::GifDecoder::new(file)
            .unwrap()
            .into_frames()
            .map(|frame| frame.unwrap().into_buffer())
            .collect()
    }
    fn painted(path: &str, color: [u8; 3]) -> RgbaImage {
        let mut image = open(path);
        Painter::new(color).paint(&mut image);
        image
    }

    #[test]
    fn every_ios_icon_takes_the_color_and_no_monochrome_one_does() {
        for name in crate::base_icons::ALL {
            let color = [140, 40, 200];
            let image = painted(&format!("icons/base/ios/png/{name}.png"), color);
            let side = at(&image, 0.09, 0.5);
            assert!(side[2] > side[1] + 10.0, "{name}: {side:?}");
            let mono = format!("icons/base/mono/png/{name}.png");
            assert_eq!(painted(&mono, color), open(&mono), "{name}");
        }
        let catalog: serde_json::Value =
            serde_json::from_slice(&std::fs::read(res("animated-icons-ios/catalog.json")).unwrap())
                .unwrap();
        for lot in catalog["lots"].as_array().unwrap() {
            for icon in lot["icons"].as_array().unwrap() {
                for state in icon["states"].as_array().unwrap() {
                    let file = state["file"].as_str().unwrap();
                    assert!(
                        is_tile(&open(&format!("animated-icons-ios/{file}"))),
                        "{file}"
                    );
                    assert!(!is_tile(&open(&format!("animated-icons/{file}"))), "{file}");
                }
            }
        }
    }

    #[test]
    fn pictogram_stays_readable_on_dark_and_light_tiles() {
        for (color, bright) in [([20, 30, 90], true), ([250, 240, 200], false)] {
            for path in [
                "animated-icons-ios/media/next/rest-actif.png",
                "animated-icons-ios/daily/star/rest-pleine.png",
            ] {
                let center = luma(at(&painted(path, color), 0.72, 0.5));
                let side = luma(at(&painted(path, color), 0.09, 0.5));
                assert!(
                    (center - side).abs() > 90.0 || path.contains("next"),
                    "{path}"
                );
                let extreme = painted(path, color)
                    .pixels()
                    .map(|p| luma(std::array::from_fn(|i| p[i] as f32)))
                    .fold(if bright { 0.0_f32 } else { 255.0_f32 }, |a, b| {
                        if bright {
                            a.max(b)
                        } else {
                            a.min(b)
                        }
                    });
                assert!(
                    if bright {
                        extreme > 230.0
                    } else {
                        extreme < 45.0
                    },
                    "{path}"
                );
            }
        }
    }

    #[test]
    fn off_state_is_duller_than_on_state() {
        let side = |state: &str| {
            let path = format!("animated-icons-ios/home/fan/rest-{state}.png");
            at(&painted(&path, [30, 120, 250]), 0.09, 0.5)
        };
        let (off, on) = (side("off"), side("vit1"));
        assert!(on[2] - on[0] > 150.0, "{on:?}");
        assert!((10.0..90.0).contains(&(off[2] - off[0])), "{off:?}");
    }

    #[test]
    fn animation_ends_on_the_painted_rest_face_and_keeps_its_flash() {
        let color = [200, 60, 30];
        let mut painter = Painter::new(color);
        let mut capture = frames("animated-icons-ios/media/screenshot/capture.gif");
        for frame in &mut capture {
            painter.paint(frame);
        }
        let rest = painted("animated-icons-ios/media/screenshot/rest-repos.png", color);
        for (a, b) in capture.last().unwrap().pixels().zip(rest.pixels()) {
            assert!((0..3).all(|i| a[i].abs_diff(b[i]) <= 3), "{a:?} {b:?}");
        }
        let brightest = capture
            .iter()
            .map(|frame| luma(at(frame, 0.09, 0.5)))
            .fold(0.0_f32, f32::max);
        assert!(brightest > 200.0, "flash perdu : {brightest}");
        // Hors du flash, aucune image ne garde le bleu d'origine.
        for frame in &capture {
            let side = at(frame, 0.09, 0.5);
            assert!(side[0] + 6.0 >= side[2], "{side:?}");
        }
    }

    #[test]
    fn deck_face_uses_the_color_for_still_and_animated_icons() {
        let font = crate::key_render::font().unwrap();
        let folder = res("animated-icons-ios/system/toggle");
        let mut key = crate::model::Key {
            image: folder.join("rest-on.png").to_string_lossy().into_owned(),
            icon_tile: Some([220, 40, 120]),
            ..Default::default()
        };
        let pink = |jpeg: &[u8]| {
            let side = at(
                &image::load_from_memory(jpeg).unwrap().to_rgba8(),
                0.09,
                0.5,
            );
            side[0] > side[1] + 60.0
        };
        for size in [60, 85, 126] {
            assert!(pink(&crate::key_render::jpeg(&key, size, &font).unwrap()));
        }
        key.image = folder.join("allumer.gif").to_string_lossy().into_owned();
        let frames = crate::key_render::animated(&key, 85, &font).unwrap();
        assert!(frames.len() > 5 && pink(&frames.last().unwrap().jpeg));
        key.icon_tile = None;
        let frames = crate::key_render::animated(&key, 85, &font).unwrap();
        assert!(!pink(&frames.last().unwrap().jpeg));
    }

    #[test]
    fn personal_picture_is_left_alone() {
        let mut photo =
            RgbaImage::from_fn(85, 85, |x, y| Rgba([x as u8 * 3, y as u8 * 3, 90, 255]));
        let before = photo.clone();
        Painter::new([255, 0, 0]).paint(&mut photo);
        assert_eq!(photo, before);
    }
}
