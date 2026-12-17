//! Châssis SVG 3D sans art individuel des touches ; relief et contenus dynamiques par egui.
//!
//! Trois couches :
//! 1. ce châssis (`res/deck/chassis.svg`, sans les faces des touches), rastérisé une fois par
//!    taille en pixels physiques puis gardé en texture ;
//! 2. les faces des touches, dessinées par egui exactement dans les emplacements du SVG
//!    (sélection, survol, glisser-déposer, flash d'appui) ;
//! 3. le contenu des touches (aperçu LCD : icônes, images, GIF, vidéos, titres), inchangé.
use crate::devices::{AuxiliaryDisplay, DisplaySide};
use eframe::egui::{self, Color32, Rect, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

const SVG: &str = include_str!("../res/deck/chassis.svg");
/// viewBox du SVG, recadrée sur le boîtier et son ombre (coordonnées d'origine 1400 × 860).
const ORIGIN: Vec2 = Vec2::new(22.0, 14.0);
pub const VIEW: Vec2 = Vec2::new(1356.0, 838.0);
pub const COLS: usize = 5;
pub const ROWS: usize = 3;
/// Le rectangle intérieur du SVG est la référence commune au châssis et aux 15 touches.
const INNER_MIN: Vec2 = Vec2::new(65.0, 54.0);
const INNER_SIZE: Vec2 = Vec2::new(1270.0, 730.0);
const GRID_PADDING: Vec2 = Vec2::new(25.0, 26.0);
const GRID_GAP: Vec2 = Vec2::new(20.0, 18.0);
pub const FACE_SIZE: Vec2 = Vec2::new(
    (INNER_SIZE.x - 2.0 * GRID_PADDING.x - 4.0 * GRID_GAP.x) / COLS as f32,
    (INNER_SIZE.y - 2.0 * GRID_PADDING.y - 2.0 * GRID_GAP.y) / ROWS as f32,
);
const FACE_ORIGIN: Vec2 = Vec2::new(INNER_MIN.x + GRID_PADDING.x, INNER_MIN.y + GRID_PADDING.y);
const FACE_PITCH: Vec2 = Vec2::new(FACE_SIZE.x + GRID_GAP.x, FACE_SIZE.y + GRID_GAP.y);
const FACE_RADIUS: f32 = 18.0;

/// Le châssis SVG ne sert qu'au format 5 × 3 (FIFINE D6 et équivalents).
pub fn applies(cols: usize, rows: usize) -> bool {
    cols == COLS && rows == ROWS
}

/// Plus grand rectangle sans déformation, centré dans la zone disponible.
pub fn fit(available: Rect) -> Rect {
    let scale = (available.width() / VIEW.x)
        .min(available.height() / VIEW.y)
        .max(0.05);
    let size = VIEW * scale;
    Rect::from_center_size(available.center(), size)
}

/// Échelle du châssis (points d'écran par unité SVG).
pub fn scale(chassis: Rect) -> f32 {
    chassis.width() / VIEW.x
}

/// Convertit une position SVG absolue en points d'écran avec le même repère que les touches.
pub fn svg_point(chassis: Rect, point: egui::Pos2) -> egui::Pos2 {
    chassis.min + (point.to_vec2() - ORIGIN) * scale(chassis)
}

/// Face de la touche `index` (0 à 14) dans le repère commun du SVG.
pub fn face(chassis: Rect, index: usize) -> Rect {
    let (col, row) = ((index % COLS) as f32, (index / COLS) as f32);
    let min = svg_point(
        chassis,
        (FACE_ORIGIN + Vec2::new(FACE_PITCH.x * col, FACE_PITCH.y * row)).to_pos2(),
    );
    Rect::from_min_size(min, FACE_SIZE * scale(chassis))
}

/// Zone carrée de l'aperçu LCD, centrée dans la face (le contenu n'est jamais déformé).
pub fn lcd(face: Rect, scale: f32) -> Rect {
    let side = (face.width().min(face.height()) - 16.0 * scale).max(8.0);
    Rect::from_center_size(face.center(), Vec2::splat(side))
}

/// Rayon de l'écran d'une touche : concentrique à l'arrondi de la face (même centre de courbure).
pub fn lcd_radius(face: Rect, scale: f32) -> f32 {
    let inset = (face.height() - lcd(face, scale).height()) * 0.5;
    (FACE_RADIUS * scale - inset).max(4.0 * scale)
}

fn rasterize(width_px: u32) -> Option<Arc<egui::ColorImage>> {
    static CACHE: OnceLock<Mutex<HashMap<u32, Arc<egui::ColorImage>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(found) = cache.lock().ok()?.get(&width_px) {
        return Some(found.clone());
    }
    let mut options = resvg::usvg::Options::default();
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    options.image_href_resolver.resolve_data = Box::new(|_, _, _| None);
    let tree = resvg::usvg::Tree::from_str(SVG, &options).ok()?;
    let height_px = (width_px as f32 * VIEW.y / VIEW.x).round() as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width_px, height_px)?;
    let scale = width_px as f32 / VIEW.x;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let image = Arc::new(egui::ColorImage::from_rgba_premultiplied(
        [width_px as usize, height_px as usize],
        pixmap.data(),
    ));
    let mut guard = cache.lock().ok()?;
    if guard.len() >= 6 {
        guard.clear();
    }
    guard.insert(width_px, image.clone());
    Some(image)
}

