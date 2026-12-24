//! Table des modèles reconnus. Aucune ligne n'ouvre de périphérique.
//!
//! Identifiants, tailles d'image et orientations relevés dans des projets publics (les faits
//! seuls : aucun code repris) :
//! - Mirabox : SDK officiel MiraboxSpace/StreamDock-Device-SDK, 4ndv/mirajazz, opendeck-akp153,
//!   opendeck-akp03, naerschhersch/opendeck-akp05, ibanks42/opendeck-m18,
//!   Grizbeard/opendeck-mirabox293v3, ezesolares/opendeck-akp815-plugin,
//!   leabergero/k1pro-opendeck-suite, mishamyrt/ajazz-sdk ;
//! - Elgato et Corsair : Julusian/node-elgato-stream-deck, streamduck-org/elgato-streamdeck ;
//! - Ulanzi : redphx/strmdck ; Loupedeck et Razer : foxxyz/loupedeck.
//!
//! Seul le FIFINE D6 a été validé sur le matériel par NovyDeck.
use super::layout::{ImageFormat, ImageSpec, Layout};
use super::{DeviceModel, Protocol};
use ImageFormat::{Bmp, Jpeg, Png, Rgb565};
use Protocol::{ElgatoMini, ElgatoModule, ElgatoV2, MiraboxV1, MiraboxV2, MiraboxV3};

type Id = (u16, u16);

#[allow(clippy::too_many_arguments)]
const fn model(
    id: &'static str,
    name: &'static str,
    usb: Id,
    layout: Layout,
    (rows, cols): (u8, u8),
    image: ImageSpec,
    protocol: Protocol,
) -> DeviceModel {
    DeviceModel {
        id,
        name,
        family: protocol.family(),
        vid: usb.0,
        pid: usb.1,
        layout,
        rows,
        cols,
        keys: rows * cols,
        image,
        packet_len: match protocol {
            MiraboxV1 => 512,
            Protocol::ElgatoV1 => 8191,
            _ => 1024,
        },
        protocol,
        verified: false,
        notes: "",
    }
}
/// AKP153, 293S et leurs clones : 3 × 5 touches et colonne d'écran à droite.
const fn akp153(id: &'static str, name: &'static str, usb: Id, protocol: Protocol) -> DeviceModel {
    let size = if matches!(protocol, MiraboxV1) {
        85
    } else {
        95
    };
    let image = ImageSpec::new(size, size, Jpeg, 90).mirrored();
    model(id, name, usb, Layout::Akp153, (3, 5), image, protocol)
}
/// AKP03, N3 et leurs clones.
const fn akp03(id: &'static str, name: &'static str, usb: Id, protocol: Protocol) -> DeviceModel {
    let image = if matches!(protocol, MiraboxV3) {
        ImageSpec::new(64, 64, Jpeg, 90)
    } else {
        ImageSpec::new(60, 60, Jpeg, 0)
    };
    model(id, name, usb, Layout::Akp03, (2, 3), image, protocol)
}
/// Autres Mirabox récents : protocole v3, seules la disposition et l'image changent.
const fn mirabox(id: &'static str, name: &'static str, usb: Id, layout: Layout) -> DeviceModel {
    let (grid, image) = match layout {
        Layout::N4 => ((2, 5), ImageSpec::new(112, 112, Jpeg, 180)),
        Layout::N1 => ((5, 3), ImageSpec::new(96, 96, Jpeg, 0)),
        Layout::M18 => ((3, 5), ImageSpec::new(64, 64, Jpeg, 0)),
        Layout::M3 => ((3, 5), ImageSpec::new(96, 96, Png, 270)),
        Layout::MiraboxXl => ((4, 8), ImageSpec::new(80, 80, Png, 180)),
        Layout::MiraboxMini => ((2, 3), ImageSpec::new(64, 64, Jpeg, 270)),
        Layout::K1Pro => ((2, 3), ImageSpec::new(64, 64, Jpeg, 90)),
        Layout::H1Pro => ((3, 4), ImageSpec::new(64, 64, Jpeg, 270)),
        _ => ((3, 5), ImageSpec::new(112, 112, Jpeg, 180)),
    };
    model(id, name, usb, layout, grid, image, MiraboxV3)
}
/// Grilles Elgato : l'image dépend de la génération et de la taille de touche.
const fn elgato_grid(
    id: &'static str,
    name: &'static str,
    pid: u16,
    grid: (u8, u8),
    protocol: Protocol,
) -> DeviceModel {
    let image = match (grid, protocol) {
        ((2, 3), _) => ImageSpec {
            mirror_x: true,
            ..ImageSpec::new(80, 80, Bmp, 90)
        },
        (_, Protocol::ElgatoV1) => ImageSpec::new(72, 72, Bmp, 0).mirrored(),
        ((4, 8), _) => ImageSpec::new(96, 96, Jpeg, 0).mirrored(),
        _ => ImageSpec::new(72, 72, Jpeg, 0).mirrored(),
    };
    model(
        id,
        name,
        (0x0fd9, pid),
        Layout::ElgatoGrid,
        grid,
        image,
        protocol,
    )
}
const fn elgato(
    id: &'static str,
    name: &'static str,
    usb: Id,
    layout: Layout,
    grid: (u8, u8),
    image: ImageSpec,
) -> DeviceModel {
    model(id, name, usb, layout, grid, image, ElgatoV2)
}
const fn loupedeck(
    id: &'static str,
    name: &'static str,
    usb: Id,
    layout: Layout,
    grid: (u8, u8),
    size: u16,
) -> DeviceModel {
    let image = ImageSpec::new(size, size, Rgb565, 0);
    model(id, name, usb, layout, grid, image, Protocol::Loupedeck)
}

