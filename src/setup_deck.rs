//! Le deck de l'installateur : quinze touches en relief, vues de trois quarts, qui tombent en
//! place, s'enfoncent sous la souris et s'allument au rythme de l'installation.
use crate::{
    iconset::{rasterize, Ico},
    motion::ease_out,
    theme::mix,
};
use eframe::egui::{
    self, epaint::Vertex, pos2, vec2, Color32, Mesh, Painter, Pos2, Shape, Stroke, TextureHandle,
    Vec2,
};

pub const COLS: usize = 5;
pub const ROWS: usize = 3;
pub const KEYS: usize = COLS * ROWS;
const PITCH: f32 = 92.0;
const KEY: f32 = 78.0;
const TALL: f32 = 13.0;
/// Hauteur d'où tombent les touches.
const DROP: f32 = 260.0;
const FALL: f32 = 0.75;

const GROUND: Color32 = Color32::from_rgb(11, 15, 23);
const BODY: Color32 = Color32::from_rgb(26, 34, 49);
const BODY_SIDE: Color32 = Color32::from_rgb(15, 20, 31);
const OFF: Color32 = Color32::from_rgb(37, 47, 66);
const OFF_ICON: Color32 = Color32::from_rgb(98, 113, 138);
const DONE: Color32 = Color32::from_rgb(22, 178, 118);

const BLUE: Color32 = Color32::from_rgb(52, 120, 246);
const VIOLET: Color32 = Color32::from_rgb(131, 88, 240);
const TEAL: Color32 = Color32::from_rgb(14, 165, 175);
const GREEN: Color32 = Color32::from_rgb(20, 168, 112);
const ORANGE: Color32 = Color32::from_rgb(238, 122, 40);
const ROSE: Color32 = Color32::from_rgb(230, 62, 116);
const FACES: [(Ico, Color32); KEYS] = [
    (Ico::Microphone, BLUE),
    (Ico::Play, VIOLET),
    (Ico::Camera, ROSE),
    (Ico::VolumeUp, TEAL),
    (Ico::Folder, ORANGE),
    (Ico::Headset, VIOLET),
    (Ico::Actions, ORANGE),
    (Ico::Music, ROSE),
    (Ico::WebPage, BLUE),
    (Ico::Sun, GREEN),
    (Ico::Broadcast, ROSE),
    (Ico::Keyboard, TEAL),
    (Ico::Screenshot, GREEN),
    (Ico::Notify, BLUE),
    (Ico::Robot, VIOLET),
];
/// Ordre d'allumage : en zigzag, jamais une simple ligne.
const ORDER: [usize; KEYS] = [6, 12, 3, 5, 14, 1, 8, 10, 4, 7, 0, 13, 9, 2, 11];

/// Ce que montre le deck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Tout allumé, une vague passe de temps en temps.
    Welcome,
    /// Allumé selon l'avancement, de 0 à 1.
    Filling(f32),
    Done,
    /// L'installation n'a pas pu se faire.
    Sad,
}

#[derive(Clone, Copy, Default)]
struct Key {
    lit: f32,
    height: f32,
    speed: f32,
    wanted: bool,
}

/// Vue de trois quarts, sans perspective : une touche reste un parallélogramme.
#[derive(Clone, Copy)]
struct View {
    at: Pos2,
    x: Vec2,
    y: Vec2,
    up: Vec2,
}
impl View {
    fn new(at: Pos2, size: f32, turn: f32, lean: f32) -> Self {
        let (sin, cos) = turn.sin_cos();
        let (rise, flat) = lean.sin_cos();
        Self {
            at,
            x: vec2(cos, sin * flat) * size,
            y: vec2(-sin, cos * flat) * size,
            up: vec2(0.0, -rise) * size,
        }
    }
    fn point(self, x: f32, y: f32, z: f32) -> Pos2 {
        self.at + self.x * x + self.y * y + self.up * z
    }
    /// Point du plateau sous un point de l'écran.
    fn board(self, p: Pos2) -> Vec2 {
        let d = p - self.at;
        let area = self.x.x * self.y.y - self.x.y * self.y.x;
        vec2(
            (d.x * self.y.y - d.y * self.y.x) / area,
            (self.x.x * d.y - self.x.y * d.x) / area,
        )
    }
    fn tile(self, center: Vec2, half: Vec2, radius: f32, z: f32) -> Vec<Pos2> {
        const STEPS: usize = 9;
        let mut out = Vec::with_capacity(4 * (STEPS + 1));
        for (corner, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            let inner = center + vec2(sx * (half.x - radius), sy * (half.y - radius));
            for step in 0..=STEPS {
                let angle =
                    (corner as f32 + step as f32 / STEPS as f32) * std::f32::consts::FRAC_PI_2;
                out.push(self.point(
                    inner.x + radius * angle.cos(),
                    inner.y + radius * angle.sin(),
                    z,
                ));
            }
        }
        out
    }
}
/// Contour convexe qui entoure tous ces points.
fn hull(mut points: Vec<Pos2>) -> Vec<Pos2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let turn = |a: Pos2, b: Pos2, c: Pos2| (b - a).x * (c - a).y - (b - a).y * (c - a).x;
    let half = |points: &mut dyn Iterator<Item = &Pos2>| {
        let mut line: Vec<Pos2> = Vec::new();
        for p in points {
            while line.len() > 1 && turn(line[line.len() - 2], line[line.len() - 1], *p) <= 0.01 {
                line.pop();
            }
            line.push(*p);
        }
        line.pop();
        line
    };
    let mut out = half(&mut points.iter());
    out.extend(half(&mut points.iter().rev()));
    out
}
fn fill(p: &Painter, points: Vec<Pos2>, color: Color32) {
    p.add(Shape::convex_polygon(points, color, Stroke::NONE));
}
fn place(index: usize) -> Vec2 {
    vec2(
        ((index % COLS) as f32 - (COLS as f32 - 1.0) / 2.0) * PITCH,
        ((index / COLS) as f32 - (ROWS as f32 - 1.0) / 2.0) * PITCH,
    )
}
fn alpha(color: Color32, a: f32) -> Color32 {
    color.gamma_multiply(a.clamp(0.0, 1.0))
}