/// Largeur en pixels physiques arrondie par paliers de 64 : redimensionner la fenêtre ne
/// rastérise pas le SVG à chaque image, et le rendu reste net (au plus 64 px de marge).
pub fn bucket(width_points: f32, pixels_per_point: f32) -> u32 {
    let px = (width_points * pixels_per_point)
        .ceil()
        .clamp(128.0, 4096.0) as u32;
    px.div_ceil(64) * 64
}

/// Nombre de rastérisations du châssis pour ce contexte (contrôle de non-régression).
#[cfg(test)]
pub fn textures_loaded(ctx: &egui::Context) -> usize {
    ctx.data(|d| {
        d.get_temp::<Arc<Mutex<HashMap<u32, egui::TextureHandle>>>>(egui::Id::new("deck_chassis"))
    })
    .and_then(|m| m.lock().ok().map(|m| m.len()))
    .unwrap_or(0)
}

/// Présélections : la première (None) restitue exactement le boîtier historique.
pub const COLORS: [(&str, Option<[u8; 3]>); 8] = [
    ("Noir actuel", None),
    ("Graphite", Some([75, 80, 88])),
    ("Blanc", Some([237, 239, 240])),
    ("Argent", Some([170, 179, 187])),
    ("Bleu nuit", Some([35, 64, 110])),
    ("Rouge", Some([156, 45, 54])),
    ("Vert", Some([46, 116, 82])),
    ("Rose", Some([181, 86, 137])),
];
fn mix(a: Color32, b: Color32, fraction: f32) -> Color32 {
    let blend = |x: u8, y: u8| (x as f32 * (1.0 - fraction) + y as f32 * fraction).round() as u8;
    Color32::from_rgb(
        blend(a.r(), b.r()),
        blend(a.g(), b.g()),
        blend(a.b(), b.b()),
    )
}
pub fn light(color: Option<[u8; 3]>) -> bool {
    color.is_some_and(|[r, g, b]| (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) > 155_000)
}
/// Peint le châssis dans `chassis`. Retourne faux si le SVG n'a pas pu être rendu (repli).
pub fn paint(painter: &egui::Painter, chassis: Rect, color: Option<[u8; 3]>) -> bool {
    let ctx = painter.ctx();
    // Jamais au-delà de la taille de texture du GPU (le châssis est alors légèrement agrandi).
    let max_side = ctx.input(|i| i.max_texture_side).max(256) as f32 * VIEW.x / VIEW.y.max(VIEW.x);
    let px = bucket(chassis.width(), ctx.pixels_per_point()).min((max_side as u32 / 64) * 64);
    let textures = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<HashMap<u32, egui::TextureHandle>>>>(egui::Id::new(
            "deck_chassis",
        ))
        .clone()
    });
    let Ok(mut textures) = textures.lock() else {
        return false;
    };
    let texture = match textures.get(&px) {
        Some(texture) => texture.clone(),
        None => {
            let Some(image) = rasterize(px) else {
                return false;
            };
            if textures.len() >= 4 {
                textures.clear();
            }
            let texture = ctx.load_texture(
                format!("deck-chassis-{px}"),
                (*image).clone(),
                egui::TextureOptions::LINEAR,
            );
            textures.insert(px, texture.clone());
            texture
        }
    };
    painter.image(
        texture.id(),
        chassis,
        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    // Neutral case above the cached geometry: same SVG coordinate system, no blue rim.
    let p = crate::theme::palette(ctx);
    let s = scale(chassis);
    let outer = Rect::from_min_max(
        svg_point(chassis, egui::pos2(31.0, 20.0)),
        svg_point(chassis, egui::pos2(1369.0, 818.0)),
    );
    for (spread, opacity) in [(12.0, 9), (7.0, 13), (3.0, 17)] {
        painter.rect_filled(
            outer.translate(Vec2::new(0.0, 8.0 * s)).expand(spread * s),
            80.0 * s,
            Color32::from_black_alpha(opacity),
        );
    }
    let base = color.map(|[r, g, b]| Color32::from_rgb(r, g, b));
    let shell_top = base.map_or(
        if ctx.style().visuals.dark_mode {
            Color32::from_rgb(43, 48, 56)
        } else {
            Color32::from_rgb(57, 61, 67)
        },
        |c| mix(c, Color32::WHITE, 0.16),
    );
    let shell_bottom = base.map_or(Color32::from_rgb(22, 25, 30), |c| {
        mix(c, Color32::BLACK, 0.28)
    });
    crate::theme::rounded_gradient(painter, outer, 80.0 * s, shell_top, shell_bottom);
    painter.rect_stroke(
        outer,
        80.0 * s,
        Stroke::new(
            (1.0 * s).max(0.8),
            base.map_or(p.border_strong, |c| {
                mix(
                    c,
                    if light(color) {
                        Color32::BLACK
                    } else {
                        Color32::WHITE
                    },
                    0.25,
                )
            }),
        ),
        egui::StrokeKind::Inside,
    );
    let inset = Rect::from_min_max(
        svg_point(chassis, egui::pos2(65.0, 54.0)),
        svg_point(chassis, egui::pos2(1335.0, 784.0)),
    );
    painter.rect_filled(
        inset,
        63.0 * s,
        base.map_or(Color32::from_rgb(18, 21, 26), |c| {
            mix(c, Color32::BLACK, 0.36)
        }),
    );
    painter.line_segment(
        [
            svg_point(chassis, egui::pos2(108.0, 60.0)),
            svg_point(chassis, egui::pos2(1290.0, 60.0)),
        ],
        Stroke::new(
            (1.0 * s).max(0.5),
            if light(color) {
                Color32::from_black_alpha(38)
            } else {
                Color32::from_white_alpha(32)
            },
        ),
    );
    true
}

