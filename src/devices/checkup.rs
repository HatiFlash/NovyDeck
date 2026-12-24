//! Contrôle complet d'un deck : ce qui a été vérifié, ce qui a été réparé et chaque rapport reçu.
//! État pur : aucun accès HID, le pilote affiche les mires et transmet ce qu'il reçoit.
use super::{Control, DeviceModel, InputEvent};
use std::collections::BTreeMap;

/// Contrôles, dans l'ordre où ils sont proposés.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Check {
    /// Le deck s'ouvre et accepte les images.
    Link,
    Direction,
    Size,
    Colours,
    Placement,
    /// Écrans annexes : colonne latérale, bande, mini-écrans.
    Sides,
    Brightness,
    Motion,
    Keys,
    /// Molettes : chaque cran arrive, dans le bon sens, et l'écran suit.
    Knobs,
    Hold,
    Fast,
    Together,
    /// L'affichage tient, sans retour du logo du fabricant.
    Stays,
    Replug,
}
pub const SCREENS: [Check; 7] = [
    Check::Direction,
    Check::Size,
    Check::Colours,
    Check::Placement,
    Check::Sides,
    Check::Brightness,
    Check::Motion,
];
pub const GESTURES: [Check; 6] = [
    Check::Knobs,
    Check::Hold,
    Check::Fast,
    Check::Together,
    Check::Stays,
    Check::Replug,
];
impl Check {
    /// Contrôles qui ont un sens sur ce modèle.
    pub fn all(model: Option<&DeviceModel>) -> Vec<Self> {
        let screens = model.is_none_or(|model| model.displays() > 0);
        std::iter::once(Self::Link)
            .chain(SCREENS)
            .chain([Self::Keys])
            .chain(GESTURES)
            .filter(|check| match check {
                Self::Sides => model.is_some_and(|model| !model.surfaces().is_empty()),
                Self::Knobs => model.is_some_and(|model| !knobs(model).is_empty()),
                Self::Stays => screens,
                check => screens || !SCREENS.contains(check),
            })
            .collect()
    }
    /// Nom dans le rapport, toujours en français : il est lu par le mainteneur.
    pub fn report_name(self) -> &'static str {
        match self {
            Self::Link => "Connexion",
            Self::Direction => "Sens des images",
            Self::Size => "Taille des images",
            Self::Colours => "Couleurs",
            Self::Placement => "Place des images",
            Self::Sides => "Écrans annexes",
            Self::Brightness => "Luminosité",
            Self::Motion => "Fluidité",
            Self::Keys => "Touches et commandes",
            Self::Knobs => "Molettes",
            Self::Hold => "Appui long",
            Self::Fast => "Appuis rapides",
            Self::Together => "Deux touches à la fois",
            Self::Stays => "Affichage stable",
            Self::Replug => "Débranchement",
        }
    }
}
/// Molettes du deck : numéro, puis entrées « vers la gauche » et « vers la droite ».
pub fn knobs(model: &DeviceModel) -> Vec<(u8, usize, usize)> {
    model
        .controls()
        .iter()
        .filter_map(|control| match control {
            Control::EncoderLeft(n) => Some((
                *n,
                model.control_index(*control)?,
                model.control_index(Control::EncoderRight(*n))?,
            )),
            _ => None,
        })
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    Fixed,
    /// Limite du deck, sans conséquence.
    Limit,
    Problem,
    Skipped,
}
impl Outcome {
    pub fn report_name(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Fixed => "réparé",
            Self::Limit => "limite du deck",
            Self::Problem => "PROBLÈME",
            Self::Skipped => "passé",
        }
    }
}