pub struct Deck {
    keys: [Key; KEYS],
    icons: Vec<TextureHandle>,
    check: Option<TextureHandle>,
    mood: Mood,
    since: f64,
    born: f64,
    last: f64,
    lean: Vec2,
    pub calm: bool,
}
impl Deck {
    pub fn new(ctx: &egui::Context, now: f64) -> Self {
        let load = |ico: Ico| {
            let white = [
                Color32::WHITE,
                Color32::TRANSPARENT,
                Color32::WHITE,
                Color32::TRANSPARENT,
            ];
            let image = rasterize(ico, white, 144)
                .unwrap_or_else(|| egui::ColorImage::new([1, 1], Color32::TRANSPARENT));
            ctx.load_texture(ico.name(), image, egui::TextureOptions::LINEAR)
        };
        Self {
            keys: [Key::default(); KEYS],
            icons: FACES.iter().map(|(ico, _)| load(*ico)).collect(),
            check: None,
            mood: Mood::Welcome,
            since: now,
            born: now,
            last: now,
            lean: Vec2::ZERO,
            calm: false,
        }
    }
    pub fn set(&mut self, mood: Mood, now: f64) {
        if std::mem::discriminant(&mood) != std::mem::discriminant(&self.mood) {
            self.since = now;
        }
        self.mood = mood;
    }
    /// Instant où une touche se pose, puis s'allume.
    fn lands(index: usize) -> f32 {
        0.25 + 0.055 * ((index % COLS) as f32 + 1.4 * (index / COLS) as f32) + FALL
    }
    fn wanted(&self, index: usize, now: f64) -> bool {
        let since = (now - self.since) as f32;
        let diagonal = (index % COLS + index / COLS) as f32;
        match self.mood {
            Mood::Welcome => (now - self.born) as f32 > Self::lands(index) + 0.18,
            Mood::Filling(done) => {
                // D'abord une vague qui éteint, puis une touche de plus à chaque quinzième.
                let rank = ORDER.iter().position(|k| *k == index).unwrap_or(0);
                let dark = since > 0.09 * diagonal;
                !dark || since > 0.75 && done * KEYS as f32 >= rank as f32 + 0.999
            }
            Mood::Done => true,
            Mood::Sad => false,
        }
    }
    fn step(&mut self, now: f64, hovered: Option<usize>, held: bool) {
        // Une image en retard ne fait pas exploser les ressorts.
        let mut left = ((now - self.last) as f32).clamp(0.0, 0.1);
        let before = self.last;
        self.last = now;
        let wave = |t: f64| ((t - self.born - 3.2).max(0.0) % 5.0 * 9.0) as f32;
        let ripple = |t: f64| ((t - self.since) * 7.5) as f32;
        let (mood, calm) = (self.mood, self.calm);
        let mut kicks = [0.0f32; KEYS];
        for (index, kick) in kicks.iter_mut().enumerate() {
            let on = self.wanted(index, now);
            let key = &mut self.keys[index];
            if on != key.wanted {
                key.wanted = on;
                *kick += if on && matches!(mood, Mood::Filling(_)) {
                    330.0
                } else {
                    0.0
                };
            }
            let at = place(index) / PITCH;
            let (line, passed) = match mood {
                Mood::Welcome => (
                    (index % COLS + index / COLS) as f32 + 1.0,
                    wave(before)..wave(now),
                ),
                Mood::Done => (at.length() + 0.4, ripple(before)..ripple(now)),
                _ => (f32::MAX, 0.0..0.0),
            };
            if passed.contains(&line) {
                *kick += if mood == Mood::Done { 420.0 } else { 150.0 };
            }
        }
        while left > 0.0 {
            let dt = left.min(1.0 / 120.0);
            left -= dt;
            for (index, key) in self.keys.iter_mut().enumerate() {
                if !calm {
                    key.speed += std::mem::take(&mut kicks[index]);
                }
                let rest = match (hovered == Some(index), held) {
                    (true, true) => -9.0,
                    (true, false) => -5.0,
                    _ => 0.0,
                };
                key.speed += ((rest - key.height) * 420.0 - key.speed * 17.0) * dt;
                key.height = (key.height + key.speed * dt).clamp(-10.0, 60.0);
                let pace = if key.wanted { 13.0 } else { 9.0 };
                let aim = f32::from(u8::from(key.wanted));
                key.lit += (aim - key.lit) * (1.0 - (-pace * dt).exp());
            }
        }
        if calm {
            for key in &mut self.keys {
                (key.height, key.speed) = (0.0, 0.0);
                key.lit = f32::from(u8::from(key.wanted));
            }
        }
    }
    pub fn paint(&mut self, p: &Painter, at: Pos2, size: f32, now: f64) {
        let ctx = p.ctx().clone();
        let (mouse, held) = ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_down()));
        let aim = mouse.map_or(Vec2::ZERO, |m| {
            ((m - ctx.screen_rect().center()) / 480.0).clamp(vec2(-1.0, -1.0), vec2(1.0, 1.0))
        });
        let follow = 1.0 - (-4.0 * (now - self.last).clamp(0.0, 0.1) as f32).exp();
        self.lean += (aim - self.lean) * follow;
        let age = if self.calm {
            99.0
        } else {
            (now - self.born) as f32
        };
        let (drift, sway) = if self.calm {
            (0.0, Vec2::ZERO)
        } else {
            ((now * 0.9).sin() as f32, self.lean)
        };
        let view = View::new(
            at + vec2(0.0, 4.0 * drift + 60.0 * (1.0 - ease_out(age / 0.7))),
            size,
            -0.30 + 0.05 * sway.x,
            0.72 - 0.05 * sway.y + 0.008 * drift,
        );
        let landed = age > Self::lands(KEYS - 1);
        let hovered = mouse.filter(|_| landed && !self.calm).and_then(|m| {
            let on = view.board(m - view.up * TALL);
            (0..KEYS).find(|i| {
                let d = (on - place(*i)).abs();
                d.x < KEY / 2.0 && d.y < KEY / 2.0
            })
        });
        self.step(now, hovered, held);

        let shown = ease_out(age / 0.5);
        let half = vec2(COLS as f32, ROWS as f32) * PITCH / 2.0 + Vec2::splat(12.0);
        // Ombre au sol, puis le boîtier.
        for ring in 0..14 {
            let grow = ring as f32 * 5.0;
            let shade = view.tile(
                vec2(8.0, 26.0),
                half + Vec2::splat(grow - 14.0),
                44.0 + grow,
                -46.0,
            );
            fill(
                p,
                shade,
                Color32::from_rgba_unmultiplied(3, 5, 10, (15.0 * shown) as u8),
            );
        }
        let mut body = view.tile(Vec2::ZERO, half, 34.0, -30.0);
        body.extend(view.tile(Vec2::ZERO, half, 34.0, 0.0));
        fill(p, hull(body), alpha(BODY_SIDE, shown));
        let top = view.tile(Vec2::ZERO, half, 34.0, 0.0);
        p.add(Shape::convex_polygon(
            top,
            alpha(BODY, shown),
            Stroke::new(1.2_f32, alpha(Color32::from_rgb(58, 72, 98), shown)),
        ));
        for index in 0..KEYS {
            fill(
                p,
                view.tile(place(index), Vec2::splat(KEY / 2.0 + 3.0), 19.0, 0.0),
                alpha(BODY_SIDE, shown),
            );
        }
        let finished = (now - self.since) as f32;
        for index in 0..KEYS {
            let key = self.keys[index];
            let spot = place(index);
            let fall = ((age - Self::lands(index) + FALL) / FALL).clamp(0.0, 1.0);
            if fall <= 0.0 {
                continue;
            }
            let drop = DROP * (1.0 - fall * fall) * (1.0 - fall).powf(0.3);
            // La touche s'écrase un peu en arrivant.
            let bump = age - Self::lands(index);
            let bounce = if (0.0..0.6).contains(&bump) {
                -7.0 * (bump * 21.0).sin() * (-8.0 * bump).exp()
            } else {
                0.0
            };
            let seen = ease_out(fall * 1.6);
            let z = TALL + key.height + drop + bounce;
            let green = self.mood == Mood::Done && {
                let reach = (spot / PITCH).length();
                finished * 7.5 > reach + 0.4
            };
            let color = if green { DONE } else { FACES[index].1 };
            let sad = self.mood == Mood::Sad;
            let lit = key.lit;
            let face = mix(if sad { mix(OFF, GROUND, 0.25) } else { OFF }, color, lit);
            // Lumière posée sur le boîtier autour d'une touche allumée.
            for ring in 1..=5 {
                let grow = ring as f32 * 3.2;
                let halo = view.tile(spot, Vec2::splat(KEY / 2.0 + grow), 17.0 + grow, 0.5);
                fill(
                    p,
                    halo,
                    alpha(color, 0.075 * lit * seen * (1.0 - fall_gap(z))),
                );
            }
            let (mut side, half) = (
                view.tile(spot, Vec2::splat(KEY / 2.0), 17.0, z - TALL - 3.0),
                Vec2::splat(KEY / 2.0),
            );
            side.extend(view.tile(spot, half, 17.0, z));
            fill(p, hull(side), alpha(mix(face, Color32::BLACK, 0.42), seen));
            p.add(Shape::convex_polygon(
                view.tile(spot, half, 17.0, z),
                alpha(face, seen),
                Stroke::new(1.0_f32, alpha(mix(face, Color32::WHITE, 0.22), seen)),
            ));
            let ink = alpha(mix(OFF_ICON, Color32::WHITE, lit), seen);
            let middle = index == KEYS / 2 && self.mood == Mood::Done && green;
            if middle {
                // Un crochet se trace sur la touche centrale.
                let t = ((finished - 0.12) / 0.45).clamp(0.0, 1.0);
                let marks = [vec2(-19.0, 1.0), vec2(-6.0, 14.0), vec2(20.0, -13.0)];
                let bend = 0.34;
                let mut line = vec![marks[0]];
                line.push(marks[0] + (marks[1] - marks[0]) * (t / bend).min(1.0));
                if t > bend {
                    line.push(marks[1] + (marks[2] - marks[1]) * ((t - bend) / (1.0 - bend)));
                }
                let line: Vec<Pos2> = line
                    .iter()
                    .map(|m| view.point(spot.x + m.x, spot.y + m.y, z))
                    .collect();
                for end in [line[0], line[line.len() - 1]] {
                    p.circle_filled(end, 3.4 * size, Color32::WHITE);
                }
                p.add(Shape::line(line, Stroke::new(6.8 * size, Color32::WHITE)));
                continue;
            }
            let mut mesh = Mesh::with_texture(self.icons[index].id());
            let r = 21.0;
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                mesh.vertices.push(Vertex {
                    pos: view.point(spot.x + x * r, spot.y + y * r, z),
                    uv: pos2((x + 1.0) / 2.0, (y + 1.0) / 2.0),
                    color: ink,
                });
            }
            mesh.indices = vec![0, 1, 2, 0, 2, 3];
            p.add(mesh);
        }
    }
}
/// Une touche encore en l'air n'éclaire pas le boîtier.
fn fall_gap(z: f32) -> f32 {
    ((z - TALL) / 60.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_point_on_the_board_is_found_again_from_the_screen() {
        let view = View::new(pos2(600.0, 300.0), 0.9, -0.3, 0.7);
        for index in 0..KEYS {
            let spot = place(index);
            let back = view.board(view.point(spot.x, spot.y, 0.0));
            assert!((back - spot).length() < 0.01, "{index}");
        }
    }
    #[test]
    fn every_key_has_its_turn_and_all_are_lit_at_the_end() {
        let mut order = ORDER;
        order.sort_unstable();
        assert!(order.iter().enumerate().all(|(i, k)| i == *k));
        let ctx = egui::Context::default();
        let mut deck = Deck::new(&ctx, 0.0);
        let mut last = 0;
        for step in 0..=20 {
            let now = 10.0 + step as f64;
            deck.set(Mood::Filling(step as f32 / 20.0), now);
            deck.since = 0.0;
            let lit = (0..KEYS).filter(|i| deck.wanted(*i, now)).count();
            assert!(lit >= last, "{step}");
            last = lit;
        }
        assert_eq!(last, KEYS);
        deck.set(Mood::Sad, 40.0);
        assert!((0..KEYS).all(|i| !deck.wanted(i, 41.0)));
    }
    #[test]
    fn the_outline_of_a_block_surrounds_it() {
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0)];
        let outline = hull(square.iter().map(|(x, y)| pos2(*x, *y)).collect());
        assert_eq!(outline.len(), 4);
        assert!(!outline.contains(&pos2(2.0, 2.0)));
    }
}
