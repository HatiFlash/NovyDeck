//! Remplissage continu des anneaux et des barres de niveau (volume, intensité lumineuse).
//!
//! Les niveaux arrivent par paliers : 1 % toutes les 60 à 180 ms pour un volume maintenu, 15 %
//! toutes les 200 ms pour une lampe. Le niveau affiché suit sa cible sans à-coup, et chaque image
//! est calculée au moment de partir : une nouvelle cible prolonge le mouvement en cours au lieu
//! de le recommencer.
use std::collections::HashMap;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// Environ 30 images par seconde et par touche.
pub const FRAME: Duration = Duration::from_millis(33);
/// Temps de réponse du suivi : un palier de lampe (200 ms) se fond dans le suivant.
const SMOOTH: f32 = 0.09;
/// Écart (en points de pourcentage) sous lequel la cible est considérée comme atteinte.
const NEAR: f32 = 0.4;

pub struct Request {
    pub id: String,
    /// Une image d'une demande remplacée ou annulée est reconnue et ignorée par l'interface.
    pub generation: u64,
    pub key: crate::model::Key,
    pub size: u32,
    pub from: f32,
    pub to: f32,
}

/// Niveau affiché, avec sa vitesse : ressort amorti qui ne dépasse jamais sa cible.
#[derive(Clone, Copy, Debug)]
struct Follow {
    value: f32,
    speed: f32,
}
impl Follow {
    fn new(value: f32) -> Self {
        Self { value, speed: 0.0 }
    }
    /// Avance vers `target` ; renvoie vrai quand elle est atteinte.
    fn step(&mut self, target: f32, dt: f32) -> bool {
        let gap = self.value - target;
        // Un changement de sens repart aussitôt du bon côté.
        if self.speed * gap > 0.0 {
            self.speed = 0.0;
        }
        let omega = 2.0 / SMOOTH;
        let x = omega * dt;
        let decay = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
        let push = (self.speed + omega * gap) * dt;
        self.speed = (self.speed - omega * push) * decay;
        let next = target + (gap + push) * decay;
        let passed = (next - target) * gap < 0.0;
        if passed || (next - target).abs() <= NEAR {
            *self = Self::new(target);
            return true;
        }
        self.value = next;
        false
    }
}

struct Active {
    request: Request,
    follow: Follow,
    last: Instant,
    due: Instant,
}

/// Une image calculée réveille la boucle de fond : elle part sans attendre le tick de 50 ms.
static WAKE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

fn wake() {
    *WAKE.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
    WAKE.1.notify_all();
}
/// Attend une image au plus `timeout` ; vrai si une image est prête.
pub fn wait(timeout: Duration) -> bool {
    let ready = WAKE.0.lock().unwrap_or_else(|e| e.into_inner());
    let (mut ready, _) = WAKE
        .1
        .wait_timeout_while(ready, timeout, |ready| !*ready)
        .unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *ready)
}