/// Face 3D dynamique : ombre intérieure dans le dégradé, un unique contour et un reflet discret.
pub fn paint_face(
    painter: &egui::Painter,
    face: Rect,
    scale: f32,
    selected: bool,
    fade: f32,
    flashing: bool,
    color: Option<[u8; 3]>,
) {
    let p = crate::theme::palette(painter.ctx());
    let radius = 10.0;
    let glow = if flashing {
        crate::theme::GREEN
    } else {
        p.accent_ring
    };
    if selected || flashing {
        painter.rect_filled(face.expand(2.0), radius + 2.0, glow.gamma_multiply(0.14));
    }
    // La géométrie reçue est déjà transformée uniquement pour le dessin ; le layout reste fixe.
    // Les faces sont posées sur le châssis graphite dans les deux thèmes : teintes fixes,
    // sinon la surface claire du thème clair dessine un liseré blanc autour des touches.
    let (rest, lit) = color.map_or(
        (Color32::from_rgb(36, 40, 47), Color32::from_rgb(48, 53, 62)),
        |[r, g, b]| {
            let base = Color32::from_rgb(r, g, b);
            (
                mix(base, Color32::BLACK, 0.22),
                mix(base, Color32::WHITE, 0.13),
            )
        },
    );
    let top = if flashing {
        Color32::from_rgb(22, 68, 62)
    } else {
        let blend = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * fade).round() as u8;
        Color32::from_rgb(
            blend(rest.r(), lit.r()),
            blend(rest.g(), lit.g()),
            blend(rest.b(), lit.b()),
        )
    };
    let bottom = if flashing {
        Color32::from_rgb(15, 46, 44)
    } else {
        color.map_or(Color32::from_rgb(24, 27, 32), |[r, g, b]| {
            mix(Color32::from_rgb(r, g, b), Color32::BLACK, 0.38)
        })
    };
    crate::theme::rounded_gradient(painter, face, radius, top, bottom);
    let stroke = if flashing {
        crate::theme::GREEN
    } else if selected {
        p.accent_ring
    } else if light(color) {
        Color32::from_black_alpha(100)
    } else {
        Color32::from_white_alpha(38)
    };
    painter.rect_stroke(
        face,
        radius,
        Stroke::new(if selected || flashing { 2.0 } else { 1.0 }, stroke),
        egui::StrokeKind::Inside,
    );
    {
        painter.line_segment(
            [
                face.left_top() + Vec2::new(20.0, 2.0) * scale,
                face.right_top() + Vec2::new(-20.0, 2.0) * scale,
            ],
            Stroke::new(
                1.0,
                if light(color) {
                    Color32::from_black_alpha(45)
                } else {
                    Color32::from_white_alpha(25)
                },
            ),
        );
    }
}

const AUX_KEY_FACE: Vec2 = Vec2::new(210.0, 210.0);
const AUX_KEY_GAP: f32 = 18.0;
const AUX_KEY_PAD: f32 = 24.0;
const AUX_DIVIDER: f32 = 20.0;
const AUX_SIDE_PAD_X: f32 = 22.0;
const AUX_SIDE_PAD_Y: f32 = 24.0;
const AUX_SIDE_SLOT_GAP: f32 = 14.0;
const AUX_SHELL_PAD_X: f32 = 34.0;
const AUX_SHELL_PAD_TOP: f32 = 34.0;
const AUX_SHELL_PAD_BOTTOM: f32 = 54.0;

/// Géométrie d'une zone d'écran auxiliaire (latéral ou inférieur) dans le repère du châssis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AuxiliarySlotLayout {
    pub index: usize,
    pub side: DisplaySide,
    pub row: u8,
    pub width: u16,
    pub height: u16,
    pub addressable: bool,
    pub rect: Rect,
}

/// Géométrie complète d'un châssis piloté par le modèle (grille de touches + écrans auxiliaires).
#[derive(Debug, Clone, PartialEq)]
pub struct AuxiliaryChassisLayout {
    pub chassis: Rect,
    pub outer: Rect,
    pub keys_bezel: Rect,
    pub side_bezel: Rect,
    pub side: DisplaySide,
    pub scale: f32,
    pub cols: usize,
    pub rows: usize,
    pub key_face_size: Vec2,
    pub keys: Vec<Rect>,
    pub auxiliary: Vec<AuxiliarySlotLayout>,
}

