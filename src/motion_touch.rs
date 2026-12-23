//! Réactions au clic : l'élément pressé s'enfonce puis rebondit avec un halo, et les menus,
//! listes et fenêtres poussent depuis l'endroit cliqué.
//!
//! Tout se passe en fin d'image, sur les formes déjà dessinées : la mise en page, les zones
//! cliquables et l'accessibilité ne changent pas. Au repos, rien n'est redessiné.
use eframe::egui::{
    self, emath::TSTransform, layers::ShapeIdx, Id, LayerId, Order, Pos2, Rect, Stroke, Vec2,
};
use std::collections::HashSet;

/// Temps minimal d'enfoncement : un clic très bref reste visible.
const PRESS: f64 = 0.07;
const SPRING: f64 = 0.36;
const POP: f64 = 0.34;
/// Un menu qui s'ouvre peu après un clic pousse depuis ce clic.
const RECENT: f64 = 0.5;

#[derive(Clone)]
struct Press {
    id: Id,
    start: f64,
    released: Option<f64>,
}
#[derive(Clone)]
struct Pop {
    layer: LayerId,
    from: Option<Pos2>,
    start: f64,
    settled: bool,
}
#[derive(Clone, Default)]
struct State {
    press: Option<Press>,
    pops: Vec<Pop>,
    seen: Option<HashSet<LayerId>>,
    click: Option<(Pos2, f64)>,
}

/// Élément qui se déplace aussi à la souris, mais qui doit réagir comme un bouton.
pub fn springy(response: &egui::Response) {
    if response.is_pointer_button_down_on() {
        response
            .ctx
            .data_mut(|d| d.insert_temp(Id::new("touch_springy"), response.id));
    }
}

/// Amplitude d'enfoncement : environ quatre pixels de chaque côté, quelle que soit la taille.
fn depth(size: Vec2) -> f32 {
    (8.0 / size.x.max(size.y).max(1.0)).clamp(0.015, 0.10)
}

/// Échelle du dessin : enfoncé à fond en 70 ms, puis ressort amorti après le relâchement.
fn press_scale(amount: f32, age: f64, since_release: Option<f64>) -> f32 {
    let down = super::ease_out((age / PRESS) as f32);
    match since_release {
        Some(t) if t > 0.0 => {
            let t = t as f32;
            1.0 - amount * (-t / 0.085).exp() * (t * std::f32::consts::TAU / 0.24).cos()
        }
        _ => 1.0 - amount * down,
    }
}

/// Échelle d'un menu qui s'ouvre : il part un peu plus petit et dépasse à peine sa taille.
fn pop_scale(size: Vec2, age: f64) -> f32 {
    let amount = (46.0 / size.x.max(size.y).max(1.0)).clamp(0.03, 0.16);
    let t = age as f32;
    1.0 - amount * (-t / 0.065).exp() * (t * std::f32::consts::TAU / 0.36).cos()
}

fn about(center: Pos2, scale: f32) -> TSTransform {
    TSTransform::from_translation(center.to_vec2())
        * TSTransform::from_scaling(scale)
        * TSTransform::from_translation(-center.to_vec2())
}

/// Bouton, ligne ou onglet ; pas un champ, un curseur ni une grande surface.
fn pressable(ctx: &egui::Context, response: &egui::Response) -> bool {
    let size = response.rect.size();
    response.enabled()
        && response.sense.senses_click()
        && (!response.sense.senses_drag()
            || ctx.data(|d| d.get_temp::<Id>(Id::new("touch_springy"))) == Some(response.id))
        && size.x >= 8.0
        && size.y >= 8.0
        && size.x <= 460.0
        && size.y <= 190.0
}

/// À appeler une fois par image, quand toute l'interface est dessinée.
pub fn end_frame(ctx: &egui::Context, accent: egui::Color32, enabled: bool) {
    let key = Id::new("touch_state");
    let mut state = ctx
        .data_mut(|d| d.remove_temp::<State>(key))
        .unwrap_or_default();
    let (now, pressed, down, position) = ctx.input(|i| {
        (
            i.time,
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.interact_pos(),
        )
    });
    if pressed {
        state.click = position.map(|at| (at, now));
    }
    let layers: HashSet<LayerId> = ctx.memory(|m| {
        m.layer_ids()
            .filter(|layer| matches!(layer.order, Order::Middle | Order::Foreground))
            .filter(|layer| m.areas().is_visible(layer))
            .collect()
    });
    if !enabled {
        state.press = None;
        state.pops.clear();
    } else {
        if pressed {
            let over = ctx.interaction_snapshot(|s| s.contains_pointer.clone());
            state.press = over
                .into_iter()
                .filter_map(|id| ctx.read_response(id))
                .find(|r| r.is_pointer_button_down_on() && pressable(ctx, r))
                .map(|r| Press {
                    id: r.id,
                    start: now,
                    released: None,
                });
        }
        if let Some(seen) = &state.seen {
            for layer in layers.difference(seen) {
                state.pops.retain(|pop| pop.layer != *layer);
                // Un élément glissé suit la souris : il ne grandit pas en même temps.
                if !down {
                    state.pops.push(Pop {
                        layer: *layer,
                        from: state
                            .click
                            .filter(|(_, at)| now - at < RECENT)
                            .map(|(from, _)| from),
                        start: now,
                        settled: false,
                    });
                }
            }
        }
        state.pops.retain(|pop| layers.contains(&pop.layer));
        paint_press(ctx, &mut state.press, now, down, accent);
        paint_pops(ctx, &mut state.pops, now);
    }
    if state.press.is_some() || !state.pops.is_empty() {
        ctx.request_repaint_after(std::time::Duration::from_millis(1));
    }
    state.seen = Some(layers);
    ctx.data_mut(|d| d.insert_temp(key, state));
}

