//! Disposition physique de chaque famille : touches, écrans annexes, molettes, boutons, leviers.
//! Un modèle désigne sa disposition ; le pilote et l'interface en déduisent tout le reste.
//!
//! Ordre des indices d'une page, commun à tous les decks :
//! 1. les touches de la grille, ligne par ligne ;
//! 2. les écrans annexes (bande tactile, colonne latérale, mini-écrans) ;
//! 3. les commandes sans écran (molettes, boutons nus, leviers, zones tactiles).

/// Nombre maximal d'entrées configurables par page, tous decks confondus.
pub const MAX_INPUTS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Jpeg,
    Bmp,
    Png,
    /// Pixels bruts 5-6-5 petit-boutistes.
    Rgb565,
}

/// Image attendue par un écran. La rotation est horaire et suivie des miroirs éventuels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSpec {
    /// Dimensions de l'image droite, avant rotation.
    pub width: u16,
    pub height: u16,
    pub format: ImageFormat,
    pub rotation: u16,
    pub mirror_x: bool,
    pub mirror_y: bool,
}
impl ImageSpec {
    pub const fn new(width: u16, height: u16, format: ImageFormat, rotation: u16) -> Self {
        Self {
            width,
            height,
            format,
            rotation,
            mirror_x: false,
            mirror_y: false,
        }
    }
    pub const fn mirrored(mut self) -> Self {
        self.mirror_x = true;
        self.mirror_y = true;
        self
    }
}

/// Où écrire l'image d'un écran annexe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Address {
    /// Numéro d'image Mirabox (commande BAT).
    Tag(u8),
    /// Rectangle d'un écran continu (bande Elgato, bandes Loupedeck).
    Region { x: u16, y: u16 },
    /// Bandeau d'information du Stream Deck Neo, écrit en entier.
    NeoInfo,
}

/// Écran annexe : il affiche une image comme une touche, sans appartenir à la grille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Surface {
    pub address: Address,
    pub image: ImageSpec,
    /// Faux : affichage seul, aucun appui n'est jamais reçu.
    pub touch: bool,
}

/// Commande physique sans écran. Elle se configure comme une touche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Button(u8),
    EncoderPress(u8),
    EncoderLeft(u8),
    EncoderRight(u8),
    LeverPress(u8),
    LeverLeft(u8),
    LeverRight(u8),
    Touch(u8),
    SwipeLeft,
    SwipeRight,
}
impl Control {
    /// Repère court affiché sur la maquette et dans l'éditeur.
    pub fn badge(self) -> String {
        match self {
            Self::Button(n) => format!("B{}", n + 1),
            Self::EncoderPress(n) => format!("M{}", n + 1),
            Self::EncoderLeft(n) => format!("M{} −", n + 1),
            Self::EncoderRight(n) => format!("M{} +", n + 1),
            Self::LeverPress(n) => format!("L{}", n + 1),
            Self::LeverLeft(n) => format!("L{} ←", n + 1),
            Self::LeverRight(n) => format!("L{} →", n + 1),
            Self::Touch(n) => format!("T{}", n + 1),
            Self::SwipeLeft => "G ←".into(),
            Self::SwipeRight => "G →".into(),
        }
    }
    /// Cran ou glissement : un événement instantané, sans relâchement ni rebond à filtrer.
    pub fn is_momentary(self) -> bool {
        matches!(
            self,
            Self::EncoderLeft(_) | Self::EncoderRight(_) | Self::SwipeLeft | Self::SwipeRight
        )
    }
}

macro_rules! controls {
    ([$($before:expr),*], knobs $($knob:literal)*, [$($after:expr),*]) => {
        &[
            $($before,)*
            $(Control::EncoderPress($knob), Control::EncoderLeft($knob), Control::EncoderRight($knob),)*
            $($after,)*
        ]
    };
}
const B0: Control = Control::Button(0);
const B1: Control = Control::Button(1);
const B2: Control = Control::Button(2);

