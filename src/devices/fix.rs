//! Corrections trouvées par le diagnostic guidé, propres au deck branché : modèle choisi à la
//! main, sens des images, touches mélangées ou au code inconnu.
use super::{tap, DeviceModel, HidInfo, InputEvent, MAX_INPUTS, MODELS};
use serde::{Deserialize, Serialize};

const MAX_CODE: usize = 64;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct DeckFix {
    /// Identifiants USB lus sur l'appareil, jamais ceux du catalogue.
    pub vid: u16,
    pub pid: u16,
    /// Modèle imposé (`DeviceModel::id`) ; vide : détection automatique.
    pub model: String,
    /// Sens constaté des images, en degrés horaires (0, 90, 180, 270).
    pub turned: u16,
    /// Images vues en miroir.
    pub mirrored: bool,
    /// Entrée décodée → entrée réellement touchée.
    pub inputs: Vec<(usize, usize)>,
    /// Rapport brut que le pilote ne connaît pas → entrée touchée.
    pub codes: Vec<(Vec<u8>, usize)>,
    /// Emplacement voulu → écran auquel envoyer son image.
    pub screens: Vec<(usize, usize)>,
    /// Côté des images de touches, en pixels ; 0 : celui du catalogue.
    pub size: u16,
    /// Largeur et hauteur des images de la colonne d'écrans, en pixels ; 0 : celles du catalogue.
    pub side: (u16, u16),
    /// Rouge et bleu échangés.
    pub swap_red_blue: bool,
    /// Le deck annonce les relâchements, contrairement à ce que prévoit son protocole.
    pub releases: bool,
    /// Repos après chaque image, en millisecondes, pour un deck qui mélange les envois.
    pub pause: u8,
}
/// Bornes d'une taille d'image choisie à la main.
pub const SIZES: std::ops::RangeInclusive<u16> = 40..=200;
/// Taille proposée pour une zone de la colonne des AKP153 : largeur du SDK Mirabox, et un tiers
/// des 480 pixels de la dalle en hauteur.
pub const SIDE_FULL: (u16, u16) = (96, 160);
/// Un rapport est complété par des zéros : seule sa partie utile l'identifie.
pub fn code(data: &[u8]) -> &[u8] {
    let end = data
        .iter()
        .rposition(|&byte| byte != 0)
        .map_or(0, |n| n + 1);
    &data[..end.min(MAX_CODE)]
}
impl DeckFix {
    pub fn is_empty(&self) -> bool {
        self.model.is_empty()
            && !self.changes_images()
            && self.inputs.is_empty()
            && self.codes.is_empty()
            && self.screens.is_empty()
            && self.size == 0
            && self.side == (0, 0)
            && !self.releases
            && self.pause == 0
    }
    pub fn changes_images(&self) -> bool {
        self.turned != 0 || self.mirrored || self.swap_red_blue
    }
    /// La correction change ce qui est affiché : les écrans sont à redessiner.
    pub fn redraws(&self, before: &Self) -> bool {
        (
            self.turned,
            self.mirrored,
            self.swap_red_blue,
            self.size,
            self.side,
            &self.screens,
        ) != (
            before.turned,
            before.mirrored,
            before.swap_red_blue,
            before.size,
            before.side,
            &before.screens,
        )
    }
    /// Écran qui reçoit l'image de l'emplacement `index`.
    pub fn screen(&self, index: usize) -> usize {
        self.screens
            .iter()
            .find(|(place, _)| *place == index)
            .map_or(index, |&(_, screen)| screen)
    }
    /// Ajoute des images vues ailleurs qu'à leur place : (emplacement allumé, emplacement touché).
    /// Faux si deux images sont apparues au même endroit : aucune correction ne serait juste.
    pub fn learn_screens(&mut self, seen: &[(usize, usize)]) -> bool {
        let mut places = std::collections::HashSet::new();
        let lit: std::collections::HashSet<_> = seen.iter().map(|(lit, _)| *lit).collect();
        if !seen
            .iter()
            .all(|(_, place)| places.insert(*place) && lit.contains(place))
        {
            return false;
        }
        let learned: Vec<_> = seen
            .iter()
            .map(|&(lit, place)| (place, self.screen(lit)))
            .collect();
        self.screens.retain(|(place, _)| !places.contains(place));
        self.screens.extend(learned);
        self.screens.retain(|(place, screen)| place != screen);
        self.screens.sort_unstable();
        true
    }
    pub fn forced(&self) -> Option<&'static DeviceModel> {
        MODELS.iter().find(|model| model.id == self.model)
    }
    /// Corrige les événements du pilote, ou reconnaît un code qu'il ignore.
    pub fn events(&self, data: &[u8], mut decoded: Vec<InputEvent>) -> Vec<InputEvent> {
        if decoded.is_empty() && !self.codes.is_empty() {
            let raw = code(data);
            return self
                .codes
                .iter()
                .find(|(known, _)| known == raw)
                .map(|&(_, index)| tap(index).to_vec())
                .unwrap_or_default();
        }
        for InputEvent(index, _) in &mut decoded {
            if let Some(&(_, real)) = self.inputs.iter().find(|(from, _)| from == index) {
                *index = real;
            }
        }
        decoded
    }
    /// Ajoute des écarts constatés avec la correction actuelle déjà appliquée.
    pub fn learn(&mut self, swaps: &[(usize, usize)]) {
        let mut map: Vec<usize> = (0..MAX_INPUTS).collect();
        for &(from, to) in &self.inputs {
            if from < MAX_INPUTS {
                map[from] = to;
            }
        }
        self.inputs = map
            .into_iter()
            .map(|seen| {
                swaps
                    .iter()
                    .find(|(got, _)| *got == seen)
                    .map_or(seen, |&(_, real)| real)
            })
            .enumerate()
            .filter(|(from, to)| from != to)
            .collect();
    }
    /// Ajoute le sens constaté avec la correction actuelle déjà appliquée.
    pub fn learn_view(&mut self, turned: u16, mirrored: bool) {
        if mirrored {
            self.mirrored = !self.mirrored;
        }
        let turned = if self.mirrored && !mirrored {
            360 - turned
        } else {
            turned
        };
        self.turned = (self.turned + turned) % 360;
    }
    /// Remet droite une image (JPEG) avant sa mise au format du deck.
    pub fn straighten(&self, jpeg: &[u8]) -> anyhow::Result<Vec<u8>> {
        use image::imageops;
        let mut image = image::load_from_memory(jpeg)?.to_rgb8();
        if self.mirrored {
            image = imageops::flip_horizontal(&image);
        }
        if self.swap_red_blue {
            image.pixels_mut().for_each(|pixel| pixel.0.swap(0, 2));
        }
        image = match self.turned {
            90 => imageops::rotate270(&image),
            180 => imageops::rotate180(&image),
            270 => imageops::rotate90(&image),
            _ => image,
        };
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode(
            &image,
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgb8,
        )?;
        Ok(out)
    }
}

