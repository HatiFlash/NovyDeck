//! Maquettes des decks : une géométrie par disposition physique, dessinée par egui.
//!
//! Chaque entrée configurable d'un modèle reçoit un emplacement cliquable, dans le même ordre que
//! ses touches. Les proportions suivent les plans publiés ou les photos des fabricants ; aucun
//! logo ni visuel de marque n'est reproduit. Le Fifine D6 garde son châssis (`deck_chassis`).
use crate::devices::{Control, DeviceModel, Layout};
use crate::relief::{self, mix};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2};

/// Ce que l'utilisateur voit et touche à un emplacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Key,
    /// Zone d'écran annexe. `false` : affichage seul.
    Screen(bool),
    /// Touche sans écran d'un pédalier.
    Pedal,
    RoundButton,
    SquareButton,
    /// Capuchon d'une molette ou d'un levier : l'appui.
    Knob,
    Lever,
    /// Pastille à gauche ou à droite d'une molette ou d'un levier.
    Minus,
    Plus,
    TouchBar,
    SwipeLeft,
    SwipeRight,
}
impl Kind {
    pub fn has_screen(self) -> bool {
        matches!(self, Self::Key | Self::Screen(_))
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    pub rect: Rect,
    pub kind: Kind,
}
/// Élément décoratif, sans interaction.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Decor {
    Body(Rect, f32),
    /// Vitre ou creux sombre.
    Panel(Rect, f32),
    /// Touche d'un clavier attenant.
    Cap(Rect),
    Light(Rect),
    /// Fenêtre d'horloge du D200.
    Clock(Rect),
    /// Grande molette du Loupedeck CT.
    Wheel(Pos2, f32),
    Port(Rect),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Mockup {
    /// Encombrement total, dans les unités de la maquette.
    pub size: Vec2,
    decor: Vec<Decor>,
    pub slots: Vec<Slot>,
}

impl Mockup {
    /// Écart entre deux rangées de touches, rapporté à la hauteur d'une touche.
    pub fn row_gap(&self) -> f32 {
        let keys = || self.slots.iter().filter(|slot| slot.kind == Kind::Key);
        let Some(first) = keys().next().map(|slot| slot.rect) else {
            return 0.0;
        };
        keys()
            .map(|slot| (slot.rect.top() - first.bottom()) / first.height())
            .filter(|gap| *gap > 0.0)
            .fold(1.0, f32::min)
    }
}

struct Builder {
    model: Option<&'static DeviceModel>,
    decor: Vec<Decor>,
    slots: Vec<Option<Slot>>,
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn around(center: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_center_size(center, vec2(w, h))
}
/// Place occupée par une molette et ses deux pastilles, pour un capuchon de diamètre 1.
const KNOB_CELL: f32 = 2.0;

impl Builder {
    fn put(&mut self, index: usize, rect: Rect, kind: Kind) {
        if self.slots.len() <= index {
            self.slots.resize(index + 1, None);
        }
        self.slots[index] = Some(Slot { rect, kind });
    }
    fn control(&mut self, control: Control, rect: Rect, kind: Kind) {
        if let Some(index) = self.model.and_then(|model| model.control_index(control)) {
            self.put(index, rect, kind);
        }
    }
    fn surface(&mut self, slot: usize, rect: Rect) {
        let Some(model) = self.model else { return };
        if let Some(surface) = model.surfaces().get(slot) {
            self.put(
                model.keys as usize + slot,
                rect,
                Kind::Screen(surface.touch),
            );
        }
    }
    /// Grille de touches ; renvoie le rectangle qu'elle occupe.
    fn grid(&mut self, origin: Pos2, (rows, cols): (usize, usize), key: Vec2, gap: Vec2) -> Rect {
        let keys = self
            .model
            .map_or(rows * cols, |model| model.keys as usize)
            .min(rows * cols);
        for index in 0..keys {
            let cell = vec2((index % cols) as f32, (index / cols) as f32);
            self.put(
                index,
                Rect::from_min_size(origin + cell * (key + gap), key),
                Kind::Key,
            );
        }
        let count = vec2(cols as f32, rows as f32);
        Rect::from_min_size(origin, count * key + (count - Vec2::splat(1.0)) * gap)
    }
    /// Capuchon au centre, cran à gauche et cran à droite de part et d'autre.
    fn knob(&mut self, n: u8, center: Pos2, diameter: f32) {
        self.triple(
            [
                (Control::EncoderPress(n), Kind::Knob),
                (Control::EncoderLeft(n), Kind::Minus),
                (Control::EncoderRight(n), Kind::Plus),
            ],
            center,
            diameter,
        );
    }
    fn lever(&mut self, n: u8, center: Pos2, size: f32) {
        self.triple(
            [
                (Control::LeverPress(n), Kind::Lever),
                (Control::LeverLeft(n), Kind::Minus),
                (Control::LeverRight(n), Kind::Plus),
            ],
            center,
            size,
        );
    }
    fn triple(&mut self, parts: [(Control, Kind); 3], center: Pos2, d: f32) {
        let side = vec2(d * 0.74, 0.0);
        let chip = vec2(d * 0.42, d * 0.62);
        let [cap, left, right] = parts;
        self.control(cap.0, around(center, d, d), cap.1);
        self.control(left.0, Rect::from_center_size(center - side, chip), left.1);
        self.control(
            right.0,
            Rect::from_center_size(center + side, chip),
            right.1,
        );
    }
    fn button(&mut self, n: u8, center: Pos2, size: f32, kind: Kind) {
        self.control(Control::Button(n), around(center, size, size), kind);
    }
    fn swipes(&mut self, strip: Rect) {
        let chip = vec2(26.0, strip.height() * 0.6);
        let away = vec2(24.0, 0.0);
        self.control(
            Control::SwipeLeft,
            Rect::from_center_size(strip.left_center() - away, chip),
            Kind::SwipeLeft,
        );
        self.control(
            Control::SwipeRight,
            Rect::from_center_size(strip.right_center() + away, chip),
            Kind::SwipeRight,
        );
    }
    /// Bande d'écran découpée en zones égales.
    fn strip(&mut self, strip: Rect, zones: usize, first: usize) {
        self.decor.push(Decor::Panel(strip.expand(6.0), 12.0));
        let width = strip.width() / zones as f32;
        for zone in 0..zones {
            let left = strip.left() + width * zone as f32;
            self.surface(
                first + zone,
                rect(left, strip.top(), width, strip.height()).shrink2(vec2(2.0, 0.0)),
            );
        }
    }
    /// Morceau de clavier voisin du pavé : décor seul.
    fn keyboard(&mut self, area: Rect, rows: usize) {
        // Touches carrées : le nombre de colonnes suit la largeur dessinée.
        let pitch = area.height() / rows as f32;
        let units = (area.width() / pitch).round().max(5.0);
        let unit = area.width() / units;
        let gap = pitch * 0.12;
        for row in 0..rows {
            // Touches de bord élargies de rangée en rangée, puis la barre d'espace.
            let (first, last) = match rows - row {
                1 => (1.25, 1.25),
                2 => (2.25, 1.75),
                3 => (1.75, 1.25),
                4 => (1.5, 1.5),
                _ => (1.0, 1.0),
            };
            let middle = units - first - last;
            let count = if rows - row == 1 { 1.0 } else { middle.floor() };
            let mut x = area.left();
            for slot in 0..count as usize + 2 {
                let width = unit
                    * match slot {
                        0 => first,
                        n if n == count as usize + 1 => last,
                        _ => middle / count,
                    };
                let y = area.top() + pitch * row as f32;
                self.decor.push(Decor::Cap(rect(
                    x + gap / 2.0,
                    y + gap / 2.0,
                    width - gap,
                    pitch - gap,
                )));
                x += width;
            }
        }
    }
    fn body(&mut self, size: Vec2, radius: f32) {
        self.decor.insert(
            0,
            Decor::Body(Rect::from_min_size(Pos2::ZERO, size), radius),
        );
    }
    fn finish(self, size: Vec2) -> Mockup {
        let slots: Vec<_> = self.slots.iter().flatten().copied().collect();
        debug_assert_eq!(slots.len(), self.slots.len(), "entrée sans emplacement");
        Mockup {
            size,
            decor: self.decor,
            slots,
        }
    }
}

/// Grille quelconque, pour un périphérique absent du catalogue.
pub fn generic(rows: usize, cols: usize) -> Mockup {
    plain(None, (rows, cols), 100.0, vec2(18.0, 18.0), 40.0, 34.0)
}
fn plain(
    model: Option<&'static DeviceModel>,
    grid: (usize, usize),
    key: f32,
    gap: Vec2,
    margin: f32,
    radius: f32,
) -> Mockup {
    let mut b = Builder {
        model,
        decor: Vec::new(),
        slots: Vec::new(),
    };
    let top = margin * 1.25;
    let keys = b.grid(pos2(margin, top), grid, Vec2::splat(key), gap);
    let size = vec2(keys.right() + margin, keys.bottom() + margin * 1.4);
    b.decor
        .push(Decor::Panel(keys.expand(margin * 0.45), radius * 0.6));
    b.body(size, radius);
    b.finish(size)
}

pub fn of(model: &'static DeviceModel) -> Mockup {
    let grid = (model.rows as usize, model.cols as usize);
    let mut b = Builder {
        model: Some(model),
        decor: Vec::new(),
        slots: Vec::new(),
    };
    let square = Vec2::splat;
    let size;
    match model.layout {
        Layout::FifineD6 | Layout::Mirabox293 => {
            return plain(Some(model), grid, 100.0, square(18.0), 40.0, 34.0)
        }
        Layout::ElgatoGrid => {
            // Côté de touche et écarts en pixels de la dalle de chaque taille.
            let (key, gap) = match grid {
                (2, _) => (80.0, square(28.0)),
                (4, _) => (96.0, vec2(32.0, 39.0)),
                _ => (72.0, square(25.0)),
            };
            // Les modules à encastrer n'ont qu'un cadre fin.
            let module = model.protocol == crate::devices::Protocol::ElgatoModule;
            let (margin, radius) = if module { (26.0, 10.0) } else { (42.0, 40.0) };
            return plain(Some(model), grid, key, gap, margin, radius);
        }
        Layout::RazerX => {
            return plain(Some(model), grid, 96.0, square(12.0), 34.0, 22.0);
        }
        Layout::Akp153 => {
            let keys = b.grid(pos2(38.0, 48.0), grid, square(100.0), square(16.0));
            let strip = rect(keys.right() + 34.0, keys.top(), 88.0, keys.height());
            b.decor.push(Decor::Panel(keys.expand(16.0), 18.0));
            b.decor.push(Decor::Panel(strip.expand(8.0), 14.0));
            let zone = strip.height() / 3.0;
            for slot in 0..3 {
                let top = strip.top() + zone * slot as f32;
                b.surface(
                    slot,
                    rect(strip.left(), top, strip.width(), zone).shrink2(vec2(0.0, 2.0)),
                );
            }
            size = vec2(strip.right() + 34.0, keys.bottom() + 58.0);
            b.body(size, 36.0);
        }
        Layout::Akp815 => {
            let keys = b.grid(pos2(640.0, 52.0), grid, square(100.0), square(10.0));
            b.decor.push(Decor::Panel(keys.expand(12.0), 14.0));
            size = vec2(keys.right() + 36.0, keys.bottom() + 52.0);
            b.keyboard(rect(32.0, 40.0, 576.0, size.y - 80.0), 6);
            b.body(size, 26.0);
        }
        Layout::Akp03 => {
            let keys = b.grid(pos2(38.0, 44.0), grid, square(100.0), square(16.0));
            b.decor.push(Decor::Panel(keys.expand(14.0), 16.0));
            b.knob(0, pos2(keys.right() + 158.0, keys.center().y), 126.0);
            let row = keys.bottom() + 76.0;
            for n in 0..3 {
                let x = keys.left() + 26.0 + 62.0 * f32::from(n);
                b.button(n, pos2(x, row), 44.0, Kind::RoundButton);
            }
            b.knob(1, pos2(keys.right() - 44.0, row), 70.0);
            b.knob(2, pos2(keys.right() + 158.0, row), 70.0);
            size = vec2(keys.right() + 316.0, row + 66.0);
            b.body(size, 36.0);
        }
        Layout::N4 => {
            let keys = b.grid(pos2(62.0, 48.0), grid, square(108.0), square(26.0));
            let strip = rect(keys.left(), keys.bottom() + 36.0, keys.width(), 102.0);
            b.decor.push(Decor::Panel(keys.expand(16.0), 18.0));
            b.strip(strip, 4, 0);
            b.swipes(strip);
            let row = strip.bottom() + 74.0;
            let trough = rect(28.0, row - 52.0, keys.width() + 68.0, 104.0);
            b.decor.push(Decor::Panel(trough, 30.0));
            for n in 0..4 {
                let x = strip.left() + strip.width() * (f32::from(n) + 0.5) / 4.0;
                b.knob(n, pos2(x, row), 74.0);
            }
            size = vec2(keys.right() + 62.0, row + 78.0);
            b.body(size, 38.0);
        }
        Layout::N1 => {
            let keys = b.grid(pos2(36.0, 228.0), grid, square(100.0), square(14.0));
            for slot in 0..3 {
                let center = keys.left() + 50.0 + 114.0 * slot as f32;
                b.surface(slot, around(pos2(center, 172.0), 64.0, 64.0));
            }
            let screens = rect(keys.left(), 134.0, keys.width(), 76.0);
            b.decor.push(Decor::Panel(
                Rect::from_two_pos(screens.min, keys.max).expand(12.0),
                18.0,
            ));
            b.button(0, pos2(66.0, 66.0), 44.0, Kind::RoundButton);
            b.button(1, pos2(128.0, 66.0), 44.0, Kind::RoundButton);
            b.knob(0, pos2(keys.right() - 78.0, 66.0), 78.0);
            size = vec2(keys.right() + 36.0, keys.bottom() + 46.0);
            b.body(size, 34.0);
        }
        Layout::M18 => {
            let keys = b.grid(pos2(42.0, 50.0), grid, square(100.0), square(18.0));
            b.decor.push(Decor::Panel(keys.expand(16.0), 18.0));
            let row = keys.bottom() + 58.0;
            for n in 0..3 {
                let x = keys.center().x + 70.0 * (f32::from(n) - 1.0);
                b.button(n, pos2(x, row), 42.0, Kind::RoundButton);
            }
            for side in [-1.0, 1.0] {
                let center = pos2(keys.center().x + side * 200.0, row);
                b.decor.push(Decor::Light(around(center, 110.0, 8.0)));
            }
            size = vec2(keys.right() + 42.0, row + 52.0);
            b.body(size, 38.0);
        }
        Layout::M3 => {
            let keys = b.grid(pos2(42.0, 50.0), grid, square(100.0), square(16.0));
            b.decor.push(Decor::Panel(keys.expand(16.0), 18.0));
            for n in 0..3 {
                let y = keys.top() + 50.0 + 116.0 * f32::from(n);
                b.knob(n, pos2(keys.right() + 108.0, y), 76.0);
            }
            size = vec2(keys.right() + 200.0, keys.bottom() + 52.0);
            b.body(size, 34.0);
        }
        Layout::MiraboxXl | Layout::MiraboxMini => {
            let gap = square(20.0);
            let keys = b.grid(pos2(44.0, 50.0), grid, square(90.0), gap);
            b.decor.push(Decor::Panel(keys.expand(16.0), 18.0));
            let row = keys.bottom() + 66.0;
            b.lever(0, pos2(keys.left() + 72.0, row), 60.0);
            b.lever(1, pos2(keys.right() - 72.0, row), 60.0);
            size = vec2(keys.right() + 44.0, row + 54.0);
            b.body(size, 32.0);
        }
        Layout::K1Pro => {
            let keys = b.grid(pos2(708.0, 156.0), grid, square(100.0), square(12.0));
            b.decor.push(Decor::Panel(keys.expand(12.0), 14.0));
            for n in 0..3 {
                let x = keys.left() + 50.0 + 112.0 * f32::from(n);
                b.knob(n, pos2(x, 82.0), 58.0);
            }
            let arrows = rect(keys.left(), keys.bottom() + 34.0, keys.width(), 176.0);
            for (col, row) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (2.0, 1.0)] {
                let origin = arrows.min + vec2(114.0 * col, 90.0 * row);
                b.decor
                    .push(Decor::Cap(Rect::from_min_size(origin, vec2(104.0, 80.0))));
            }
            size = vec2(keys.right() + 36.0, arrows.bottom() + 36.0);
            b.keyboard(rect(32.0, 36.0, 640.0, size.y - 72.0), 6);
            b.body(size, 26.0);
        }
        Layout::H1Pro => {
            let keys = b.grid(pos2(40.0, 46.0), grid, square(100.0), square(14.0));
            b.decor.push(Decor::Panel(keys.expand(14.0), 16.0));
            size = vec2(keys.right() + 270.0, keys.bottom() + 50.0);
            for row in 0..4 {
                let y = keys.top() + 26.0 + 86.0 * row as f32;
                let width = if row % 2 == 0 { 116.0 } else { 74.0 };
                b.decor.push(Decor::Port(around(
                    pos2(keys.right() + 146.0, y),
                    width,
                    30.0,
                )));
            }
            b.body(size, 26.0);
        }
        Layout::ElgatoNeo => {
            let keys = b.grid(pos2(48.0, 50.0), grid, square(96.0), square(30.0));
            let left = keys.left() - 3.0;
            let top = keys.top() - 9.0;
            b.strip(rect(left + 116.0, top + 262.0, 248.0, 58.0), 1, 0);
            for (n, x) in [(0, 3.0), (1, 381.0)] {
                b.control(
                    Control::Touch(n),
                    rect(left + x, top + 278.0, 96.0, 26.0),
                    Kind::TouchBar,
                );
            }
            size = vec2(keys.right() + 48.0, top + 366.0);
            b.body(size, 70.0);
        }
        Layout::ElgatoPlus => {
            let keys = b.grid(pos2(66.0, 48.0), grid, square(120.0), vec2(99.0, 40.0));
            let strip = rect(keys.left() - 13.0, keys.bottom() + 48.0, 800.0, 100.0);
            knobs_below(&mut b, strip, 219.0, 4);
            size = vec2(strip.right() + 53.0, strip.bottom() + 268.0);
            b.body(size, 44.0);
        }
        Layout::ElgatoPlusXl => {
            let keys = b.grid(pos2(64.0, 52.0), grid, square(112.0), square(32.0));
            let strip = rect(keys.center().x - 600.0, keys.bottom() + 50.0, 1200.0, 100.0);
            knobs_below(&mut b, strip, 206.0, 6);
            size = vec2(keys.right() + 64.0, strip.bottom() + 268.0);
            b.body(size, 48.0);
        }
        Layout::ElgatoStudio => {
            let keys = b.grid(pos2(300.0, 34.0), grid, vec2(144.0, 112.0), square(16.0));
            b.decor.push(Decor::Panel(keys.expand(14.0), 12.0));
            b.knob(0, pos2(148.0, keys.center().y), 116.0);
            b.knob(1, pos2(keys.right() + 152.0, keys.center().y), 116.0);
            size = vec2(keys.right() + 300.0, keys.bottom() + 34.0);
            b.body(size, 12.0);
        }
        Layout::ElgatoPedal => {
            size = vec2(500.0, 380.0);
            for (index, (x, y, w, h)) in [
                (19.0, 54.0, 83.0, 280.0),
                (110.0, 34.0, 280.0, 310.0),
                (398.0, 54.0, 83.0, 280.0),
            ]
            .into_iter()
            .enumerate()
            {
                b.put(index, rect(x, y, w, h), Kind::Pedal);
            }
            b.body(size, 46.0);
        }
        Layout::Galleon => {
            // Seul le pavé est dessiné, sans le clavier qui l'entoure.
            let screen = rect(56.0, 236.0, 720.0, 300.0);
            let keys = b.grid(
                pos2(screen.left() + 56.0, screen.bottom() + 56.0),
                grid,
                square(160.0),
                vec2(64.0, 40.0),
            );
            b.strip(screen, 3, 0);
            for (n, x) in [(0, 180.0), (1, 540.0)] {
                b.knob(n, pos2(screen.left() + x, 124.0), 144.0);
            }
            size = vec2(screen.right() + 56.0, keys.bottom() + 64.0);
            b.body(size, 60.0);
        }
        Layout::UlanziD200 => {
            let keys = b.grid(pos2(40.0, 46.0), grid, square(100.0), square(14.0));
            b.decor.push(Decor::Panel(keys.expand(14.0), 18.0));
            b.decor.push(Decor::Clock(rect(
                keys.left() + 3.0 * 114.0,
                keys.top() + 2.0 * 114.0,
                214.0,
                100.0,
            )));
            size = vec2(keys.right() + 40.0, keys.bottom() + 50.0);
            b.body(size, 30.0);
        }
        Layout::LoupedeckLive | Layout::LoupedeckCt => {
            let keys = b.grid(pos2(244.0, 44.0), grid, square(90.0), square(8.0));
            let zone = vec2(58.0, 90.0);
            let left = keys.left() - 72.0;
            let right = keys.right() + 14.0;
            b.decor.push(Decor::Panel(
                Rect::from_min_max(pos2(left, keys.top()), pos2(right + zone.x, keys.bottom()))
                    .expand(10.0),
                16.0,
            ));
            for row in 0..3u8 {
                let y = keys.top() + 98.0 * f32::from(row);
                b.surface(row.into(), Rect::from_min_size(pos2(left, y), zone));
                b.surface(
                    usize::from(row) + 3,
                    Rect::from_min_size(pos2(right, y), zone),
                );
                b.knob(row, pos2(left - 76.0, y + 45.0), 62.0);
                b.knob(row + 3, pos2(right + zone.x + 76.0, y + 45.0), 62.0);
            }
            let width = right + zone.x + 152.0 + 20.0;
            let row = keys.bottom() + 56.0;
            for n in 0..8 {
                let x = width / 2.0 + 84.0 * (f32::from(n) - 3.5);
                b.button(n, pos2(x, row), 44.0, Kind::RoundButton);
            }
            let mut bottom = row + 48.0;
            if model.layout == Layout::LoupedeckCt {
                let center = pos2(width / 2.0, bottom + 142.0);
                b.decor.push(Decor::Wheel(center, 250.0));
                for (control, kind, side) in [
                    (Control::EncoderLeft(6), Kind::Minus, -1.0),
                    (Control::EncoderRight(6), Kind::Plus, 1.0),
                ] {
                    b.control(
                        control,
                        around(center + vec2(side * 156.0, 0.0), 40.0, 90.0),
                        kind,
                    );
                }
                for n in 0..12u8 {
                    let (col, line) = (f32::from(n % 6 % 2), f32::from(n % 6 / 2));
                    let block = if n < 6 { -272.0 } else { 212.0 };
                    let spot = center + vec2(block + 62.0 * col, 80.0 * (line - 1.0));
                    b.button(n + 8, spot, 50.0, Kind::SquareButton);
                }
                bottom = center.y + 162.0;
            }
            size = vec2(width, bottom);
            b.body(size, 30.0);
        }
        Layout::LoupedeckLiveS => {
            let keys = b.grid(pos2(176.0, 42.0), grid, square(90.0), square(8.0));
            b.decor.push(Decor::Panel(keys.expand(10.0), 16.0));
            for n in 0..2 {
                let y = keys.top() + 45.0 + 98.0 * f32::from(n);
                b.knob(n, pos2(84.0, y), 64.0);
            }
            b.button(0, pos2(84.0, keys.bottom() - 45.0), 44.0, Kind::RoundButton);
            for n in 1..4 {
                let y = keys.top() + 45.0 + 98.0 * f32::from(n - 1);
                b.button(n, pos2(keys.right() + 56.0, y), 44.0, Kind::RoundButton);
            }
            size = vec2(keys.right() + 104.0, keys.bottom() + 46.0);
            b.body(size, 28.0);
        }
    }
    b.finish(size)
}
/// Bande tactile et molettes en creux des Stream Deck Plus.
fn knobs_below(b: &mut Builder, strip: Rect, pitch: f32, count: u8) {
    b.strip(strip, count.into(), 0);
    b.swipes(strip);
    let row = strip.bottom() + 148.0;
    let trough = around(pos2(strip.center().x, row), strip.width() + 70.0, 176.0);
    b.decor.push(Decor::Panel(trough, 60.0));
    for n in 0..count {
        let x = strip.center().x + pitch * (f32::from(n) - f32::from(count - 1) / 2.0);
        b.knob(n, pos2(x, row), 104.0_f32.min(pitch / KNOB_CELL));
    }
}

/// Maquette placée à l'écran : même repère pour le décor et les emplacements.
pub struct Placed {
    pub rect: Rect,
    pub scale: f32,
}
impl Placed {
    /// Plus grande taille sans déformation, centrée dans `available`.
    pub fn fit(size: Vec2, available: Rect) -> Self {
        // Place pour la tranche du boîtier et son ombre, plus basses que la face.
        let mut inner = available.shrink2(vec2(14.0, 8.0));
        inner.max.y -= 16.0;
        let scale = (inner.width() / size.x)
            .min(inner.height() / size.y)
            .clamp(0.05, 2.4);
        Self {
            rect: Rect::from_center_size(inner.center(), size * scale),
            scale,
        }
    }
    pub fn map(&self, r: Rect) -> Rect {
        Rect::from_min_size(
            self.rect.min + r.min.to_vec2() * self.scale,
            r.size() * self.scale,
        )
    }
}

/// Teintes du boîtier, dérivées de la couleur choisie par l'utilisateur.
struct Tones {
    top: Color32,
    bottom: Color32,
    edge: Color32,
    glass: Color32,
}
fn tones(color: Option<[u8; 3]>) -> Tones {
    let base = color.map_or(Color32::from_rgb(38, 42, 50), |[r, g, b]| {
        Color32::from_rgb(r, g, b)
    });
    Tones {
        top: mix(base, Color32::WHITE, 0.10),
        bottom: mix(base, Color32::BLACK, 0.30),
        edge: mix(base, Color32::WHITE, 0.26),
        glass: mix(base, Color32::BLACK, 0.62),
    }
}

/// Boîtier et éléments décoratifs, sous les emplacements.
pub fn paint_body(
    painter: &egui::Painter,
    mockup: &Mockup,
    placed: &Placed,
    color: Option<[u8; 3]>,
) {
    let t = tones(color);
    let s = placed.scale;
    for decor in &mockup.decor {
        match *decor {
            Decor::Body(r, radius) => {
                case(painter, placed.map(r), radius * s, (t.top, t.bottom));
            }
            Decor::Panel(r, radius) => {
                relief::recess(painter, placed.map(r), radius * s, t.glass, 7.0 * s + 1.0);
            }
            Decor::Cap(r) => {
                let r = placed.map(r);
                let height = r.height() * 0.10;
                let cap = Rect::from_min_max(r.min, r.max - vec2(0.0, height));
                let tone = mix(t.top, t.bottom, 0.45);
                relief::block(
                    painter,
                    cap,
                    (cap.height() * 0.16).min(9.0),
                    height,
                    (
                        mix(tone, Color32::WHITE, 0.10),
                        mix(tone, Color32::BLACK, 0.18),
                    ),
                );
            }
            Decor::Light(r) => {
                let r = placed.map(r);
                let accent = crate::theme::palette(painter.ctx()).accent;
                relief::recess(painter, r.expand(2.0 * s), r.height(), t.glass, 2.0);
                for halo in 1..=4u8 {
                    let grow = f32::from(halo) * 2.2 * s;
                    painter.rect_filled(
                        r.expand(grow),
                        r.height() / 2.0 + grow,
                        accent.gamma_multiply(0.09),
                    );
                }
                let core = mix(accent, Color32::WHITE, 0.35);
                relief::plate(painter, r, r.height() / 2.0, core, accent);
            }
            Decor::Clock(r) => {
                let r = placed.map(r);
                screen_well(painter, r, 12.0 * s);
                painter.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    "12:45",
                    FontId::proportional((r.height() * 0.42).max(6.0)),
                    Color32::from_rgb(206, 214, 228),
                );
                glass(painter, r, 12.0 * s);
            }
            Decor::Wheel(center, diameter) => {
                let center = placed.map(around(center, 1.0, 1.0)).center();
                let radius = diameter * s / 2.0;
                cylinder(painter, center, radius, radius * 0.09, t.top, t.glass);
                relief::metal(
                    painter,
                    center,
                    radius * 0.97,
                    mix(t.top, Color32::WHITE, 0.10),
                    0.5,
                );
                let face = Rect::from_center_size(center, Vec2::splat(radius * 1.48));
                screen_well(painter, face, radius);
                glass(painter, face, radius);
            }
            Decor::Port(r) => {
                let r = placed.map(r);
                relief::recess(painter, r, r.height() / 2.0, t.glass, r.height() * 0.3);
                let tongue = around(r.center(), r.width() * 0.7, r.height() * 0.24);
                let metal = mix(t.edge, Color32::BLACK, 0.25);
                relief::plate(painter, tongue, r.height() * 0.12, t.edge, metal);
            }
        }
    }
}
/// Boîtier : ombre au sol, tranche épaisse, dessus éclairé et arêtes adoucies.
pub fn case(painter: &egui::Painter, r: Rect, radius: f32, tones: (Color32, Color32)) {
    let depth = (r.width().min(r.height()) * CASE_DEPTH).clamp(3.0, 16.0);
    let mut footprint = r;
    footprint.max.y += depth;
    relief::shadow(painter, footprint, radius, depth * 1.4, depth * 3.4, 120);
    relief::shadow(painter, footprint, radius, 2.0, 7.0, 130);
    relief::block(painter, r, radius, depth, tones);
}
/// Épaisseur visible du boîtier, rapportée à son petit côté.
const CASE_DEPTH: f32 = 0.032;