pub const MODELS: &[DeviceModel] = &[
    DeviceModel {
        verified: true,
        notes: "Taille de rapport mesurée sur le descripteur HID à la connexion ; 512 nominal.",
        ..model(
            "fifine_d6",
            "FIFINE D6",
            (0x3142, 0x0060),
            Layout::FifineD6,
            (3, 5),
            ImageSpec::new(126, 126, Jpeg, 180).mirrored(),
            MiraboxV1,
        )
    },
    // --- AKP153 / 293S : 15 touches et trois zones latérales ---
    akp153("akp153", "AJAZZ AKP153", (0x5548, 0x6674), MiraboxV1),
    akp153("akp153e", "AJAZZ AKP153E", (0x0300, 0x1010), MiraboxV1),
    akp153("akp153r", "AJAZZ AKP153R", (0x0300, 0x1020), MiraboxV1),
    akp153(
        "akp153e_rev2",
        "AJAZZ AKP153E rev. 2 (0300:3010)",
        (0x0300, 0x3010),
        MiraboxV3,
    ),
    akp153(
        "akp153r_rev2",
        "AJAZZ AKP153R rev. 2",
        (0x0300, 0x3011),
        MiraboxV3,
    ),
    akp153("hsv293s", "Mirabox HSV293S", (0x5548, 0x6670), MiraboxV1),
    akp153(
        "hsv293s_v3",
        "Mirabox HSV293S V3",
        (0x6603, 0x1014),
        MiraboxV3,
    ),
    akp153(
        "msd_one",
        "Mars Gaming MSD-ONE",
        (0x0b00, 0x1000),
        MiraboxV1,
    ),
    akp153(
        "msd_one_v3",
        "Mars Gaming MSD-ONE V3",
        (0x0b00, 0x1005),
        MiraboxV3,
    ),
    akp153("gk150k", "Mad Dog GK150K", (0x0c00, 0x1000), MiraboxV1),
    akp153(
        "gk150k_v3",
        "Mad Dog GK150K V3",
        (0x1200, 0x2014),
        MiraboxV3,
    ),
    akp153(
        "risemode_vision01",
        "Risemode Vision 01",
        (0x0a00, 0x1001),
        MiraboxV1,
    ),
    akp153(
        "soomfon_sc",
        "Soomfon Stream Controller",
        (0x1500, 0x3003),
        MiraboxV3,
    ),
    akp153(
        "exibel_a3503a",
        "Exibel XF-A3503A",
        (0x1500, 0x3004),
        MiraboxV3,
    ),
    akp153("streonor_s15", "Streonor S15", (0x1500, 0x3005), MiraboxV3),
    akp153(
        "tmice_sc",
        "TMICE Stream Controller",
        (0x0500, 0x1001),
        MiraboxV1,
    ),
    akp153("womier_d15", "Womier D15", (0x0600, 0x1000), MiraboxV1),
    akp153(
        "monstargear_ts115",
        "Monstargear MonstarDeck TS115",
        (0x0400, 0x1000),
        MiraboxV1,
    ),
    akp153(
        "anko_dock",
        "Anko Shortcut Dock",
        (0x0100, 0x1008),
        MiraboxV3,
    ),
    // --- AKP03 / N3 : 6 touches, trois boutons, trois molettes ---
    akp03("akp03", "AJAZZ AKP03", (0x0300, 0x1001), MiraboxV2),
    akp03(
        "akp03e_v2",
        "AJAZZ AKP03E (0300:1002)",
        (0x0300, 0x1002),
        MiraboxV2,
    ),
    akp03("akp03e", "AJAZZ AKP03E", (0x0300, 0x3002), MiraboxV3),
    akp03("akp03r", "AJAZZ AKP03R", (0x0300, 0x1003), MiraboxV2),
    akp03(
        "akp03r_rev2",
        "AJAZZ AKP03R rev. 2",
        (0x0300, 0x3003),
        MiraboxV3,
    ),
    akp03(
        "n3_1000",
        "Mirabox N3 (6602:1000)",
        (0x6602, 0x1000),
        MiraboxV2,
    ),
    akp03("n3", "Mirabox N3", (0x6602, 0x1002), MiraboxV2),
    akp03(
        "n3_1003",
        "Mirabox N3 (6602:1003)",
        (0x6602, 0x1003),
        MiraboxV2,
    ),
    akp03(
        "n3_2929",
        "Mirabox N3 (6602:2929)",
        (0x6602, 0x2929),
        MiraboxV2,
    ),
    akp03("n3_rev3", "Mirabox N3 rev. 3", (0x6603, 0x1002), MiraboxV3),
    akp03("n3en", "Mirabox N3EN", (0x6603, 0x1003), MiraboxV3),
    akp03(
        "soomfon_se",
        "Soomfon Stream Controller SE",
        (0x1500, 0x3001),
        MiraboxV3,
    ),
    akp03(
        "msd_two",
        "Mars Gaming MSD-TWO",
        (0x0b00, 0x1001),
        MiraboxV2,
    ),
    akp03("treaslin_n3", "TreasLin N3", (0x5548, 0x1001), MiraboxV3),
    akp03(
        "redragon_ss551",
        "Redragon Skyrider SS-551",
        (0x0200, 0x2000),
        MiraboxV3,
    ),
    // --- AKP05 / N4 : 10 touches, bande tactile, quatre molettes ---
    mirabox("n4", "Mirabox N4", (0x6602, 0x1001), Layout::N4),
    mirabox("n4en", "Mirabox N4EN", (0x6603, 0x1007), Layout::N4),
    mirabox("n4_pro", "Mirabox N4 Pro", (0x5548, 0x1008), Layout::N4),
    mirabox("n4_pro_e", "Mirabox N4 Pro E", (0x5548, 0x1021), Layout::N4),
    mirabox("vsd_n4", "VSDinside N4", (0x5548, 0x1004), Layout::N4),
    mirabox(
        "vsd_n4_pro",
        "VSDinside N4 Pro",
        (0x5548, 0x1023),
        Layout::N4,
    ),
    mirabox("akp05", "AJAZZ AKP05", (0x0300, 0x3006), Layout::N4),
    mirabox("akp05e", "AJAZZ AKP05E", (0x0300, 0x3004), Layout::N4),
    mirabox(
        "akp05e_pro",
        "AJAZZ AKP05E Pro",
        (0x0300, 0x3013),
        Layout::N4,
    ),
    mirabox(
        "akp05cn_pro",
        "AJAZZ AKP05CN Pro",
        (0x0300, 0x3014),
        Layout::N4,
    ),
    mirabox(
        "msd_pro",
        "Mars Gaming MSD-PRO",
        (0x0b00, 0x1003),
        Layout::N4,
    ),
    mirabox(
        "soomfon_cn003",
        "Soomfon CN003",
        (0x1500, 0x3002),
        Layout::N4,
    ),
    mirabox(
        "streonor_s10_pro",
        "Streonor S10 Pro",
        (0x1500, 0x3007),
        Layout::N4,
    ),
    mirabox(
        "redragon_ss552",
        "Redragon Skyrider SS-552",
        (0x0200, 0x3001),
        Layout::N4,
    ),
    // --- Autres Mirabox et AJAZZ ---
    model(
        "mirabox_293",
        "Mirabox 293",
        (0x5500, 0x1001),
        Layout::Mirabox293,
        (3, 5),
        ImageSpec::new(100, 100, Jpeg, 180),
        MiraboxV1,
    ),
    mirabox(
        "mirabox_293v3",
        "Mirabox 293 V3 (6603:1005)",
        (0x6603, 0x1005),
        Layout::Mirabox293,
    ),
    mirabox(
        "mirabox_293v3_en",
        "Mirabox 293 V3 (6603:1006)",
        (0x6603, 0x1006),
        Layout::Mirabox293,
    ),
    mirabox(
        "mirabox_293v3_v25",
        "Mirabox 293 V3 (6603:1010)",
        (0x6603, 0x1010),
        Layout::Mirabox293,
    ),
    model(
        "akp815",
        "AJAZZ AKP815",
        (0x5548, 0x6672),
        Layout::Akp815,
        (5, 3),
        ImageSpec::new(100, 100, Jpeg, 180),
        MiraboxV1,
    ),
    mirabox("n1", "Mirabox N1 (6603:1000)", (0x6603, 0x1000), Layout::N1),
    mirabox(
        "n1en",
        "Mirabox N1 (6603:1011)",
        (0x6603, 0x1011),
        Layout::N1,
    ),
    mirabox("vsd_n1", "VSDinside N1", (0x5548, 0x1002), Layout::N1),
    mirabox("m18", "Mirabox M18", (0x6603, 0x1009), Layout::M18),
    mirabox(
        "m18en",
        "Mirabox M18 (6603:1012)",
        (0x6603, 0x1012),
        Layout::M18,
    ),
    mirabox("vsd_m18", "VSDinside M18", (0x5548, 0x1000), Layout::M18),
    mirabox("m3", "Mirabox M3", (0x5548, 0x1020), Layout::M3),
    mirabox(
        "m3_1032",
        "Mirabox M3 (5548:1032)",
        (0x5548, 0x1032),
        Layout::M3,
    ),
    mirabox(
        "mirabox_xl",
        "Mirabox Stream Dock XL",
        (0x5548, 0x1028),
        Layout::MiraboxXl,
    ),
    mirabox(
        "mirabox_xl_1031",
        "Mirabox Stream Dock XL (5548:1031)",
        (0x5548, 0x1031),
        Layout::MiraboxXl,
    ),
    mirabox(
        "mirabox_mini",
        "Mirabox Stream Dock Mini",
        (0x5548, 0x1036),
        Layout::MiraboxMini,
    ),
    mirabox(
        "mirabox_mini_1037",
        "Mirabox Stream Dock Mini (5548:1037)",
        (0x5548, 0x1037),
        Layout::MiraboxMini,
    ),
    mirabox("k1_pro", "Mirabox K1 Pro", (0x6603, 0x1015), Layout::K1Pro),
    mirabox(
        "k1_pro_1019",
        "Mirabox K1 Pro (6603:1019)",
        (0x6603, 0x1019),
        Layout::K1Pro,
    ),
    mirabox(
        "vsd_k1_pro",
        "VSDinside K1 Pro",
        (0x5548, 0x1025),
        Layout::K1Pro,
    ),
    mirabox("h1_pro", "Mirabox H1 Pro", (0x5548, 0x1030), Layout::H1Pro),
    mirabox(
        "h1_pro_1033",
        "Mirabox H1 Pro (5548:1033)",
        (0x5548, 0x1033),
        Layout::H1Pro,
    ),
    // --- Elgato et Corsair ---
    // Diagnostic complet réussi sur un vrai deck, firmware 1.0.191203 (NovyDeck 0.24.3).
    DeviceModel {
        verified: true,
        ..elgato_grid(
            "elgato_original",
            "Elgato Stream Deck Original",
            0x0060,
            (3, 5),
            Protocol::ElgatoV1,
        )
    },
    elgato_grid(
        "elgato_original_v2",
        "Elgato Stream Deck Original V2",
        0x006d,
        (3, 5),
        ElgatoV2,
    ),
    elgato_grid(
        "elgato_mini",
        "Elgato Stream Deck Mini",
        0x0063,
        (2, 3),
        ElgatoMini,
    ),
    elgato_grid(
        "elgato_mini_mk2",
        "Elgato Stream Deck Mini Mk2",
        0x0090,
        (2, 3),
        ElgatoMini,
    ),
    elgato_grid(
        "elgato_mini_discord",
        "Elgato Stream Deck Mini Discord",
        0x00b3,
        (2, 3),
        ElgatoMini,
    ),
    elgato_grid(
        "elgato_mk2",
        "Elgato Stream Deck MK.2",
        0x0080,
        (3, 5),
        ElgatoV2,
    ),
    elgato_grid(
        "elgato_mk2_scissor",
        "Elgato Stream Deck MK.2 scissor",
        0x00a5,
        (3, 5),
        ElgatoV2,
    ),
    elgato_grid(
        "elgato_xl",
        "Elgato Stream Deck XL",
        0x006c,
        (4, 8),
        ElgatoV2,
    ),
    elgato_grid(
        "elgato_xl_v2",
        "Elgato Stream Deck XL V2",
        0x008f,
        (4, 8),
        ElgatoV2,
    ),
    elgato(
        "elgato_neo",
        "Elgato Stream Deck Neo",
        (0x0fd9, 0x009a),
        Layout::ElgatoNeo,
        (2, 4),
        ImageSpec::new(96, 96, Jpeg, 0).mirrored(),
    ),
    elgato(
        "elgato_plus",
        "Elgato Stream Deck Plus",
        (0x0fd9, 0x0084),
        Layout::ElgatoPlus,
        (2, 4),
        ImageSpec::new(120, 120, Jpeg, 0),
    ),
    elgato(
        "elgato_plus_xl",
        "Elgato Stream Deck Plus XL",
        (0x0fd9, 0x00c6),
        Layout::ElgatoPlusXl,
        (4, 9),
        ImageSpec::new(112, 112, Jpeg, 270),
    ),
    elgato(
        "elgato_studio",
        "Elgato Stream Deck Studio",
        (0x0fd9, 0x00aa),
        Layout::ElgatoStudio,
        (2, 16),
        ImageSpec::new(144, 112, Jpeg, 0),
    ),
    elgato_grid(
        "elgato_module_6",
        "Elgato Module 6",
        0x00b8,
        (2, 3),
        ElgatoModule,
    ),
    elgato_grid(
        "elgato_module_15",
        "Elgato Module 15",
        0x00b9,
        (3, 5),
        ElgatoModule,
    ),
    elgato_grid(
        "elgato_module_15_scissor",
        "Elgato Module 15 scissor",
        0x00e4,
        (3, 5),
        ElgatoModule,
    ),
    elgato_grid(
        "elgato_module_32",
        "Elgato Module 32",
        0x00ba,
        (4, 8),
        ElgatoModule,
    ),
    DeviceModel {
        notes: "Aucun écran : seules les trois pédales sont lues.",
        ..elgato(
            "elgato_pedal",
            "Elgato Stream Deck Pedal",
            (0x0fd9, 0x0086),
            Layout::ElgatoPedal,
            (1, 3),
            ImageSpec::new(72, 72, Jpeg, 0),
        )
    },
    elgato(
        "corsair_galleon",
        "Corsair Galleon 100 SD",
        (0x1b1c, 0x2b18),
        Layout::Galleon,
        (4, 3),
        ImageSpec::new(160, 160, Jpeg, 0),
    ),
    // --- Ulanzi ---
    DeviceModel {
        // La troisième rangée ne compte que trois touches, suivies de la petite fenêtre.
        keys: 13,
        notes: "La petite fenêtre affiche l’heure ; elle n’est pas configurable.",
        ..model(
            "ulanzi_d200",
            "Ulanzi D200",
            (0x2207, 0x0019),
            Layout::UlanziD200,
            (3, 5),
            ImageSpec::new(196, 196, Png, 0),
            Protocol::Ulanzi,
        )
    },
    // --- Loupedeck et Razer : liaison série USB ---
    loupedeck(
        "loupedeck_live",
        "Loupedeck Live",
        (0x2ec2, 0x0004),
        Layout::LoupedeckLive,
        (3, 4),
        90,
    ),
    loupedeck(
        "loupedeck_live_s",
        "Loupedeck Live S",
        (0x2ec2, 0x0006),
        Layout::LoupedeckLiveS,
        (3, 5),
        90,
    ),
    loupedeck(
        "loupedeck_ct",
        "Loupedeck CT",
        (0x2ec2, 0x0003),
        Layout::LoupedeckCt,
        (3, 4),
        90,
    ),
    loupedeck(
        "loupedeck_ct_v2",
        "Loupedeck CT V2",
        (0x2ec2, 0x0007),
        Layout::LoupedeckCt,
        (3, 4),
        90,
    ),
    loupedeck(
        "razer_sc",
        "Razer Stream Controller",
        (0x1532, 0x0d06),
        Layout::LoupedeckLive,
        (3, 4),
        90,
    ),
    loupedeck(
        "razer_sc_x",
        "Razer Stream Controller X",
        (0x1532, 0x0d09),
        Layout::RazerX,
        (3, 5),
        96,
    ),
];