/// Mire affichée sur le deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Pattern {
    #[default]
    Numbers,
    /// Cadre au bord de l'image et cercle au centre : coupe et déformation se voient.
    Frame,
    Colours,
    /// Un seul écran allumé.
    Lit(usize),
    /// Barre qui défile, aussi vite que le deck l'accepte.
    Motion,
    /// Niveau de 0 à 100 % sur tous les écrans, piloté par une molette.
    Level(u8),
}
/// Couleurs de la mire, une par touche et en boucle.
pub const COLOURS: [[u8; 3]; 5] = [
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 255],
    [0, 0, 0],
];
/// Fond des écrans annexes pendant le test des numéros.
pub const SIDES: [[u8; 3]; 3] = [[24, 98, 176], [22, 122, 72], [158, 84, 20]];
impl Pattern {
    /// Image droite de l'écran `index` ; vide pour les numéros, dessinés avec une police.
    pub fn image(self, index: usize, side: u32, step: u32) -> Option<image::RgbImage> {
        use image::Rgb;
        let last = side.saturating_sub(1).max(1);
        Some(match self {
            Self::Numbers => return None,
            Self::Frame => {
                let line = (side / 14).max(2);
                let (centre, radius) = (last as f32 / 2.0, side as f32 * 0.28);
                image::RgbImage::from_fn(side, side, |x, y| {
                    let edge = x.min(y).min(last - x.min(last)).min(last - y.min(last));
                    let from = (x as f32 - centre).hypot(y as f32 - centre);
                    if edge < line {
                        Rgb([255, 210, 0])
                    } else if (from - radius).abs() < line as f32 / 2.0 {
                        Rgb([255, 255, 255])
                    } else {
                        Rgb([16, 32, 60])
                    }
                })
            }
            Self::Colours => {
                image::RgbImage::from_pixel(side, side, Rgb(COLOURS[index % COLOURS.len()]))
            }
            Self::Lit(lit) => image::RgbImage::from_pixel(
                side,
                side,
                Rgb(if lit == index {
                    [40, 220, 90]
                } else {
                    [0, 0, 0]
                }),
            ),
            Self::Level(level) => {
                let top = side - side * u32::from(level.min(100)) / 100;
                image::RgbImage::from_fn(side, side, |_, y| {
                    Rgb(if y >= top {
                        [72, 155, 244]
                    } else {
                        [12, 18, 30]
                    })
                })
            }
            Self::Motion => {
                let bar = (side / 5).max(1);
                let at = (step * bar / 2 + index as u32 * bar / 3) % side;
                image::RgbImage::from_fn(side, side, |x, _| {
                    if (x + side - at) % side < bar {
                        Rgb([90, 170, 255])
                    } else {
                        Rgb([12, 18, 30])
                    }
                })
            }
        })
    }
}

/// Un rapport reçu pendant le contrôle.
#[derive(Clone, Debug)]
pub struct Received {
    pub at: u64,
    pub raw: Vec<u8>,
    pub events: Vec<InputEvent>,
}
const TRACE: usize = 400;

/// Débit mesuré : images envoyées, durée totale et image la plus lente, en millisecondes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Speed {
    pub images: u32,
    pub ms: u32,
    pub slowest: u32,
}
impl Speed {
    pub fn per_second(self) -> f32 {
        self.images as f32 * 1000.0 / self.ms.max(1) as f32
    }
}

/// Résultat d'un geste, traduit par l'interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// Rien reçu pour l'instant, ou geste en cours.
    Waiting,
    /// Appui long : durée entre l'appui et le relâchement, en millisecondes.
    Held(u64),
    /// Le protocole prévu ignore les relâchements, mais ce deck les envoie.
    HiddenRelease(u64),
    /// Aucun relâchement : l'appui long ne peut pas marcher.
    NoRelease,
    /// Appuis comptés et plus petit écart entre deux, en millisecondes.
    Presses(usize, u64),
    /// Deux touches différentes reçues, et tenues ensemble ou non.
    Two(bool),
    One,
}