const LEVERS: &[Control] = &[
    Control::LeverPress(0),
    Control::LeverLeft(0),
    Control::LeverRight(0),
    Control::LeverPress(1),
    Control::LeverLeft(1),
    Control::LeverRight(1),
];
const LOUPEDECK_LIVE: &[Control] = controls!(
    [
        B0,
        B1,
        B2,
        Control::Button(3),
        Control::Button(4),
        Control::Button(5),
        Control::Button(6),
        Control::Button(7)
    ],
    knobs 0 1 2 3 4 5,
    []
);
/// Le CT ajoute douze boutons carrés et une grande molette centrale à écran tactile.
const LOUPEDECK_CT: &[Control] = controls!(
    [
        B0,
        B1,
        B2,
        Control::Button(3),
        Control::Button(4),
        Control::Button(5),
        Control::Button(6),
        Control::Button(7),
        Control::Button(8),
        Control::Button(9),
        Control::Button(10),
        Control::Button(11),
        Control::Button(12),
        Control::Button(13),
        Control::Button(14),
        Control::Button(15),
        Control::Button(16),
        Control::Button(17),
        Control::Button(18),
        Control::Button(19)
    ],
    knobs 0 1 2 3 4 5,
    [Control::EncoderLeft(6), Control::EncoderRight(6)]
);

const fn akp153_side(tag: u8, size: u16) -> Surface {
    Surface {
        address: Address::Tag(tag),
        image: ImageSpec::new(size, size, ImageFormat::Jpeg, 90).mirrored(),
        // Un écran d'affichage au bord du boîtier, sans dalle tactile.
        touch: false,
    }
}
const AKP153_SIDE_V1: &[Surface] = &[
    akp153_side(16, 85),
    akp153_side(17, 85),
    akp153_side(18, 85),
];
const AKP153_SIDE_V3: &[Surface] = &[
    akp153_side(16, 82),
    akp153_side(17, 82),
    akp153_side(18, 82),
];
const fn n4_zone(tag: u8) -> Surface {
    Surface {
        address: Address::Tag(tag),
        image: ImageSpec::new(176, 112, ImageFormat::Jpeg, 180),
        touch: true,
    }
}
const fn n1_screen(tag: u8) -> Surface {
    Surface {
        address: Address::Tag(tag),
        image: ImageSpec::new(64, 64, ImageFormat::Jpeg, 0),
        touch: false,
    }
}
const fn region(x: u16, y: u16, image: ImageSpec, touch: bool) -> Surface {
    Surface {
        address: Address::Region { x, y },
        image,
        touch,
    }
}
const PLUS_ZONE: ImageSpec = ImageSpec::new(200, 100, ImageFormat::Jpeg, 0);
const PLUS_XL_ZONE: ImageSpec = ImageSpec::new(200, 100, ImageFormat::Jpeg, 270);
const GALLEON_ZONE: ImageSpec = ImageSpec::new(240, 384, ImageFormat::Jpeg, 0);
const LOUPEDECK_ZONE: ImageSpec = ImageSpec::new(60, 90, ImageFormat::Rgb565, 0);
const LOUPEDECK_SIDES: &[Surface] = &[
    region(0, 0, LOUPEDECK_ZONE, true),
    region(0, 90, LOUPEDECK_ZONE, true),
    region(0, 180, LOUPEDECK_ZONE, true),
    region(420, 0, LOUPEDECK_ZONE, true),
    region(420, 90, LOUPEDECK_ZONE, true),
    region(420, 180, LOUPEDECK_ZONE, true),
];

