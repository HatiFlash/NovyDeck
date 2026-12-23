//! Petites animations d'interface : intro au démarrage, indicateur de chargement, fondus de
//! changement de page ou d'onglet.
//!
//! Règles : rien ne bloque la souris ni le clavier, rien ne déplace les éléments cliquables
//! (seule l'opacité varie), aucune image n'est redessinée en continu hors animation, et
//! l'option « Réduire les animations » coupe tout sauf l'indicateur de chargement.
use eframe::egui::{self, Color32, Vec2};
use std::hash::Hash;

#[path = "motion_touch.rs"]
pub mod touch;

/// Windows accessibility setting, read once at startup (headless tests keep animations enabled).
pub fn system_animations() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if cfg!(test) {
        return true;
    } // CI runners disable Windows animations; tests drive the preference.
    *ENABLED.get_or_init(|| {
        #[cfg(windows)]
        {
            let mut enabled: i32 = 1;
            // A failed query must not silently turn off the user's saved preference.
            let ok = unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
                    windows_sys::Win32::UI::WindowsAndMessaging::SPI_GETCLIENTAREAANIMATION,
                    0,
                    &mut enabled as *mut i32 as *mut _,
                    0,
                )
            };
            ok == 0 || enabled != 0
        }
        #[cfg(not(windows))]
        {
            true
        }
    })
}

/// Durée des transitions entre onglets et pages.
pub const FADE: f64 = 0.26;
/// Durée totale de l'intro (logo, puis fondu vers l'interface).
pub const INTRO: f64 = 1.15;
const INTRO_HOLD: f64 = 0.6;

/// Décélération douce (ease-out cubique).
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn now(ctx: &egui::Context) -> f64 {
    ctx.input(|i| i.time)
}

/// Première image d'une transition : elle construit souvent tout un écran et dure plus longtemps
/// que les suivantes. Son retard n'est pas rattrapé, sinon le mouvement démarre par un saut.
const FIRST_FRAME: f64 = 0.034;

/// Début corrigé d'une transition commencée à `start`, vue pour la deuxième fois à `time`.
fn settle_start(start: f64, time: f64) -> f64 {
    start.max(time - FIRST_FRAME)
}

/// Avancement 0 → 1 depuis le dernier changement de `key` pour `id`.
/// Premier affichage : pas d'animation (1.0).
pub fn progress(
    ctx: &egui::Context,
    id: egui::Id,
    key: impl Hash,
    seconds: f64,
    enabled: bool,
) -> f32 {
    ease_out(linear(ctx, id, key, seconds, enabled))
}

/// Comme `progress`, sans adoucissement.
fn linear(ctx: &egui::Context, id: egui::Id, key: impl Hash, seconds: f64, enabled: bool) -> f32 {
    let key = egui::Id::new(key).value();
    let time = now(ctx);
    let start = ctx.data_mut(|d| {
        let state = d.get_temp_mut_or_insert_with(id, || (key, f64::NEG_INFINITY, false));
        if state.0 != key {
            *state = (key, time, true);
        } else if state.2 && time > state.1 {
            state.1 = settle_start(state.1, time);
            state.2 = false;
        }
        state.1
    });
    if !enabled {
        return 1.0;
    }
    let t = ((time - start) / seconds) as f32;
    if t < 1.0 {
        // A non-zero delay avoids egui's extra outstanding frame after the animation ends.
        ctx.request_repaint_after(std::time::Duration::from_millis(1));
    }
    t.clamp(0.0, 1.0)
}

/// Durée d'un changement de page à l'écran.
const CASCADE: f64 = 0.34;

/// Changement de page : les touches changent sur place, en cascade depuis le coin haut gauche,
/// comme sur le deck. `rank` va de 0 (première touche) à 1 (dernière diagonale).
pub fn cascade(
    ctx: &egui::Context,
    id: egui::Id,
    page: impl Hash,
    rank: f32,
    enabled: bool,
) -> f32 {
    let t = linear(ctx, id, page, CASCADE, enabled);
    ease_out((t - 0.4 * rank.clamp(0.0, 1.0)) / 0.6)
}

