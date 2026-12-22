//! Loupedeck Live, Live S, CT et Razer Stream Controller : trames binaires sur port série USB.
//! Format décrit par foxxyz/loupedeck. Fonctions pures.
use super::{ticks, Address, Control, DeviceModel, InputEvent, InputState, Layout};
use anyhow::{ensure, Context, Result};

/// Le deck parle un « WebSocket sur port série » : cet en-tête ouvre l'échange.
pub const UPGRADE: &[u8] = b"GET /index.html\nHTTP/1.1\nConnection: Upgrade\nUpgrade: websocket\nSec-WebSocket-Key: 123abc\n\n";
pub const UPGRADE_REPLY: &[u8] = b"HTTP/1.1";
/// Trame de fermeture : sans elle, la connexion suivante peut être refusée.
pub const CLOSE: &[u8] = &[0x88, 0x80, 0, 0, 0, 0];

const BUTTON: u8 = 0x00;
const ROTATE: u8 = 0x01;
const BRIGHTNESS: u8 = 0x09;
const DRAW: u8 = 0x0f;
const FRAMEBUFFER: u8 = 0x10;
const TOUCH: u8 = 0x4d;
const TOUCH_END: u8 = 0x6d;

/// Message complet prêt à écrire. Une transaction nulle serait ignorée par le deck.
fn message(command: u8, transaction: u8, data: &[u8]) -> Vec<u8> {
    let length = data.len() + 3;
    let mut out = if length > 0x7f {
        let mut prefix = vec![0x82, 0xff, 0, 0, 0, 0];
        prefix.extend((length as u32).to_be_bytes());
        prefix.resize(14, 0);
        prefix
    } else {
        vec![0x82, 0x80 + length as u8, 0, 0, 0, 0]
    };
    out.extend([length.min(0xff) as u8, command, transaction.max(1)]);
    out.extend(data);
    out
}
pub fn brightness(percent: u8, transaction: u8) -> Vec<u8> {
    let level = (u16::from(percent.min(100)) + 5) / 10;
    message(BRIGHTNESS, transaction, &[level as u8])
}

/// Écran visé et position en pixels de l'image `index`.
fn target(model: &DeviceModel, index: usize) -> Result<([u8; 2], u16, u16)> {
    // La première révision du CT adresse ses trois dalles séparément.
    let split = model.id == "loupedeck_ct";
    if let Some(surface) = model.surface(index) {
        let Address::Region { x, y } = surface.address else {
            anyhow::bail!("Écran annexe sans position");
        };
        return Ok(match (split, x) {
            (false, _) => (*b"\0M", x, y),
            (true, 0) => (*b"\0L", 0, y),
            (true, _) => (*b"\0R", 0, y),
        });
    }
    ensure!(index < model.keys as usize, "Touche hors grille : {index}");
    let (col, row) = (
        (index % model.cols as usize) as u16,
        (index / model.cols as usize) as u16,
    );
    let left = if split { 0 } else { grid_left(model.layout) };
    let screen = if split { *b"\0A" } else { *b"\0M" };
    Ok((
        screen,
        left + col * model.image.width,
        row * model.image.height,
    ))
}
/// Décalage de la grille dans la dalle de 480 pixels.
fn grid_left(layout: Layout) -> u16 {
    match layout {
        Layout::LoupedeckLiveS => 15,
        Layout::RazerX => 0,
        _ => 60,
    }
}
/// Écriture d'une image RGB565 puis rafraîchissement de son écran.
pub fn image(
    model: &DeviceModel,
    index: usize,
    pixels: &[u8],
    transaction: u8,
) -> Result<[Vec<u8>; 2]> {
    let (screen, x, y) = target(model, index)?;
    let spec = model.image_spec(index).context("Entrée sans écran")?;
    ensure!(
        pixels.len() == usize::from(spec.width) * usize::from(spec.height) * 2,
        "Image Loupedeck de taille inattendue"
    );
    let mut data = screen.to_vec();
    for value in [x, y, spec.width, spec.height] {
        data.extend(value.to_be_bytes());
    }
    data.extend(pixels);
    Ok([
        message(FRAMEBUFFER, transaction, &data),
        message(DRAW, transaction.wrapping_add(1), &screen),
    ])
}