#[derive(Default)]
pub struct Checkup {
    results: BTreeMap<Check, (Outcome, String)>,
    /// Ce que le deck dit de lui-même.
    pub identity: Vec<String>,
    pub speed: Option<Speed>,
    pub trace: Vec<Received>,
    /// Rapports du geste en cours : complets, même quand `trace` est pleine.
    heard: Vec<Received>,
    /// (emplacement allumé, emplacement touché)
    pub lit: Vec<(usize, usize)>,
    /// Débranchement : instant de la coupure.
    gone: Option<u64>,
    pub waiting_replug: bool,
}
impl Checkup {
    pub fn get(&self, check: Check) -> Option<Outcome> {
        self.results.get(&check).map(|(outcome, _)| *outcome)
    }
    pub fn detail(&self, check: Check) -> &str {
        self.results.get(&check).map_or("", |(_, detail)| detail)
    }
    pub fn set(&mut self, check: Check, outcome: Outcome, detail: impl Into<String>) {
        // Un contrôle refait après une correction, et réussi, reste noté « réparé ».
        let outcome = match (self.get(check), outcome) {
            (Some(Outcome::Fixed), Outcome::Ok) => return,
            _ => outcome,
        };
        self.results.insert(check, (outcome, detail.into()));
    }
    pub fn forget(&mut self, check: Check) {
        self.results.remove(&check);
    }
    pub fn count(&self, outcome: Outcome) -> usize {
        self.results.values().filter(|(o, _)| *o == outcome).count()
    }
    /// Premier contrôle de la liste qui n'a pas encore de résultat.
    pub fn next(&self, among: &[Check]) -> Option<Check> {
        among
            .iter()
            .copied()
            .find(|check| !self.results.contains_key(check))
    }
    pub fn receive(&mut self, at: u64, raw: Vec<u8>, events: Vec<InputEvent>) {
        let received = Received { at, raw, events };
        if self.trace.len() < TRACE {
            self.trace.push(received.clone());
        }
        if self.heard.len() < 10 * TRACE {
            self.heard.push(received);
        }
    }
    /// Oublie ce qui précède : le geste demandé commence maintenant.
    pub fn listen(&mut self) {
        self.heard.clear();
    }
    pub fn heard_nothing(&self) -> bool {
        self.heard.is_empty()
    }
    fn presses(&self) -> Vec<(u64, usize)> {
        self.heard
            .iter()
            .flat_map(|r| {
                r.events
                    .iter()
                    .filter(|event| event.1)
                    .map(|event| (r.at, event.0))
            })
            .collect()
    }
    /// Touche gardée appuyée deux secondes. `press_only` : le pilote ajoute lui-même les
    /// relâchements, seuls les rapports bruts disent si le deck en envoie.
    pub fn hold(&self, now: u64, press_only: bool) -> Gesture {
        let Some(&(start, key)) = self.presses().first() else {
            return Gesture::Waiting;
        };
        if press_only {
            let again = self
                .presses()
                .into_iter()
                .find(|&(at, index)| index == key && at > start + 300);
            if let Some((at, _)) = again {
                return Gesture::HiddenRelease(at - start);
            }
        } else {
            let release = self
                .heard
                .iter()
                .find(|r| r.events.contains(&InputEvent(key, false)));
            if let Some(release) = release {
                return Gesture::Held(release.at - start);
            }
        }
        if now > start + 5000 {
            Gesture::NoRelease
        } else {
            Gesture::Waiting
        }
    }
    /// Cinq appuis rapides sur la même touche.
    pub fn fast(&self, now: u64) -> Gesture {
        let presses = self.presses();
        let Some(&(last, _)) = presses.last() else {
            return Gesture::Waiting;
        };
        if now < last + 1500 {
            return Gesture::Waiting;
        }
        let gap = presses
            .windows(2)
            .map(|pair| pair[1].0 - pair[0].0)
            .min()
            .unwrap_or(0);
        Gesture::Presses(presses.len(), gap)
    }
    /// Deux touches appuyées ensemble.
    pub fn together(&self, now: u64) -> Gesture {
        let presses = self.presses();
        let Some(&(start, first)) = presses.first() else {
            return Gesture::Waiting;
        };
        let second = presses
            .iter()
            .find(|&&(at, index)| index != first && at <= start + 1500);
        if let Some(&(at, _)) = second {
            let released = self
                .heard
                .iter()
                .any(|r| r.at < at && r.events.contains(&InputEvent(first, false)));
            return Gesture::Two(!released);
        }
        if now > start + 2000 {
            Gesture::One
        } else {
            Gesture::Waiting
        }
    }
    /// Crans reçus d'une molette, vers la gauche et vers la droite.
    pub fn turns(&self, (_, left, right): (u8, usize, usize)) -> (usize, usize) {
        let presses = self.presses();
        let count = |wanted| presses.iter().filter(|(_, index)| *index == wanted).count();
        (count(left), count(right))
    }
    /// Niveau affiché : la dernière molette tournée part du milieu, 5 % par cran.
    pub fn level(&self, knobs: &[(u8, usize, usize)]) -> u8 {
        let presses = self.presses();
        let last = presses
            .iter()
            .rev()
            .find_map(|&(_, index)| knobs.iter().find(|k| k.1 == index || k.2 == index));
        let Some(&(_, left, right)) = last else {
            return 50;
        };
        presses.iter().fold(50, |level: u8, &(_, index)| {
            if index == left {
                level.saturating_sub(5)
            } else if index == right {
                (level + 5).min(100)
            } else {
                level
            }
        })
    }
    /// Plus petit écart entre deux crans : la réactivité réelle du deck.
    pub fn quickest(&self) -> Option<u64> {
        self.presses()
            .windows(2)
            .map(|pair| pair[1].0 - pair[0].0)
            .min()
    }
    /// Suit la connexion pendant le débranchement ; rend la durée de l'absence au retour.
    pub fn linked(&mut self, at: u64, connected: bool) -> Option<u64> {
        if !self.waiting_replug {
            return None;
        }
        if !connected {
            self.gone.get_or_insert(at);
            return None;
        }
        let gone = self.gone.take()?;
        self.waiting_replug = false;
        Some(at - gone)
    }
    pub fn is_gone(&self) -> bool {
        self.gone.is_some()
    }
    pub fn start_replug(&mut self) {
        self.waiting_replug = true;
        self.gone = None;
    }
    /// Lignes « contrôle : résultat » du rapport, dans l'ordre du contrôle.
    pub fn lines(&self, model: Option<&DeviceModel>) -> Vec<(String, String, String)> {
        Check::all(model)
            .into_iter()
            .map(|check| {
                let outcome = self.get(check).map_or("non fait", Outcome::report_name);
                (
                    check.report_name().into(),
                    outcome.into(),
                    self.detail(check).into(),
                )
            })
            .collect()
    }
    /// Tous les rapports reçus, pour comprendre un deck sans l'avoir en main.
    pub fn trace_text(&self) -> String {
        self.trace
            .iter()
            .map(|r| {
                let events: Vec<_> = r
                    .events
                    .iter()
                    .map(|InputEvent(index, down)| {
                        format!("{}{}", index + 1, if *down { "↓" } else { "↑" })
                    })
                    .collect();
                format!(
                    "+{} ms | {} | {}\n",
                    r.at,
                    super::report::hex(&r.raw),
                    if events.is_empty() {
                        "non reconnu".into()
                    } else {
                        events.join(" ")
                    }
                )
            })
            .collect()
    }
}

