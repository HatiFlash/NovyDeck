//! Modèle et calcul pur des transitions de jauge (aucun accès UI ou HID).
use serde::{Deserialize, Serialize};

pub struct Request {
    pub id: String,
    pub key: crate::model::Key,
    pub size: u32,
    pub value: f32,
    pub reduce_motion: bool,
    pub effect: Option<(Effect, Vec<u8>)>,
    pub fade_from: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Confirm,
    Error,
    StateFade,
    AudioGif,
    AudioCancel,
    Boot,
    BootEnd,
    BootCancel,
    NavNext,
    NavBack,
    TitleRoll,
    LongPress,
    LongPressEnd,
    Run,
    RunEnd,
}

/// Images d'une transition à deux faces : `value` porte le budget de navigation (8, ou 4 en mode allégé).
pub const NAV_FRAMES: usize = 8;
pub const NAV_LIGHT_FRAMES: usize = 4;
fn transition_steps(effect: Effect, value: f32) -> usize {
    match effect {
        Effect::NavNext | Effect::NavBack => (value as usize).clamp(NAV_LIGHT_FRAMES, NAV_FRAMES),
        _ => 8,
    }
}

/// Écart minimal entre deux images d'une même touche, y compris pendant une reprise de maintien.
const MIN_GAP: std::time::Duration = std::time::Duration::from_millis(33);

/// Cadence de chaque effet : 30 images/s pour un fondu, 25 pour une jauge ou un titre qui défile.
/// Les flashs et les GIF du catalogue gardent leur rythme propre de 20 images/s.
fn frame_interval(effect: Option<Effect>) -> std::time::Duration {
    std::time::Duration::from_millis(match effect {
        Some(Effect::StateFade) => 33,
        None | Some(Effect::TitleRoll | Effect::NavNext | Effect::NavBack) => 40,
        _ => 50,
    })
}

struct Active {
    request: Request,
    displayed: f32,
    frames: std::collections::VecDeque<(f32, Vec<u8>)>,
    due: std::time::Instant,
    hold_until: std::time::Instant,
    last_sent: Option<std::time::Instant>,
    interval: std::time::Duration,
    cycle: Vec<Vec<u8>>,
    cycle_pos: usize,
    cycle_left: u32,
}

/// Images par tour de l'arc `run`, qui fait un tour par seconde.
const RUN_TURN: usize = 20;
/// Plafond de la boucle `run` : 5 min, puis l'arc reste fixe.
pub const RUN_LOOP_MAX: u32 = 300 * RUN_TURN as u32;
const RING_INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

fn is_ring_effect(effect: Effect) -> bool {
    matches!(
        effect,
        Effect::LongPress | Effect::LongPressEnd | Effect::Run | Effect::RunEnd
    )
}

enum RingPlan {
    /// Rien à émettre ; `remove` retire l'animation en attente (jamais affichée).
    Skip { remove: bool },
    Frames {
        frames: std::collections::VecDeque<(f32, Vec<u8>)>,
        interval: std::time::Duration,
        delay: std::time::Duration,
        cycle: Vec<Vec<u8>>,
    },
}

/// Anneaux `run` (arc discret) et `longpress-armed` ; la dernière image est toujours `rest`.
/// `previous` = (effet en cours, déjà affiché ?, valeur affichée).
fn ring_plan(
    effect: Effect,
    value: f32,
    reduce: bool,
    rest: &[u8],
    previous: Option<(Option<Effect>, bool, f32)>,
) -> RingPlan {
    use crate::key_render::ring_frame as ring;
    let mut frames = std::collections::VecDeque::new();
    let mut cycle = Vec::new();
    let mut interval = RING_INTERVAL;
    let mut delay = std::time::Duration::ZERO;
    match effect {
        Effect::Run => {
            // Pas d'indicateur avant 300 ms : une macro courte ne scintille pas.
            delay = std::time::Duration::from_millis(300);
            if reduce {
                if let Ok(jpeg) = ring(rest, -90.0, 90.0, 1.0, 0.0) {
                    frames.push_back((0.0, jpeg));
                }
            } else {
                for i in 1..=3 {
                    if let Ok(jpeg) = ring(rest, -90.0, 90.0, i as f32 / 3.0, 0.0) {
                        frames.push_back((0.0, jpeg));
                    }
                }
                cycle = (0..RUN_TURN)
                    .filter_map(|k| {
                        let start = -90.0 + 360.0 * k as f32 / RUN_TURN as f32;
                        ring(rest, start, 90.0, 1.0, 0.0).ok()
                    })
                    .collect();
            }
        }
        Effect::RunEnd => {
            let shown = previous.is_some_and(|(e, sent, _)| e == Some(Effect::Run) && sent);
            if !shown {
                let remove = previous.is_some_and(|(e, _, _)| e == Some(Effect::Run));
                return RingPlan::Skip { remove };
            }
            if !reduce {
                for i in 1..=3 {
                    if let Ok(jpeg) = ring(rest, -90.0, 90.0 + 270.0 * i as f32 / 3.0, 1.0, 0.0) {
                        frames.push_back((0.0, jpeg));
                    }
                }
                for i in 1..6 {
                    let alpha = 1.0 - Easing::EaseInOut.sample(i as f32 / 6.0);
                    if let Ok(jpeg) = ring(rest, -90.0, 360.0, alpha, 0.0) {
                        frames.push_back((0.0, jpeg));
                    }
                }
            }
        }
        Effect::LongPress => {
            delay = std::time::Duration::from_millis(150);
            let threshold = value.max(0.0) as u64;
            if reduce {
                interval = std::time::Duration::from_millis((threshold / 4).max(67));
                for step in 1..=4 {
                    let frac = step as f32 / 4.0;
                    if let Ok(jpeg) = ring(rest, -90.0, 360.0 * frac, 1.0, 0.35) {
                        frames.push_back((frac, jpeg));
                    }
                }
            } else {
                // L'anneau est plein au moment exact où l'appui long se déclenche.
                let span = threshold.saturating_sub(150).max(100);
                let steps = (span / 33).clamp(2, 45);
                interval = std::time::Duration::from_millis(span / steps);
                for step in 1..=steps {
                    let frac = step as f32 / steps as f32;
                    if let Ok(jpeg) = ring(rest, -90.0, 360.0 * frac, 1.0, 0.35) {
                        frames.push_back((frac, jpeg));
                    }
                }
            }
        }
        _ => {
            let from = match previous {
                Some((Some(Effect::LongPress), sent, shown)) => {
                    if !sent {
                        return RingPlan::Skip { remove: true };
                    }
                    shown
                }
                Some(_) => return RingPlan::Skip { remove: false },
                None => value,
            };
            if !reduce {
                for i in 1..6 {
                    let e = Easing::EaseInOut.sample(i as f32 / 6.0);
                    let frac = from * (1.0 - e);
                    if let Ok(jpeg) = ring(rest, -90.0, 360.0 * frac, 1.0 - e, 0.35) {
                        frames.push_back((frac, jpeg));
                    }
                }
            }
        }
    }
    // `run` reste affiché jusqu'à RunEnd (ou au plafond) : pas de retour au repos ici.
    if effect != Effect::Run {
        frames.push_back((0.0, rest.to_vec()));
    }
    RingPlan::Frames {
        frames,
        interval,
        delay,
        cycle,
    }
}

