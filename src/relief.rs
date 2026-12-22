//! Volume des maquettes : plaques en dégradé, biseaux éclairés, creux, disques et reflets.
//! Tout est en triangles colorés, sans texture : net à toutes les tailles et peu coûteux.
//! La lumière vient toujours d'en haut, légèrement à gauche.
use eframe::egui::{self, Color32, CornerRadius, Mesh, Pos2, Rect, Shape, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const LIGHT: Vec2 = Vec2::new(-0.37, -0.93);

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let blend = |x: u8, y: u8| (f32::from(x) * (1.0 - t) + f32::from(y) * t).round() as u8;
    // Couleurs prémultipliées : le mélange canal par canal vaut aussi pour la transparence.
    Color32::from_rgba_premultiplied(
        blend(a.r(), b.r()),
        blend(a.g(), b.g()),
        blend(a.b(), b.b()),
        blend(a.a(), b.a()),
    )
}
fn white(alpha: f32) -> Color32 {
    Color32::from_white_alpha(alpha.clamp(0.0, 255.0) as u8)
}
fn black(alpha: f32) -> Color32 {
    Color32::from_black_alpha(alpha.clamp(0.0, 255.0) as u8)
}

/// Contour d'un rectangle arrondi : position et direction vers l'extérieur.
fn outline(r: Rect, radius: f32, pixels: f32) -> Vec<(Pos2, Vec2)> {
    let radius = radius.clamp(0.0, r.width().min(r.height()) / 2.0);
    let steps = ((radius * pixels).sqrt() * 1.6).ceil().clamp(3.0, 22.0) as usize;
    let corners = [
        (r.left_top() + Vec2::splat(radius), PI),
        (r.right_top() + Vec2::new(-radius, radius), PI + FRAC_PI_2),
        (r.right_bottom() - Vec2::splat(radius), 0.0),
        (r.left_bottom() + Vec2::new(radius, -radius), FRAC_PI_2),
    ];
    corners
        .into_iter()
        .flat_map(|(center, start)| {
            (0..=steps).map(move |i| {
                let normal = Vec2::angled(start + FRAC_PI_2 * i as f32 / steps as f32);
                (center + normal * radius, normal)
            })
        })
        .collect()
}
/// Forme convexe coloriée point par point, au bord lissé.
fn fill(
    painter: &egui::Painter,
    center: Pos2,
    ring: &[(Pos2, Vec2)],
    color: impl Fn(Pos2) -> Color32,
) {
    let feather = 0.5 / painter.ctx().pixels_per_point();
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color(center));
    for &(pos, normal) in ring {
        mesh.colored_vertex(pos - normal * feather, color(pos));
        mesh.colored_vertex(pos + normal * feather, Color32::TRANSPARENT);
    }
    let n = ring.len() as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, a_out, b, b_out) = (1 + 2 * i, 2 + 2 * i, 1 + 2 * j, 2 + 2 * j);
        mesh.add_triangle(0, a, b);
        mesh.add_triangle(a, a_out, b_out);
        mesh.add_triangle(a, b_out, b);
    }
    painter.add(Shape::mesh(mesh));
}

