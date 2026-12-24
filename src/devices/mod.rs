//! Périphériques reconnus : modèles, dispositions et traduction des rapports, sans ouverture HID.
//! La reconnaissance d'un modèle ne garantit pas que son protocole a été validé sur le matériel.

pub mod catalog;
pub mod checkup;
pub mod elgato;
pub mod fix;
pub mod layout;
pub mod loupedeck;
pub mod mirabox;
pub mod report;
pub mod test_assistant;
pub mod ulanzi;

pub use catalog::MODELS;
pub use fix::DeckFix;
pub use layout::{Address, Control, ImageFormat, ImageSpec, Layout, Surface, MAX_INPUTS};
use std::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Mirabox,
    Elgato,
    Ulanzi,
    /// Loupedeck et Razer Stream Controller, sur port série USB.
    Loupedeck,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    MiraboxV1,
    MiraboxV2,
    MiraboxV3,
    ElgatoV1,
    ElgatoV2,
    ElgatoMini,
    ElgatoModule,
    Ulanzi,
    Loupedeck,
}
impl Protocol {
    pub const fn family(self) -> Family {
        match self {
            Self::MiraboxV1 | Self::MiraboxV2 | Self::MiraboxV3 => Family::Mirabox,
            Self::Ulanzi => Family::Ulanzi,
            Self::Loupedeck => Family::Loupedeck,
            _ => Family::Elgato,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceModel {
    pub id: &'static str,
    pub name: &'static str,
    pub family: Family,
    pub vid: u16,
    pub pid: u16,
    pub layout: Layout,
    pub rows: u8,
    pub cols: u8,
    pub keys: u8,
    /// Image d'une touche de la grille.
    pub image: ImageSpec,
    /// Taille nominale ; D6 lit la taille reelle du descripteur HID.
    pub packet_len: u16,
    pub protocol: Protocol,
    /// Seul le D6 est valide par captures locales ; autres modeles experimentaux.
    pub verified: bool,
    pub notes: &'static str,
}

impl DeviceModel {
    pub fn is_d6(&self) -> bool {
        self.layout == Layout::FifineD6
    }
    /// Écrans annexes, distincts de la grille `rows` × `cols`.
    pub fn surfaces(&self) -> &'static [Surface] {
        self.layout.surfaces(self.protocol == Protocol::MiraboxV1)
    }
    pub fn controls(&self) -> &'static [Control] {
        self.layout.controls()
    }
    /// Emplacements qui affichent une image ; ils portent toujours les premiers indices.
    pub fn displays(&self) -> usize {
        if self.layout.keys_have_screens() {
            self.keys as usize + self.surfaces().len()
        } else {
            0
        }
    }
    /// Toutes les entrées configurables : touches, écrans annexes, puis commandes sans écran.
    pub fn inputs(&self) -> usize {
        self.keys as usize + self.surfaces().len() + self.controls().len()
    }
    pub fn surface(&self, index: usize) -> Option<&'static Surface> {
        self.surfaces().get(index.checked_sub(self.keys as usize)?)
    }
    pub fn control(&self, index: usize) -> Option<Control> {
        self.controls()
            .get(index.checked_sub(self.keys as usize + self.surfaces().len())?)
            .copied()
    }
    pub fn control_index(&self, control: Control) -> Option<usize> {
        let slot = self.controls().iter().position(|&c| c == control)?;
        Some(self.keys as usize + self.surfaces().len() + slot)
    }
    /// Image attendue par l'écran `index`, touche ou écran annexe.
    pub fn image_spec(&self, index: usize) -> Option<ImageSpec> {
        if index < self.keys as usize {
            self.layout.keys_have_screens().then_some(self.image)
        } else {
            self.surface(index).map(|surface| surface.image)
        }
    }
    /// Repère d'un emplacement : numéro de touche, S1 pour un écran annexe, M1 pour une molette.
    pub fn badge(&self, index: usize) -> String {
        if let Some(control) = self.control(index) {
            control.badge()
        } else if self.surface(index).is_some() {
            format!("S{}", index - self.keys as usize + 1)
        } else {
            format!("{:02}", index + 1)
        }
    }
    /// Les Mirabox v1 et v2 (hors D6) n'envoient qu'un rapport par appui, jamais de relâchement.
    pub fn press_only(&self) -> bool {
        !self.is_d6() && matches!(self.protocol, Protocol::MiraboxV1 | Protocol::MiraboxV2)
    }
}