/// Fondu du contenu quand `key` change, de transparent à opaque.
pub fn fade(ui: &mut egui::Ui, id: &str, key: impl Hash, _from: f32, enabled: bool) {
    let t = progress(
        ui.ctx(),
        egui::Id::new(("motion_fade", id)),
        key,
        FADE,
        enabled,
    );
    if t < 1.0 {
        ui.set_opacity(t);
    }
}

/// Position de l'indicateur : mémorise le rectangle précédent, sans déplacer les hit-tests.
pub fn indicator(
    ctx: &egui::Context,
    id: egui::Id,
    target: egui::Rect,
    enabled: bool,
) -> egui::Rect {
    let time = now(ctx);
    let (from, to, start, _) = ctx.data_mut(|d| {
        let state = d.get_temp_mut_or_insert_with(id, || (target, target, time - FADE, false));
        if state.3 && time > state.2 {
            state.2 = settle_start(state.2, time);
            state.3 = false;
        }
        if state.1 != target {
            let t = ease_out(((time - state.2) / FADE) as f32);
            state.0 = egui::Rect::from_min_max(
                state.0.min.lerp(state.1.min, t),
                state.0.max.lerp(state.1.max, t),
            );
            state.1 = target;
            state.2 = time;
            state.3 = true;
        }
        *state
    });
    if !enabled {
        return target;
    }
    let t = ease_out(((time - start) / FADE) as f32);
    if t < 1.0 {
        ctx.request_repaint();
    }
    egui::Rect::from_min_max(from.min.lerp(to.min, t), from.max.lerp(to.max, t))
}

/// Glissement du dessin seulement : l'UI réelle reste à sa place pour le layout et les clics.
/// `begin_slide` précède le contenu et `end_slide` suit sa dernière forme peinte.
pub struct Slide {
    first: usize,
    layer: egui::LayerId,
    clip: egui::Rect,
    offset: f32,
}

pub fn begin_slide(ui: &egui::Ui, id: &str, index: i32, enabled: bool) -> Slide {
    let ctx = ui.ctx();
    let direction = ctx.data_mut(|d| {
        let slot =
            d.get_temp_mut_or_insert_with(egui::Id::new(("slide_index", id)), || (index, 1.0_f32));
        if slot.0 != index {
            slot.1 = if index > slot.0 { 1.0 } else { -1.0 };
            slot.0 = index;
        }
        slot.1
    });
    let t = progress(
        ctx,
        egui::Id::new(("slide_progress", id)),
        index,
        FADE,
        enabled,
    );
    let layer = ui.layer_id();
    let first = ctx.graphics_mut(|g| g.entry(layer).next_idx().0);
    Slide {
        first,
        layer,
        clip: ui.clip_rect().intersect(ui.available_rect_before_wrap()),
        offset: direction * 72.0 * (1.0 - t),
    }
}

