use super::*;
use crate::device::display_index;
use crate::devices::{Protocol, MODELS};

fn model(id: &str) -> &'static DeviceModel {
    MODELS.iter().find(|m| m.id == id).unwrap()
}
/// Un modèle par combinaison qui change les octets envoyés : le reste du catalogue est identique.
fn distinct_models() -> Vec<&'static DeviceModel> {
    let mut seen = Vec::new();
    MODELS
        .iter()
        .filter(|m| {
            let key = (m.layout, m.protocol, m.rows, m.cols, m.image, m.packet_len);
            let new = !seen.contains(&key);
            seen.push(key);
            new
        })
        .collect()
}
/// Quatre quadrants de couleur : toute rotation ou tout miroir se voit.
const QUADRANTS: [[u8; 3]; 4] = [[230, 20, 20], [20, 200, 20], [20, 20, 230], [240, 240, 240]];
fn quadrant_jpeg() -> Vec<u8> {
    let upright = image::RgbImage::from_fn(126, 126, |x, y| {
        image::Rgb(QUADRANTS[(y / 63 * 2 + x / 63) as usize])
    });
    // key_render livre des images tournées de 180° pour le D6.
    let source = image::imageops::rotate180(&upright);
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95)
        .encode(&source, 126, 126, image::ExtendedColorType::Rgb8)
        .unwrap();
    jpeg
}
/// Image minime : ces tests portent sur les séquences, pas sur le rendu.
fn small_jpeg() -> Vec<u8> {
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode(&[90; 8 * 8 * 3], 8, 8, image::ExtendedColorType::Rgb8)
        .unwrap();
    jpeg
}
/// Quadrants d'une image reçue par le deck, de gauche à droite et de haut en bas.
fn quadrants(image: &image::RgbImage) -> [usize; 4] {
    let (w, h) = image.dimensions();
    [(1, 1), (3, 1), (1, 3), (3, 3)].map(|(x, y)| {
        let pixel = image.get_pixel(w * x / 4, h * y / 4).0;
        (0..4)
            .min_by_key(|&q| {
                (0..3)
                    .map(|c| (i32::from(pixel[c]) - i32::from(QUADRANTS[q][c])).abs())
                    .sum::<i32>()
            })
            .unwrap()
    })
}

