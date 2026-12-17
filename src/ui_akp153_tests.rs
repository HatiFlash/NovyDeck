use super::*;

#[test]
fn akp153e_rev2_device_model_exposes_three_side_displays_and_renders_cleanly() {
    let mut h = Harness::new();
    let (device, commands) = mpsc::channel();
    h.app.device = device;
    h.app
        .hold_events
        .send(Event::DeviceModel {
            name: "AJAZZ AKP153E rev. 2 (0300:3010)".into(),
            keys: 15,
            rows: 3,
            cols: 5,
            experimental: true,
        })
        .unwrap();
    h.app.events();
    let grid = h
        .app
        .device_model
        .as_ref()
        .expect("modèle AKP153E rev. 2 chargé");
    assert_eq!(grid.keys, 15);
    assert_eq!(grid.rows, 3);
    assert_eq!(grid.cols, 5);
    assert_eq!(grid.auxiliary.len(), 3);
    assert!(grid.auxiliary.iter().enumerate().all(|(row, s)| {
        s.address == Some(crate::devices::DisplayAddress::MiraboxBat(16 + row as u8))
            && s.touch_tag == Some(16 + row as u8)
    }));
    assert_eq!(h.app.device_keys(), 18);
    assert_eq!(h.app.config.keys().len(), 18);
    assert_eq!(h.app.key_badge(15), "S1");
    assert_eq!(h.app.key_badge(17), "S3");

    // Rendu complet sans panique à deux tailles de fenêtre (desktop et compact).
    h.frame(Vec2::new(1280.0, 800.0), vec![]);
    h.app.selected = 15;
    h.frame(Vec2::new(760.0, 620.0), vec![]);
    h.app.config.keys_mut()[15].label = "OBS".into();
    h.app.push_auxiliary_images();
    let commands: Vec<_> = commands.try_iter().collect();
    assert!(
        !commands
            .iter()
            .any(|cmd| matches!(cmd, Command::AuxiliaryImage(..))),
        "S1-S3 passent par les touches 15..18 du flux HID principal"
    );
}