/// Draw-only displacement for workshop cards; layout and hit-tests retain their original rects.
/// The target can change repeatedly while a slot is being hovered: restart from the painted position.
pub fn workshop_card(
    ctx: &egui::Context,
    id: egui::Id,
    target: egui::Pos2,
    inserted: bool,
    enabled: bool,
) -> (egui::Vec2, f32) {
    let now = ctx.input(|i| i.time);
    let previous = ctx.data(|d| d.get_temp::<(egui::Pos2, egui::Pos2, f64, f64)>(id));
    if !enabled {
        ctx.data_mut(|d| d.insert_temp(id, (target, target, now, -1.0)));
        return (egui::Vec2::ZERO, 1.0);
    }
    let (origin, destination, start, born) = match previous {
        None => (target, target, now, if inserted { now } else { -1.0 }),
        Some((from, old_target, since, born)) if old_target != target => {
            let t = ease_out(((now - since) / 0.22).clamp(0.0, 1.0) as f32);
            (from.lerp(old_target, t), target, now, born)
        }
        Some(state) => state,
    };
    let t = ((now - start) / 0.22).clamp(0.0, 1.0) as f32;
    let offset = origin.lerp(destination, ease_out(t)) - target;
    let pop = if born < 0.0 {
        1.0
    } else {
        let u = ((now - born) / 0.22).clamp(0.0, 1.0) as f32;
        1.0 + 0.10 * (1.0 - u).powi(2) * (u * std::f32::consts::PI * 2.0).sin()
            - 0.12 * (1.0 - ease_out((u * 2.0).min(1.0)))
    };
    ctx.data_mut(|d| d.insert_temp(id, (origin, destination, start, born)));
    if t < 1.0 && offset.length_sq() > 0.01 || born >= 0.0 && now - born < 0.22 {
        ctx.request_repaint_after(std::time::Duration::from_millis(1));
    }
    (offset, pop)
}

pub fn end_slide(ui: &egui::Ui, slide: Slide) {
    if slide.offset.abs() < 0.01 {
        return;
    }
    let ctx = ui.ctx();
    ctx.graphics_mut(|g| {
        let paint = g.entry(slide.layer);
        let end = paint.next_idx().0;
        for index in slide.first..end {
            paint.mutate_shape(egui::layers::ShapeIdx(index), |clipped| {
                clipped.shape.translate(Vec2::new(slide.offset, 0.0));
                clipped.clip_rect = clipped.clip_rect.intersect(slide.clip);
            });
        }
    });
}

/// Impulsion amortie sur la face peinte seulement (les rectangles interactifs restent fixes).
pub fn bounce(t: f32) -> f32 {
    if t >= 1.0 {
        return 1.0;
    }
    if t < 0.38 {
        1.0 - 0.08 * ease_out(t / 0.38)
    } else if t < 0.70 {
        0.92 + 0.12 * ease_out((t - 0.38) / 0.32)
    } else {
        1.04 - 0.04 * ease_out((t - 0.70) / 0.30)
    }
}

