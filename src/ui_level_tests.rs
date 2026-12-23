//! Jauges en mouvement : du niveau reçu jusqu'aux images envoyées au deck.
use super::*;
use crate::level_anim::Request;

struct Rig {
    h: Harness,
    level_rx: mpsc::Receiver<Request>,
    device_rx: mpsc::Receiver<Command>,
    events_tx: mpsc::Sender<Event>,
}
const SOURCE: fn() -> crate::key_anim::ValueSource = || crate::key_anim::ValueSource::AppVolume {
    target: "foreground".into(),
    include_children: true,
};
fn rig() -> Rig {
    let mut h = Harness::new();
    h.app.config.keys_mut()[0] = Key {
        background: true,
        color: [76, 166, 137],
        steps: vec![serde_json::from_value(serde_json::json!({
            "type": "app_volume", "target": "foreground", "action": "up", "step": 1,
            "level": 0, "include_children": true, "hold_accelerate": true
        }))
        .unwrap()],
        ..Key::default()
    };
    h.app.applied = h.app.config.clone();
    h.app.applied.d6_animations = true;
    h.app.preferences.reduce_motion = false;
    h.app.wanted = true;
    h.app.gate.connected = true;
    h.app.gate.dirty = false;
    let (level_tx, level_rx) = mpsc::channel();
    h.app.level_anim = Some(level_tx);
    let (device_tx, device_rx) = mpsc::channel();
    h.app.device = device_tx;
    let (events_tx, events) = mpsc::channel();
    h.app.events = events;
    Rig {
        h,
        level_rx,
        device_rx,
        events_tx,
    }
}
impl Rig {
    fn volume(&mut self, level: f32) {
        self.volume_muted(level, false);
    }
    fn volume_muted(&mut self, level: f32, muted: bool) {
        let key = self.h.app.face_id(0);
        self.events_tx
            .send(Event::ValueChanged {
                key,
                source: SOURCE(),
                level,
                muted: Some(muted),
            })
            .unwrap();
        self.h.app.events();
    }
    fn frame(&mut self, generation: u64, byte: u8, done: bool) {
        let key = self.h.app.face_id(0);
        self.events_tx
            .send(Event::LevelFrame {
                key,
                generation,
                jpeg: vec![byte],
                done,
            })
            .unwrap();
        self.h.app.events();
    }
    fn sent(&self) -> Vec<Vec<u8>> {
        self.device_rx
            .try_iter()
            .filter_map(|command| match command {
                Command::KeyImage(0, jpeg) => Some(jpeg),
                _ => None,
            })
            .collect()
    }
}

#[test]
fn a_known_level_moves_continuously_to_the_next_one() {
    let mut rig = rig();
    rig.volume(40.0);
    assert_eq!(rig.sent().len(), 1, "le premier niveau s'affiche d'un coup");
    assert!(rig.level_rx.try_recv().is_err());

    rig.volume(43.0);
    assert!(rig.sent().is_empty(), "aucun saut direct");
    let request = rig.level_rx.try_recv().expect("jauge en mouvement");
    assert_eq!((request.from, request.to), (40.0, 43.0));
    assert_eq!(request.key.runtime_level, Some(43.0));

    // Une cible plus récente garde les images déjà en route : la jauge ne s'arrête pas.
    rig.volume(46.0);
    let next = rig.level_rx.try_recv().unwrap();
    rig.frame(request.generation, 1, false);
    rig.frame(next.generation, 2, true);
    assert_eq!(rig.sent(), [vec![1], vec![2]]);
    // Terminée : une image attardée ne la fait plus bouger.
    rig.frame(next.generation, 3, false);
    assert!(rig.sent().is_empty());
}

#[test]
fn a_direct_face_or_a_full_apply_discards_late_frames() {
    let mut rig = rig();
    rig.volume(40.0);
    rig.volume(60.0);
    let request = rig.level_rx.try_recv().unwrap();
    rig.sent();
    rig.h.app.reset_levels();
    rig.frame(request.generation, 9, false);
    assert!(rig.sent().is_empty());
    // Le niveau affiché par l'envoi complet sert de départ au mouvement suivant.
    rig.volume(70.0);
    assert_eq!(rig.level_rx.try_recv().unwrap().from, 60.0);

    rig.h.app.gate.dirty = true;
    let generation = rig.h.app.levels.borrow().generation;
    rig.frame(generation, 9, false);
    assert!(rig.sent().is_empty(), "profil en cours d'édition");
}

#[test]
fn reduced_motion_and_disabled_animations_jump_to_the_level() {
    for reduce in [true, false] {
        let mut rig = rig();
        rig.h.app.preferences.reduce_motion = reduce;
        rig.h.app.applied.d6_animations = reduce;
        rig.volume(40.0);
        rig.volume(80.0);
        assert!(rig.level_rx.try_recv().is_err());
        assert_eq!(rig.sent().len(), 2);
    }
}

#[test]
fn muting_does_not_start_a_level_movement() {
    let mut rig = rig();
    rig.volume(40.0);
    rig.volume_muted(40.0, true);
    assert!(rig.level_rx.try_recv().is_err());
}