fn boot_next_index(remaining: usize, thin: bool) -> usize {
    let mut index = crate::boot_anim::FRAMES - remaining;
    while index < crate::boot_anim::FRAMES && !crate::boot_anim::thin_frame(index, 0, thin).1 {
        index += 1;
    }
    index
}

fn boot_frame_policy(
    previous: Option<usize>,
    acknowledged: usize,
    already_thin: bool,
) -> (bool, bool) {
    let pending = previous.is_some_and(|frame| acknowledged != frame + 1);
    (already_thin || pending, !pending)
}

const BOOT_ACK_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(500);

fn boot_ack_expired(
    previous: Option<usize>,
    acknowledged: usize,
    sent_at: Option<std::time::Instant>,
    now: std::time::Instant,
) -> bool {
    previous.is_some_and(|frame| acknowledged != frame + 1)
        && sent_at.is_some_and(|sent| now.saturating_duration_since(sent) >= BOOT_ACK_TIMEOUT)
}

/// Boot requests carry grid dimensions alongside the key index in the exact
/// integer range of f32 (at most 32 keys). Other effects keep their normal value.
pub fn boot_value(index: usize, cols: usize, rows: usize, count: usize) -> f32 {
    (index + cols * 32 + rows * 1024 + count * 32768) as f32
}

fn boot_coordinates(value: f32) -> (usize, usize, usize, usize) {
    let encoded = value as usize;
    (
        encoded % 32,
        (encoded / 32) % 32,
        (encoded / 1024) % 32,
        encoded / 32768,
    )
}

#[cfg(test)]
fn boot_intro_frames(rest: &[u8], index: usize) -> anyhow::Result<Vec<Vec<u8>>> {
    boot_intro_frames_for_grid(rest, index, 5, 3)
}

fn boot_intro_frames_for_grid(
    rest: &[u8],
    index: usize,
    cols: usize,
    rows: usize,
) -> anyhow::Result<Vec<Vec<u8>>> {
    let rendered = crate::boot_anim::frames_for_grid(rest, index, cols, rows)?;
    anyhow::ensure!(
        rendered.len() == crate::boot_anim::FRAMES,
        "Intro incomplète"
    );
    Ok(rendered)
}

#[cfg(test)]
mod boot_ack_tests {
    use super::boot_frame_policy;

    #[test]
    fn device_ack_controls_thinning_and_never_resumes_full_rate() {
        assert_eq!(boot_frame_policy(None, 0, false), (false, true));
        assert_eq!(boot_frame_policy(Some(0), 1, false), (false, true));
        assert_eq!(boot_frame_policy(Some(0), 0, false), (true, false));
        assert_eq!(boot_frame_policy(Some(0), 1, true), (true, true));
        assert_eq!(boot_frame_policy(Some(1), 1, true), (true, false));
    }
}

#[cfg(test)]
mod boot_safety_tests {
    use super::{boot_ack_expired, boot_intro_frames, BOOT_ACK_TIMEOUT};

    #[test]
    fn lost_ack_expires_only_after_half_a_second() {
        let sent = std::time::Instant::now();
        assert!(!boot_ack_expired(
            Some(0),
            0,
            Some(sent),
            sent + BOOT_ACK_TIMEOUT - std::time::Duration::from_millis(1)
        ));
        assert!(boot_ack_expired(
            Some(0),
            0,
            Some(sent),
            sent + BOOT_ACK_TIMEOUT
        ));
        assert!(!boot_ack_expired(
            Some(0),
            1,
            Some(sent),
            sent + BOOT_ACK_TIMEOUT
        ));
        assert!(!boot_ack_expired(
            None,
            0,
            Some(sent),
            sent + BOOT_ACK_TIMEOUT
        ));
    }

    #[test]
    fn invalid_face_cannot_start_intro() {
        assert!(boot_intro_frames(b"invalid jpeg", 0).is_err());
    }
}

fn gauge_value(start: f32, target: f32, frame: usize, total: usize) -> f32 {
    start + (target - start) * Easing::EaseOut.sample(frame as f32 / total as f32)
}

#[cfg(test)]
mod step_gauge_tests {
    use super::gauge_value;

    #[test]
    fn interpolation_is_monotone_and_ends_on_actual_value() {
        for (start, target) in [(0.23, 0.79), (0.79, 0.23)] {
            let values: Vec<_> = (1..=3).map(|i| gauge_value(start, target, i, 3)).collect();
            assert!(values
                .iter()
                .all(|v| (*v - start) * (target - start) >= 0.0));
            assert!(values
                .windows(2)
                .all(|p| (p[1] - p[0]) * (target - start) >= 0.0));
            assert!((values[2] - target).abs() < 0.00001);
        }
    }
}

/// Une animation par touche; les JPEG sont calculés hors UI.
pub fn spawn(tx: std::sync::mpsc::Sender<crate::Event>) -> std::sync::mpsc::Sender<Request> {
    spawn_with_ack(
        tx,
        std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
    )
}