/// Retrouve un modèle du catalogue par son nom affiché (ex. depuis `Event::DeviceModel`).
pub fn by_name(name: &str) -> Option<&'static DeviceModel> {
    MODELS.iter().find(|model| model.name == name)
}

/// Appui ou relâchement de l'entrée `0`, déjà exprimée dans l'ordre d'une page NovyDeck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputEvent(pub usize, pub bool);

/// Dernier état connu des entrées d'un deck branché.
#[derive(Debug, Default)]
pub struct InputState {
    down: Cell<u64>,
    /// Le deck a envoyé au moins un vrai relâchement : inutile de les simuler.
    releases: Cell<bool>,
    /// Correction du diagnostic : ce deck annonce ses relâchements.
    pub announces: Cell<bool>,
    /// Loupedeck : premier point de contact de chaque doigt, jusqu'à son retrait.
    touches: Cell<[Option<(u8, u8)>; 5]>,
}
impl InputState {
    pub fn is_down(&self, index: usize) -> bool {
        index < MAX_INPUTS && self.down.get() & (1 << index) != 0
    }
    /// Oublie les touches tenues (fin du test matériel).
    pub fn clear(&self) {
        self.down.set(0);
        self.touches.set([None; 5]);
    }
    /// Enregistre un état ; renvoie l'événement s'il change.
    fn edge(&self, index: usize, down: bool) -> Option<InputEvent> {
        if index >= MAX_INPUTS || self.is_down(index) == down {
            return None;
        }
        self.down.set(self.down.get() ^ (1 << index));
        Some(InputEvent(index, down))
    }
}
/// Appui complet d'une entrée qui n'annonce pas de relâchement.
fn tap(index: usize) -> [InputEvent; 2] {
    [InputEvent(index, true), InputEvent(index, false)]
}
/// Crans d'une molette : autant d'appuis complets, bornés pour qu'un geste vif reste maîtrisé.
fn ticks(model: &DeviceModel, knob: u8, amount: i8) -> Vec<InputEvent> {
    let control = if amount < 0 {
        Control::EncoderLeft(knob)
    } else {
        Control::EncoderRight(knob)
    };
    let count = usize::from(amount.unsigned_abs()).min(8);
    model
        .control_index(control)
        .map(|index| tap(index).repeat(count))
        .unwrap_or_default()
}

/// Traduit un rapport brut en événements, quel que soit le modèle.
/// `testing` : assistant matériel, qui veut les appuis sans relâchement ajouté.
pub fn decode(
    model: &DeviceModel,
    data: &[u8],
    state: &InputState,
    testing: bool,
) -> Vec<InputEvent> {
    match model.family {
        Family::Mirabox => mirabox::decode(model, data, state, testing),
        Family::Elgato => elgato::decode(model, data, state),
        Family::Ulanzi => ulanzi::decode(model, data, state),
        Family::Loupedeck => loupedeck::decode(model, data, state),
    }
}

/// Descripteur HID reduit : construire depuis hidapi plus tard, sans ouvrir le materiel ici.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidInfo {
    pub vid: u16,
    pub pid: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub interface: i32,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub path: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detection {
    Matched {
        info: HidInfo,
        model: &'static DeviceModel,
    },
    UnknownCandidate {
        info: HidInfo,
        reason: String,
    },
}