/// Une variante par agencement physique réellement distinct.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layout {
    /// Fifine D6 : boîtier d'origine de NovyDeck.
    FifineD6,
    /// Grille 3 × 5 seule de la famille Mirabox 293.
    Mirabox293,
    /// AKP153 et 293S : 3 × 5 touches et une colonne d'écran S1 à S3 à droite.
    Akp153,
    /// AKP815 : pavé d'écran vertical, 5 lignes de 3 touches.
    Akp815,
    /// AKP03 et N3 : 2 × 3 touches, trois boutons, une grande molette et deux petites.
    Akp03,
    /// AKP05 et N4 : 2 × 5 touches, bande tactile en quatre zones et quatre molettes.
    N4,
    /// N1 : boîtier vertical, 5 × 3 touches, trois mini-écrans, deux boutons, une molette.
    N1,
    /// M18 : 3 × 5 touches et trois boutons ronds.
    M18,
    /// M3 : 3 × 5 touches et trois molettes en colonne à droite.
    M3,
    /// Stream Dock XL : 4 × 8 touches et deux leviers.
    MiraboxXl,
    /// Stream Dock Mini : 2 × 3 touches et deux leviers.
    MiraboxMini,
    /// K1 Pro : clavier avec 2 × 3 touches et trois molettes.
    K1Pro,
    /// H1 Pro : station d'accueil avec 3 × 4 touches.
    H1Pro,
    /// Stream Deck classiques, Mini, XL et modules : une grille seule.
    ElgatoGrid,
    ElgatoNeo,
    ElgatoPlus,
    ElgatoPlusXl,
    ElgatoStudio,
    ElgatoPedal,
    /// Corsair Galleon 100 SD : clavier avec pavé 4 × 3, écran et deux molettes.
    Galleon,
    /// Ulanzi D200 : treize touches et une petite fenêtre large, qui affiche l'heure.
    UlanziD200,
    LoupedeckLive,
    LoupedeckCt,
    LoupedeckLiveS,
    /// Razer Stream Controller X : 3 × 5 touches, sans molette.
    RazerX,
}
impl Layout {
    /// Écrans annexes. `older` : premières révisions, dont les images ont une autre taille.
    pub fn surfaces(self, older: bool) -> &'static [Surface] {
        match self {
            Self::Akp153 if older => AKP153_SIDE_V1,
            Self::Akp153 => AKP153_SIDE_V3,
            Self::N4 => &const { [n4_zone(1), n4_zone(2), n4_zone(3), n4_zone(4)] },
            Self::N1 => &const { [n1_screen(16), n1_screen(17), n1_screen(18)] },
            Self::ElgatoPlus => {
                &const {
                    [
                        region(0, 0, PLUS_ZONE, true),
                        region(200, 0, PLUS_ZONE, true),
                        region(400, 0, PLUS_ZONE, true),
                        region(600, 0, PLUS_ZONE, true),
                    ]
                }
            }
            Self::ElgatoPlusXl => {
                &const {
                    [
                        region(0, 0, PLUS_XL_ZONE, true),
                        region(200, 0, PLUS_XL_ZONE, true),
                        region(400, 0, PLUS_XL_ZONE, true),
                        region(600, 0, PLUS_XL_ZONE, true),
                        region(800, 0, PLUS_XL_ZONE, true),
                        region(1000, 0, PLUS_XL_ZONE, true),
                    ]
                }
            }
            Self::ElgatoNeo => {
                &const {
                    [Surface {
                        address: Address::NeoInfo,
                        image: ImageSpec::new(248, 58, ImageFormat::Jpeg, 0).mirrored(),
                        touch: false,
                    }]
                }
            }
            Self::Galleon => {
                &const {
                    [
                        region(0, 0, GALLEON_ZONE, false),
                        region(240, 0, GALLEON_ZONE, false),
                        region(480, 0, GALLEON_ZONE, false),
                    ]
                }
            }
            Self::LoupedeckLive | Self::LoupedeckCt => LOUPEDECK_SIDES,
            _ => &[],
        }
    }
    pub fn controls(self) -> &'static [Control] {
        match self {
            Self::Akp03 => controls!([B0, B1, B2], knobs 0 1 2, []),
            Self::N4 | Self::ElgatoPlus => {
                controls!([], knobs 0 1 2 3, [Control::SwipeLeft, Control::SwipeRight])
            }
            Self::ElgatoPlusXl => {
                controls!([], knobs 0 1 2 3 4 5, [Control::SwipeLeft, Control::SwipeRight])
            }
            Self::N1 => controls!([B0, B1], knobs 0, []),
            Self::M18 => &[B0, B1, B2],
            Self::M3 | Self::K1Pro => controls!([], knobs 0 1 2, []),
            Self::MiraboxXl | Self::MiraboxMini => LEVERS,
            Self::ElgatoNeo => &[Control::Touch(0), Control::Touch(1)],
            Self::ElgatoStudio | Self::Galleon => controls!([], knobs 0 1, []),
            Self::LoupedeckLive => LOUPEDECK_LIVE,
            Self::LoupedeckCt => LOUPEDECK_CT,
            Self::LoupedeckLiveS => {
                controls!([B0, B1, B2, Control::Button(3)], knobs 0 1, [])
            }
            _ => &[],
        }
    }
    /// Les pédales n'ont aucun écran ; toutes les autres grilles affichent une image par touche.
    pub fn keys_have_screens(self) -> bool {
        self != Self::ElgatoPedal
    }
}