/// Interpole une nouvelle couleur de boîtier sans toucher aux rectangles ni au choix sauvegardé.
pub fn deck_color(ctx: &egui::Context, color: Option<[u8; 3]>, enabled: bool) -> Option<[u8; 3]> {
    let id = egui::Id::new("deck_color_previous");
    let (previous, current) = ctx.data_mut(|d| {
        let pair = d.get_temp_mut_or_insert_with(id, || (color, color));
        if pair.1 != color {
            *pair = (pair.1, color);
        }
        *pair
    });
    let t = progress(ctx, id.with("fade"), color, 0.18, enabled);
    if t >= 1.0 {
        return current;
    }
    let old = previous.unwrap_or([30, 35, 42]);
    let new = current.unwrap_or([30, 35, 42]);
    Some(std::array::from_fn(|i| {
        (old[i] as f32 + (new[i] as f32 - old[i] as f32) * t).round() as u8
    }))
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Peint l'indicateur NovyDeck : 4 touches (2 × 2) qui s'allument tour à tour, comme le logo.
pub fn paint_loader(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    accent: Color32,
    time: f64,
) {
    let gap = size * 0.12;
    let cell = (size - gap) / 2.0;
    // Ordre horaire : haut gauche, haut droite, bas droite, bas gauche.
    let cells = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let phase = (time * 1.6).rem_euclid(1.0) as f32 * 4.0;
    let origin = center - Vec2::splat(size / 2.0);
    let dim = mix(accent, Color32::from_gray(128), 0.55);
    for (i, (x, y)) in cells.iter().enumerate() {
        // Distance (en tours) derrière la touche active : la lumière s'estompe en traînée.
        let behind = (phase - i as f32).rem_euclid(4.0);
        let glow = (1.0 - behind / 2.2).clamp(0.0, 1.0);
        let min = origin + Vec2::new(x * (cell + gap), y * (cell + gap));
        let grow = cell * 0.08 * glow;
        let rect = egui::Rect::from_min_size(min, Vec2::splat(cell)).expand(grow);
        let color = mix(dim, accent, glow).gamma_multiply(0.45 + 0.55 * glow);
        painter.rect_filled(rect, cell * 0.28, color);
    }
}

/// Cadence plafonnée des animations d'attente (~30 images/s).
const WAIT_FRAME: std::time::Duration = std::time::Duration::from_millis(33);

/// Délai du prochain repaint d'une animation d'attente : `None` = immédiat. Pendant un déplacement
/// de la fenêtre, la boucle modale de Windows ne sert pas `request_repaint_after` : on repeint
/// alors tout de suite pour ne pas saccader.
fn wait_repaint_delay(window_moved: bool) -> Option<std::time::Duration> {
    if window_moved {
        None
    } else {
        Some(WAIT_FRAME)
    }
}

/// La position de la fenêtre a-t-elle changé entre deux frames ?
fn window_moved(previous: Option<egui::Rect>, current: Option<egui::Rect>) -> bool {
    matches!((previous, current), (Some(a), Some(b)) if a.min != b.min)
}

#[derive(Clone, Copy, Default)]
struct MoveState {
    pass: u64,
    last: Option<egui::Rect>,
    moved: bool,
}

/// Point unique de demande de repaint des animations d'attente (loader, point d'état).
fn request_wait_repaint(ctx: &egui::Context) {
    let id = egui::Id::new("motion-wait-repaint");
    let pass = ctx.cumulative_pass_nr();
    let mut state: MoveState = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    if state.pass != pass {
        let current = ctx.input(|i| i.viewport().outer_rect);
        state.moved = window_moved(state.last, current);
        state.last = current;
        state.pass = pass;
        ctx.data_mut(|d| d.insert_temp(id, state));
    }
    match wait_repaint_delay(state.moved) {
        None => ctx.request_repaint(),
        Some(delay) => ctx.request_repaint_after(delay),
    }
}

/// Indicateur de chargement (remplace `ui.spinner()`), animé tant qu'il est visible.
pub fn loader(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_loader(
            ui.painter(),
            rect.center(),
            size,
            crate::theme::accent(),
            now(ui.ctx()),
        );
        request_wait_repaint(ui.ctx());
    }
    response
}

/// Indicateur suivi d'un texte, sur une ligne.
pub fn loading(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) {
    ui.horizontal(|ui| {
        loader(ui, 16.0);
        ui.label(text);
    });
}

/// Point d'état qui « respire » pendant une attente (connexion du périphérique…).
pub fn status_dot(
    painter: &egui::Painter,
    center: egui::Pos2,
    color: Color32,
    waiting: bool,
    enabled: bool,
) {
    if waiting && enabled {
        let t = (now(painter.ctx()) * 1.4).rem_euclid(1.0) as f32;
        painter.circle_filled(
            center,
            4.0 + 6.0 * ease_out(t),
            color.gamma_multiply(0.45 * (1.0 - t)),
        );
        request_wait_repaint(painter.ctx());
    }
    painter.circle_filled(center, 4.0, color);
}