/// Calcule un châssis proportionnel et adaptatif pour tout modèle doté d'écrans auxiliaires.
pub fn fit_auxiliary(
    available: Rect,
    cols: usize,
    rows: usize,
    surfaces: &[AuxiliaryDisplay],
) -> Option<AuxiliaryChassisLayout> {
    if cols == 0 || rows == 0 || surfaces.is_empty() {
        return None;
    }
    let primary_side = surfaces[0].side;
    let grid_w = cols as f32 * AUX_KEY_FACE.x + (cols.saturating_sub(1)) as f32 * AUX_KEY_GAP;
    let grid_h = rows as f32 * AUX_KEY_FACE.y + (rows.saturating_sub(1)) as f32 * AUX_KEY_GAP;
    let keys_bezel_size = Vec2::new(grid_w + 2.0 * AUX_KEY_PAD, grid_h + 2.0 * AUX_KEY_PAD);

    let (side_bezel_size, view_size, keys_bezel_min, side_bezel_min, slot_rects) =
        match primary_side {
            DisplaySide::Left | DisplaySide::Right => {
                let count = surfaces.len().max(1);
                let max_row = surfaces
                    .iter()
                    .map(|s| s.row as usize + 1)
                    .max()
                    .unwrap_or(count)
                    .max(rows);
                let pitch_y = AUX_KEY_FACE.y + AUX_KEY_GAP;
                let nominal_slot_side = 196.0_f32.min(
                    (grid_h - (max_row.saturating_sub(1)) as f32 * AUX_SIDE_SLOT_GAP)
                        / max_row as f32,
                );
                let max_slot_w = surfaces
                    .iter()
                    .map(|s| {
                        let aspect =
                            (s.width.max(1) as f32 / s.height.max(1) as f32).clamp(0.4, 2.5);
                        (nominal_slot_side * aspect).clamp(120.0, AUX_KEY_FACE.x)
                    })
                    .fold(nominal_slot_side, f32::max);
                let side_bezel_size =
                    Vec2::new(max_slot_w + 2.0 * AUX_SIDE_PAD_X, keys_bezel_size.y);
                let outer_w =
                    2.0 * AUX_SHELL_PAD_X + keys_bezel_size.x + AUX_DIVIDER + side_bezel_size.x;
                let outer_h = AUX_SHELL_PAD_TOP + keys_bezel_size.y + AUX_SHELL_PAD_BOTTOM;
                let (keys_min, side_min) = if primary_side == DisplaySide::Right {
                    (
                        Vec2::new(AUX_SHELL_PAD_X, AUX_SHELL_PAD_TOP),
                        Vec2::new(
                            AUX_SHELL_PAD_X + keys_bezel_size.x + AUX_DIVIDER,
                            AUX_SHELL_PAD_TOP,
                        ),
                    )
                } else {
                    (
                        Vec2::new(
                            AUX_SHELL_PAD_X + side_bezel_size.x + AUX_DIVIDER,
                            AUX_SHELL_PAD_TOP,
                        ),
                        Vec2::new(AUX_SHELL_PAD_X, AUX_SHELL_PAD_TOP),
                    )
                };
                let mut rects = Vec::with_capacity(surfaces.len());
                for (idx, surface) in surfaces.iter().enumerate() {
                    let aspect = (surface.width.max(1) as f32 / surface.height.max(1) as f32)
                        .clamp(0.4, 2.5);
                    let slot_h = nominal_slot_side;
                    let slot_w = (slot_h * aspect).clamp(100.0, max_slot_w);
                    let center_x = side_min.x + side_bezel_size.x * 0.5;
                    let center_y = if (surface.row as usize) < rows {
                        keys_min.y
                            + AUX_KEY_PAD
                            + surface.row as f32 * pitch_y
                            + AUX_KEY_FACE.y * 0.5
                    } else {
                        let step = (side_bezel_size.y - 2.0 * AUX_SIDE_PAD_Y) / count as f32;
                        side_min.y + AUX_SIDE_PAD_Y + step * (idx as f32 + 0.5)
                    };
                    rects.push(Rect::from_center_size(
                        egui::pos2(center_x, center_y),
                        Vec2::new(slot_w, slot_h),
                    ));
                }
                (
                    side_bezel_size,
                    Vec2::new(outer_w, outer_h),
                    keys_min,
                    side_min,
                    rects,
                )
            }
            DisplaySide::Below => {
                let count = surfaces.len().max(1);
                let strip_h = 156.0_f32;
                let side_bezel_size = Vec2::new(keys_bezel_size.x, strip_h + 2.0 * AUX_SIDE_PAD_Y);
                let outer_w = 2.0 * AUX_SHELL_PAD_X + keys_bezel_size.x;
                let outer_h = AUX_SHELL_PAD_TOP
                    + keys_bezel_size.y
                    + AUX_DIVIDER
                    + side_bezel_size.y
                    + AUX_SHELL_PAD_BOTTOM;
                let keys_min = Vec2::new(AUX_SHELL_PAD_X, AUX_SHELL_PAD_TOP);
                let side_min = Vec2::new(
                    AUX_SHELL_PAD_X,
                    AUX_SHELL_PAD_TOP + keys_bezel_size.y + AUX_DIVIDER,
                );
                let inner_w = side_bezel_size.x - 2.0 * AUX_SIDE_PAD_X;
                let cell_w =
                    (inner_w - (count.saturating_sub(1)) as f32 * AUX_SIDE_SLOT_GAP) / count as f32;
                let mut rects = Vec::with_capacity(surfaces.len());
                for idx in 0..surfaces.len() {
                    let x = side_min.x + AUX_SIDE_PAD_X + idx as f32 * (cell_w + AUX_SIDE_SLOT_GAP);
                    rects.push(Rect::from_min_size(
                        egui::pos2(x, side_min.y + AUX_SIDE_PAD_Y),
                        Vec2::new(cell_w, strip_h),
                    ));
                }
                (
                    side_bezel_size,
                    Vec2::new(outer_w, outer_h),
                    keys_min,
                    side_min,
                    rects,
                )
            }
        };

    let scale = (available.width() / view_size.x)
        .min(available.height() / view_size.y)
        .max(0.05);
    let chassis = Rect::from_center_size(available.center(), view_size * scale);
    let to_screen = |rect: Rect| -> Rect {
        Rect::from_min_size(
            chassis.min + rect.min.to_vec2() * scale,
            rect.size() * scale,
        )
    };

    let keys_bezel = to_screen(Rect::from_min_size(
        keys_bezel_min.to_pos2(),
        keys_bezel_size,
    ));
    let side_bezel = to_screen(Rect::from_min_size(
        side_bezel_min.to_pos2(),
        side_bezel_size,
    ));

    let mut keys = Vec::with_capacity(rows * cols);
    for row in 0..rows {
        for col in 0..cols {
            let min = keys_bezel_min
                + Vec2::splat(AUX_KEY_PAD)
                + Vec2::new(
                    col as f32 * (AUX_KEY_FACE.x + AUX_KEY_GAP),
                    row as f32 * (AUX_KEY_FACE.y + AUX_KEY_GAP),
                );
            keys.push(to_screen(Rect::from_min_size(min.to_pos2(), AUX_KEY_FACE)));
        }
    }

    let auxiliary = surfaces
        .iter()
        .enumerate()
        .zip(slot_rects)
        .map(|((index, surface), local_rect)| AuxiliarySlotLayout {
            index,
            side: surface.side,
            row: surface.row,
            width: surface.width,
            height: surface.height,
            addressable: surface.address.is_some(),
            rect: to_screen(local_rect),
        })
        .collect();

    Some(AuxiliaryChassisLayout {
        chassis,
        outer: chassis,
        keys_bezel,
        side_bezel,
        side: primary_side,
        scale,
        cols,
        rows,
        key_face_size: AUX_KEY_FACE * scale,
        keys,
        auxiliary,
    })
}

