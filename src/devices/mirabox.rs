//! Protocole Mirabox (Fifine, AJAZZ, Mirabox et clones) : numérotation et lecture des entrées.
//! Fonctions pures. Un numéro d'image et un numéro d'entrée peuvent différer sur un même deck.
use super::{tap, Address, Control, DeviceModel, InputEvent, InputState, Layout, Protocol};

/// Grille des 293 et dérivés : les images sont numérotées depuis la rangée du bas.
fn flipped(model: &DeviceModel, index: usize) -> usize {
    let (rows, cols) = (model.rows as usize, model.cols as usize);
    (rows - 1 - index / cols) * cols + index % cols
}
/// AKP153 / 293S : numérotation par colonnes, de droite à gauche.
const AKP153_TAGS: [u8; 15] = [13, 10, 7, 4, 1, 14, 11, 8, 5, 2, 15, 12, 9, 6, 3];
const K1_PRO_TAGS: [u8; 6] = [5, 3, 1, 6, 4, 2];

/// Numéro d'image (commande BAT) de l'écran `index` d'une page.
pub fn image_tag(model: &DeviceModel, index: usize) -> Option<u8> {
    if index >= model.keys as usize {
        return match model.surface(index)?.address {
            Address::Tag(tag) => Some(tag),
            _ => None,
        };
    }
    Some(match model.layout {
        Layout::FifineD6 | Layout::Mirabox293 | Layout::M18 | Layout::M3 | Layout::MiraboxXl => {
            flipped(model, index) as u8 + 1
        }
        Layout::Akp153 => AKP153_TAGS[index],
        Layout::K1Pro => K1_PRO_TAGS[index],
        Layout::Akp815 => 15 - index as u8,
        Layout::N4 if index < 5 => index as u8 + 11,
        _ => index as u8 + 1,
    })
}

/// Commande sans écran désignée par un numéro d'entrée.
fn control(layout: Layout, tag: u8) -> Option<Control> {
    use Control::*;
    /// Une molette : cran à gauche, cran à droite, appui.
    fn knob(tag: u8, knobs: &[(u8, u8, u8)]) -> Option<Control> {
        knobs
            .iter()
            .enumerate()
            .find_map(|(n, &(left, right, press))| {
                let n = n as u8;
                if tag == left {
                    Some(EncoderLeft(n))
                } else if tag == right {
                    Some(EncoderRight(n))
                } else {
                    (tag == press).then_some(EncoderPress(n))
                }
            })
    }
    fn lever(tag: u8, first: u8, n: u8) -> Option<Control> {
        match tag.checked_sub(first)? {
            0 => Some(LeverLeft(n)),
            1 => Some(LeverPress(n)),
            2 => Some(LeverRight(n)),
            _ => None,
        }
    }
    let round_button = || {
        let slot = [0x25, 0x30, 0x31].iter().position(|&t| t == tag)?;
        Some(Button(slot as u8))
    };
    match layout {
        Layout::Akp03 => round_button().or_else(|| {
            // La grande du haut, puis les deux petites du bas de gauche à droite.
            knob(
                tag,
                &[(0x50, 0x51, 0x35), (0x90, 0x91, 0x33), (0x60, 0x61, 0x34)],
            )
        }),
        Layout::N4 => match tag {
            0x38 => Some(SwipeLeft),
            0x39 => Some(SwipeRight),
            _ => knob(
                tag,
                &[
                    (0xa0, 0xa1, 0x37),
                    (0x50, 0x51, 0x35),
                    (0x90, 0x91, 0x33),
                    (0x70, 0x71, 0x36),
                ],
            ),
        },
        Layout::N1 => match tag {
            0x1e => Some(Button(0)),
            0x1f => Some(Button(1)),
            _ => knob(tag, &[(0x32, 0x33, 0x23)]),
        },
        Layout::M18 => round_button(),
        // De haut en bas ; le SDK du fabricant les numérote de bas en haut.
        Layout::M3 => knob(
            tag,
            &[(0x50, 0x51, 0x35), (0x90, 0x91, 0x33), (0xa0, 0xa1, 0x37)],
        ),
        Layout::K1Pro => knob(
            tag,
            &[(0x50, 0x51, 0x25), (0x60, 0x61, 0x30), (0x90, 0x91, 0x31)],
        ),
        Layout::MiraboxXl => lever(tag, 0x21, 0).or_else(|| lever(tag, 0x24, 1)),
        Layout::MiraboxMini => lever(tag, 0x24, 0).or_else(|| lever(tag, 0x21, 1)),
        _ => None,
    }
}

