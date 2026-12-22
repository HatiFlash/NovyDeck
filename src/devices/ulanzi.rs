//! Ulanzi D200 : les icônes partent dans une archive ZIP découpée en rapports HID.
//! Format décrit par redphx/strmdck. Fonctions pures.
use super::{DeviceModel, InputEvent, InputState};
use anyhow::{ensure, Context, Result};
use std::io::{Cursor, Write};

pub const PACKET: usize = 1024;
const HEADER: usize = 8;
const SET_BUTTONS: u16 = 0x0001;
const UPDATE_BUTTONS: u16 = 0x000d;
const SMALL_WINDOW: u16 = 0x0006;
const BRIGHTNESS: u16 = 0x000a;
const IN_BUTTON: u16 = 0x0101;

/// Premier rapport (signature, commande, longueur totale) puis suite brute des données.
fn packets(command: u16, data: &[u8]) -> Vec<Vec<u8>> {
    let mut first = vec![0x7c, 0x7c];
    first.extend(command.to_be_bytes());
    first.extend((data.len() as u32).to_le_bytes());
    let (head, rest) = data.split_at(data.len().min(PACKET - HEADER));
    first.extend(head);
    std::iter::once(first)
        .chain(rest.chunks(PACKET).map(<[u8]>::to_vec))
        .map(|mut packet| {
            packet.resize(PACKET, 0);
            packet
        })
        .collect()
}
pub fn brightness(percent: u8) -> Vec<Vec<u8>> {
    packets(BRIGHTNESS, percent.min(100).to_string().as_bytes())
}
/// Petite fenêtre en mode horloge ; sert aussi à maintenir la liaison.
pub fn clock(hour: u16, minute: u16, second: u16) -> Vec<Vec<u8>> {
    let text = format!("1|0|0|{hour:02}:{minute:02}:{second:02}|0");
    packets(SMALL_WINDOW, text.as_bytes())
}

/// Le micrologiciel lit mal une archive dont un rapport de suite commence par 0x00 ou 0x7C.
fn safe(archive: &[u8]) -> bool {
    archive
        .iter()
        .skip(PACKET - HEADER)
        .step_by(PACKET)
        .all(|byte| !matches!(byte, 0x00 | 0x7c))
}
fn archive(model: &DeviceModel, icons: &[(usize, Vec<u8>)], padding: usize) -> Result<Vec<u8>> {
    let mut manifest = serde_json::Map::new();
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(1));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    if padding > 0 {
        // Placé en tête, un contenu peu compressible décale toute la suite de l'archive.
        zip.start_file("dummy.txt", options)?;
        let mut seed = padding as u32;
        let filler: Vec<u8> = (0..padding * 8)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                b'a' + (seed >> 24) as u8 % 26
            })
            .collect();
        zip.write_all(&filler)?;
    }
    for (index, png) in icons {
        ensure!(*index < model.keys as usize, "Touche D200 hors grille");
        let (col, row) = (index % model.cols as usize, index / model.cols as usize);
        let icon = format!("icons/{index}.png");
        manifest.insert(
            format!("{col}_{row}"),
            serde_json::json!({"State": 0, "ViewParam": [{"Icon": icon}]}),
        );
        zip.start_file(icon, options)?;
        zip.write_all(png)?;
    }
    zip.start_file("manifest.json", options)?;
    zip.write_all(&serde_json::to_vec_pretty(&manifest)?)?;
    Ok(zip.finish()?.into_inner())
}
/// Rapports qui affichent `icons` (PNG). `all` : remplace toute la page, sinon complète.
pub fn buttons(model: &DeviceModel, icons: &[(usize, Vec<u8>)], all: bool) -> Result<Vec<Vec<u8>>> {
    let archive = (0..200)
        .map(|padding| archive(model, icons, padding))
        .find(|built| built.as_ref().map_or(true, |bytes| safe(bytes)))
        .context("Archive D200 impossible à aligner")??;
    let command = if all { SET_BUTTONS } else { UPDATE_BUTTONS };
    Ok(packets(command, &archive))
}