/// Hauteur d'une touche au-dessus du boîtier.
pub fn key_depth(key: Rect) -> f32 {
    (key.height() * 0.055).clamp(1.0, 7.0)
}
/// Touche en relief avec son écran encastré ; renvoie l'écran et son arrondi.
pub fn paint_key(
    painter: &egui::Painter,
    r: Rect,
    look: Look,
    color: Option<[u8; 3]>,
) -> (Rect, f32) {
    let t = tones(color);
    let depth = key_depth(r);
    let side = r.width().min(r.height());
    let radius = side * 0.13;
    // Logement de la touche, puis la touche, enfoncée pendant l'appui.
    let mut well = r;
    well.max.y += depth;
    painter.rect_filled(
        well.expand((side * 0.022).max(1.0)),
        radius * 1.15,
        Color32::from_black_alpha(150),
    );
    let sink = if look.flashing { depth * 0.8 } else { 0.0 };
    let face = r.translate(vec2(0.0, sink));
    halo(painter, well, radius, look);
    let tone = mix(t.top, t.bottom, 0.35);
    let lift = 0.16 + 0.10 * look.hover;
    relief::block(
        painter,
        face,
        radius,
        depth - sink,
        (
            mix(tone, Color32::WHITE, lift),
            mix(tone, Color32::BLACK, 0.30),
        ),
    );
    rim(painter, face, radius, look);
    let screen = crate::deck_chassis::lcd(face, r.width() / crate::deck_chassis::FACE_SIZE.x);
    let screen_radius = radius * 0.72;
    screen_well(painter, screen, screen_radius);
    (screen, screen_radius)
}
/// Écran éteint, sous l'image.
pub fn screen_well(painter: &egui::Painter, r: Rect, radius: f32) {
    let black = Color32::from_rgb(8, 9, 12);
    relief::recess(
        painter,
        r,
        radius,
        black,
        (r.height() * 0.05).clamp(1.0, 5.0),
    );
}
/// Zone d'un écran sans touche : dalle affleurante, à peine séparée de ses voisines.
pub fn paint_screen(painter: &egui::Painter, r: Rect, radius: f32, back: Color32, look: Look) {
    halo(painter, r, radius, look);
    let lift = 0.05 + 0.08 * look.hover;
    relief::plate(
        painter,
        r.shrink(0.75),
        radius,
        mix(back, Color32::WHITE, lift),
        mix(back, Color32::BLACK, 0.18),
    );
}
/// Vitre au-dessus de l'image : reflet en biais et bord ombré.
pub fn glass(painter: &egui::Painter, r: Rect, radius: f32) {
    relief::gloss(painter, r, radius, 0.42);
    let edge = (r.width().min(r.height()) * 0.045).clamp(1.0, 5.0);
    relief::bevel(painter, r, radius, edge, 0.55, false);
}
/// Lueur autour d'une entrée sélectionnée ou pressée.
pub fn halo(painter: &egui::Painter, r: Rect, radius: f32, look: Look) {
    let Some(ring) = look.ring(painter.ctx()) else {
        return;
    };
    for spread in 1..=4u8 {
        let grow = f32::from(spread) * 1.4;
        painter.rect_filled(r.expand(grow), radius + grow, ring.gamma_multiply(0.13));
    }
}
/// Liseré d'une entrée sélectionnée ou pressée.
pub fn rim(painter: &egui::Painter, r: Rect, radius: f32, look: Look) {
    if let Some(ring) = look.ring(painter.ctx()) {
        painter.rect_stroke(
            r,
            radius,
            Stroke::new(2.0_f32, ring),
            egui::StrokeKind::Inside,
        );
    }
}
/// Cylindre vu de dessus : ombre, puis flanc sombre sous la face.
fn cylinder(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    height: f32,
    tone: Color32,
    well: Color32,
) {
    let base = Rect::from_center_size(center + vec2(0.0, height), Vec2::splat(radius * 2.0));
    let gap = (radius * 0.07).max(1.0);
    relief::recess(painter, base.expand(gap), radius + gap, well, radius * 0.16);
    relief::shadow(painter, base, radius, radius * 0.16, radius * 0.45, 150);
    let mut flank = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    flank.max.y += height;
    let dark = mix(tone, Color32::BLACK, 0.45);
    relief::plate(
        painter,
        flank,
        radius,
        dark,
        mix(tone, Color32::BLACK, 0.80),
    );
}