/// Extrait la prochaine trame reçue ; le reste attend la suite des octets.
pub fn next_frame(buffer: &mut Vec<u8>) -> Option<Vec<u8>> {
    let Some(start) = buffer.iter().position(|&byte| byte == 0x82) else {
        buffer.clear();
        return None;
    };
    buffer.drain(..start);
    let end = usize::from(*buffer.get(1)?) + 2;
    if buffer.len() < end {
        return None;
    }
    let frame = buffer.drain(..end).skip(2).collect();
    Some(frame)
}

/// Entrée sous un point de contact de la dalle.
fn touched(model: &DeviceModel, x: u16, y: u16) -> Option<usize> {
    let zone = model.surfaces().iter().position(|zone| {
        let Address::Region { x: left, y: top } = zone.address else {
            return false;
        };
        (left..left + zone.image.width).contains(&x) && (top..top + zone.image.height).contains(&y)
    });
    if let Some(zone) = zone {
        return Some(model.keys as usize + zone);
    }
    let col = x.checked_sub(grid_left(model.layout))? / model.image.width;
    let row = y / model.image.height;
    (col < u16::from(model.cols) && row < u16::from(model.rows))
        .then(|| usize::from(row) * model.cols as usize + usize::from(col))
}

fn button(model: &DeviceModel, id: u8) -> Option<usize> {
    if model.layout == Layout::RazerX {
        return id
            .checked_sub(0x1b)
            .filter(|&key| key < model.keys)
            .map(usize::from);
    }
    model.control_index(match id {
        1..=6 => Control::EncoderPress(id - 1),
        7..=0x1a => Control::Button(id - 7),
        _ => return None,
    })
}