pub fn spawn_with_ack(
    tx: std::sync::mpsc::Sender<crate::Event>,
    boot_ack: std::sync::Arc<std::sync::atomic::AtomicUsize>,
) -> std::sync::mpsc::Sender<Request> {
    let (input, rx) = std::sync::mpsc::channel::<Request>();
    std::thread::Builder::new()
        .name("key-anim".into())
        .spawn(move || {
            let Ok(font) = crate::key_render::font() else {
                return;
            };
            let mut active = std::collections::HashMap::<String, Active>::new();
            // All intro keys share one frame clock and one thinning decision.
            let mut boot_thin = false;
            let mut boot_started = false;
            let mut last_boot_frame = None;
            let mut last_boot_sent_at = None;
            let mut boot_failed = false;
            let mut precise = None;
            loop {
                // Process pending replacements before any frame due from an older transition.
                let queued = rx.try_recv().ok();
                let now = std::time::Instant::now();
                if boot_ack_expired(
                    last_boot_frame,
                    boot_ack.load(std::sync::atomic::Ordering::Acquire),
                    last_boot_sent_at,
                    now,
                ) {
                    active.retain(|_, state| {
                        state.request.effect.as_ref().map(|(effect, _)| *effect)
                            != Some(Effect::Boot)
                    });
                    boot_started = false;
                    boot_failed = true;
                    last_boot_frame = None;
                    last_boot_sent_at = None;
                    if tx.send(crate::Event::BootIntroFailed).is_err() {
                        return;
                    }
                }
                if queued.is_none() && !boot_started {
                    let boot_count = active
                        .values()
                        .filter(|state| {
                            state.request.effect.as_ref().map(|(effect, _)| *effect)
                                == Some(Effect::Boot)
                        })
                        .count();
                    let expected = active
                        .values()
                        .find(|state| {
                            state.request.effect.as_ref().map(|(effect, _)| *effect)
                                == Some(Effect::Boot)
                        })
                        .map_or(0, |state| boot_coordinates(state.request.value).3);
                    if boot_count > 0 && boot_count == expected {
                        for state in active.values_mut() {
                            if state.request.effect.as_ref().map(|(effect, _)| *effect)
                                == Some(Effect::Boot)
                            {
                                state.due = now;
                            }
                        }
                        boot_started = true;
                    }
                }
                let mut relayed = false;
                let ready: Vec<_> = if queued.is_some() {
                    Vec::new()
                } else {
                    active
                        .iter()
                        .filter(|(_, state)| state.due <= now)
                        .map(|(id, _)| id.clone())
                        .collect()
                };
                let boot_ready = ready.iter().any(|id| {
                    active.get(id).is_some_and(|state| {
                        state.request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::Boot)
                    })
                });
                let (allow_boot, _) = if boot_ready {
                    let (thin, allow) = boot_frame_policy(
                        last_boot_frame,
                        boot_ack.load(std::sync::atomic::Ordering::Acquire),
                        boot_thin,
                    );
                    boot_thin = thin;
                    (allow, thin)
                } else {
                    (true, boot_thin)
                };
                if boot_ready && allow_boot {
                    let index = active
                        .values()
                        .filter(|state| {
                            state.request.effect.as_ref().map(|(effect, _)| *effect)
                                == Some(Effect::Boot)
                        })
                        .map(|state| crate::boot_anim::FRAMES - state.frames.len())
                        .min();
                    last_boot_frame =
                        index.map(|i| boot_next_index(crate::boot_anim::FRAMES - i, boot_thin));
                    last_boot_sent_at = Some(now);
                }
                for id in ready {
                    let Some(state) = active.get_mut(&id) else {
                        continue;
                    };
                    if !allow_boot
                        && state.request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::Boot)
                    {
                        state.due = now + std::time::Duration::from_millis(10);
                        continue;
                    }
                    if state.frames.is_empty() && state.cycle_left > 0 && !state.cycle.is_empty() {
                        state.cycle_left -= 1;
                        let jpeg = state.cycle[state.cycle_pos % state.cycle.len()].clone();
                        state.cycle_pos += 1;
                        state.frames.push_back((0.0, jpeg));
                    }
                    if state.request.effect.as_ref().map(|(effect, _)| *effect)
                        == Some(Effect::Boot)
                    {
                        let next = boot_next_index(state.frames.len(), boot_thin);
                        while crate::boot_anim::FRAMES - state.frames.len() < next {
                            state.frames.pop_front();
                        }
                    }
                    if let Some((value, jpeg)) = state.frames.pop_front() {
                        state.displayed = value;
                        state.last_sent = Some(now);
                        state.due = if state.request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::Boot)
                        {
                            now + state.interval * if boot_thin { 2 } else { 1 }
                        } else if state.request.reduce_motion
                            && state
                                .request
                                .effect
                                .as_ref()
                                .is_some_and(|(effect, _)| *effect == Effect::Error)
                            && state.frames.len() == 1
                        {
                            now + std::time::Duration::from_millis(400)
                        } else if state.request.effect.is_none()
                            && (state.frames.len() == 6
                                || (state.request.reduce_motion && state.frames.len() == 1))
                        {
                            (now + std::time::Duration::from_millis(u64::from(
                                state
                                    .request
                                    .key
                                    .anim
                                    .as_ref()
                                    .map_or(700, |anim| anim.overlay.hold_ms),
                            )))
                            .max(state.hold_until)
                        } else {
                            crate::pace::next_due(state.due, now, state.interval)
                        };
                        let is_boot = state.request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::Boot);
                        let event = if is_boot {
                            crate::Event::BootFrame {
                                index: boot_coordinates(state.request.value).0,
                                frame: last_boot_frame.unwrap_or(0),
                                jpeg,
                                final_frame: state.frames.is_empty(),
                            }
                        } else {
                            crate::Event::AnimFrame {
                                key: id,
                                jpeg,
                                effect: state.request.effect.as_ref().map(|(effect, _)| *effect),
                            }
                        };
                        if tx.send(event).is_err() {
                            return;
                        }
                        relayed = true;
                    } else if state.request.effect.as_ref().map(|(effect, _)| *effect)
                        == Some(Effect::Run)
                    {
                        // L'arc fixe (mode allégé ou boucle épuisée) reste actif jusqu'à RunEnd.
                        // Le canal de requêtes réveille recv_timeout sans polling ni nouvelle image.
                        state.due = now + std::time::Duration::from_secs(300);
                    } else {
                        active.remove(&id);
                    }
                }
                if relayed {
                    crate::pace::wake();
                }
                crate::pace::Precise::hold(
                    &mut precise,
                    active
                        .values()
                        .any(|state| state.due.saturating_duration_since(now) < MIN_GAP * 5),
                );
                let next = active
                    .values()
                    .map(|state| state.due)
                    .min()
                    .into_iter()
                    .chain(
                        last_boot_sent_at
                            .filter(|_| {
                                last_boot_frame.is_some_and(|frame| {
                                    boot_ack.load(std::sync::atomic::Ordering::Acquire) != frame + 1
                                })
                            })
                            .map(|sent| sent + BOOT_ACK_TIMEOUT),
                    )
                    .min();
                let received = if let Some(request) = queued {
                    Ok(request)
                } else {
                    match next {
                        Some(due) => rx
                            .recv_timeout(due.saturating_duration_since(std::time::Instant::now())),
                        None => rx
                            .recv()
                            .map_err(|_| std::sync::mpsc::RecvTimeoutError::Disconnected),
                    }
                };
                let request = match received {
                    Ok(request) => request,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                };
                let now = std::time::Instant::now();
                if request.effect.as_ref().map(|(effect, _)| *effect) == Some(Effect::Boot)
                    && boot_failed
                {
                    continue;
                }
                if request.effect.as_ref().map(|(effect, _)| *effect) == Some(Effect::Boot)
                    && !active.values().any(|state| {
                        state.request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::Boot)
                    })
                {
                    boot_started = false;
                    boot_thin = false;
                    last_boot_frame = None;
                    last_boot_sent_at = None;
                }
                if request.effect.as_ref().map(|(effect, _)| *effect) == Some(Effect::BootCancel) {
                    last_boot_frame = None;
                    last_boot_sent_at = None;
                    if active.get(&request.id).is_some_and(|state| {
                        state.request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::Boot)
                    }) {
                        active.remove(&request.id);
                    }
                    continue;
                }
                if request.effect.as_ref().map(|(effect, _)| *effect) == Some(Effect::AudioCancel) {
                    if active.get(&request.id).is_some_and(|state| {
                        state.request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::AudioGif)
                    }) {
                        active.remove(&request.id);
                    }
                    continue;
                }
                if let Some((effect, rest)) = &request.effect {
                    let mut frames = std::collections::VecDeque::new();
                    let mut interval = frame_interval(Some(*effect));
                    let mut delay = std::time::Duration::ZERO;
                    let mut cycle = Vec::new();
                    if *effect == Effect::Boot {
                        if !request.reduce_motion {
                            let (index, cols, rows, _) = boot_coordinates(request.value);
                            match boot_intro_frames_for_grid(rest, index, cols, rows) {
                                Ok(rendered) => {
                                    interval = std::time::Duration::from_millis(
                                        crate::boot_anim::INTERVAL_MS,
                                    );
                                    for frame in rendered {
                                        frames.push_back((0.0, frame));
                                    }
                                }
                                Err(error) => {
                                    let _ = tx.send(crate::Event::Log(format!(
                                        "Animation de démarrage : {error}"
                                    )));
                                    active.retain(|_, state| {
                                        state.request.effect.as_ref().map(|(effect, _)| *effect)
                                            != Some(Effect::Boot)
                                    });
                                    boot_failed = true;
                                    boot_started = false;
                                    last_boot_frame = None;
                                    last_boot_sent_at = None;
                                    let _ = tx.send(crate::Event::BootIntroFailed);
                                    continue;
                                }
                            }
                        } else {
                            frames.push_back((0.0, rest.clone()));
                        }
                    } else if is_ring_effect(*effect) {
                        let previous = active.get(&request.id).map(|state| {
                            (
                                state.request.effect.as_ref().map(|(effect, _)| *effect),
                                state.last_sent.is_some(),
                                state.displayed,
                            )
                        });
                        match ring_plan(
                            *effect,
                            request.value,
                            request.reduce_motion,
                            rest,
                            previous,
                        ) {
                            RingPlan::Skip { remove } => {
                                if remove {
                                    active.remove(&request.id);
                                }
                                continue;
                            }
                            RingPlan::Frames {
                                frames: planned,
                                interval: planned_interval,
                                delay: planned_delay,
                                cycle: planned_cycle,
                            } => {
                                frames = planned;
                                interval = planned_interval;
                                delay = planned_delay;
                                cycle = planned_cycle;
                            }
                        }
                    } else if *effect == Effect::AudioGif {
                        if !request.reduce_motion {
                            match crate::key_render::animated(&request.key, request.size, &font) {
                                Ok(rendered) if !rendered.is_empty() => {
                                    interval = rendered[0].delay.clamp(MIN_GAP, 3 * MIN_GAP);
                                    for frame in rendered {
                                        frames.push_back((0.0, frame.jpeg));
                                    }
                                }
                                Ok(_) => {
                                    let _ = tx.send(crate::Event::Log(format!(
                                        "Transition GIF sans images : {}",
                                        request.key.image
                                    )));
                                }
                                Err(error) => {
                                    let _ = tx.send(crate::Event::Log(format!(
                                        "Transition GIF illisible : {error}"
                                    )));
                                }
                            }
                        }
                        frames.push_back((0.0, rest.clone()));
                    } else if matches!(
                        effect,
                        Effect::StateFade | Effect::NavNext | Effect::NavBack | Effect::TitleRoll
                    ) {
                        if let Some(from) = request.fade_from.as_ref() {
                            if !request.reduce_motion {
                                let steps = transition_steps(*effect, request.value);
                                for i in 1..steps {
                                    let p = Easing::EaseInOut.sample(i as f32 / steps as f32);
                                    let rendered = if *effect == Effect::StateFade {
                                        crate::key_render::state_fade_frame(from, rest, p)
                                    } else {
                                        crate::key_render::transition_frame(from, rest, *effect, p)
                                    };
                                    if let Ok(jpeg) = rendered {
                                        frames.push_back((0.0, jpeg));
                                    }
                                }
                            }
                            frames.push_back((0.0, rest.clone()));
                        }
                    } else if request.reduce_motion {
                        if *effect == Effect::Error {
                            if let Ok(jpeg) =
                                crate::key_render::plugin_effect_frame(rest, *effect, 1.0)
                            {
                                frames.push_back((0.0, jpeg));
                            }
                            frames.push_back((0.0, rest.clone()));
                        }
                    } else {
                        let count = if *effect == Effect::Confirm { 8 } else { 10 };
                        for i in 1..=count {
                            let progress = if i <= 2 {
                                Easing::EaseOut.sample(i as f32 / 2.0)
                            } else {
                                1.0 - Easing::EaseInOut.sample((i - 2) as f32 / (count - 2) as f32)
                            };
                            if let Ok(jpeg) =
                                crate::key_render::plugin_effect_frame(rest, *effect, progress)
                            {
                                frames.push_back((0.0, jpeg));
                            }
                        }
                    }
                    let previous_sent = active.get(&request.id).and_then(|state| state.last_sent);
                    // Rendering (including the first atlas decode) must not age frame zero.
                    let now = std::time::Instant::now();
                    let cycle_left = if cycle.is_empty() { 0 } else { RUN_LOOP_MAX };
                    if !frames.is_empty() {
                        let is_boot = request.effect.as_ref().map(|(effect, _)| *effect)
                            == Some(Effect::Boot);
                        active.insert(
                            request.id.clone(),
                            Active {
                                request,
                                displayed: 0.0,
                                frames,
                                due: if is_boot {
                                    now + std::time::Duration::from_secs(60)
                                } else {
                                    previous_sent.map_or(now, |last| (last + MIN_GAP).max(now))
                                        + delay
                                },
                                hold_until: now,
                                last_sent: previous_sent,
                                interval,
                                cycle,
                                cycle_pos: 0,
                                cycle_left,
                            },
                        );
                    }
                    continue;
                }
                let Some(anim) = request.key.anim.as_ref() else {
                    continue;
                };
                let now = std::time::Instant::now();
                let previous = active.get(&request.id);
                let start = previous.map_or(request.value, |state| state.displayed);
                let due = previous
                    .and_then(|state| state.last_sent)
                    .map_or(now, |last| (last + MIN_GAP).max(now));
                let hold_until =
                    now + std::time::Duration::from_millis(u64::from(anim.overlay.hold_ms));
                if previous
                    .is_some_and(|state| (state.request.value - request.value).abs() <= 0.005)
                {
                    if let Some(state) = active.get_mut(&request.id) {
                        state.hold_until = hold_until;
                    }
                    continue;
                }
                let mut frames = std::collections::VecDeque::new();
                let render =
                    |v, p| crate::key_render::jpeg_gauge(&request.key, request.size, &font, v, p);
                if request.reduce_motion {
                    if let Ok(jpeg) = render(request.value, 1.0) {
                        frames.push_back((request.value, jpeg));
                    }
                    if let Ok(jpeg) = render(request.value, 0.0) {
                        frames.push_back((request.value, jpeg));
                    }
                } else {
                    // Seules les touches de volume sautent la face de repos initiale :
                    // les autres jauges gardent leurs 18 images historiques (repos,
                    // onze images de progression, six images de sortie).
                    let volume_step = matches!(
                        request.key.steps.as_slice(),
                        [crate::model::Step::DeviceVolume { .. }
                            | crate::model::Step::AppVolume { .. }]
                    );
                    if previous.is_none() && !volume_step {
                        if let Ok(jpeg) = render(start, 0.0) {
                            frames.push_back((start, jpeg));
                        }
                    }
                    // Une seule interpolation monotone, sans recul à chaque appui.
                    let steps = if previous.is_some() {
                        2
                    } else if volume_step {
                        3
                    } else {
                        11
                    };
                    for i in 1..=steps {
                        let t = i as f32 / steps as f32;
                        let v = gauge_value(start, request.value, i, steps);
                        if let Ok(jpeg) = render(v, t) {
                            frames.push_back((v, jpeg));
                        }
                    }
                    for i in 1..=6 {
                        let p = 1.0 - Easing::EaseInOut.sample(i as f32 / 6.0);
                        if let Ok(jpeg) = render(request.value, p) {
                            frames.push_back((request.value, jpeg));
                        }
                    }
                }
                let previous_sent = previous.and_then(|state| state.last_sent);
                if !frames.is_empty() {
                    active.insert(
                        request.id.clone(),
                        Active {
                            request,
                            displayed: start,
                            frames,
                            due,
                            hold_until,
                            last_sent: previous_sent,
                            interval: frame_interval(None),
                            cycle: Vec::new(),
                            cycle_pos: 0,
                            cycle_left: 0,
                        },
                    );
                }
            }
        })
        .expect("thread key-anim");
    input
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KeyAnim {
    pub overlay: ValueOverlay,
    pub duration_ms: u16,
    pub easing: Easing,
    pub frames: u8,
}
impl Default for KeyAnim {
    fn default() -> Self {
        Self {
            overlay: ValueOverlay::default(),
            duration_ms: 300,
            easing: Easing::EaseOut,
            frames: 8,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Easing {
    Linear,
    #[default]
    EaseOut,
    EaseInOut,
}
impl Easing {
    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseOut => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOut => {
                if t < 0.5 {
                    4.0 * t.powi(3)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GaugeStyle {
    Bar,
    #[default]
    Ring,
    Arc,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GaugePosition {
    #[default]
    Bottom,
    Center,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ValueSource {
    #[default]
    Auto,
    DeviceVolume {
        input: bool,
        device: String,
    },
    AppVolume {
        target: String,
        include_children: bool,
    },
    PluginNumber {
        state_id: String,
    },
    PluginBool {
        state_id: String,
    },
    Encoder {
        index: usize,
    },
    #[serde(other)]
    Unknown,
}
fn default_max() -> f32 {
    100.0
}
fn default_hold() -> u16 {
    700
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ValueOverlay {
    pub source: ValueSource,
    pub style: GaugeStyle,
    pub min: f32,
    #[serde(default = "default_max")]
    pub max: f32,
    #[serde(default = "default_hold")]
    pub hold_ms: u16,
    pub position: GaugePosition,
}
impl Default for ValueOverlay {
    fn default() -> Self {
        Self {
            source: ValueSource::Auto,
            style: GaugeStyle::Bar,
            min: 0.0,
            max: 100.0,
            hold_ms: 700,
            position: GaugePosition::Bottom,
        }
    }
}
impl KeyAnim {
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (100..=1000).contains(&self.duration_ms),
            "Animation : durée de 100 à 1000 ms"
        );
        anyhow::ensure!((6..=10).contains(&self.frames), "Animation : 6 à 10 images");
        anyhow::ensure!(
            self.overlay.min.is_finite()
                && self.overlay.max.is_finite()
                && self.overlay.min < self.overlay.max,
            "Jauge : minimum inférieur au maximum et valeurs finies"
        );
        Ok(())
    }
    pub fn normalize(&self, value: f32) -> Option<f32> {
        value.is_finite().then(|| {
            ((value - self.overlay.min) / (self.overlay.max - self.overlay.min)).clamp(0.0, 1.0)
        })
    }
    pub fn frames_from(&self, start: f32, target: f32) -> Vec<f32> {
        (0..self.frames)
            .map(|i| {
                let t = (i + 1) as f32 / self.frames as f32;
                start + (target - start) * self.easing.sample(t)
            })
            .collect()
    }
}
/// Une seule cible par touche. Une nouvelle cible reprend à la valeur interpolée courante.
#[derive(Clone, Debug, Default)]
pub struct Transition {
    start: f32,
    target: f32,
    started_ms: u64,
    pending: Option<f32>,
    last_render_ms: Option<u64>,
}
impl Transition {
    pub fn value_at(&self, now_ms: u64, anim: &KeyAnim) -> f32 {
        let t = now_ms.saturating_sub(self.started_ms) as f32 / anim.duration_ms as f32;
        self.start + (self.target - self.start) * anim.easing.sample(t)
    }
    pub fn submit(&mut self, value: f32) {
        if value.is_finite() {
            self.pending = Some(value.clamp(0.0, 1.0));
        }
    }
    pub fn delta(&mut self, delta: i32, step: f32) {
        let base = self.pending.unwrap_or(self.target);
        self.submit(base + delta as f32 * step);
    }
    /// Rend au plus une fois toutes les 80 ms pendant un flot de modifications.
    pub fn flush(&mut self, now_ms: u64, anim: &KeyAnim) -> Option<Vec<f32>> {
        if self
            .last_render_ms
            .is_some_and(|last| now_ms.saturating_sub(last) < 80)
        {
            return None;
        }
        let target = self.pending.take()?;
        let current = self.value_at(now_ms, anim);
        self.start = current;
        self.target = target;
        self.started_ms = now_ms;
        self.last_render_ms = Some(now_ms);
        Some(anim.frames_from(current, target))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_grid_uses_one_thinning_decision_and_identical_indices() {
        let mut remaining = [crate::boot_anim::FRAMES; 15];
        let mut sequences = vec![Vec::new(); 15];
        let mut thin = false;
        while remaining[0] > 0 {
            let index = crate::boot_anim::FRAMES - remaining[0];
            thin = crate::boot_anim::thin_frame(
                index,
                if index == 4 {
                    crate::boot_anim::INTERVAL_MS
                } else {
                    0
                },
                thin,
            )
            .0;
            for (left, sequence) in remaining.iter_mut().zip(sequences.iter_mut()) {
                let next = boot_next_index(*left, thin);
                sequence.push(next);
                *left = crate::boot_anim::FRAMES - next - 1;
            }
        }
        assert!(thin);
        assert!(sequences.iter().all(|sequence| sequence == &sequences[0]));
        assert_eq!(sequences[0].last(), Some(&(crate::boot_anim::FRAMES - 1)));
    }
    #[test]
    fn defaults_validation_and_unknown_source() {
        let anim: KeyAnim = serde_json::from_str("{}").unwrap();
        anim.validate().unwrap();
        assert_eq!(anim.frames_from(0.0, 1.0).len(), 8);
        assert!(
            serde_json::from_str::<ValueSource>("{\"type\":\"future\"}").unwrap()
                == ValueSource::Unknown
        );
        assert!(KeyAnim {
            frames: 5,
            ..anim.clone()
        }
        .validate()
        .is_err());
        assert!(KeyAnim {
            duration_ms: 1001,
            ..anim.clone()
        }
        .validate()
        .is_err());
        assert!(KeyAnim {
            overlay: ValueOverlay {
                max: 0.0,
                ..anim.overlay
            },
            ..anim
        }
        .validate()
        .is_err());
    }
    #[test]
    fn coalescing_and_encoder_clamp() {
        let anim = KeyAnim::default();
        let mut transition = Transition::default();
        for _ in 0..1000 {
            transition.delta(1, 0.01);
        }
        assert_eq!(
            transition.flush(100, &anim).unwrap().last().copied(),
            Some(1.0)
        );
        transition.submit(0.0);
        assert!(transition.flush(150, &anim).is_none());
        let current = transition.value_at(200, &anim);
        let frames = transition.flush(200, &anim).unwrap();
        assert!(frames[0] <= current);
        assert_eq!(frames.last().copied(), Some(0.0));
        assert!(transition.flush(300, &anim).is_none());
    }

    #[test]
    fn plugin_confirmation_frames_finish_on_rest_and_reduced_mode_skips_halo() {
        let mut preferences = crate::catalog::Preferences::default();
        preferences.plugin_ok_animation = false;
        assert!(!crate::ui::plugin_effect_enabled(
            &preferences,
            Effect::Confirm
        ));
        assert!(crate::ui::plugin_effect_enabled(
            &preferences,
            Effect::Error
        ));
        preferences.plugin_ok_animation = true;
        assert!(crate::ui::plugin_effect_enabled(
            &preferences,
            Effect::Confirm
        ));
        preferences.reduce_motion = true;
        assert!(!crate::ui::plugin_effect_enabled(
            &preferences,
            Effect::Confirm
        ));
        let font = crate::key_render::font().unwrap();
        let key = crate::model::Key::default();
        let rest = crate::key_render::for_plugin(&key, 85, &font, None, None).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(150))
            .is_err());
        input
            .send(Request {
                id: "on".into(),
                key: key.clone(),
                size: 85,
                value: 0.0,
                reduce_motion: false,
                effect: Some((Effect::Confirm, rest.clone())),
                fade_from: None,
            })
            .unwrap();
        let mut frames = Vec::new();
        for _ in 0..8 {
            if let crate::Event::AnimFrame { jpeg, .. } =
                rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap()
            {
                frames.push(jpeg);
            }
        }
        assert!(frames[..7].iter().any(|jpeg| jpeg != &rest));
        assert_eq!(frames.last(), Some(&rest));
        input
            .send(Request {
                id: "reduced".into(),
                key,
                size: 85,
                value: 0.0,
                reduce_motion: true,
                effect: Some((Effect::Confirm, rest)),
                fade_from: None,
            })
            .unwrap();
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(200))
            .is_err());
    }

    #[test]
    fn audio_gif_plays_once_then_rest_even_when_source_loops() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let gif = root.join("res/animated-icons/audio/master-speaker-ring/mute.gif");
        let font = crate::key_render::font().unwrap();
        let key = crate::model::Key {
            image: gif.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let count = crate::key_render::animated(&key, 85, &font).unwrap().len();
        assert!(count > 1);
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        let rest = vec![1, 2, 3];
        input
            .send(Request {
                id: "gif".into(),
                key,
                size: 85,
                value: 0.0,
                reduce_motion: false,
                effect: Some((Effect::AudioGif, rest.clone())),
                fade_from: None,
            })
            .unwrap();
        let mut frames = Vec::new();
        while frames.len() <= count {
            if let crate::Event::AnimFrame { jpeg, .. } =
                rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap()
            {
                frames.push(jpeg);
            }
        }
        assert_eq!(frames.len(), count + 1);
        assert_eq!(frames.last(), Some(&rest));
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(250))
            .is_err());
    }

    #[test]
    fn unreadable_gif_logs_and_falls_back_to_rest() {
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        let key = crate::model::Key {
            image: "missing-transition.gif".into(),
            ..Default::default()
        };
        input
            .send(Request {
                id: "missing".into(),
                key,
                size: 85,
                value: 0.0,
                reduce_motion: false,
                effect: Some((Effect::AudioGif, vec![1, 2, 3])),
                fade_from: None,
            })
            .unwrap();
        assert!(matches!(
            rx.recv_timeout(std::time::Duration::from_secs(3)),
            Ok(crate::Event::Log(message)) if message.contains("Transition GIF illisible")
        ));
        assert!(matches!(
            rx.recv_timeout(std::time::Duration::from_secs(3)),
            Ok(crate::Event::AnimFrame { jpeg, .. }) if jpeg == vec![1, 2, 3]
        ));
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(250))
            .is_err());
    }