/// Intro du démarrage : logo qui apparaît en grandissant, nom, indicateur, puis fondu vers l'interface.
/// Peinte au premier plan sans capter la souris ; disparaît d'elle-même après `INTRO` secondes.
pub fn intro(ctx: &egui::Context, logo: &egui::TextureHandle, enabled: bool) -> bool {
    let id = egui::Id::new("motion_intro_start");
    let time = now(ctx);
    let start = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || time));
    let elapsed = time - start;
    if !enabled || elapsed >= INTRO {
        return false;
    }
    let p = crate::theme::palette(ctx);
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("motion_intro"),
    ));
    let veil = if elapsed < INTRO_HOLD {
        1.0
    } else {
        1.0 - ease_out(((elapsed - INTRO_HOLD) / (INTRO - INTRO_HOLD)) as f32)
    };
    painter.rect_filled(screen, 0.0, p.bg.gamma_multiply(veil));
    let appear = ease_out((elapsed / 0.45) as f32);
    let alpha = appear * veil;
    let center = screen.center() - Vec2::new(0.0, 30.0);
    let size = 112.0 * (0.82 + 0.18 * appear);
    painter.image(
        logo.id(),
        egui::Rect::from_center_size(
            center - Vec2::new(0.0, 10.0 * (1.0 - appear)),
            Vec2::splat(size),
        ),
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE.gamma_multiply(alpha),
    );
    painter.text(
        center + Vec2::new(0.0, 80.0),
        egui::Align2::CENTER_CENTER,
        "NovyDeck",
        egui::FontId::proportional(26.0),
        p.ink.gamma_multiply(alpha),
    );
    paint_loader(
        &painter,
        center + Vec2::new(0.0, 124.0),
        22.0,
        p.accent.gamma_multiply(alpha),
        time,
    );
    ctx.request_repaint();
    true
}

#[cfg(test)]
mod tests {
    #[test]
    fn wait_repaint_is_capped_unless_window_moves() {
        let rect = |x: f32| egui::Rect::from_min_size(egui::pos2(x, 0.0), Vec2::splat(100.0));
        assert!(!window_moved(None, Some(rect(0.0))));
        assert!(!window_moved(Some(rect(0.0)), Some(rect(0.0))));
        assert!(window_moved(Some(rect(0.0)), Some(rect(5.0))));
        assert_eq!(
            wait_repaint_delay(false),
            Some(std::time::Duration::from_millis(33))
        );
        assert_eq!(wait_repaint_delay(true), None);
    }

    use super::*;