fn paint_press(
    ctx: &egui::Context,
    slot: &mut Option<Press>,
    now: f64,
    down: bool,
    accent: egui::Color32,
) {
    let Some(press) = slot else { return };
    if !down && press.released.is_none() {
        press.released = Some(now.max(press.start + PRESS));
    }
    let since = press.released.map(|at| now - at);
    let shown = ctx.read_response(press.id);
    let (Some(response), true) = (shown, since.is_none_or(|t| t < SPRING)) else {
        *slot = None;
        return;
    };
    let rect = response.rect;
    let scale = press_scale(depth(rect.size()), now - press.start, since);
    let clip = transform_shapes(
        ctx,
        response.layer_id,
        about(rect.center(), scale),
        |shape| rect.expand(3.0).contains_rect(shape),
    );
    // Halo qui s'élargit une fois relâché, au-dessus de l'élément.
    if let (Some(clip), Some(t)) = (clip, since.filter(|t| *t > 0.0)) {
        let t = super::ease_out((t / SPRING) as f32);
        ctx.layer_painter(response.layer_id)
            .with_clip_rect(clip)
            .rect_stroke(
                rect.expand(1.0 + 7.0 * t),
                8.0 + 7.0 * t,
                Stroke::new(2.0 - 1.4 * t, accent.gamma_multiply(0.55 * (1.0 - t))),
                egui::StrokeKind::Outside,
            );
    }
}

fn paint_pops(ctx: &egui::Context, pops: &mut Vec<Pop>, now: f64) {
    let screen = ctx.screen_rect();
    pops.retain_mut(|pop| {
        // La première image construit tout le menu : son retard n'est pas rattrapé.
        if !pop.settled && now > pop.start {
            pop.start = super::settle_start(pop.start, now);
            pop.settled = true;
        }
        let age = now - pop.start;
        let Some(rect) = ctx.memory(|m| m.area_rect(pop.layer.id)) else {
            return age < POP;
        };
        // Un voile plein écran n'est pas un menu.
        if age >= POP || rect.width() > screen.width() * 0.95 {
            return false;
        }
        let from = pop.from.map_or(rect.center(), |at| rect.clamp(at));
        let transform = about(from, pop_scale(rect.size(), age));
        transform_shapes(ctx, pop.layer, transform, |_| true);
        true
    });
}

/// Transforme les formes retenues d'un calque ; rend la zone de découpe de la première.
fn transform_shapes(
    ctx: &egui::Context,
    layer: LayerId,
    transform: TSTransform,
    keep: impl Fn(Rect) -> bool,
) -> Option<Rect> {
    ctx.graphics_mut(|graphics| {
        let paint = graphics.entry(layer);
        let mut clip = None;
        for index in 0..paint.next_idx().0 {
            paint.mutate_shape(ShapeIdx(index), |clipped| {
                let bounds = clipped.shape.visual_bounding_rect();
                if bounds.is_positive() && clipped.clip_rect.intersects(bounds) && keep(bounds) {
                    clip.get_or_insert(clipped.clip_rect);
                    clipped.shape.transform(transform);
                }
            });
        }
        clip
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_sinks_then_overshoots_and_settles() {
        let amount = depth(Vec2::new(100.0, 32.0));
        assert!((0.05..=0.1).contains(&amount));
        assert_eq!(press_scale(amount, 0.0, None), 1.0);
        assert!((press_scale(amount, PRESS, None) - (1.0 - amount)).abs() < 1e-4);
        let spring: Vec<f32> = (1..=36)
            .map(|n| press_scale(amount, 1.0, Some(f64::from(n) * 0.01)))
            .collect();
        assert!(spring.iter().any(|s| *s > 1.005), "rebond visible");
        assert!((spring[35] - 1.0).abs() < 0.003, "retour au repos");
        assert!(depth(Vec2::new(400.0, 40.0)) < amount);
    }

    #[test]
    fn a_menu_grows_to_its_exact_size() {
        let size = Vec2::new(250.0, 300.0);
        assert!(pop_scale(size, 0.0) < 0.9);
        assert!((1..=34).any(|n| pop_scale(size, f64::from(n) * 0.01) > 1.0));
        assert!((pop_scale(size, POP) - 1.0).abs() < 0.002);
    }
}