pub fn spawn(tx: Sender<crate::Event>) -> Sender<Request> {
    let (input, rx) = channel::<Request>();
    std::thread::Builder::new()
        .name("level-anim".into())
        .spawn(move || {
            let Ok(font) = crate::key_render::font() else {
                return;
            };
            let mut active = HashMap::<String, Active>::new();
            loop {
                let next = active.values().map(|state| state.due).min();
                let received = match next {
                    Some(due) => rx.recv_timeout(due.saturating_duration_since(Instant::now())),
                    None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
                };
                match received {
                    Ok(request) => {
                        let now = Instant::now();
                        match active.get_mut(&request.id) {
                            Some(state) => state.request = request,
                            None => {
                                active.insert(
                                    request.id.clone(),
                                    Active {
                                        follow: Follow::new(request.from),
                                        request,
                                        // La première image avance déjà d'un pas.
                                        last: now - FRAME,
                                        due: now,
                                    },
                                );
                            }
                        }
                        continue;
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                let now = Instant::now();
                let mut finished = Vec::new();
                for (id, state) in active.iter_mut().filter(|(_, state)| state.due <= now) {
                    let dt = (now - state.last).as_secs_f32().clamp(0.005, 0.1);
                    let done = state.follow.step(state.request.to, dt);
                    state.last = now;
                    state.due = now + FRAME;
                    state.request.key.runtime_level = Some(state.follow.value);
                    if done {
                        finished.push(id.clone());
                    }
                    let Ok(jpeg) = crate::key_render::for_plugin(
                        &state.request.key,
                        state.request.size,
                        &font,
                        None,
                        None,
                    ) else {
                        continue;
                    };
                    let event = crate::Event::LevelFrame {
                        key: id.clone(),
                        generation: state.request.generation,
                        jpeg,
                        done,
                    };
                    if tx.send(event).is_err() {
                        return;
                    }
                }
                for id in finished {
                    active.remove(&id);
                }
                wake();
            }
        })
        .expect("thread level-anim");
    input
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.033;

    #[test]
    fn a_step_fills_gradually_and_lands_exactly_on_the_target() {
        for (from, to) in [(20.0f32, 35.0f32), (80.0, 10.0), (0.0, 100.0), (50.0, 51.0)] {
            let mut follow = Follow::new(from);
            let mut previous = from;
            let mut frames = 0;
            while !follow.step(to, DT) {
                assert!((to - from) * (follow.value - previous) > 0.0, "recul");
                assert!((to - follow.value) * (to - from) > 0.0, "cible dépassée");
                previous = follow.value;
                frames += 1;
                assert!(frames < 30, "{from} → {to} trop lent");
            }
            assert_eq!(follow.value, to);
            if (to - from).abs() > 10.0 {
                assert!(frames >= 4, "{from} → {to} en {frames} images");
            }
        }
    }

    /// Lampe maintenue : +15 % toutes les 200 ms. L'anneau ne s'arrête jamais entre deux paliers.
    #[test]
    fn held_steps_blend_into_one_continuous_movement() {
        let mut follow = Follow::new(20.0);
        let mut moves = Vec::new();
        for frame in 0..30 {
            let target = 20.0 + 15.0 * (1 + frame / 6).min(5) as f32;
            let before = follow.value;
            follow.step(target, DT);
            moves.push(follow.value - before);
        }
        for (frame, step) in moves.iter().take(24).enumerate() {
            assert!(*step > 0.0, "arrêt à l'image {frame} : {moves:?}");
            assert!(*step < 7.5, "saut à l'image {frame} : {moves:?}");
        }
    }

    #[test]
    fn reversing_never_keeps_going_the_wrong_way() {
        let mut follow = Follow::new(20.0);
        for _ in 0..4 {
            follow.step(80.0, DT);
        }
        let turn = follow.value;
        follow.step(10.0, DT);
        assert!(follow.value < turn);
    }

    #[test]
    fn worker_sends_ordered_distinct_frames_then_the_exact_rest_face() {
        let (tx, rx) = channel();
        let input = spawn(tx);
        let key = crate::model::Key {
            runtime_brightness: Some(60),
            ..Default::default()
        };
        input
            .send(Request {
                id: "touche".into(),
                generation: 7,
                key: key.clone(),
                size: 126,
                from: 20.0,
                to: 60.0,
            })
            .unwrap();
        let mut frames = Vec::new();
        loop {
            let crate::Event::LevelFrame {
                key,
                generation,
                jpeg,
                done,
            } = rx.recv_timeout(Duration::from_secs(20)).unwrap()
            else {
                panic!("événement inattendu");
            };
            assert_eq!((key.as_str(), generation), ("touche", 7));
            frames.push(jpeg);
            if done {
                break;
            }
        }
        assert!(frames.len() >= 3);
        assert!(frames.windows(2).all(|pair| pair[0] != pair[1]));
        let font = crate::key_render::font().unwrap();
        let rest = crate::key_render::for_plugin(&key, 126, &font, None, None).unwrap();
        assert_eq!(frames.last(), Some(&rest));
        assert!(
            wait(Duration::from_secs(1)),
            "la boucle de fond est réveillée"
        );
    }
}