/// Apparence instantanée d'une commande.
#[derive(Clone, Copy)]
pub struct Look {
    pub selected: bool,
    pub flashing: bool,
    /// Survol, de 0 à 1.
    pub hover: f32,
    /// Une action est affectée.
    pub configured: bool,
}
impl Look {
    fn ring(self, ctx: &egui::Context) -> Option<Color32> {
        if self.flashing {
            Some(crate::theme::GREEN)
        } else {
            self.selected
                .then(|| crate::theme::palette(ctx).accent_ring)
        }
    }
}
/// Dessine une commande sans écran ; renvoie la place réservée à l'icône de son action.
pub fn paint_control(
    painter: &egui::Painter,
    r: Rect,
    kind: Kind,
    look: Look,
    color: Option<[u8; 3]>,
) -> Rect {
    let t = tones(color);
    let short = r.width().min(r.height());
    let center = r.center();
    let tone = mix(mix(t.top, t.bottom, 0.4), Color32::WHITE, 0.07 * look.hover);
    let faces = (
        mix(tone, Color32::WHITE, 0.17),
        mix(tone, Color32::BLACK, 0.28),
    );
    let height = |share: f32| {
        let full = (short * share).max(1.0);
        // Un bouton pressé descend dans son logement ; une molette aussi.
        if look.flashing {
            full * 0.35
        } else {
            full
        }
    };
    let light_case = crate::deck_chassis::light(color);
    let ink = if light_case && !matches!(kind, Kind::TouchBar) {
        Color32::from_black_alpha(165)
    } else {
        Color32::from_white_alpha(if look.hover > 0.5 { 235 } else { 170 })
    };
    let line = Stroke::new((short * 0.06).clamp(1.0, 3.2), ink);
    let arm = short * 0.18;
    // Partie de la commande qui porte l'icône ou le repère.
    let mut icon = Vec2::splat(short * 0.66);
    match kind {
        Kind::Knob => {
            let radius = short / 2.0;
            let rise = height(0.085);
            let top = center - vec2(0.0, rise * 0.5);
            halo(painter, r, radius, look);
            cylinder(painter, top, radius, rise, tone, t.glass);
            let skirt = Rect::from_center_size(top, Vec2::splat(short));
            relief::plate(painter, skirt, radius, faces.0, faces.1);
            // Crans du pourtour, éclairés selon leur orientation.
            let notches = ((short * 0.75) as usize).clamp(24, 60);
            for notch in 0..notches {
                let dir = Vec2::angled(std::f32::consts::TAU * notch as f32 / notches as f32);
                let lit = relief::lighting(dir);
                let shade = mix(
                    Color32::from_black_alpha(170),
                    Color32::from_white_alpha(95),
                    lit * lit,
                );
                painter.line_segment(
                    [top + dir * radius * 0.86, top + dir * radius * 0.985],
                    Stroke::new((short * 0.018).max(0.7), shade),
                );
            }
            let cap = Rect::from_center_size(top, Vec2::splat(short * 0.80));
            relief::shadow(
                painter,
                cap,
                cap.width() / 2.0,
                short * 0.02,
                short * 0.07,
                130,
            );
            relief::metal(
                painter,
                top,
                cap.width() / 2.0,
                mix(tone, Color32::WHITE, 0.16),
                0.42,
            );
            relief::bevel(painter, cap, cap.width() / 2.0, short * 0.045, 1.0, true);
            // Dessus légèrement creusé.
            let dish = Rect::from_center_size(top, Vec2::splat(short * 0.64));
            relief::bevel(painter, dish, dish.width() / 2.0, short * 0.06, 0.45, false);
            rim(painter, skirt, radius, look);
            if !look.configured {
                let mark = around(
                    top - vec2(0.0, short * 0.265),
                    (short * 0.055).max(1.4),
                    short * 0.13,
                );
                painter.rect_filled(mark, mark.width() / 2.0, ink);
            }
            icon = Vec2::splat(short * 0.56);
        }
        Kind::RoundButton | Kind::SquareButton | Kind::Pedal => {
            let (radius, share) = match kind {
                Kind::RoundButton => (short / 2.0, 0.09),
                Kind::SquareButton => (short * 0.20, 0.09),
                _ => (short * 0.15, 0.055),
            };
            let rise = height(share);
            let full = (short * share).max(1.0);
            let mut well = r;
            well.max.y += full * 0.4;
            let gap = (short * 0.045).clamp(1.0, 5.0);
            relief::recess(painter, well.expand(gap), radius + gap, t.glass, gap * 1.6);
            halo(painter, well, radius, look);
            let face = r.translate(vec2(0.0, full * 0.4 - rise));
            relief::shadow(painter, face, radius, rise, rise * 2.0_f32, 120);
            relief::block(painter, face, radius, rise, faces);
            if kind == Kind::Pedal {
                // Stries antidérapantes : une arête sombre et son arête éclairée.
                let step = r.height() * 0.085;
                for row in -4i32..=4 {
                    let y = face.center().y + step * row as f32;
                    // Le milieu reste lisse pour l'icône ou le repère.
                    if row.abs() < 2 || look.configured && row.abs() < 3 {
                        continue;
                    }
                    let (left, right) = (
                        face.left() + r.width() * 0.16,
                        face.right() - r.width() * 0.16,
                    );
                    for (shift, tint) in [
                        (0.0, Color32::from_black_alpha(130)),
                        (1.6, Color32::from_white_alpha(38)),
                    ] {
                        painter.line_segment(
                            [pos2(left, y + shift), pos2(right, y + shift)],
                            Stroke::new(1.8_f32, tint),
                        );
                    }
                }
                icon = Vec2::splat(short * 0.55);
            } else {
                // Centre un peu creusé, comme sous le doigt.
                let dish = face.shrink(short * 0.13);
                relief::bevel(painter, dish, radius * 0.8, short * 0.10, 0.35, false);
            }
            rim(painter, face, radius, look);
        }
        Kind::Lever => {
            // Fente, puis palette qui en dépasse.
            let slot = around(center, r.width(), r.height() * 0.46);
            relief::recess(painter, slot, slot.height() / 2.0, t.glass, short * 0.08);
            halo(painter, slot, slot.height() / 2.0, look);
            let rise = height(0.12);
            let paddle = around(center - vec2(0.0, rise / 2.0), short * 0.62, short * 0.94);
            let radius = short * 0.16;
            relief::shadow(painter, paddle, radius, rise, rise * 2.0, 150);
            relief::block(painter, paddle, radius, rise, faces);
            rim(painter, paddle, radius, look);
            icon = Vec2::splat(short * 0.52);
        }
        Kind::TouchBar => {
            let radius = r.height() / 2.0;
            halo(painter, r, radius, look);
            relief::recess(painter, r, radius, t.glass, r.height() * 0.28);
            if !look.configured {
                let strip = around(
                    pos2(center.x, r.bottom() - r.height() * 0.2),
                    r.width() * 0.5,
                    (r.height() * 0.07).max(1.0),
                );
                let accent = crate::theme::palette(painter.ctx()).accent;
                painter.rect_filled(strip, strip.height() / 2.0, accent.gamma_multiply(0.75));
            }
            rim(painter, r, radius, look);
            icon = Vec2::splat(short * 0.86);
        }
        _ => {
            let radius = r.width() * 0.42;
            let rise = height(0.10);
            halo(painter, r, radius, look);
            relief::shadow(painter, r, radius, rise, rise * 2.5, 110);
            relief::block(painter, r, radius, rise, faces);
            rim(painter, r, radius, look);
            icon = Vec2::splat(r.width() * 0.78);
            if !look.configured {
                match kind {
                    Kind::Minus | Kind::Plus => {
                        painter
                            .line_segment([center - vec2(arm, 0.0), center + vec2(arm, 0.0)], line);
                        if kind == Kind::Plus {
                            painter.line_segment(
                                [center - vec2(0.0, arm), center + vec2(0.0, arm)],
                                line,
                            );
                        }
                    }
                    _ => {
                        let side = if kind == Kind::SwipeLeft { -1.0 } else { 1.0 };
                        let tip = center + vec2(side * arm, 0.0);
                        for vertical in [-1.0, 1.0] {
                            let tail = center + vec2(-side * arm * 0.6, vertical * arm * 1.6);
                            painter.line_segment([tail, tip], line);
                        }
                    }
                }
            }
        }
    }
    let shown = if look.configured { icon } else { Vec2::ZERO };
    Rect::from_center_size(center, shown)
}

#[cfg(test)]
#[path = "deck_mockup_tests.rs"]
mod tests;