/// Peint un châssis matériel avec grille de touches et logement d'écran auxiliaire.
pub fn paint_auxiliary_chassis(
    painter: &egui::Painter,
    layout: &AuxiliaryChassisLayout,
    color: Option<[u8; 3]>,
) {
    let ctx = painter.ctx();
    let p = crate::theme::palette(ctx);
    let s = layout.scale;
    let dark = ctx.style().visuals.dark_mode;
    let radius = (44.0 * s).clamp(12.0, 56.0);

    // Ombre portée douce sous le boîtier.
    for layer in 0..8 {
        let grow = (2.0 + layer as f32 * 2.6) * s.max(0.4);
        let alpha = if dark {
            13u8.saturating_sub(layer as u8)
        } else {
            7u8.saturating_sub((layer / 2) as u8)
        };
        painter.rect_filled(
            layout
                .outer
                .translate(Vec2::new(0.0, (5.0 + layer as f32 * 1.1) * s.max(0.4)))
                .expand(grow),
            (radius + grow).min(255.0),
            Color32::from_black_alpha(alpha),
        );
    }

    let base = color.map(|[r, g, b]| Color32::from_rgb(r, g, b));
    let shell_top = base.map_or(
        if dark {
            Color32::from_rgb(43, 48, 56)
        } else {
            Color32::from_rgb(57, 61, 67)
        },
        |c| mix(c, Color32::WHITE, 0.16),
    );
    let shell_bottom = base.map_or(Color32::from_rgb(22, 25, 30), |c| {
        mix(c, Color32::BLACK, 0.28)
    });
    crate::theme::rounded_gradient(painter, layout.outer, radius, shell_top, shell_bottom);
    painter.rect_stroke(
        layout.outer,
        radius,
        Stroke::new(
            (1.2 * s).max(0.8),
            base.map_or(p.border_strong, |c| {
                mix(
                    c,
                    if light(color) {
                        Color32::BLACK
                    } else {
                        Color32::WHITE
                    },
                    0.25,
                )
            }),
        ),
        egui::StrokeKind::Inside,
    );

    // Reflet supérieur discret du boîtier.
    painter.line_segment(
        [
            layout.outer.left_top() + Vec2::new(radius * 0.9, (2.0 * s).max(1.0)),
            layout.outer.right_top() + Vec2::new(-radius * 0.9, (2.0 * s).max(1.0)),
        ],
        Stroke::new(
            (1.0 * s).max(0.6),
            if light(color) {
                Color32::from_black_alpha(38)
            } else {
                Color32::from_white_alpha(34)
            },
        ),
    );

    // Cuvette sombre de la grille de touches.
    let inner_radius = (26.0 * s).clamp(8.0, 34.0);
    painter.rect_filled(
        layout.keys_bezel,
        inner_radius,
        base.map_or(Color32::from_rgb(18, 21, 26), |c| {
            mix(c, Color32::BLACK, 0.36)
        }),
    );
    painter.rect_stroke(
        layout.keys_bezel,
        inner_radius,
        Stroke::new((1.0 * s).max(0.6), Color32::from_white_alpha(18)),
        egui::StrokeKind::Inside,
    );

    // Rainure physique de séparation entre les touches et l'écran auxiliaire.
    let groove_color = if light(color) {
        Color32::from_black_alpha(42)
    } else {
        Color32::from_black_alpha(110)
    };
    match layout.side {
        DisplaySide::Right => {
            let x = (layout.keys_bezel.right() + layout.side_bezel.left()) * 0.5;
            painter.line_segment(
                [
                    egui::pos2(x, layout.keys_bezel.top() + 18.0 * s),
                    egui::pos2(x, layout.keys_bezel.bottom() - 18.0 * s),
                ],
                Stroke::new((2.0 * s).max(1.0), groove_color),
            );
        }
        DisplaySide::Left => {
            let x = (layout.side_bezel.right() + layout.keys_bezel.left()) * 0.5;
            painter.line_segment(
                [
                    egui::pos2(x, layout.keys_bezel.top() + 18.0 * s),
                    egui::pos2(x, layout.keys_bezel.bottom() - 18.0 * s),
                ],
                Stroke::new((2.0 * s).max(1.0), groove_color),
            );
        }
        DisplaySide::Below => {
            let y = (layout.keys_bezel.bottom() + layout.side_bezel.top()) * 0.5;
            painter.line_segment(
                [
                    egui::pos2(layout.keys_bezel.left() + 18.0 * s, y),
                    egui::pos2(layout.keys_bezel.right() - 18.0 * s, y),
                ],
                Stroke::new((2.0 * s).max(1.0), groove_color),
            );
        }
    }

    // Verre sombre affleurant de l'écran auxiliaire.
    crate::theme::rounded_gradient(
        painter,
        layout.side_bezel,
        inner_radius,
        Color32::from_rgb(16, 19, 25),
        Color32::from_rgb(10, 12, 16),
    );
    painter.rect_stroke(
        layout.side_bezel,
        inner_radius,
        Stroke::new((1.2 * s).max(0.8), Color32::from_white_alpha(28)),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [
            layout.side_bezel.left_top() + Vec2::new(inner_radius * 0.8, (2.0 * s).max(1.0)),
            layout.side_bezel.right_top() + Vec2::new(-inner_radius * 0.8, (2.0 * s).max(1.0)),
        ],
        Stroke::new((1.0 * s).max(0.5), Color32::from_white_alpha(36)),
    );

    // Signature discrète en bas du châssis.
    let footer_y =
        (layout.keys_bezel.bottom().max(layout.side_bezel.bottom()) + layout.outer.bottom()) * 0.5;
    painter.text(
        egui::pos2(layout.outer.center().x, footer_y),
        egui::Align2::CENTER_CENTER,
        "NOVYDECK",
        egui::FontId::proportional((20.0 * s).clamp(7.0, 12.0)),
        if light(color) {
            Color32::from_rgb(36, 44, 58)
        } else {
            Color32::from_rgba_unmultiplied(150, 172, 204, 150)
        },
    );
}