/// Pilotes à essayer un par un sur un deck que NovyDeck ne reconnaît pas, les plus probables
/// d'abord. Deux modèles pilotés exactement pareil ne sont proposés qu'une fois.
/// `keys` : nombre de touches compté par l'utilisateur, 0 s'il ne sait pas.
pub fn drivers(info: &HidInfo, keys: u8) -> Vec<&'static DeviceModel> {
    use super::Family;
    let family = match info.vid {
        0x0fd9 => Family::Elgato,
        0x2207 => Family::Ulanzi,
        _ if info.usage_page >= 0xff00 => Family::Mirabox,
        _ => return Vec::new(),
    };
    let mut models: Vec<_> = MODELS
        .iter()
        .filter(|model| model.family == family && (keys == 0 || model.keys == keys))
        .collect();
    models.sort_by_key(|model| {
        (
            (model.vid, model.pid) != (info.vid, info.pid),
            model.vid != info.vid,
        )
    });
    let mut seen = Vec::new();
    models.retain(|model| {
        let driver = (
            model.layout,
            model.protocol,
            model.rows,
            model.cols,
            model.image,
        );
        let new = !seen.contains(&driver);
        seen.push(driver);
        new
    });
    models
}

/// Fabricants dont les identifiants désignent presque toujours un deck.
pub fn known_vendor(vid: u16) -> bool {
    matches!(
        vid,
        0x0fd9 | 0x5548 | 0x0300 | 0x3142 | 0x6602 | 0x6603 | 0x2207 | 0x2ec2 | 0x1532
    ) || MODELS.iter().any(|model| model.vid == vid)
}
/// Appareils USB qui peuvent être un deck, les plus probables d'abord, sans doublon.
pub fn candidates(devices: &[HidInfo]) -> Vec<HidInfo> {
    let mut list: Vec<HidInfo> = Vec::new();
    for info in devices {
        // Une collection propre au fabricant, ou un appareil d'une marque de decks.
        if !(info.usage_page >= 0xff00 || known_vendor(info.vid)) {
            continue;
        }
        match list
            .iter_mut()
            .find(|known| (known.vid, known.pid) == (info.vid, info.pid))
        {
            Some(known) if known.usage_page < info.usage_page => *known = info.clone(),
            Some(_) => {}
            None => list.push(info.clone()),
        }
    }
    let known = |info: &HidInfo| {
        MODELS
            .iter()
            .any(|model| (model.vid, model.pid) == (info.vid, info.pid))
    };
    list.sort_by_key(|info| {
        (
            !known(info),
            !known_vendor(info.vid),
            info.usage_page != 0xffa0,
        )
    });
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    fn info(vid: u16, pid: u16, usage_page: u16) -> HidInfo {
        HidInfo {
            vid,
            pid,
            usage_page,
            usage: 1,
            interface: 0,
            product: None,
            manufacturer: None,
            path: format!("{vid}-{pid}-{usage_page}"),
        }
    }
    #[test]
    fn swapped_inputs_are_learned_even_over_an_older_correction() {
        let mut fix = DeckFix::default();
        // Les touches 0 et 2 répondent l'une pour l'autre.
        fix.learn(&[(2, 0), (0, 2)]);
        let press = |fix: &DeckFix, index| fix.events(&[1], vec![InputEvent(index, true)]);
        assert_eq!(press(&fix, 2), [InputEvent(0, true)]);
        assert_eq!(press(&fix, 1), [InputEvent(1, true)]);
        // Nouvel essai : 0 et 1 sont encore échangées après correction.
        fix.learn(&[(0, 1), (1, 0)]);
        assert_eq!(press(&fix, 2), [InputEvent(1, true)]);
        assert_eq!(press(&fix, 1), [InputEvent(0, true)]);
        assert_eq!(press(&fix, 0), [InputEvent(2, true)]);
        // Revenir en arrière efface la correction.
        fix.learn(&[(1, 2), (0, 1), (2, 0)]);
        assert!(fix.is_empty());
    }
    #[test]
    fn an_unknown_code_becomes_a_press() {
        let fix = DeckFix {
            codes: vec![(vec![4, 65, 0, 9], 6)],
            ..DeckFix::default()
        };
        assert_eq!(fix.events(&[4, 65, 0, 9, 0, 0], vec![]), tap(6));
        assert!(fix.events(&[4, 65, 0, 8, 0, 0], vec![]).is_empty());
    }
    #[test]
    fn straightened_images_undo_what_was_seen() {
        // Un coin rouge en haut à gauche, vu tourné d'un quart de tour à droite.
        let mut image = image::RgbImage::from_pixel(64, 64, image::Rgb([0, 0, 0]));
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            if x < 32 && y < 32 {
                *pixel = image::Rgb([255, 0, 0]);
            }
        }
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95)
            .encode(&image, 64, 64, image::ExtendedColorType::Rgb8)
            .unwrap();
        for (turned, mirrored) in [(90, false), (180, false), (270, false), (0, true)] {
            let fix = DeckFix {
                turned,
                mirrored,
                ..DeckFix::default()
            };
            let sent = image::load_from_memory(&fix.straighten(&jpeg).unwrap())
                .unwrap()
                .to_rgb8();
            let seen = match turned {
                90 => image::imageops::rotate90(&sent),
                180 => image::imageops::rotate180(&sent),
                270 => image::imageops::rotate270(&sent),
                _ => image::imageops::flip_horizontal(&sent),
            };
            assert!(seen.get_pixel(8, 8)[0] > 200, "{turned} {mirrored}");
            assert!(seen.get_pixel(56, 56)[0] < 60, "{turned} {mirrored}");
        }
    }
    #[test]
    fn misplaced_images_are_sent_where_they_show_up() {
        // Le deck affiche les images 0, 1, 2 aux emplacements 1, 2, 0.
        let shown = |screen: usize| (screen + 1) % 3;
        let mut fix = DeckFix::default();
        let look = |fix: &DeckFix| {
            (0..3)
                .map(|lit| (lit, shown(fix.screen(lit))))
                .collect::<Vec<_>>()
        };
        assert!(fix.learn_screens(&look(&fix)));
        assert_eq!(look(&fix), [(0, 0), (1, 1), (2, 2)]);
        // Un second passage ne change plus rien.
        let before = fix.clone();
        assert!(fix.learn_screens(&look(&before)) && fix == before);
        // Deux images au même endroit, ou un essai incomplet : pas de correction au hasard.
        assert!(!fix.learn_screens(&[(0, 1), (1, 1)]));
        assert!(!fix.learn_screens(&[(0, 1)]));
        assert_eq!(fix, before);
    }
    #[test]
    fn swapped_colours_are_put_back() {
        let fix = DeckFix {
            swap_red_blue: true,
            ..DeckFix::default()
        };
        assert!(!fix.is_empty() && fix.redraws(&DeckFix::default()));
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95)
            .encode(
                &[250, 0, 0].repeat(64),
                8,
                8,
                image::ExtendedColorType::Rgb8,
            )
            .unwrap();
        let sent = image::load_from_memory(&fix.straighten(&jpeg).unwrap())
            .unwrap()
            .to_rgb8();
        let pixel = sent.get_pixel(4, 4);
        assert!(pixel[2] > 200 && pixel[0] < 40, "{pixel:?}");
    }
    #[test]
    fn unknown_decks_get_a_short_list_of_drivers() {
        let deck = info(0x0300, 0x9999, 0xffa0);
        let all = drivers(&deck, 0);
        assert_eq!(all[0].vid, 0x0300);
        assert!(all
            .iter()
            .all(|m| m.family == crate::devices::Family::Mirabox));
        let fifteen = drivers(&deck, 15);
        assert!(!fifteen.is_empty() && fifteen.len() < all.len());
        assert!(fifteen.iter().all(|m| m.keys == 15));
        // Une souris ou un clavier n'est jamais piloté comme un deck.
        assert!(drivers(&info(0x046d, 1, 1), 0).is_empty());
        assert!(drivers(&info(0x0fd9, 0xdead, 0x0c), 0)
            .iter()
            .all(|m| m.family == crate::devices::Family::Elgato));
    }
    #[test]
    fn a_second_look_corrects_what_the_first_one_left() {
        // Le deck applique miroir puis quart de tour : deux réponses suffisent à le compenser.
        let seen = |fix: &DeckFix| {
            // Coin repéré : (0,0) haut gauche, (1,0) haut droit, (1,1) bas droit, (0,1) bas gauche.
            let turn =
                |(x, y): (u8, u8), times: u16| (0..times).fold((x, y), |(x, y), _| (1 - y, x));
            [(0, 0), (1, 0)].map(|corner: (u8, u8)| {
                let (x, y) = corner;
                let sent = turn(
                    if fix.mirrored { (1 - x, y) } else { (x, y) },
                    (360 - fix.turned) % 360 / 90,
                );
                turn((1 - sent.0, sent.1), 1)
            })
        };
        let mut fix = DeckFix::default();
        assert_ne!(seen(&fix), [(0, 0), (1, 0)]);
        fix.learn_view(0, true);
        // Reste un quart de tour, dans un sens ou dans l'autre.
        let turned = match seen(&fix)[0] {
            (0, 0) => 0,
            (1, 0) => 90,
            (1, 1) => 180,
            _ => 270,
        };
        fix.learn_view(turned, false);
        assert_eq!(seen(&fix), [(0, 0), (1, 0)]);
    }
    #[test]
    fn the_chosen_model_wins_over_detection() {
        use crate::devices::{detect_with, Detection};
        let unknown = info(0x0300, 0x9999, 0xffa0);
        let fix = DeckFix {
            vid: 0x0300,
            pid: 0x9999,
            model: "akp03".into(),
            ..DeckFix::default()
        };
        let model = |found: &[Detection]| match found {
            [Detection::Matched { model, .. }] => Some(model.id),
            _ => None,
        };
        let devices = [unknown];
        assert_eq!(model(&detect_with(&devices, &[])), None);
        assert_eq!(model(&detect_with(&devices, &[fix.clone()])), Some("akp03"));
        // Un modèle reconnu à tort est remplacé, pas ajouté à côté.
        let akp153 = MODELS.iter().find(|m| m.id == "akp153e_rev2").unwrap();
        let devices = [info(akp153.vid, akp153.pid, 0xffa0)];
        assert_eq!(model(&detect_with(&devices, &[])), Some("akp153e_rev2"));
        let fix = DeckFix {
            vid: akp153.vid,
            pid: akp153.pid,
            ..fix
        };
        assert_eq!(model(&detect_with(&devices, &[fix])), Some("akp03"));
    }
    #[test]
    fn candidates_leave_out_mice_and_keyboards() {
        let list = candidates(&[
            info(0x046d, 1, 1),
            info(0x046d, 2, 0xff00),
            info(0x0300, 0x9999, 1),
            info(0x0300, 0x9999, 0xffa0),
            info(0x5548, 0x6674, 0xffa0),
        ]);
        let ids: Vec<_> = list.iter().map(|i| (i.vid, i.usage_page)).collect();
        assert_eq!(ids.len(), 3);
        assert_eq!(ids[2], (0x046d, 0xff00));
        assert!(ids.contains(&(0x0300, 0xffa0)));
    }
}
