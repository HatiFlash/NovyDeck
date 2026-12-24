use super::*;
use crate::devices::{decode, MODELS};

fn model(id: &str) -> &'static DeviceModel {
    MODELS.iter().find(|m| m.id == id).unwrap()
}
fn report(tag: u8, state: u8) -> Vec<u8> {
    let mut data = b"ACK\0\0OK\0\0".to_vec();
    data.extend([tag, state]);
    data.resize(64, 0);
    data
}
fn mirabox_models() -> impl Iterator<Item = &'static DeviceModel> {
    MODELS
        .iter()
        .filter(|m| m.family == crate::devices::Family::Mirabox)
}

#[test]
fn every_screen_and_every_input_has_a_distinct_number() {
    for model in mirabox_models() {
        let mut tags: Vec<_> = (0..model.displays())
            .map(|index| image_tag(model, index).unwrap())
            .collect();
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(tags.len(), model.displays(), "images de {}", model.id);
        assert_eq!(image_tag(model, model.displays()), None, "{}", model.id);

        let mut inputs: Vec<_> = (0..=255u8).filter_map(|t| input_index(model, t)).collect();
        inputs.sort_unstable();
        // Un écran d'affichage n'attend aucun appui, mais une variante tactile resterait lue ;
        // tout le reste a exactement une entrée.
        let shown_only = |i: &usize| model.surface(*i).is_some_and(|surface| !surface.touch);
        inputs.retain(|i| !shown_only(i));
        let expected: Vec<_> = (0..model.inputs()).filter(|i| !shown_only(i)).collect();
        assert_eq!(inputs, expected, "entrées de {}", model.id);
        assert_eq!(input_index(model, 0), None);
        assert_eq!(input_index(model, 0xff), None);
    }
}
#[test]
fn akp153_family_counts_by_columns_from_the_right() {
    let tags = [
        13, 10, 7, 4, 1, 14, 11, 8, 5, 2, 15, 12, 9, 6, 3, 16, 17, 18,
    ];
    for id in ["akp153", "akp153e", "akp153r", "akp153e_rev2"] {
        let model = model(id);
        assert_eq!(model.inputs(), 18);
        for (index, tag) in tags.into_iter().enumerate() {
            assert_eq!(image_tag(model, index), Some(tag), "{id}");
            // La colonne de droite affiche seulement : elle n'est pas tactile.
            let pressed = (index < 15).then_some(index);
            assert_eq!(input_index(model, tag), pressed, "{id}");
        }
        assert_eq!(input_index(model, 19), None);
    }
}
#[test]
fn knobs_buttons_and_strip_of_the_small_decks() {
    use Control::*;
    let expect = |id: &str, tag: u8, control: Control| {
        let model = model(id);
        assert_eq!(
            input_index(model, tag),
            model.control_index(control),
            "{id} {tag:#x}"
        );
        assert!(model.control_index(control).is_some());
    };
    for (tag, control) in [
        (0x25, Button(0)),
        (0x30, Button(1)),
        (0x31, Button(2)),
        // La grande molette du haut porte le numéro 1.
        (0x50, EncoderLeft(0)),
        (0x51, EncoderRight(0)),
        (0x35, EncoderPress(0)),
        (0x90, EncoderLeft(1)),
        (0x91, EncoderRight(1)),
        (0x33, EncoderPress(1)),
        (0x60, EncoderLeft(2)),
        (0x61, EncoderRight(2)),
        (0x34, EncoderPress(2)),
    ] {
        expect("akp03", tag, control);
        expect("n3", tag, control);
    }
    let n4 = MODELS.iter().find(|m| m.layout == Layout::N4).unwrap();
    for (tag, control) in [
        (0xa0, EncoderLeft(0)),
        (0x37, EncoderPress(0)),
        (0x51, EncoderRight(1)),
        (0x33, EncoderPress(2)),
        (0x71, EncoderRight(3)),
        (0x38, SwipeLeft),
        (0x39, SwipeRight),
    ] {
        expect(n4.id, tag, control);
    }
    for zone in 0..4u8 {
        assert_eq!(input_index(n4, 0x40 + zone), Some(10 + zone as usize));
    }
}
#[test]
fn older_firmware_only_announces_presses() {
    // v1 et v2 : chaque rapport est un appui, quel que soit l'octet d'état.
    for id in ["akp153", "n3"] {
        let model = model(id);
        assert!(model.press_only(), "{id}");
        let state = InputState::default();
        for value in [0, 1, 1] {
            let index = input_index(model, 1).unwrap();
            assert_eq!(
                decode(model, &report(1, value), &state, false),
                [InputEvent(index, true), InputEvent(index, false)]
            );
        }
        assert!((0..crate::devices::MAX_INPUTS).all(|index| !state.is_down(index)));
    }
}
#[test]
fn recent_firmware_adapts_to_missing_releases() {
    let model = model("akp153e_rev2");
    let state = InputState::default();
    let tap = [InputEvent(0, true), InputEvent(0, false)];
    // Aucun relâchement reçu : la touche ne doit jamais rester tenue.
    for _ in 0..3 {
        assert_eq!(decode(model, &report(13, 1), &state, false), tap);
    }
    // Premier relâchement réel : il prouve que les suivants seront annoncés.
    assert!(decode(model, &report(13, 0), &state, false).is_empty());
    assert_eq!(
        decode(model, &report(13, 1), &state, false),
        [InputEvent(0, true)]
    );
    assert_eq!(
        decode(model, &report(13, 0), &state, false),
        [InputEvent(0, false)]
    );
    // Relâchement perdu : la touche est rendue avant le nouvel appui.
    assert_eq!(
        decode(model, &report(13, 1), &state, false),
        [InputEvent(0, true)]
    );
    assert_eq!(
        decode(model, &report(13, 1), &state, false),
        [InputEvent(0, false), InputEvent(0, true)]
    );
    // L'assistant de test compte les appuis, sans relâchement ajouté.
    let testing = InputState::default();
    assert_eq!(
        decode(model, &report(14, 1), &testing, true),
        [InputEvent(5, true)]
    );
    assert!(decode(model, &report(14, 1), &testing, true).is_empty());
}
#[test]
fn knob_turns_are_complete_taps() {
    let model = MODELS
        .iter()
        .find(|m| m.layout == Layout::Akp03 && m.protocol == Protocol::MiraboxV3)
        .unwrap();
    let state = InputState::default();
    let index = model.control_index(Control::EncoderRight(0)).unwrap();
    for value in [0, 1] {
        assert_eq!(
            decode(model, &report(0x51, value), &state, false),
            [InputEvent(index, true), InputEvent(index, false)]
        );
    }
}
#[test]
fn acknowledgements_and_foreign_reports_are_ignored() {
    for model in mirabox_models() {
        let state = InputState::default();
        assert!(
            decode(model, &report(0, 0), &state, false).is_empty(),
            "{}",
            model.id
        );
        assert!(decode(model, &[], &state, false).is_empty());
        assert!(decode(model, &report(1, 1)[..9], &state, false).is_empty());
        let mut other = report(1, 1);
        other[5..7].copy_from_slice(b"TF");
        assert!(decode(model, &other, &state, false).is_empty());
    }
}
#[test]
fn a_leading_report_number_is_skipped() {
    let model = MODELS.iter().find(|m| m.layout == Layout::K1Pro).unwrap();
    let mut data = vec![4];
    data.extend(report(5, 1));
    let events = decode(model, &data, &InputState::default(), false);
    assert_eq!(events[0], InputEvent(0, true));
}