/// Peint une zone individuelle de l'écran auxiliaire (éditable ou non adressable).
#[allow(dead_code)]
pub fn paint_auxiliary_slot(
    painter: &egui::Painter,
    slot: &AuxiliarySlotLayout,
    scale: f32,
    selected: bool,
    hover: f32,
    texture_id: Option<egui::TextureId>,
    empty_label: Option<&str>,
) {
    let p = crate::theme::palette(painter.ctx());
    let radius = (12.0 * scale).clamp(4.0, 14.0);
    let rect = slot.rect;

    if selected {
        painter.rect_filled(
            rect.expand((2.5 * scale).max(1.5)),
            radius + 2.0,
            p.accent_ring.gamma_multiply(0.18),
        );
    }

    if slot.addressable {
        let bg_top = if hover > 0.01 {
            Color32::from_rgb(28, 33, 42)
        } else {
            Color32::from_rgb(20, 23, 30)
        };
        let bg_bottom = Color32::from_rgb(14, 16, 22);
        crate::theme::rounded_gradient(painter, rect, radius, bg_top, bg_bottom);
        let screen = rect.shrink((3.0 * scale).max(1.5));
        let screen_radius = (radius - (2.0 * scale).max(1.0)).max(3.0);
        if let Some(id) = texture_id {
            crate::theme::rounded_image(painter, id, screen, screen_radius);
        } else if let Some(hint) = empty_label {
            painter.text(
                screen.center(),
                egui::Align2::CENTER_CENTER,
                hint,
                egui::FontId::proportional((18.0 * scale).clamp(8.0, 12.0)),
                p.muted,
            );
        }
        let stroke_color = if selected {
            p.accent_ring
        } else if hover > 0.01 {
            Color32::from_white_alpha(80)
        } else {
            Color32::from_white_alpha(32)
        };
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(if selected { 2.0 } else { 1.0 }, stroke_color),
            egui::StrokeKind::Inside,
        );
    } else {
        // Zone non adressable : rendu verre matériel mat clairement indiqué non éditable.
        painter.rect_filled(rect, radius, Color32::from_rgb(22, 24, 30));
        let clipped = painter.with_clip_rect(rect);
        let step = (14.0 * scale).clamp(6.0, 16.0);
        let mut offset = -rect.height();
        while offset < rect.width() {
            clipped.line_segment(
                [
                    egui::pos2(rect.left() + offset, rect.bottom()),
                    egui::pos2(rect.left() + offset + rect.height(), rect.top()),
                ],
                Stroke::new(1.0, Color32::from_white_alpha(12)),
            );
            offset += step;
        }
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(
                if selected { 1.8 } else { 1.0 },
                if selected {
                    p.muted
                } else {
                    Color32::from_white_alpha(28)
                },
            ),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            empty_label.unwrap_or("Aperçu"),
            egui::FontId::proportional((16.0 * scale).clamp(7.0, 11.0)),
            p.muted,
        );
    }

    // Repère discret S1, S2, S3 sous la zone.
    painter.text(
        rect.right_bottom() + Vec2::new(0.0, (2.0 * scale).max(1.0)),
        egui::Align2::RIGHT_TOP,
        format!("S{}", slot.index + 1),
        egui::FontId::proportional((10.0 * scale).clamp(6.0, 10.0)),
        p.text_tertiary,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chassis_contains_no_key_art_and_dynamic_faces_fill_the_inner_shell() {
        assert!(
            !SVG.contains("id=\"key-"),
            "aucune bordure de touche dans le SVG"
        );
        assert!(
            !SVG.contains("url(#edge)"),
            "aucun biseau individuel dans le SVG"
        );
        assert!(
            !SVG.contains("key-shadow"),
            "aucune ombre individuelle dans le SVG"
        );
        let chassis = Rect::from_min_size(ORIGIN.to_pos2(), VIEW);
        let first = face(chassis, 0);
        let last = face(chassis, 14);
        assert_eq!(first.min, egui::pos2(90.0, 80.0));
        assert_eq!(first.size(), Vec2::new(228.0, 214.0));
        assert_eq!(last.max, egui::pos2(1310.0, 758.0));
        assert_eq!((face(chassis, 1).left() - first.right()).round(), 20.0);
        assert_eq!((face(chassis, 5).top() - first.bottom()).round(), 18.0);
        for available in [
            Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(900.0, 300.0)),
            Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(500.0, 900.0)),
        ] {
            let fitted = fit(available);
            assert!(available.contains_rect(fitted));
            assert!((fitted.width() / fitted.height() - VIEW.x / VIEW.y).abs() < 1e-3);
            assert!(
                fitted.contains_rect(face(fitted, 0)) && fitted.contains_rect(face(fitted, 14))
            );
        }
    }

    #[test]
    fn dynamic_faces_remain_in_the_inner_shell_at_every_scale() {
        let chassis = Rect::from_min_size(ORIGIN.to_pos2(), VIEW);
        let inner = Rect::from_min_size(INNER_MIN.to_pos2(), INNER_SIZE);
        for i in 0..15 {
            assert!(
                inner.contains_rect(face(chassis, i)),
                "touche {i} contenue dans le châssis"
            );
        }
        assert_eq!(face(chassis, 0).left() - inner.left(), GRID_PADDING.x);
        assert_eq!(inner.right() - face(chassis, 4).right(), GRID_PADDING.x);
        assert_eq!(inner.bottom() - face(chassis, 14).bottom(), GRID_PADDING.y);
        for available in [
            Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(900.0, 300.0)),
            Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(500.0, 900.0)),
        ] {
            let c = fit(available);
            assert!(
                (c.width() / c.height() - VIEW.x / VIEW.y).abs() < 1e-3,
                "sans déformation"
            );
            assert!(available.contains_rect(c));
            let s = scale(c);
            for i in 0..15 {
                let f = face(c, i);
                assert!(c.contains_rect(f));
                let l = lcd(f, s);
                assert!(
                    (l.width() - l.height()).abs() < 1e-3 && f.contains_rect(l),
                    "aperçu carré dans la face"
                );
            }
        }
    }

    #[test]
    fn chassis_is_rasterized_once_per_size_bucket() {
        assert_eq!(bucket(700.0, 1.0), 704);
        assert_eq!(bucket(700.0, 1.5), 1088);
        assert!(SVG.contains(r#"viewBox="22 14 1356 838""#));
        assert_eq!(
            bucket(690.0, 1.0),
            bucket(700.0, 1.0),
            "même palier : pas de nouveau rendu en redimensionnant"
        );
        let image = rasterize(704).expect("SVG rendu");
        assert_eq!(image.size, [704, 435]);
        let opaque = image.pixels.iter().filter(|p| p.a() > 200).count();
        assert!(opaque > 704 * 435 / 2, "châssis visible");
        // Le centre de la touche reste le fond sombre du châssis, jamais une face SVG.
        let s = 704.0 / VIEW.x;
        let center = face(Rect::from_min_size(egui::Pos2::ZERO, VIEW * s), 7).center();
        let p = image.pixels[(center.y as usize) * 704 + center.x as usize];
        assert!(
            p.r() < 45 && p.b() < 90,
            "aucune surface de touche prédessinée : {p:?}"
        );
        assert!(Arc::ptr_eq(&image, &rasterize(704).unwrap()));
    }
}

#[cfg(test)]
mod auxiliary_layout_tests {
    use super::*;
    use crate::devices::{AuxiliaryDisplay, DisplaySide, ImageFormat};

    #[test]
    fn akp153e_rev2_layout_places_three_right_side_screens_aligned_with_3x5_keys() {
        let model = crate::devices::by_name("AJAZZ AKP153E rev. 2 (0300:3010)")
            .expect("AKP153E rev. 2 présent dans le catalogue");
        let surfaces = model.auxiliary_displays();
        assert_eq!(surfaces.len(), 3);

        for size in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(900.0, 340.0),
            Vec2::new(520.0, 900.0),
            Vec2::new(640.0, 480.0),
        ] {
            let available = Rect::from_min_size(egui::Pos2::ZERO, size);
            let layout = fit_auxiliary(
                available,
                model.cols as usize,
                model.rows as usize,
                surfaces,
            )
            .expect("layout auxiliaire calculé");
            assert!(
                available.contains_rect(layout.chassis),
                "châssis dans {size:?}"
            );
            assert_eq!(layout.keys.len(), 15, "grille 3×5 préservée");
            assert_eq!(layout.auxiliary.len(), 3, "3 zones d'écran latéral");
            assert_eq!(layout.side, DisplaySide::Right);
            assert!(
                layout.side_bezel.left() > layout.keys_bezel.right(),
                "écran latéral strictement à droite de la grille de touches"
            );
            // Mapping des 15 touches : gauche→droite, haut→bas, sans chevauchement.
            for row in 0..3 {
                for col in 0..5 {
                    let idx = row * 5 + col;
                    let key = layout.keys[idx];
                    assert!(layout.keys_bezel.contains_rect(key));
                    if col > 0 {
                        assert!(layout.keys[idx - 1].right() < key.left());
                    }
                    if row > 0 {
                        assert!(layout.keys[idx - 5].bottom() < key.top());
                    }
                }
            }
            // Les 3 zones latérales sont alignées avec les 3 rangées de touches et carrées (82×82).
            for (i, slot) in layout.auxiliary.iter().enumerate() {
                assert!(!slot.addressable);
                assert_eq!(slot.width, 82);
                assert_eq!(slot.height, 82);
                assert!(layout.side_bezel.contains_rect(slot.rect));
                assert!(
                    (slot.rect.width() - slot.rect.height()).abs() < 1e-2,
                    "ratio 1:1 pour 82×82"
                );
                let row_key_center_y = layout.keys[i * 5].center().y;
                assert!(
                    (slot.rect.center().y - row_key_center_y).abs() < 1.0,
                    "zone latérale {i} alignée verticalement avec la rangée {i}"
                );
                if i > 0 {
                    assert!(layout.auxiliary[i - 1].rect.bottom() < slot.rect.top());
                }
            }
        }
    }

    #[test]
    fn generic_auxiliary_layout_supports_left_below_and_non_addressable_surfaces() {
        let d6 = crate::devices::by_name("FIFINE D6").expect("FIFINE D6 présent");
        assert!(fit_auxiliary(
            Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(800.0, 500.0)),
            d6.cols as usize,
            d6.rows as usize,
            d6.auxiliary_displays(),
        )
        .is_none());

        let left_readonly = [AuxiliaryDisplay {
            side: DisplaySide::Left,
            width: 80,
            height: 80,
            row: 0,
            address: None,
            touch_tag: None,
            format: ImageFormat::Jpeg,
            rotation: 0,
            mirror_x: false,
            mirror_y: false,
        }];
        let available = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1000.0, 600.0));
        let left_layout = fit_auxiliary(available, 5, 3, &left_readonly).unwrap();
        assert!(left_layout.side_bezel.right() < left_layout.keys_bezel.left());
        assert!(!left_layout.auxiliary[0].addressable);

        let below_surfaces = [AuxiliaryDisplay {
            side: DisplaySide::Below,
            width: 248,
            height: 58,
            row: 0,
            address: None,
            touch_tag: None,
            format: ImageFormat::Jpeg,
            rotation: 0,
            mirror_x: false,
            mirror_y: false,
        }];
        let below_layout = fit_auxiliary(available, 4, 2, &below_surfaces).unwrap();
        assert!(below_layout.side_bezel.top() > below_layout.keys_bezel.bottom());
        assert_eq!(below_layout.keys.len(), 8);
    }
}