/// `frame` : trame sans son préfixe, `[longueur, commande, transaction, données…]`.
pub fn decode(model: &DeviceModel, frame: &[u8], state: &InputState) -> Vec<InputEvent> {
    let Some(data) = frame.get(3..) else {
        return Vec::new();
    };
    match (frame[1], data) {
        (BUTTON, &[id, up, ..]) => button(model, id)
            .and_then(|index| state.edge(index, up == 0))
            .into_iter()
            .collect(),
        (ROTATE, &[id @ 0..=6, amount, ..]) => {
            // La grande molette du CT porte le numéro 0 et se range après les six autres.
            let knob = if id == 0 { 6 } else { id - 1 };
            ticks(model, knob, amount as i8)
        }
        (command @ (TOUCH | TOUCH_END), &[_, x1, x0, y1, y0, finger, ..]) => {
            let mut touches = state.touches.take();
            let slot = touches
                .iter()
                .position(|touch| touch.is_some_and(|(id, _)| id == finger));
            let event = if command == TOUCH_END {
                // Le relâchement vise la touche d'origine, même si le doigt a glissé.
                slot.and_then(|slot| touches[slot].take())
                    .and_then(|(_, index)| state.edge(index as usize, false))
            } else if slot.is_none() {
                let index = touched(
                    model,
                    u16::from_be_bytes([x1, x0]),
                    u16::from_be_bytes([y1, y0]),
                );
                let free = touches.iter().position(Option::is_none);
                free.zip(index).and_then(|(free, index)| {
                    touches[free] = Some((finger, index as u8));
                    state.edge(index, true)
                })
            } else {
                None
            };
            state.touches.set(touches);
            event.into_iter().collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::tap;
    fn model(id: &str) -> &'static DeviceModel {
        crate::devices::MODELS.iter().find(|m| m.id == id).unwrap()
    }
    #[test]
    fn frames_and_brightness() {
        assert_eq!(brightness(100, 5), [0x82, 0x84, 0, 0, 0, 0, 4, 9, 5, 10]);
        assert_eq!(brightness(4, 0)[8..], [1, 0]);
        let live = model("loupedeck_live");
        let [pixels, draw] = image(live, 5, &vec![7; 90 * 90 * 2], 9).unwrap();
        assert_eq!(pixels[..2], [0x82, 0xff]);
        let length = 3 + 10 + 90 * 90 * 2;
        assert_eq!(pixels[6..10], (length as u32).to_be_bytes());
        assert_eq!(pixels.len(), 14 + length);
        assert_eq!(pixels[14..17], [0xff, 0x10, 9]);
        // Key 5 is on the second row, second column, after the 60 px side strip.
        assert_eq!(pixels[17..27], [0, b'M', 0, 150, 0, 90, 0, 90, 0, 90]);
        assert_eq!(draw[6..], [5, 0x0f, 10, 0, b'M']);
        assert!(image(live, 18, &[0; 4], 1).is_err());
        assert!(image(live, 0, &[0; 4], 1).is_err());
        let (screen, x, y) = target(model("loupedeck_ct"), 16).unwrap();
        assert_eq!((screen, x, y), (*b"\0R", 0, 90));
        assert_eq!(target(live, 16).unwrap(), (*b"\0M", 420, 90));
    }
    #[test]
    fn serial_bytes_are_split_into_frames() {
        let mut buffer = b"HTTP/1.1 101\r\n\r\n".to_vec();
        buffer.extend([0x82, 5, 5, 0, 0, 7]);
        assert_eq!(next_frame(&mut buffer), None);
        buffer.extend([0, 0x82, 4, 5, 1]);
        assert_eq!(next_frame(&mut buffer), Some(vec![5, 0, 0, 7, 0]));
        assert_eq!(next_frame(&mut buffer), None);
        buffer.extend([0, 1, 0xff]);
        assert_eq!(next_frame(&mut buffer), Some(vec![5, 1, 0, 1]));
        assert_eq!(buffer, [0xff]);
        assert_eq!(next_frame(&mut buffer), None);
        assert!(buffer.is_empty());
    }
    #[test]
    fn buttons_knobs_and_touches() {
        let live = model("loupedeck_live");
        let state = InputState::default();
        let at = |control| live.control_index(control).unwrap();
        assert_eq!(
            decode(live, &[5, 0, 0, 7, 0], &state),
            vec![InputEvent(at(Control::Button(0)), true)]
        );
        assert_eq!(
            decode(live, &[5, 0, 0, 7, 1], &state),
            vec![InputEvent(at(Control::Button(0)), false)]
        );
        assert_eq!(
            decode(live, &[5, 1, 0, 4, 0xff], &state),
            tap(at(Control::EncoderLeft(3))).to_vec()
        );
        let touch = |command, x: u16, y: u16, finger| {
            let mut frame = vec![9, command, 0, 0];
            frame.extend(x.to_be_bytes());
            frame.extend(y.to_be_bytes());
            frame.push(finger);
            decode(live, &frame, &state)
        };
        assert_eq!(touch(TOUCH, 200, 100, 1), vec![InputEvent(5, true)]);
        assert!(touch(TOUCH, 210, 100, 1).is_empty());
        assert_eq!(touch(TOUCH, 10, 200, 2), vec![InputEvent(14, true)]);
        assert_eq!(touch(TOUCH_END, 400, 5, 1), vec![InputEvent(5, false)]);
        assert_eq!(touch(TOUCH_END, 10, 200, 2), vec![InputEvent(14, false)]);
        assert!(touch(TOUCH_END, 10, 200, 2).is_empty());
        let razer = model("razer_sc_x");
        assert_eq!(
            decode(razer, &[5, 0, 0, 0x29, 0], &state),
            vec![InputEvent(14, true)]
        );
        assert!(decode(razer, &[5, 0, 0, 0x2a, 0], &state).is_empty());
        assert!(decode(live, &[2, 0], &state).is_empty());
    }
    #[test]
    fn the_ct_wheel_comes_after_the_six_side_knobs() {
        let ct = model("loupedeck_ct_v2");
        assert_eq!(
            decode(ct, &[5, 1, 0, 0, 1], &InputState::default()),
            tap(ct.control_index(Control::EncoderRight(6)).unwrap()).to_vec()
        );
    }
}