pub fn decode(model: &DeviceModel, data: &[u8], state: &InputState) -> Vec<InputEvent> {
    if data.len() < 12 || data[..2] != [0x7c, 0x7c] || data[2..4] != IN_BUTTON.to_be_bytes() {
        return Vec::new();
    }
    let index = data[9] as usize;
    if index >= model.keys as usize {
        return Vec::new();
    }
    state.edge(index, data[11] == 1).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn model() -> &'static DeviceModel {
        crate::devices::MODELS
            .iter()
            .find(|m| m.id == "ulanzi_d200")
            .unwrap()
    }
    /// Reassemble what the device would receive.
    fn payload(packets: &[Vec<u8>]) -> Vec<u8> {
        let length = u32::from_le_bytes(packets[0][4..8].try_into().unwrap()) as usize;
        let mut data = packets[0][HEADER..].to_vec();
        for packet in &packets[1..] {
            data.extend(packet);
        }
        data.truncate(length);
        data
    }
    #[test]
    fn short_commands_match_the_documented_frame() {
        let packet = &brightness(80)[0];
        assert_eq!(packet.len(), PACKET);
        assert_eq!(
            &packet[..10],
            &[0x7c, 0x7c, 0, 0x0a, 2, 0, 0, 0, b'8', b'0']
        );
        let packet = &clock(9, 5, 7)[0];
        assert_eq!(&packet[..4], &[0x7c, 0x7c, 0, 6]);
        assert_eq!(&packet[8..24], b"1|0|0|09:05:07|0");
    }
    #[test]
    fn page_archive_is_readable_and_never_starts_a_report_with_a_forbidden_byte() {
        // Incompressible icons so that the archive spans many reports.
        let mut seed = 7u32;
        let icons: Vec<_> = (0..13)
            .map(|index| {
                let png = (0..6000)
                    .map(|_| {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        (seed >> 24) as u8
                    })
                    .collect::<Vec<u8>>();
                (index, png)
            })
            .collect();
        let packets = buttons(model(), &icons, true).unwrap();
        assert!(packets.len() > 70);
        assert_eq!(&packets[0][..4], &[0x7c, 0x7c, 0, 1]);
        for packet in &packets[1..] {
            assert!(!matches!(packet[0], 0x00 | 0x7c));
        }
        let mut zip = zip::ZipArchive::new(Cursor::new(payload(&packets))).unwrap();
        let manifest: serde_json::Value =
            serde_json::from_reader(zip.by_name("manifest.json").unwrap()).unwrap();
        assert_eq!(manifest.as_object().unwrap().len(), 13);
        assert_eq!(manifest["2_2"]["ViewParam"][0]["Icon"], "icons/12.png");
        let mut icon = Vec::new();
        std::io::Read::read_to_end(&mut zip.by_name("icons/12.png").unwrap(), &mut icon).unwrap();
        assert_eq!(icon, icons[12].1);
        assert_eq!(buttons(model(), &icons[..1], false).unwrap()[0][3], 0x0d);
        assert!(buttons(model(), &[(13, vec![1])], false).is_err());
    }
    #[test]
    fn presses_and_releases() {
        let state = InputState::default();
        let mut report = vec![0u8; 1024];
        report[..12].copy_from_slice(&[0x7c, 0x7c, 1, 1, 4, 0, 0, 0, 0, 12, 1, 1]);
        assert_eq!(decode(model(), &report, &state), vec![InputEvent(12, true)]);
        report[11] = 0;
        assert_eq!(
            decode(model(), &report, &state),
            vec![InputEvent(12, false)]
        );
        report[9] = 13;
        assert!(decode(model(), &report, &state).is_empty());
        report[2] = 3;
        assert!(decode(model(), &report, &state).is_empty());
    }
}