    #[test]
    fn new_gif_request_replaces_remaining_frames_of_old_transition() {
        let gif = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("res/animated-icons/audio/master-speaker-ring/mute.gif");
        let key = crate::model::Key {
            image: gif.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        input
            .send(Request {
                id: "same-key".into(),
                key: key.clone(),
                size: 85,
                value: 0.0,
                reduce_motion: false,
                effect: Some((Effect::AudioGif, vec![1])),
                fade_from: None,
            })
            .unwrap();
        assert!(matches!(
            rx.recv_timeout(std::time::Duration::from_secs(3)),
            Ok(crate::Event::AnimFrame { jpeg, .. }) if jpeg != vec![1]
        ));
        input
            .send(Request {
                id: "same-key".into(),
                key,
                size: 85,
                value: 0.0,
                reduce_motion: true,
                effect: Some((Effect::AudioGif, vec![2])),
                fade_from: None,
            })
            .unwrap();
        assert!(matches!(
            rx.recv_timeout(std::time::Duration::from_secs(3)),
            Ok(crate::Event::AnimFrame { jpeg, .. }) if jpeg == vec![2]
        ));
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(250))
            .is_err());
    }

    #[test]
    fn cancel_audio_gif_drops_remaining_frames_and_allows_new_transition() {
        let gif = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("res/animated-icons/audio/master-speaker-ring/mute.gif");
        let key = crate::model::Key {
            image: gif.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        let request = |key: crate::model::Key, effect, reduce_motion| Request {
            id: "same-key".into(),
            key,
            size: 85,
            value: 0.0,
            reduce_motion,
            effect: Some(effect),
            fade_from: None,
        };
        input
            .send(request(key.clone(), (Effect::AudioGif, vec![1]), false))
            .unwrap();
        assert!(matches!(
            rx.recv_timeout(std::time::Duration::from_secs(3)),
            Ok(crate::Event::AnimFrame { jpeg, .. }) if jpeg != vec![1]
        ));
        input
            .send(request(
                key.clone(),
                (Effect::AudioCancel, Vec::new()),
                false,
            ))
            .unwrap();
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(250))
            .is_err());
        input
            .send(request(key, (Effect::AudioGif, vec![2]), true))
            .unwrap();
        assert!(matches!(
            rx.recv_timeout(std::time::Duration::from_secs(3)),
            Ok(crate::Event::AnimFrame { jpeg, .. }) if jpeg == vec![2]
        ));
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(250))
            .is_err());
    }

    #[test]
    fn reduced_gauge_sends_only_active_and_rest() {
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        let key = crate::model::Key {
            anim: Some(KeyAnim::default()),
            ..crate::model::Key::default()
        };
        input
            .send(Request {
                id: "reduced-gauge".into(),
                key,
                size: 85,
                value: 0.6,
                reduce_motion: true,
                effect: None,
                fade_from: None,
            })
            .unwrap();
        let first = rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap();
        let last = rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap();
        assert!(
            matches!((&first, &last), (crate::Event::AnimFrame { jpeg: a, .. }, crate::Event::AnimFrame { jpeg: b, .. }) if a != b)
        );
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(200))
            .is_err());
    }

    #[test]
    fn final_frame_is_persistent_rest_and_idle_emits_nothing() {
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(150))
            .is_err());
        let key = crate::model::Key {
            anim: Some(KeyAnim::default()),
            ..crate::model::Key::default()
        };
        let expected =
            crate::key_render::jpeg_gauge(&key, 85, &crate::key_render::font().unwrap(), 0.6, 0.0)
                .unwrap();
        input
            .send(Request {
                id: "test".into(),
                key,
                size: 85,
                value: 0.6,
                reduce_motion: false,
                effect: None,
                fade_from: None,
            })
            .unwrap();
        let mut last = None;
        let mut count = 0;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(6);
        while count < 18 && std::time::Instant::now() < deadline {
            match rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())) {
                Ok(crate::Event::AnimFrame { jpeg, .. }) => {
                    last = Some(jpeg);
                    count += 1;
                }
                Ok(other) => panic!("événement inattendu: {other:?}"),
                Err(error) => panic!("animation incomplète ({count} images): {error}"),
            }
        }
        assert_eq!(count, 18);
        assert_eq!(last.unwrap(), expected);
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(200))
            .is_err());
        drop(input);
    }

    fn drain(rx: &std::sync::mpsc::Receiver<crate::Event>, ms: u64) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        while let Ok(event) = rx.recv_timeout(std::time::Duration::from_millis(ms)) {
            if let crate::Event::AnimFrame { jpeg, .. } = event {
                out.push(jpeg);
            }
        }
        out
    }

    #[test]
    fn every_effect_ends_on_rest() {
        let font = crate::key_render::font().unwrap();
        let key = crate::model::Key::default();
        let rest = crate::key_render::for_plugin(&key, 85, &font, None, None).unwrap();
        let other = crate::key_render::for_plugin(
            &crate::model::Key {
                label: "X".into(),
                ..crate::model::Key::default()
            },
            85,
            &font,
            None,
            None,
        )
        .unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        for (effect, fade_from) in [
            (Effect::Confirm, None),
            (Effect::Error, None),
            (Effect::StateFade, Some(other.clone())),
        ] {
            input
                .send(Request {
                    id: format!("{effect:?}"),
                    key: key.clone(),
                    size: 85,
                    value: 0.0,
                    reduce_motion: false,
                    effect: Some((effect, rest.clone())),
                    fade_from,
                })
                .unwrap();
            let frames = drain(&rx, 600);
            assert!(frames.len() > 1, "{effect:?}");
            assert_eq!(frames.last(), Some(&rest), "{effect:?}");
        }
    }

    #[test]
    fn reduced_state_fade_sends_only_final_face() {
        let font = crate::key_render::font().unwrap();
        let key = crate::model::Key::default();
        let rest = crate::key_render::for_plugin(&key, 85, &font, None, None).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        input
            .send(Request {
                id: "reduced-fade".into(),
                key,
                size: 85,
                value: 0.0,
                reduce_motion: true,
                effect: Some((Effect::StateFade, rest.clone())),
                fade_from: Some(vec![0]),
            })
            .unwrap();
        assert_eq!(drain(&rx, 400), vec![rest]);
    }

    fn two_faces() -> (Vec<u8>, Vec<u8>) {
        let font = crate::key_render::font().unwrap();
        let face = |label: &str| {
            crate::key_render::for_plugin(
                &crate::model::Key {
                    label: label.into(),
                    ..crate::model::Key::default()
                },
                85,
                &font,
                None,
                None,
            )
            .unwrap()
        };
        (face("A"), face("42"))
    }

    #[test]
    fn nav_slide_and_title_roll_end_on_rest_within_frame_budget() {
        let (from, rest) = two_faces();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        for (effect, value, max) in [
            (Effect::NavNext, NAV_FRAMES, NAV_FRAMES),
            (Effect::NavBack, NAV_FRAMES, NAV_FRAMES),
            (Effect::NavNext, NAV_LIGHT_FRAMES, NAV_LIGHT_FRAMES),
            (Effect::TitleRoll, 0, 8),
        ] {
            input
                .send(Request {
                    id: format!("{effect:?}{value}"),
                    key: crate::model::Key::default(),
                    size: 85,
                    value: value as f32,
                    reduce_motion: false,
                    effect: Some((effect, rest.clone())),
                    fade_from: Some(from.clone()),
                })
                .unwrap();
            let frames = drain(&rx, 600);
            assert!(frames.len() > 1 && frames.len() <= max, "{effect:?}");
            assert!(frames[0] != rest, "{effect:?}");
            assert_eq!(frames.last(), Some(&rest), "{effect:?}");
        }
    }

    #[test]
    fn reduced_nav_and_roll_send_only_final_face() {
        let (from, rest) = two_faces();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        for effect in [Effect::NavNext, Effect::NavBack, Effect::TitleRoll] {
            input
                .send(Request {
                    id: format!("reduced-{effect:?}"),
                    key: crate::model::Key::default(),
                    size: 85,
                    value: 8.0,
                    reduce_motion: true,
                    effect: Some((effect, rest.clone())),
                    fade_from: Some(from.clone()),
                })
                .unwrap();
            assert_eq!(drain(&rx, 400), vec![rest.clone()], "{effect:?}");
        }
    }

    fn ring_request(id: &str, effect: Effect, value: f32, reduce: bool, rest: &[u8]) -> Request {
        Request {
            id: id.into(),
            key: crate::model::Key::default(),
            size: 85,
            value,
            reduce_motion: reduce,
            effect: Some((effect, rest.to_vec())),
            fade_from: None,
        }
    }

    #[test]
    fn run_arc_is_bounded_and_ends_on_rest() {
        let (_, rest) = two_faces();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        input
            .send(ring_request("run", Effect::Run, 0.0, false, &rest))
            .unwrap();
        // Rien avant 300 ms (macro courte : pas de scintillement).
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(200))
            .is_err());
        let first = rx.recv_timeout(std::time::Duration::from_secs(1)).unwrap();
        assert!(matches!(first, crate::Event::AnimFrame { jpeg, .. } if jpeg != rest));
        input
            .send(ring_request("run", Effect::RunEnd, 0.0, false, &rest))
            .unwrap();
        let frames = drain(&rx, 600);
        assert!(frames.len() > 1 && frames.len() <= 40);
        assert_eq!(frames.last(), Some(&rest));
        // Fin avant l'apparition de l'arc : aucun envoi.
        input
            .send(ring_request("short", Effect::Run, 0.0, false, &rest))
            .unwrap();
        input
            .send(ring_request("short", Effect::RunEnd, 0.0, false, &rest))
            .unwrap();
        assert!(drain(&rx, 500).is_empty());
    }

    #[test]
    fn longpress_ring_fills_then_cancels_on_rest() {
        let (_, rest) = two_faces();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        input
            .send(ring_request("lp", Effect::LongPress, 500.0, false, &rest))
            .unwrap();
        for _ in 0..2 {
            rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        }
        input
            .send(ring_request("lp", Effect::LongPressEnd, 1.0, false, &rest))
            .unwrap();
        let frames = drain(&rx, 600);
        assert!(frames.len() > 1);
        assert_eq!(frames.last(), Some(&rest));
        // Relâché avant le premier palier : rien n'a été affiché, rien n'est envoyé.
        input
            .send(ring_request("tap", Effect::LongPress, 500.0, false, &rest))
            .unwrap();
        input
            .send(ring_request("tap", Effect::LongPressEnd, 1.0, false, &rest))
            .unwrap();
        assert!(drain(&rx, 500).is_empty());
    }

    /// Un anneau d'appui long avance d'au plus 1/10 de tour par image et finit plein au seuil.
    #[test]
    fn longpress_ring_is_smooth_and_full_when_the_press_fires() {
        let (_, rest) = two_faces();
        for threshold in [500.0f32, 800.0, 1500.0, 3000.0] {
            let RingPlan::Frames {
                frames,
                interval,
                delay,
                ..
            } = ring_plan(Effect::LongPress, threshold, false, &rest, None)
            else {
                panic!("anneau attendu");
            };
            let fills: Vec<f32> = frames.iter().map(|(value, _)| *value).collect();
            let (last, fills) = fills.split_last().unwrap();
            assert_eq!(*last, 0.0, "retour au repos");
            assert!(fills.windows(2).all(|p| p[1] > p[0] && p[1] - p[0] <= 0.11));
            assert_eq!(*fills.last().unwrap(), 1.0);
            assert!(interval >= MIN_GAP && interval <= MIN_GAP * 2);
            let full = delay + interval * fills.len() as u32;
            let gap = (full.as_secs_f32() * 1000.0 - threshold).abs();
            assert!(gap <= 50.0, "{threshold} ms : plein à {full:?}");
        }
    }

    /// Le fondu d'état dure un quart de seconde, sans trou de plus de deux images.
    #[test]
    fn state_fade_keeps_a_regular_pace() {
        let (from, rest) = two_faces();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        input
            .send(Request {
                id: "pace".into(),
                key: crate::model::Key::default(),
                size: 85,
                value: 0.0,
                reduce_motion: false,
                effect: Some((Effect::StateFade, rest.clone())),
                fade_from: Some(from),
            })
            .unwrap();
        let mut at = Vec::new();
        while let Ok(crate::Event::AnimFrame { jpeg, .. }) =
            rx.recv_timeout(std::time::Duration::from_secs(3))
        {
            at.push(std::time::Instant::now());
            if jpeg == rest {
                break;
            }
        }
        assert_eq!(at.len(), 8);
        let total = at[7] - at[0];
        assert!(
            (200..600).contains(&total.as_millis()),
            "durée du fondu : {total:?}"
        );
    }

    #[test]
    fn reduced_run_and_longpress_use_fixed_steps_then_rest() {
        let (_, rest) = two_faces();
        let (tx, rx) = std::sync::mpsc::channel();
        let input = spawn(tx);
        input
            .send(ring_request("r", Effect::Run, 0.0, true, &rest))
            .unwrap();
        let frames = drain(&rx, 800);
        assert_eq!(frames.len(), 1);
        assert_ne!(frames[0], rest);
        input
            .send(ring_request("r", Effect::RunEnd, 0.0, true, &rest))
            .unwrap();
        assert_eq!(drain(&rx, 400), vec![rest.clone()]);
        input
            .send(ring_request("l", Effect::LongPress, 400.0, true, &rest))
            .unwrap();
        let frames = drain(&rx, 600);
        assert_eq!(frames.len(), 5);
        assert_eq!(frames.last(), Some(&rest));
    }
}