/// Plaque pleine, éclairée de `top` vers `bottom` dans l'axe de la lumière.
pub fn plate(painter: &egui::Painter, r: Rect, radius: f32, top: Color32, bottom: Color32) {
    if !r.is_positive() {
        return;
    }
    let reach = (r.width() * LIGHT.x.abs() + r.height() * LIGHT.y.abs()) / 2.0;
    let ring = outline(r, radius, painter.ctx().pixels_per_point());
    fill(painter, r.center(), &ring, |pos| {
        let along = (pos - r.center()).dot(-LIGHT) / reach.max(0.01);
        mix(top, bottom, (0.5 + along * 0.5).clamp(0.0, 1.0))
    });
}
/// Biseau intérieur : `raised` éclaire l'arête du haut, sinon elle est dans l'ombre (creux).
pub fn bevel(
    painter: &egui::Painter,
    r: Rect,
    radius: f32,
    width: f32,
    strength: f32,
    raised: bool,
) {
    if !r.is_positive() {
        return;
    }
    let width = width.clamp(0.0, r.width().min(r.height()) / 2.0);
    let mut mesh = Mesh::default();
    let ring = outline(r, radius, painter.ctx().pixels_per_point());
    for &(pos, normal) in &ring {
        let lit = normal.dot(LIGHT) * if raised { 1.0 } else { -1.0 };
        let color = if lit > 0.0 {
            white(110.0 * strength * lit)
        } else {
            black(190.0 * strength * -lit)
        };
        mesh.colored_vertex(pos, color);
        mesh.colored_vertex(pos - normal * width, Color32::TRANSPARENT);
    }
    let n = ring.len() as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        mesh.add_triangle(2 * i, 2 * i + 1, 2 * j + 1);
        mesh.add_triangle(2 * i, 2 * j + 1, 2 * j);
    }
    painter.add(Shape::mesh(mesh));
}
/// Creux sombre, comme une vitre ou un logement en retrait.
pub fn recess(painter: &egui::Painter, r: Rect, radius: f32, color: Color32, depth: f32) {
    // Lèvre éclairée sous le creux, puis ombre portée par le bord du haut.
    let lip = (depth * 0.35).clamp(0.6, 2.0);
    plate(
        painter,
        r.translate(Vec2::new(0.0, lip)),
        radius,
        white(0.0),
        white(46.0),
    );
    plate(painter, r, radius, mix(color, Color32::BLACK, 0.45), color);
    bevel(painter, r, radius, depth, 0.75, false);
}
/// Ombre portée floue.
pub fn shadow(painter: &egui::Painter, r: Rect, radius: f32, drop: f32, blur: f32, alpha: u8) {
    let shadow = egui::epaint::Shadow {
        offset: [0, drop.clamp(0.0, 100.0) as i8],
        blur: blur.clamp(1.0, 200.0) as u8,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    };
    painter.add(shadow.as_shape(r, CornerRadius::same(radius.clamp(0.0, 255.0) as u8)));
}
/// Bloc en relief : tranche visible sous la face, face éclairée et arêtes biseautées.
pub fn block(
    painter: &egui::Painter,
    r: Rect,
    radius: f32,
    depth: f32,
    (top, bottom): (Color32, Color32),
) {
    let mut side = r;
    side.max.y += depth;
    plate(
        painter,
        side,
        radius,
        mix(bottom, Color32::BLACK, 0.30),
        mix(bottom, Color32::BLACK, 0.72),
    );
    plate(painter, r, radius, top, bottom);
    let edge = (r.width().min(r.height()) * 0.05).clamp(1.2, 9.0);
    bevel(painter, r, radius, edge, 0.85, true);
}
/// Reflet d'une vitre : un pan clair coupé en biais, qui laisse le contenu lisible.
pub fn gloss(painter: &egui::Painter, r: Rect, radius: f32, strength: f32) {
    if !r.is_positive() {
        return;
    }
    let ring = outline(r, radius, painter.ctx().pixels_per_point());
    // Droite de coupe : du haut à droite vers le milieu du bord gauche.
    let from = Pos2::new(r.left() + r.width() * 0.78, r.top());
    let to = Pos2::new(r.left(), r.top() + r.height() * 0.62);
    let axis = to - from;
    let side = |pos: Pos2| axis.x * (pos.y - from.y) - axis.y * (pos.x - from.x);
    let mut kept = Vec::new();
    for (i, &(pos, _)) in ring.iter().enumerate() {
        let (next, _) = ring[(i + 1) % ring.len()];
        let (a, b) = (side(pos), side(next));
        if a >= 0.0 {
            kept.push(pos);
        }
        if (a >= 0.0) != (b >= 0.0) {
            kept.push(pos + (next - pos) * (a / (a - b)));
        }
    }
    if kept.len() < 3 {
        return;
    }
    let mut mesh = Mesh::default();
    for &pos in &kept {
        let t = ((pos.y - r.top()) / (r.height() * 0.62)).clamp(0.0, 1.0);
        mesh.colored_vertex(pos, white(40.0 * strength * (1.0 - t * 0.85)));
    }
    for i in 1..kept.len() as u32 - 1 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
}
/// Disque de métal brossé : la lumière tourne autour du centre.
pub fn metal(painter: &egui::Painter, center: Pos2, radius: f32, base: Color32, strength: f32) {
    const STEPS: usize = 64;
    let ring: Vec<_> = (0..STEPS)
        .map(|i| {
            let normal = Vec2::angled(TAU * i as f32 / STEPS as f32);
            (center + normal * radius, normal)
        })
        .collect();
    let toward = LIGHT.angle();
    fill(painter, center, &ring, |pos| {
        if pos == center {
            return base;
        }
        let angle = (pos - center).angle() - toward;
        // Deux reflets opposés, celui du côté de la lumière plus marqué.
        let shine = (angle.cos().abs().powi(6) * if angle.cos() > 0.0 { 1.0 } else { 0.55 })
            - 0.55 * (angle.sin().abs()).powi(3);
        if shine > 0.0 {
            mix(base, Color32::WHITE, shine * strength)
        } else {
            mix(base, Color32::BLACK, -shine * strength)
        }
    });
}
/// Éclairage d'un point du pourtour d'un cylindre, de 0 (ombre) à 1.
pub fn lighting(direction: Vec2) -> f32 {
    0.5 + 0.5 * direction.dot(LIGHT)
}