/// Entrée d'une page désignée par le numéro reçu dans un rapport.
pub fn input_index(model: &DeviceModel, tag: u8) -> Option<usize> {
    if let Some(control) = control(model.layout, tag) {
        return model.control_index(control);
    }
    let zone = match model.layout {
        Layout::Akp153 => tag.checked_sub(16),
        Layout::N4 => tag.checked_sub(0x40),
        _ => None,
    };
    if let Some(zone) = zone.filter(|&zone| (zone as usize) < model.surfaces().len()) {
        return Some(model.keys as usize + zone as usize);
    }
    if !(1..=model.keys).contains(&tag) {
        return None;
    }
    match model.layout {
        Layout::Akp153 => AKP153_TAGS.iter().position(|&t| t == tag),
        Layout::K1Pro => K1_PRO_TAGS.iter().position(|&t| t == tag),
        Layout::Akp815 => Some(15 - tag as usize),
        _ => Some(tag as usize - 1),
    }
}

pub fn decode(
    model: &DeviceModel,
    data: &[u8],
    state: &InputState,
    testing: bool,
) -> Vec<InputEvent> {
    if model.is_d6() {
        return crate::device::decode_input(data)
            .map(|(index, down)| vec![InputEvent(index, down)])
            .unwrap_or_default();
    }
    // Le numéro de rapport éventuel (0, ou 4 sur le K1 Pro) précède la signature.
    let d = match data.iter().take(2).position(|&byte| byte == b'A') {
        Some(start) => &data[start..],
        None => data,
    };
    let signed = d.starts_with(b"ACK") && d.get(5..7) == Some(b"OK");
    if d.len() < 11 || !(signed || d[..9].iter().all(|&byte| byte == 0)) {
        return Vec::new();
    }
    // 0 et 0xFF accompagnent les accusés de réception, jamais une touche.
    let Some(index) = input_index(model, d[9]) else {
        return Vec::new();
    };
    let instant = model.press_only() && !state.announces.get()
        || model.control(index).is_some_and(Control::is_momentary)
        // Zones tactiles du N4 : un seul rapport par contact, toujours avec l'état 0.
        || model.layout == Layout::N4 && model.surface(index).is_some();
    if instant {
        return tap(index).to_vec();
    }
    debug_assert!(model.protocol == Protocol::MiraboxV3 || state.announces.get());
    let down = d[10] != 0;
    if testing {
        return state.edge(index, down).into_iter().collect();
    }
    if !state.releases.get() {
        // Tant qu'aucun relâchement réel n'est arrivé, il est ajouté à l'appui : certaines
        // révisions (AKP153E rev. 2 notamment) n'en envoient pas et la touche resterait tenue.
        if down {
            return tap(index).to_vec();
        }
        state.releases.set(true);
        return Vec::new();
    }
    // Un appui sur une touche déjà tenue signale un relâchement perdu.
    let lost = if down { state.edge(index, false) } else { None };
    lost.into_iter().chain(state.edge(index, down)).collect()
}

/// Appui bien reçu, mais dont le code ne correspond à aucune entrée de ce modèle.
pub fn unknown_input(model: &DeviceModel, data: &[u8]) -> bool {
    if model.family != super::Family::Mirabox {
        return false;
    }
    let start = data.iter().take(2).position(|&byte| byte == b'A');
    let d = &data[start.unwrap_or(0)..];
    let signed = d.starts_with(b"ACK") && d.get(5..7) == Some(b"OK");
    if d.len() < 11 || !(signed || d[..9].iter().all(|&byte| byte == 0)) || matches!(d[9], 0 | 0xFF)
    {
        return false;
    }
    if model.is_d6() {
        d[10] != 0 && crate::device::decode_input(data).is_none()
    } else {
        input_index(model, d[9]).is_none()
    }
}
#[cfg(test)]
#[test]
fn only_unlisted_codes_are_unknown() {
    let report = |code: u8, state: u8| {
        let mut data = *b"ACK\0\0OK\0\0\0\0\0\0";
        (data[9], data[10]) = (code, state);
        data
    };
    for id in ["fifine_d6", "akp153e_rev2", "n4"] {
        let model = super::MODELS.iter().find(|m| m.id == id).unwrap();
        assert!(!unknown_input(model, &report(0, 0)), "{id} : accusé");
        assert!(!unknown_input(model, &report(0xFF, 0)), "{id} : accusé");
        assert!(!unknown_input(model, &report(1, 1)), "{id} : touche 1");
        assert!(unknown_input(model, &report(0xEE, 1)), "{id}");
    }
}

#[cfg(test)]
#[test]
fn a_press_only_deck_that_does_release_can_be_corrected() {
    let model = super::MODELS.iter().find(|m| m.id == "akp153").unwrap();
    assert!(model.press_only());
    let report = |state: u8| {
        let mut data = *b"ACK\0\0OK\0\0\0\0\0\0";
        (data[9], data[10]) = (13, state);
        data
    };
    let state = InputState::default();
    // Sans correction, le relâchement compte pour un second appui.
    assert_eq!(decode(model, &report(1), &state, true), tap(0));
    assert_eq!(decode(model, &report(0), &state, true), tap(0));
    state.announces.set(true);
    assert_eq!(
        decode(model, &report(1), &state, true),
        [InputEvent(0, true)]
    );
    assert_eq!(
        decode(model, &report(0), &state, true),
        [InputEvent(0, false)]
    );
}

#[cfg(test)]
#[path = "mirabox_tests.rs"]
mod tests;