#[test]
fn d6_apply_still_sends_exactly_the_validated_sequence() {
    let d6 = model("fifine_d6");
    let deck = Deck::recorder(d6);
    let config = Config::default();
    deck.apply(&config).unwrap();
    let sent = deck.recorded();
    let font = crate::key_render::font().unwrap();
    let mut expected: Vec<Vec<u8>> = Vec::new();
    let mut push = |payload: &[u8]| {
        let mut data = vec![0u8; deck.packet + 1];
        data[1..1 + payload.len()].copy_from_slice(payload);
        expected.push(data);
    };
    push(b"CRT\0\0DIS");
    push(&[
        b'C',
        b'R',
        b'T',
        0,
        0,
        b'L',
        b'I',
        b'G',
        0,
        0,
        config.brightness,
    ]);
    push(b"HAN");
    push(b"CRT\0\0CLE\0\0\0\xff");
    for (index, key) in config.keys().iter().enumerate() {
        let (jpeg, _) = render_key_or_default(key, config.image_size, &font).unwrap();
        let mut bat = b"CRT\0\0BAT\0\0".to_vec();
        bat.extend([
            (jpeg.len() >> 8) as u8,
            jpeg.len() as u8,
            display_index(index) as u8 + 1,
        ]);
        push(&bat);
        jpeg.chunks(deck.packet).for_each(&mut push);
    }
    push(b"CRT\0\0ULEND");
    push(b"CRT\0\0STP");
    assert!(sent == expected, "séquence du D6 modifiée");
}
#[test]
fn d6_packets_preserve_legacy_bytes() {
    let d6 = model("fifine_d6");
    for idx in 0..15 {
        for len in [0, 1, 511, 512, 65535] {
            let old = [
                b'B',
                b'A',
                b'T',
                0,
                0,
                (len >> 8) as u8,
                len as u8,
                display_index(idx) as u8 + 1,
            ];
            assert_eq!(bat_tail(d6, idx, len).unwrap(), old);
        }
    }
    assert!(bat_tail(d6, 15, 1).is_err());
    assert!(bat_tail(d6, 0, 65536).is_err());
    let jpeg = quadrant_jpeg();
    assert_eq!(
        device_image(&jpeg, d6, 0, &DeckFix::default()).unwrap(),
        jpeg
    );
}
#[test]
fn other_mirabox_decks_are_cleared_once_then_only_repainted() {
    let config = Config::default();
    for model in distinct_models()
        .into_iter()
        .filter(|m| m.family == Family::Mirabox && !m.is_d6())
    {
        let deck = Deck::recorder(model);
        let images = vec![small_jpeg(); model.displays()];
        let commands = |sent: Vec<Vec<u8>>| -> Vec<String> {
            sent.iter()
                .filter(|data| data[1..].starts_with(b"CRT\0\0"))
                .map(|data| String::from_utf8_lossy(&data[6..9]).into_owned())
                .collect()
        };
        deck.apply_other(&config, &images).unwrap();
        let sent = deck.recorded();
        assert!(sent.iter().all(|data| data.len() == deck.packet + 1));
        let first = commands(sent);
        assert_eq!(first.iter().filter(|c| *c == "CLE").count(), 1);
        assert_eq!(
            first.iter().filter(|c| *c == "BAT").count(),
            model.displays(),
            "{}",
            model.id
        );
        assert!(!first.iter().any(|c| c == "ULE" || c == "HAN"));
        deck.apply_other(&config, &images).unwrap();
        let second = commands(deck.recorded());
        assert!(!second
            .iter()
            .any(|c| c == "CLE" || c == "DIS" || c == "MOD"));
        assert_eq!(second[0], "LIG");
        assert_eq!(
            second.iter().filter(|c| *c == "BAT").count(),
            model.displays()
        );
    }
}
#[test]
fn every_deck_receives_one_well_sized_image_per_screen() {
    let jpeg = quadrant_jpeg();
    let mut seen = Vec::new();
    for model in MODELS.iter().filter(|m| !m.is_d6()) {
        for index in 0..model.displays() {
            let spec = model.image_spec(index).unwrap();
            if seen.contains(&spec) {
                continue;
            }
            seen.push(spec);
            let bytes = device_image(&jpeg, model, index, &DeckFix::default()).unwrap();
            let swapped = matches!(spec.rotation, 90 | 270);
            let (w, h) = (u32::from(spec.width), u32::from(spec.height));
            let expected = if swapped { (h, w) } else { (w, h) };
            if spec.format == ImageFormat::Rgb565 {
                assert_eq!(bytes.len() as u32, 2 * w * h, "{}", model.id);
                continue;
            }
            let image = image::load_from_memory(&bytes).unwrap().to_rgb8();
            assert_eq!(image.dimensions(), expected, "{} {index}", model.id);
            // Le deck annule cette transformation : l'image reste droite à l'écran.
            if w == h {
                let mut shown = image;
                if spec.mirror_y {
                    shown = image::imageops::flip_vertical(&shown);
                }
                if spec.mirror_x {
                    shown = image::imageops::flip_horizontal(&shown);
                }
                shown = match spec.rotation {
                    90 => image::imageops::rotate270(&shown),
                    180 => image::imageops::rotate180(&shown),
                    270 => image::imageops::rotate90(&shown),
                    _ => shown,
                };
                assert_eq!(quadrants(&shown), [0, 1, 2, 3], "{} {index}", model.id);
            }
        }
        assert!(device_image(&jpeg, model, model.displays(), &DeckFix::default()).is_err());
    }
}
#[test]
fn wide_screens_show_the_whole_key_without_stretching() {
    let source = image::RgbImage::from_pixel(126, 126, image::Rgb([17, 129, 41]));
    let wide = fit(&source, 200, 100);
    assert_eq!(wide.dimensions(), (200, 100));
    for x in [0, 50, 100, 199] {
        assert_eq!(wide.get_pixel(x, 50).0, [17, 129, 41]);
    }
    let mut marked = source.clone();
    for y in 0..126 {
        marked.put_pixel(63, y, image::Rgb([255, 255, 255]));
    }
    // La bande centrale garde sa place et sa largeur : aucun étirement horizontal.
    let wide = fit(&marked, 200, 100);
    let bright = (0..200)
        .filter(|&x| wide.get_pixel(x, 50).0[0] > 90)
        .count();
    assert!((1..=2).contains(&bright), "{bright}");
}
/// Colonne des AKP153 : la zone est remplie en hauteur, sans étirer la touche.
#[test]
fn a_side_screen_can_be_filled_from_edge_to_edge() {
    let model = MODELS.iter().find(|m| m.id == "akp153e_rev2").unwrap();
    // Fond bleu, bande rouge en bas : chacun se prolonge de son côté.
    let key = image::RgbImage::from_fn(126, 126, |_, y| {
        image::Rgb(if y < 100 {
            [20, 40, 200]
        } else {
            [200, 40, 20]
        })
    });
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95)
        .encode_image(&image::imageops::rotate180(&key))
        .unwrap();
    let fix = DeckFix {
        side: crate::devices::fix::SIDE_FULL,
        ..DeckFix::default()
    };
    assert!(!fix.is_empty() && fix.redraws(&DeckFix::default()));
    let shown = |index| {
        let bytes = device_image(&jpeg, model, index, &fix).unwrap();
        let mut image = image::load_from_memory(&bytes).unwrap().to_rgb8();
        image = image::imageops::flip_vertical(&image);
        image = image::imageops::flip_horizontal(&image);
        image::imageops::rotate270(&image)
    };
    let zone = shown(15);
    assert_eq!(zone.dimensions(), (96, 160));
    for x in [4, 48, 91] {
        assert!(zone.get_pixel(x, 2)[2] > 150, "haut {x}");
        assert!(zone.get_pixel(x, 157)[0] > 150, "bas {x}");
    }
    // Les touches gardent leur taille, et un autre deck ignore ce réglage.
    assert_eq!(shown(0).dimensions(), (95, 95));
    let n4 = MODELS.iter().find(|m| m.layout == Layout::N4).unwrap();
    assert_eq!(
        device_image(&jpeg, n4, 10, &fix).unwrap(),
        device_image(&jpeg, n4, 10, &DeckFix::default()).unwrap()
    );
}
#[test]
fn an_input_without_screen_is_never_painted() {
    let jpeg = quadrant_jpeg();
    for model in MODELS {
        let deck = Deck::recorder(model);
        for index in model.displays()..model.inputs() {
            deck.set_key_image(index, &jpeg).unwrap();
        }
        assert!(deck.recorded().is_empty(), "{}", model.id);
    }
}
#[test]
fn every_catalogued_deck_accepts_a_full_page() {
    let config = Config::default();
    for model in distinct_models().into_iter().filter(|m| !m.is_d6()) {
        let deck = Deck::recorder(model);
        deck.apply_other(&config, &vec![small_jpeg(); model.displays()])
            .unwrap_or_else(|e| panic!("{} : {e}", model.id));
        deck.set_brightness(100).unwrap();
        deck.keepalive().unwrap();
        assert!(!deck.recorded().is_empty(), "{}", model.id);
    }
}
#[test]
fn descriptor_sizes_are_not_hardcoded() {
    assert_eq!(
        output_report(&[0x75, 8, 0x96, 0, 2, 0x91, 2]).unwrap(),
        (512, 0)
    );
    assert_eq!(
        output_report(&[0x85, 1, 0x75, 8, 0x96, 0, 4, 0x91, 2]).unwrap(),
        (1024, 1)
    );
    assert!(output_report(&[0x75]).is_err());
}
#[test]
fn vendor_software_only_blocks_the_decks_it_drives() {
    let app = VendorApp::from_process;
    assert_eq!(app("FIFINE Control Deck.exe"), Some(VendorApp::Fifine));
    assert_eq!(app("StreamDock.exe"), Some(VendorApp::StreamDock));
    assert_eq!(app("Stream Dock AJAZZ.exe"), Some(VendorApp::StreamDock));
    assert_eq!(app("Ulanzi Deck.exe"), Some(VendorApp::Ulanzi));
    for harmless in [
        "streamdockSwitchAudio.exe",
        "StreamDeck.exe",
        "novydeck.exe",
        "fifine mic.exe",
        "explorer.exe",
    ] {
        assert_eq!(app(harmless), None, "{harmless}");
    }
    for model in MODELS {
        let blocking: Vec<_> = [VendorApp::Fifine, VendorApp::StreamDock, VendorApp::Ulanzi]
            .into_iter()
            .filter(|app| app.drives(model))
            .collect();
        let expected = match model.protocol {
            _ if model.is_d6() => vec![VendorApp::Fifine],
            Protocol::MiraboxV1 | Protocol::MiraboxV2 | Protocol::MiraboxV3 => {
                vec![VendorApp::StreamDock]
            }
            Protocol::Ulanzi => vec![VendorApp::Ulanzi],
            _ => vec![],
        };
        assert_eq!(blocking, expected, "{}", model.id);
    }
}