    fn frame(ctx: &egui::Context, time: f64, add: impl FnMut(&mut egui::Ui)) {
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut add = add;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| add(ui));
        });
    }

    #[test]
    fn easing_is_bounded_and_monotonic() {
        assert_eq!(ease_out(-1.0), 0.0);
        assert_eq!(ease_out(2.0), 1.0);
        let mut last = 0.0;
        for i in 1..=20 {
            let v = ease_out(i as f32 / 20.0);
            assert!(v > last);
            last = v;
        }
    }

    #[test]
    fn fade_runs_only_after_a_change_and_ends_on_time() {
        let ctx = egui::Context::default();
        let mut seen = Vec::new();
        let mut key = 1;
        for (i, time) in [0.0, 0.1, 0.2, 0.3, 0.32, 0.4, 0.6].into_iter().enumerate() {
            if i == 3 {
                key = 2;
            }
            frame(&ctx, time, |ui| {
                seen.push(progress(ui.ctx(), egui::Id::new("t"), key, FADE, true))
            });
        }
        assert_eq!(
            &seen[..3],
            &[1.0, 1.0, 1.0],
            "pas d'animation au premier affichage"
        );
        assert_eq!(seen[3], 0.0, "le changement relance le fondu");
        assert!(seen[4] > 0.0 && seen[4] < 1.0);
        assert_eq!(seen[6], 1.0, "fini après {FADE} s");
        let ctx = egui::Context::default();
        frame(&ctx, 0.0, |ui| {
            assert_eq!(progress(ui.ctx(), egui::Id::new("t"), 1, FADE, false), 1.0)
        });
        frame(&ctx, 0.1, |ui| {
            assert_eq!(
                progress(ui.ctx(), egui::Id::new("t"), 2, FADE, false),
                1.0,
                "« Réduire les animations »"
            )
        });
    }

    /// Un écran long à construire ne fait pas sauter le mouvement qui commence avec lui.
    #[test]
    fn a_slow_first_frame_does_not_skip_the_start_of_a_transition() {
        let ctx = egui::Context::default();
        let id = egui::Id::new("slow");
        let mut seen = Vec::new();
        for (time, key) in [(0.0, 1), (1.0, 2), (1.2, 2), (1.216, 2), (1.6, 2)] {
            frame(&ctx, time, |ui| {
                seen.push(progress(ui.ctx(), id, key, FADE, true))
            });
        }
        assert_eq!(seen[1], 0.0);
        assert!(
            seen[2] > 0.1 && seen[2] < 0.4,
            "image de 200 ms : {}",
            seen[2]
        );
        assert!(seen[3] > seen[2] && seen[3] < 0.6);
        assert_eq!(seen[4], 1.0);
    }

    #[test]
    fn page_cascade_starts_top_left_and_ends_together() {
        let ctx = egui::Context::default();
        let id = egui::Id::new("cascade");
        let mut rows = Vec::new();
        for (time, page) in [
            (0.0, "a"),
            (1.0, "b"),
            (1.03, "b"),
            (1.15, "b"),
            (1.35, "b"),
        ] {
            frame(&ctx, time, |ui| {
                rows.push([0.0, 0.5, 1.0].map(|rank| cascade(ui.ctx(), id, page, rank, true)))
            });
        }
        assert_eq!(rows[0], [1.0; 3], "premier affichage sans animation");
        assert_eq!(rows[1], [0.0; 3]);
        assert!(rows[2][0] > 0.0 && rows[2][2] == 0.0);
        assert!(rows[3][0] > rows[3][1] && rows[3][1] > rows[3][2]);
        assert_eq!(rows[4], [1.0; 3]);
        frame(&ctx, 1.4, |ui| {
            assert_eq!(cascade(ui.ctx(), id, "c", 1.0, false), 1.0)
        });
    }

    #[test]
    fn repaint_stops_after_transition_and_is_absent_when_disabled() {
        let ctx = egui::Context::default();
        let id = egui::Id::new("repaint_transition");
        let mut delays = Vec::new();
        let mut values = Vec::new();
        for (time, key, enabled) in [
            (0.0, 0, true),
            (0.1, 1, true),
            (0.2, 1, true),
            (0.35, 1, true),
            (0.5, 1, true),
            (0.6, 2, false),
        ] {
            let output = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        values.push(progress(ui.ctx(), id, key, 0.18, enabled))
                    });
                },
            );
            delays.push(output.viewport_output[&egui::ViewportId::ROOT].repaint_delay);
        }
        assert!(delays[1].is_zero(), "repaint pendant le fondu");
        assert_eq!(values[3], 1.0);
        assert!(!delays[4].is_zero(), "pas de boucle de rendu après la fin");
        assert_eq!(values[5], 1.0);
        assert!(
            !delays[5].is_zero(),
            "préférence désactivée : pas de repaint"
        );
    }

    #[test]
    fn bounce_and_indicator_keep_final_layout_and_stop_repainting() {
        assert_eq!(bounce(0.0), 1.0);
        assert_eq!(bounce(0.38), 0.92);
        assert_eq!(bounce(0.70), 1.04);
        assert_eq!(bounce(1.0), 1.0);
        let ctx = egui::Context::default();
        let id = egui::Id::new("indicator_test");
        let a = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), Vec2::new(40.0, 2.0));
        let b = egui::Rect::from_min_size(egui::pos2(110.0, 20.0), Vec2::new(60.0, 2.0));
        let mut seen = Vec::new();
        let mut delays = Vec::new();
        for (time, rect) in [(0.0, a), (0.1, b), (0.16, b), (0.4, b), (0.5, b)] {
            let output = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| seen.push(indicator(ctx, id, rect, true)),
            );
            delays.push(output.viewport_output[&egui::ViewportId::ROOT].repaint_delay);
        }
        assert_eq!(seen[0], a);
        assert_eq!(seen[1], a);
        assert!(seen[2].min.x > a.min.x && seen[2].min.x < b.min.x);
        assert_eq!(seen[3], b);
        assert!(!delays[4].is_zero(), "aucun repaint après l'arrivée");
        let output = ctx.run(
            egui::RawInput {
                time: Some(0.6),
                ..Default::default()
            },
            |ctx| assert_eq!(indicator(ctx, id, a, false), a),
        );
        assert!(!output.viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
            .is_zero());
    }

    #[test]
    fn settings_and_deck_slides_move_only_paint_in_navigation_direction() {
        for name in ["settings_tabs", "deck_page_grid"] {
            let ctx = egui::Context::default();
            let mut samples = Vec::new();
            for (time, index) in [
                (0.0, 0),
                (0.01, 2),
                (0.08, 2),
                (0.30, 2),
                (0.31, 0),
                (0.38, 0),
                (0.65, 0),
                (0.66, 2),
            ] {
                let mut widget = egui::Rect::NOTHING;
                let output = ctx.run(
                    egui::RawInput {
                        time: Some(time),
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(400.0, 200.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            let slide = begin_slide(ui, name, index, time != 0.66);
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(80.0, 24.0), egui::Sense::click());
                            ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
                            end_slide(ui, slide);
                            widget = rect;
                        });
                    },
                );
                let painted = output
                    .shapes
                    .iter()
                    .find_map(|clipped| match &clipped.shape {
                        egui::Shape::Rect(shape) if shape.fill == Color32::WHITE => {
                            Some(shape.rect.min.x)
                        }
                        _ => None,
                    })
                    .expect("painted rectangle");
                samples.push((
                    widget,
                    painted,
                    output.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
                ));
            }
            assert!(
                samples.iter().all(|sample| sample.0 == samples[0].0),
                "layout and hit-test unchanged: {name}"
            );
            assert!(
                samples[1].1 > samples[2].1 && samples[2].1 > samples[3].1,
                "forward slide: {name}"
            );
            assert!(
                samples[4].1 < samples[5].1 && samples[5].1 < samples[6].1,
                "backward slide: {name}: {:?}",
                samples.iter().map(|s| s.1).collect::<Vec<_>>()
            );
            assert_eq!(samples[3].1, samples[0].1);
            assert_eq!(samples[6].1, samples[0].1);
            assert_eq!(
                samples[7].1, samples[0].1,
                "disabled jumps straight to final paint"
            );
            assert!(!samples[6].2.is_zero(), "no repaint after slide: {name}");
        }
    }

    #[test]
    fn activity_panel_height_eases_between_collapsed_and_expanded() {
        let ctx = egui::Context::default();
        let id = egui::Id::new("activity_height_test");
        let mut heights = Vec::new();
        for (time, expanded) in [
            (0.0, false),
            (0.01, true),
            (0.07, true),
            (0.14, true),
            (0.31, true),
            (0.32, false),
            (0.40, false),
            (0.65, false),
        ] {
            frame(&ctx, time, |ui| {
                let t = ui.ctx().animate_bool_with_time(id, expanded, 0.26);
                heights.push(36.0 + 129.0 * ease_out(t));
            });
        }
        assert_eq!(heights[0], 36.0);
        assert!(heights[1] < heights[2] && heights[2] < heights[3] && heights[3] < heights[4]);
        assert_eq!(heights[4], 165.0);
        assert!(heights[5] > heights[6] && heights[6] > heights[7]);
        assert_eq!(heights[7], 36.0);
    }

    #[test]
    fn intro_shows_then_disappears_and_can_be_disabled() {
        let ctx = egui::Context::default();
        let logo = ctx.load_texture(
            "logo",
            egui::ColorImage::new([4, 4], Color32::WHITE),
            Default::default(),
        );
        let mut shown = Vec::new();
        for time in [0.0, 0.3, 0.9, INTRO + 0.01, 3.0] {
            let input = egui::RawInput {
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| shown.push(intro(ctx, &logo, true)));
        }
        assert_eq!(shown, [true, true, true, false, false]);
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| assert!(!intro(ctx, &logo, false)));
    }
}