/// Texte lisible d'une réponse binaire, par exemple une version interne.
pub fn printable(data: &[u8]) -> Option<String> {
    let text: String = data
        .iter()
        .skip_while(|byte| !byte.is_ascii_alphanumeric())
        .take_while(|byte| byte.is_ascii_graphic() || **byte == b' ')
        .map(|&byte| byte as char)
        .collect();
    (text.len() >= 3).then_some(text)
}

/// Rapports annoncés par un descripteur HID : sens, numéro et taille en octets.
pub fn reports(descriptor: &[u8]) -> Vec<String> {
    let (mut size, mut count, mut id) = (0usize, 0usize, 0usize);
    let mut stack = Vec::new();
    let mut found = BTreeMap::<(u8, usize), usize>::new();
    let mut i = 0;
    while let Some(&prefix) = descriptor.get(i) {
        i += 1;
        if prefix == 0xfe {
            i += 2 + descriptor.get(i).map_or(0, |&len| len as usize);
            continue;
        }
        let len = [0, 1, 2, 4][usize::from(prefix & 3)];
        let Some(bytes) = descriptor.get(i..i + len) else {
            break;
        };
        let value = bytes
            .iter()
            .rev()
            .fold(0usize, |value, &byte| value << 8 | byte as usize);
        i += len;
        match prefix & 0xfc {
            0x74 => size = value,
            0x94 => count = value,
            0x84 => id = value,
            0xa4 => stack.push((size, count, id)),
            0xb4 => (size, count, id) = stack.pop().unwrap_or((size, count, id)),
            kind @ (0x80 | 0x90 | 0xb0) => {
                let bits = found.entry((kind, id)).or_default();
                *bits = bits.saturating_add(size.saturating_mul(count));
            }
            _ => {}
        }
    }
    found
        .into_iter()
        .map(|((kind, id), bits)| {
            let name = match kind {
                0x80 => "entrée",
                0x90 => "sortie",
                _ => "réglage",
            };
            format!("Rapport HID {name} n° {id} : {} octets", bits.div_ceil(8))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn press(checkup: &mut Checkup, at: u64, index: usize, down: bool) {
        checkup.receive(at, vec![1], vec![InputEvent(index, down)]);
    }
    #[test]
    fn a_long_press_is_measured_or_declared_impossible() {
        let mut c = Checkup::default();
        press(&mut c, 0, 3, true);
        press(&mut c, 90, 3, false);
        c.listen();
        assert_eq!(c.hold(50_000, false), Gesture::Waiting);
        press(&mut c, 1000, 0, true);
        assert_eq!(c.hold(2000, false), Gesture::Waiting);
        assert_eq!(c.hold(6100, false), Gesture::NoRelease);
        press(&mut c, 3100, 0, false);
        assert_eq!(c.hold(3100, false), Gesture::Held(2100));
        // Sans relâchement prévu, un second rapport tardif en est un.
        c.listen();
        let tap = |index| vec![InputEvent(index, true), InputEvent(index, false)];
        c.receive(10_000, vec![1], tap(4));
        assert_eq!(c.hold(11_000, true), Gesture::Waiting);
        assert_eq!(c.hold(15_100, true), Gesture::NoRelease);
        c.receive(12_000, vec![1], tap(4));
        assert_eq!(c.hold(12_000, true), Gesture::HiddenRelease(2000));
    }
    #[test]
    fn fast_and_simultaneous_presses_are_counted() {
        let mut c = Checkup::default();
        for at in [0, 180, 330, 520, 700] {
            press(&mut c, at, 2, true);
            press(&mut c, at + 60, 2, false);
        }
        assert_eq!(c.fast(1500), Gesture::Waiting);
        assert_eq!(c.fast(2300), Gesture::Presses(5, 150));
        c.listen();
        press(&mut c, 5000, 0, true);
        assert_eq!(c.together(5100), Gesture::Waiting);
        assert_eq!(c.together(7100), Gesture::One);
        press(&mut c, 5040, 1, true);
        assert_eq!(c.together(7100), Gesture::Two(true));
        c.listen();
        press(&mut c, 9000, 0, true);
        press(&mut c, 9100, 0, false);
        press(&mut c, 9200, 1, true);
        assert_eq!(c.together(9300), Gesture::Two(false));
    }
    #[test]
    fn replugging_is_timed_only_when_asked() {
        let mut c = Checkup::default();
        assert_eq!(c.linked(0, false), None);
        c.start_replug();
        assert_eq!(c.linked(5, true), None, "pas encore débranché");
        assert_eq!(c.linked(1000, false), None);
        assert_eq!(c.linked(4000, false), None, "« en attente » se répète");
        assert!(c.is_gone());
        assert_eq!(c.linked(6000, true), Some(5000));
        assert!(!c.waiting_replug && !c.is_gone());
    }
    #[test]
    fn a_repaired_check_stays_marked_as_repaired() {
        let mut c = Checkup::default();
        c.set(Check::Direction, Outcome::Fixed, "90°");
        c.set(Check::Direction, Outcome::Ok, "");
        assert_eq!(c.get(Check::Direction), Some(Outcome::Fixed));
        c.set(Check::Direction, Outcome::Problem, "rien");
        assert_eq!(c.get(Check::Direction), Some(Outcome::Problem));
        assert_eq!(c.next(&SCREENS), Some(Check::Size));
        let pedal = crate::devices::MODELS
            .iter()
            .find(|m| m.id == "elgato_pedal");
        assert!(!Check::all(pedal).contains(&Check::Colours));
        let lines = c.lines(None);
        assert_eq!(lines.len(), 13);
        assert!(lines.iter().any(|(name, outcome, detail)| {
            name == "Sens des images" && outcome == "PROBLÈME" && detail == "rien"
        }));
    }
    #[test]
    fn patterns_reach_the_edges() {
        let frame = Pattern::Frame.image(0, 85, 0).unwrap();
        for (x, y) in [(0, 0), (84, 0), (0, 84), (84, 84), (42, 0), (84, 42)] {
            assert_eq!(frame.get_pixel(x, y).0, [255, 210, 0], "{x},{y}");
        }
        assert_ne!(frame.get_pixel(42, 42).0, [255, 210, 0]);
        let lit = Pattern::Lit(2);
        assert_eq!(lit.image(1, 8, 0).unwrap().get_pixel(4, 4).0, [0, 0, 0]);
        assert_ne!(lit.image(2, 8, 0).unwrap().get_pixel(4, 4).0, [0, 0, 0]);
        let moved = |step| Pattern::Motion.image(0, 80, step).unwrap();
        assert_ne!(moved(0), moved(1));
        assert!(Pattern::Numbers.image(0, 8, 0).is_none());
    }
    #[test]
    fn knobs_and_side_screens_are_only_asked_when_they_exist() {
        let model = |id: &str| crate::devices::MODELS.iter().find(|m| m.id == id);
        let has = |id: &str, check| Check::all(model(id)).contains(&check);
        assert!(!has("fifine_d6", Check::Knobs) && !has("fifine_d6", Check::Sides));
        assert!(!has("akp153", Check::Knobs) && has("akp153", Check::Sides));
        assert!(has("akp03", Check::Knobs) && !has("akp03", Check::Sides));
        let knobs = knobs(model("akp03").unwrap());
        assert_eq!(knobs.len(), 3);
        let (_, left, right) = knobs[1];
        let mut c = Checkup::default();
        // Un long test ne prive pas les gestes suivants de leurs rapports.
        for at in 0..2 * TRACE as u64 {
            press(&mut c, at, 0, true);
        }
        c.listen();
        assert_eq!((c.level(&knobs), c.quickest()), (50, None));
        for (at, index) in [(1000, left), (1012, left), (1100, right)] {
            let tap = vec![InputEvent(index, true), InputEvent(index, false)];
            c.receive(at, vec![1], tap);
        }
        assert_eq!(c.turns(knobs[1]), (2, 1));
        assert_eq!(c.turns(knobs[0]), (0, 0));
        assert_eq!((c.level(&knobs), c.quickest()), (45, Some(12)));
        let half = Pattern::Level(50).image(0, 10, 0).unwrap();
        assert_ne!(half.get_pixel(5, 2), half.get_pixel(5, 8));
    }
    #[test]
    fn descriptors_and_versions_are_readable() {
        // Usage vendeur, sortie de 1024 octets et entrée de 512.
        let descriptor = [
            0x06, 0xa0, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x75, 0x08, 0x96, 0x00, 0x02, 0x81, 0x02,
            0x96, 0x00, 0x04, 0x91, 0x02, 0xc0,
        ];
        assert_eq!(
            reports(&descriptor),
            [
                "Rapport HID entrée n° 0 : 512 octets",
                "Rapport HID sortie n° 0 : 1024 octets"
            ]
        );
        assert!(reports(&[0x96, 0x00]).is_empty());
        assert_eq!(
            printable(b"\x01\0V3.AKP153E.01.007\0\0").as_deref(),
            Some("V3.AKP153E.01.007")
        );
        assert_eq!(printable(&[0, 1, 2, 0xff]), None);
    }
}