/// Comme `detect`, mais un modèle choisi par l'utilisateur l'emporte sur le catalogue.
pub fn detect_with(devices: &[HidInfo], fixes: &[DeckFix]) -> Vec<Detection> {
    let mut found = Vec::new();
    for fix in fixes {
        let Some(model) = fix.forced() else { continue };
        let mut interfaces: Vec<_> = devices
            .iter()
            .filter(|info| (info.vid, info.pid) == (fix.vid, fix.pid))
            .filter(|info| match model.family {
                Family::Mirabox => info.usage_page >= 0xff00,
                Family::Elgato | Family::Ulanzi => info.interface <= 0,
                Family::Loupedeck => false,
            })
            .collect();
        interfaces.sort_by_key(|info| (info.usage_page != 0xffa0, info.usage != 1));
        found.extend(interfaces.first().map(|info| Detection::Matched {
            info: (*info).clone(),
            model,
        }));
    }
    let rest: Vec<_> = devices
        .iter()
        .filter(|info| {
            !fixes
                .iter()
                .any(|fix| fix.forced().is_some() && (info.vid, info.pid) == (fix.vid, fix.pid))
        })
        .cloned()
        .collect();
    found.extend(detect(&rest));
    found
}

pub fn detect(devices: &[HidInfo]) -> Vec<Detection> {
    devices
        .iter()
        .filter_map(|info| {
            // Fabricants dont les VID désignent presque toujours un deck : un modèle inconnu
            // est alors signalé dans le rapport au lieu d'être ignoré.
            let known_vendor = matches!(
                info.vid,
                0x0fd9 | 0x5548 | 0x0300 | 0x3142 | 0x6602 | 0x6603
            );
            // Les clones emploient des VID génériques que d'autres produits peuvent porter :
            // seule l'interface propre à cette famille de decks est alors retenue.
            let deck_interface = info.usage_page == 0xffa0 && info.usage == 1;
            let model = MODELS
                .iter()
                .find(|m| (m.vid, m.pid) == (info.vid, info.pid));
            let Some(model) = model else {
                return known_vendor.then(|| Detection::UnknownCandidate {
                    info: info.clone(),
                    reason: format!(
                        "VID connu 0x{:04x}, PID inconnu 0x{:04x} : modele experimental a identifier",
                        info.vid, info.pid
                    ),
                });
            };
            let right_interface = match model.family {
                _ if model.id == "akp153e_rev2" => info.interface == 0 && deck_interface,
                Family::Mirabox if known_vendor => info.usage_page >= 0xff00,
                Family::Mirabox => deck_interface,
                // Le Galleon est aussi un clavier : seule cette collection pilote les écrans.
                Family::Elgato if model.layout == Layout::Galleon => {
                    info.interface == 0 && info.usage == 1
                }
                Family::Elgato | Family::Ulanzi => info.interface == 0,
                // Trouvé par son port série, jamais par une interface HID.
                Family::Loupedeck => false,
            };
            if right_interface {
                Some(Detection::Matched {
                    info: info.clone(),
                    model,
                })
            } else {
                known_vendor.then(|| Detection::UnknownCandidate {
                    info: info.clone(),
                    reason: format!(
                        "Interface HID non retenue pour {} : usage_page=0x{:04x}, interface={}",
                        model.name, info.usage_page, info.interface
                    ),
                })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ligne d'un modèle dans `docs/DECKS.md`.
    fn documented(model: &DeviceModel) -> String {
        let count =
            |wanted: fn(&Control) -> bool| model.controls().iter().filter(|c| wanted(c)).count();
        let touch = model.surfaces().iter().filter(|s| s.touch).count();
        let parts = [
            (touch, "écran tactile", "écrans tactiles"),
            (model.surfaces().len() - touch, "écran", "écrans"),
            (
                count(|c| matches!(c, Control::EncoderRight(_))),
                "molette",
                "molettes",
            ),
            (
                count(|c| matches!(c, Control::LeverPress(_))),
                "levier",
                "leviers",
            ),
            (
                count(|c| matches!(c, Control::Button(_))),
                "bouton",
                "boutons",
            ),
            (
                count(|c| matches!(c, Control::Touch(_))),
                "touche sensitive",
                "touches sensitives",
            ),
            (
                count(|c| matches!(c, Control::SwipeRight)),
                "glissement",
                "glissements",
            ),
        ];
        let extras: Vec<_> = parts
            .iter()
            .filter(|(count, ..)| *count > 0)
            .map(|(count, one, many)| format!("{count} {}", if *count > 1 { many } else { one }))
            .collect();
        format!(
            "| {} | {:04X}:{:04X} | {} ({} × {}) | {} | {} |",
            model.name,
            model.vid,
            model.pid,
            model.keys,
            model.rows,
            model.cols,
            if extras.is_empty() {
                "—".into()
            } else {
                extras.join(", ")
            },
            if model.verified {
                "**Validé**"
            } else {
                "Expérimental"
            }
        )
    }
    /// La liste publiée suit le catalogue ; `NOVYDECK_DECKS_OUTPUT` écrit le tableau à jour.
    #[test]
    fn the_deck_list_matches_the_catalogue() {
        let table: Vec<_> = MODELS.iter().map(documented).collect();
        if let Some(path) = std::env::var_os("NOVYDECK_DECKS_OUTPUT") {
            std::fs::write(path, table.join("\n")).unwrap();
            return;
        }
        let document = include_str!("../../docs/DECKS.md");
        for line in table {
            assert!(document.contains(&line), "absent de docs/DECKS.md : {line}");
        }
    }
    fn info(vid: u16, pid: u16, page: u16, interface: i32) -> HidInfo {
        HidInfo {
            vid,
            pid,
            usage_page: page,
            usage: 1,
            interface,
            product: None,
            manufacturer: None,
            path: "chemin fictif".into(),
        }
    }
    #[test]
    fn table_is_consistent_and_unambiguous() {
        assert!(!MODELS.is_empty());
        for (i, m) in MODELS.iter().enumerate() {
            // La fenêtre d'horloge du D200 occupe deux cases de sa dernière rangée.
            let missing = if m.layout == Layout::UlanziD200 { 2 } else { 0 };
            assert_eq!(m.keys + missing, m.rows * m.cols, "{}", m.id);
            assert_eq!(m.family, m.protocol.family());
            for image in std::iter::once(m.image).chain(m.surfaces().iter().map(|s| s.image)) {
                assert!([0, 90, 180, 270].contains(&image.rotation));
                assert!(!m.layout.keys_have_screens() || image.width > 0 && image.height > 0);
            }
            assert!(m.packet_len > 0);
            assert!(
                MODELS[..i]
                    .iter()
                    .all(|other| other.id != m.id && (other.vid, other.pid) != (m.vid, m.pid)),
                "{}",
                m.id
            );
            assert_eq!(m.verified, ["fifine_d6", "elgato_original"].contains(&m.id));
            assert!(MODELS[..i].iter().all(|other| other.name != m.name));
            assert!(m.inputs() <= MAX_INPUTS, "{} : trop d'entrées", m.id);
            assert!(m.displays() <= m.inputs());
        }
    }
    #[test]
    fn d6_filter_is_identical_to_existing_device_code() {
        for page in [0, 0xfeff, 0xff00, 0xffff] {
            for (vid, pid) in [(0x3142, 0x0060), (0x3142, 0x0061), (0x0300, 0x1001)] {
                let dev = info(vid, pid, page, -1);
                let matched = detect(&[dev]).iter().any(
                    |d| matches!(d, Detection::Matched { model, .. } if model.id == "fifine_d6"),
                );
                assert_eq!(matched, vid == 0x3142 && pid == 0x0060 && page >= 0xff00);
            }
        }
    }
    #[test]
    fn unknown_pid_and_interface_are_candidates() {
        assert!(matches!(
            detect(&[info(0x0fd9, 0xdead, 0, 0)])[0],
            Detection::UnknownCandidate { .. }
        ));
        assert!(matches!(
            detect(&[info(0x3142, 0x0060, 0, 0)])[0],
            Detection::UnknownCandidate { .. }
        ));
        assert!(matches!(
            detect(&[info(0x0fd9, 0x0080, 0, 1)])[0],
            Detection::UnknownCandidate { .. }
        ));
        assert!(detect(&[info(0x9999, 1, 0, 0)]).is_empty());
        assert!(matches!(
            detect(&[info(0x0fd9, 0x0080, 0, 0)])[0],
            Detection::Matched { .. }
        ));
        assert!(
            matches!(detect(&[info(0x0300, 0x1001, 0xff00, 0)])[0], Detection::Matched { model, .. } if model.id == "akp03")
        );
    }
    #[test]
    fn clones_on_generic_vendor_ids_need_the_deck_interface() {
        for (vid, pid, id) in [
            (0x1500, 0x3003, "soomfon_sc"),
            (0x0b00, 0x1001, "msd_two"),
            (0x0200, 0x2000, "redragon_ss551"),
        ] {
            assert!(
                matches!(detect(&[info(vid, pid, 0xffa0, 0)])[0], Detection::Matched { model, .. } if model.id == id)
            );
            // A mouse or keyboard sharing the vendor id must not even be reported.
            assert!(detect(&[info(vid, pid, 0xff00, 0)]).is_empty());
            assert!(detect(&[info(vid, pid, 1, 1)]).is_empty());
        }
    }
    #[test]
    fn controls_follow_the_displays_and_round_trip() {
        for (id, displays, inputs) in [
            ("fifine_d6", 15, 15),
            ("akp153", 18, 18),
            ("akp153e_rev2", 18, 18),
            ("n3", 6, 18),
            ("elgato_plus", 12, 26),
            ("elgato_neo", 9, 11),
            ("elgato_pedal", 0, 3),
            ("elgato_xl", 32, 32),
        ] {
            let model = MODELS.iter().find(|m| m.id == id).unwrap();
            assert_eq!(
                (model.displays(), model.inputs()),
                (displays, inputs),
                "{id}"
            );
            for &control in model.controls() {
                let index = model.control_index(control).unwrap();
                assert!(index >= model.displays() && index < model.inputs());
                assert_eq!(model.control(index), Some(control));
            }
            assert_eq!(model.control(0), None);
        }
    }
    #[test]
    fn akp153e_rev2_vendor_interface_only() {
        let vendor = info(0x0300, 0x3010, 0xffa0, 0);
        let mut keyboard = info(0x0300, 0x3010, 1, 1);
        keyboard.usage = 6;
        let results = detect(&[vendor, keyboard]);
        assert!(
            matches!(results[0], Detection::Matched { model, .. } if model.id == "akp153e_rev2")
        );
        assert!(matches!(results[1], Detection::UnknownCandidate { .. }));
        for (page, interface, usage) in [(0xffa0, 1, 1), (0xff00, 0, 1), (0xffa0, 0, 6)] {
            let mut other = info(0x0300, 0x3010, page, interface);
            other.usage = usage;
            assert!(matches!(
                detect(&[other])[0],
                Detection::UnknownCandidate { .. }
            ));
        }
        let model = MODELS.iter().find(|m| m.id == "akp153e_rev2").unwrap();
        assert_eq!((model.rows, model.cols, model.keys), (3, 5, 15));
        assert_eq!(
            (
                model.image.format,
                model.image.width,
                model.image.height,
                model.packet_len,
                model.protocol
            ),
            (ImageFormat::Jpeg, 95, 95, 1024, Protocol::MiraboxV3)
        );
    }
}
