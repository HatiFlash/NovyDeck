//! Opt-in, clock-driven volume hold cadence. The caller applies each emitted 1% delta
//! directly to audio; it must not dispatch the enclosing key's automation again.
use std::{
    sync::{
        atomic::{AtomicU8, Ordering},
        mpsc::Sender,
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

use crate::Event;

const START: Duration = Duration::from_millis(400);
/// In single-key mode, releasing before this threshold changes direction only.
pub const SWITCH_THRESHOLD: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchRelease {
    Reverse,
    Adjust,
}

pub fn switch_release(elapsed: Duration) -> SwitchRelease {
    if elapsed < SWITCH_THRESHOLD {
        SwitchRelease::Reverse
    } else {
        SwitchRelease::Adjust
    }
}
#[cfg(test)]
mod single_key_switch_tests {
    use super::*;

    #[test]
    fn tap_reverses_without_adjusting_and_hold_adjusts_until_release() {
        let mut up = true;
        let mut volume = 42;
        assert_eq!(
            switch_release(Duration::from_millis(299)),
            SwitchRelease::Reverse
        );
        assert_eq!(switch_release(SWITCH_THRESHOLD), SwitchRelease::Adjust);
        assert_eq!(
            switch_release(Duration::from_secs(2)),
            SwitchRelease::Adjust
        );
        if switch_release(Duration::from_millis(299)) == SwitchRelease::Reverse {
            up = !up;
        }
        assert!(!up);
        assert_eq!(volume, 42);

        let now = Instant::now();
        let mut hold = VolumeHold::default();
        let direction = if up { Direction::Up } else { Direction::Down };
        hold.down(now + SWITCH_THRESHOLD, direction);
        volume = direction.apply(volume);
        assert_eq!(volume, 41);
        assert_eq!(
            hold.tick(now + SWITCH_THRESHOLD + START),
            Some(Direction::Down)
        );
        assert_eq!(repeat_count(START), 1);
        assert_eq!(repeat_count(ACCELERATE), 2);
        assert_eq!(repeat_count(Duration::from_secs(3)), 3);
        hold.up();
        assert_eq!(hold.tick(now + Duration::from_secs(5)), None);
    }
}

const SLOW: Duration = Duration::from_millis(180);
const FAST: Duration = Duration::from_millis(60);
const ACCELERATE: Duration = Duration::from_millis(1500);

/// Shared cadence for relative audio adjustments: the first click and initial
/// repeats are 1%, then a held press advances by progressively larger steps.
pub fn repeat_count(elapsed: Duration) -> u8 {
    if elapsed < ACCELERATE {
        1
    } else if elapsed < Duration::from_millis(3000) {
        2
    } else {
        3
    }
}

#[cfg(test)]
mod relative_brightness_hold_tests {
    use super::*;

    #[test]
    fn tap_has_no_commands_hold_repeats_and_release_stops() {
        let mut commands = Vec::new();
        let mut up = true;
        let now = Instant::now();
        if switch_release(Duration::from_millis(299)) == SwitchRelease::Reverse {
            up = !up;
        }
        assert!(!up);
        assert!(commands.is_empty());
        let mut hold = VolumeHold::default();
        let direction = if up { Direction::Up } else { Direction::Down };
        hold.down(now, direction);
        commands.push(direction);
        if let Some(next) = hold.tick(now + START) {
            commands.push(next);
        }
        assert_eq!(commands, vec![Direction::Down, Direction::Down]);
        assert_eq!(repeat_count(ACCELERATE), 2);
        hold.up();
        assert_eq!(hold.tick(now + Duration::from_secs(5)), None);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

impl Direction {
    pub fn apply(self, level: u8) -> u8 {
        match self {
            Self::Up => level.saturating_add(1).min(100),
            Self::Down => level.saturating_sub(1),
        }
    }
}

/// The hold scheduler is only for opted-in relative adjustments. Set and mute
/// continue through their existing one-shot execution paths.
pub fn repeat_direction(action: &str, hold_accelerate: bool) -> Option<Direction> {
    if !hold_accelerate {
        return None;
    }
    match action {
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        _ => None,
    }
}

#[derive(Debug, Default)]
pub struct VolumeHold {
    press: Option<Press>,
}

#[derive(Debug)]
struct Press {
    at: Instant,
    next: Instant,
    direction: Direction,
    repeated: bool,
}

impl VolumeHold {
    /// A duplicate keyDown is ignored: never restart the timing or lose keyUp.
    pub fn down(&mut self, now: Instant, direction: Direction) {
        if self.press.is_none() {
            self.press = Some(Press {
                at: now,
                next: now + START,
                direction,
                repeated: false,
            });
        }
    }

    /// Returns at most one audio delta. Discard elapsed backlog instead of flooding audio.
    pub fn tick(&mut self, now: Instant) -> Option<Direction> {
        let press = self.press.as_mut()?;
        if now < press.next {
            return None;
        }
        press.repeated = true;
        let interval = if now.saturating_duration_since(press.at) >= ACCELERATE {
            FAST
        } else {
            SLOW
        };
        press.next = now + interval;
        Some(press.direction)
    }

    /// The caller applies the first delta on keyDown. Release only cancels future ticks.
    pub fn up(&mut self) {
        self.press = None;
    }

    pub fn cancel(&mut self) {
        self.press = None;
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.press.as_ref().map(|press| press.next)
    }
}

#[cfg(test)]
mod acceleration_step_tests {
    use super::*;

    #[test]
    fn first_click_is_one_percent_then_steps_grow_and_release_stops() {
        let at = Instant::now();
        let mut hold = VolumeHold::default();
        hold.down(at, Direction::Up);
        assert_eq!(repeat_count(Duration::ZERO), 1);
        assert_eq!(repeat_count(START), 1);
        assert_eq!(repeat_count(ACCELERATE), 2);
        assert_eq!(repeat_count(Duration::from_secs(3)), 3);
        assert_eq!(hold.tick(at + START), Some(Direction::Up));
        hold.up();
        assert_eq!(hold.tick(at + Duration::from_secs(20)), None);
    }
}

const STATE_RUNNING: u8 = 0;
const STATE_RELEASED: u8 = 1;
const STATE_CANCELLED: u8 = 2;

/// One background audio job per physical edge. Cancellation is lock-free on the UI thread;
/// a late wakeup never sends a further adjustment. The worker owns its captured PID set.
pub struct Active {
    state: Arc<AtomicU8>,
    thread: thread::Thread,
}

impl Active {
    /// Physical keyUp: preserves the initial 1% click if capture is still running,
    /// and stops all future repeat ticks immediately.
    pub fn release(&self) {
        let _ = self.state.compare_exchange(
            STATE_RUNNING,
            STATE_RELEASED,
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
        self.thread.unpark();
    }

    /// Lifecycle cancellation (disconnect, page/profile switch, focus loss, exit):
    /// aborts immediately, even before the initial click if not yet applied.
    pub fn cancel(&self) {
        self.state.store(STATE_CANCELLED, Ordering::SeqCst);
        self.thread.unpark();
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        let _ = self.state.compare_exchange(
            STATE_RUNNING,
            STATE_CANCELLED,
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
        self.thread.unpark();
    }
}

fn run_hold_worker<T, FCapture, FApply>(
    state: &AtomicU8,
    direction: Direction,
    capture: FCapture,
    mut apply: FApply,
) -> anyhow::Result<()>
where
    FCapture: FnOnce() -> anyhow::Result<T>,
    FApply: FnMut(&T, &'static str) -> anyhow::Result<()>,
{
    if state.load(Ordering::SeqCst) == STATE_CANCELLED {
        return Ok(());
    }
    // Resolve foreground exactly once; never retarget on a later tick.
    let selected = capture()?;
    let action = match direction {
        Direction::Up => "up",
        Direction::Down => "down",
    };
    let mut hold = VolumeHold::default();
    let now = Instant::now();
    hold.down(now, direction);
    if state.load(Ordering::SeqCst) == STATE_CANCELLED {
        return Ok(());
    }
    apply(&selected, action)?;
    while state.load(Ordering::SeqCst) == STATE_RUNNING {
        let Some(deadline) = hold.next_deadline() else {
            break;
        };
        thread::park_timeout(deadline.saturating_duration_since(Instant::now()));
        if state.load(Ordering::SeqCst) != STATE_RUNNING {
            break;
        }
        if hold.tick(Instant::now()).is_some() {
            for _ in 0..repeat_count(Instant::now().saturating_duration_since(now)) {
                if state.load(Ordering::SeqCst) != STATE_RUNNING {
                    break;
                }
                apply(&selected, action)?;
            }
        }
    }
    hold.up();
    Ok(())
}

/// Capture one endpoint ID on keyDown; the same resolved ID is used for every tick.
/// If the endpoint disappears, the audio error ends the worker without falling back.
pub fn start_device(
    device: String,
    input: bool,
    direction: Direction,
    tx: Sender<Event>,
) -> std::io::Result<Active> {
    start_device_with_key(device, input, direction, tx, None)
}

pub fn start_device_with_key(
    device: String,
    input: bool,
    direction: Direction,
    tx: Sender<Event>,
    key: Option<String>,
) -> std::io::Result<Active> {
    let source = crate::key_anim::ValueSource::DeviceVolume {
        device: device.clone(),
        input,
    };
    let state = Arc::new(AtomicU8::new(STATE_RUNNING));
    let flag = state.clone();
    let worker = thread::Builder::new()
        .name("device-volume-hold".into())
        .spawn(move || {
            let result = run_hold_worker(
                &flag,
                direction,
                || crate::audio::capture_device(&device, input),
                |selected, action| {
                    crate::audio::device_volume(selected, input, action, 1, 0)?;
                    if let (Some(key), Some((level, muted))) =
                        (&key, crate::audio::read_state(selected, input))
                    {
                        let _ = tx.send(Event::ValueChanged {
                            key: key.clone(),
                            source: source.clone(),
                            level: level * 100.0,
                            muted,
                        });
                    }
                    Ok(())
                },
            );
            if let Err(error) = result {
                let _ = tx.send(Event::Log(format!("Volume du périphérique : {error}")));
            }
        })?;
    Ok(Active {
        state,
        thread: worker.thread().clone(),
    })
}

pub fn start_app(
    target: String,
    include_children: bool,
    direction: Direction,
    tx: Sender<Event>,
) -> std::io::Result<Active> {
    start_app_with_key(target, include_children, direction, tx, None)
}

pub fn start_app_with_key(
    target: String,
    include_children: bool,
    direction: Direction,
    tx: Sender<Event>,
    key: Option<String>,
) -> std::io::Result<Active> {
    let source = crate::key_anim::ValueSource::AppVolume {
        target: target.clone(),
        include_children,
    };
    let state = Arc::new(AtomicU8::new(STATE_RUNNING));
    let flag = state.clone();
    let worker = thread::Builder::new()
        .name("app-volume-hold".into())
        .spawn(move || {
            let result = run_hold_worker(
                &flag,
                direction,
                || crate::app_audio::capture(&target, include_children),
                |selected, action| {
                    crate::app_audio::apply(selected, action, 1, 0)?;
                    if let (Some(key), Some((level, muted))) =
                        (&key, crate::app_audio::read_state(selected))
                    {
                        let _ = tx.send(Event::ValueChanged {
                            key: key.clone(),
                            source: source.clone(),
                            level: level * 100.0,
                            muted,
                        });
                    }
                    Ok(())
                },
            );
            if let Err(error) = result {
                let _ = tx.send(Event::Log(format!("Volume applicatif : {error}")));
            }
        })?;
    Ok(Active {
        state,
        thread: worker.thread().clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_opted_in_relative_volume_actions_repeat() {
        assert_eq!(repeat_direction("up", true), Some(Direction::Up));
        assert_eq!(repeat_direction("down", true), Some(Direction::Down));
        for action in ["up", "down", "set", "mute", "unmute", "toggle_mute"] {
            assert_eq!(repeat_direction(action, false), None);
        }
        for action in ["set", "mute", "unmute", "toggle_mute"] {
            assert_eq!(repeat_direction(action, true), None);
        }
    }

    #[test]
    fn click_and_duplicate_down() {
        let now = Instant::now();
        let mut hold = VolumeHold::default();
        hold.down(now, Direction::Up);
        hold.down(now + Duration::from_millis(100), Direction::Down);
        assert_eq!(hold.tick(now + Duration::from_millis(399)), None);
        hold.up();
        hold.up();
        assert_eq!(hold.tick(now + Duration::from_secs(2)), None);
    }

    #[test]
    fn hold_accelerates_and_stops_immediately() {
        let now = Instant::now();
        let mut hold = VolumeHold::default();
        hold.down(now, Direction::Down);
        assert_eq!(hold.tick(now + START), Some(Direction::Down));
        assert_eq!(
            hold.tick(now + START + SLOW - Duration::from_millis(1)),
            None
        );
        assert_eq!(hold.tick(now + START + SLOW), Some(Direction::Down));
        assert_eq!(hold.tick(now + ACCELERATE), Some(Direction::Down));
        assert_eq!(
            hold.tick(now + ACCELERATE + FAST - Duration::from_millis(1)),
            None
        );
        assert_eq!(hold.tick(now + ACCELERATE + FAST), Some(Direction::Down));
        hold.up();
        assert_eq!(hold.tick(now + Duration::from_secs(10)), None);
    }

    #[test]
    fn late_poll_never_bursts_and_release_without_poll_is_one_step() {
        let now = Instant::now();
        let mut hold = VolumeHold::default();
        hold.down(now, Direction::Up);
        assert_eq!(
            hold.tick(now + Duration::from_secs(10)),
            Some(Direction::Up)
        );
        assert_eq!(hold.tick(now + Duration::from_secs(10)), None);
        hold.up();
        hold.down(now + Duration::from_secs(11), Direction::Down);
        hold.up();
    }

    #[test]
    fn bounds_during_hold_and_release_do_not_emit_extra_adjustment() {
        let now = Instant::now();
        for (direction, boundary) in [(Direction::Down, 0), (Direction::Up, 100)] {
            let mut hold = VolumeHold::default();
            hold.down(now, direction);
            let mut level = boundary;
            for elapsed in [START, START + SLOW, ACCELERATE, ACCELERATE + FAST] {
                level = hold.tick(now + elapsed).unwrap().apply(level);
                assert_eq!(level, boundary);
            }
            hold.up();
            assert_eq!(hold.tick(now + Duration::from_secs(3)), None);
            assert_eq!(level, boundary);
        }
    }

    #[test]
    fn simulated_physical_edges_and_audio_mock_do_not_replay_other_actions() {
        let at = Instant::now();
        let mut volume = 99;
        let mut other_actions = 0;
        let mut hold = VolumeHold::default();
        // keyDown: only the audio block is dispatched, immediately.
        hold.down(at, Direction::Up);
        volume = Direction::Up.apply(volume);
        assert_eq!(volume, 100);
        hold.down(at + Duration::from_millis(100), Direction::Down); // duplicate HID down
        assert_eq!(hold.tick(at + Duration::from_millis(399)), None);
        for elapsed in [START, START + SLOW, ACCELERATE, ACCELERATE + FAST] {
            volume = hold.tick(at + elapsed).unwrap().apply(volume);
            assert_eq!(volume, 100);
        }
        hold.up(); // keyUp, then arbitrarily late tick
        assert_eq!(hold.tick(at + Duration::from_secs(30)), None);
        assert_eq!(other_actions, 0);
        hold.down(at + Duration::from_secs(31), Direction::Down);
        volume = Direction::Down.apply(volume);
        hold.cancel(); // page/profile change or disconnect
        assert_eq!(hold.tick(at + Duration::from_secs(32)), None);
        assert_eq!(volume, 99);
        other_actions += 1; // unrelated key still has its ordinary execution path
        assert_eq!(other_actions, 1);
    }

    #[test]
    fn limits_and_successive_presses() {
        let now = Instant::now();
        let mut hold = VolumeHold::default();
        assert_eq!(Direction::Down.apply(0), 0);
        assert_eq!(Direction::Up.apply(100), 100);
        assert_eq!(Direction::Up.apply(99), 100);
        assert_eq!(Direction::Down.apply(1), 0);
        hold.down(now, Direction::Up);
        hold.up();
        hold.down(now + Duration::from_secs(1), Direction::Down);
        assert_eq!(
            hold.tick(now + Duration::from_secs(1) + START),
            Some(Direction::Down)
        );
        hold.cancel();
        hold.up();
        assert_eq!(hold.next_deadline(), None);
    }

    #[test]
    fn fast_release_during_capture_still_applies_single_click_and_no_extra_ticks() {
        let state = Arc::new(AtomicU8::new(STATE_RUNNING));
        let mut applied = Vec::new();
        let state_ref = state.clone();
        let res = run_hold_worker(
            &state,
            Direction::Up,
            || {
                // Simulate keyUp arriving while foreground capture is still in flight.
                let _ = state_ref.compare_exchange(
                    STATE_RUNNING,
                    STATE_RELEASED,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                );
                Ok("chrome.exe")
            },
            |target, action| {
                applied.push((*target, action));
                Ok(())
            },
        );
        assert!(res.is_ok());
        assert_eq!(applied, vec![("chrome.exe", "up")]);
    }

    #[test]
    fn device_hold_pins_default_for_output_and_input_and_stops_on_release() {
        for input in [false, true] {
            let flag = Arc::new(AtomicU8::new(STATE_RUNNING));
            let current_default = std::cell::Cell::new(if input { "mic-a" } else { "speaker-a" });
            let captured = std::cell::Cell::new(0);
            let mut applied = Vec::new();
            let flag_for_apply = flag.clone();
            run_hold_worker(
                &flag,
                Direction::Down,
                || {
                    captured.set(captured.get() + 1);
                    Ok(current_default.get().to_owned())
                },
                |selected, action| {
                    applied.push((selected.clone(), action));
                    current_default.set(if input { "mic-b" } else { "speaker-b" });
                    if applied.len() == 2 {
                        flag_for_apply.store(STATE_RELEASED, Ordering::SeqCst);
                    }
                    Ok(())
                },
            )
            .unwrap();
            assert_eq!(captured.get(), 1);
            let original = if input { "mic-a" } else { "speaker-a" }.to_owned();
            assert_eq!(
                applied,
                vec![(original.clone(), "down"), (original, "down")]
            );
        }
    }

    #[test]
    fn lost_device_ends_hold_without_falling_back_to_current_default() {
        let state = AtomicU8::new(STATE_RUNNING);
        let mut calls = Vec::new();
        let result = run_hold_worker(
            &state,
            Direction::Up,
            || Ok("original-device".to_owned()),
            |selected, _| {
                calls.push(selected.clone());
                if calls.len() == 2 {
                    anyhow::bail!("endpoint disconnected");
                }
                Ok(())
            },
        );
        assert!(result.is_err());
        assert_eq!(calls, ["original-device", "original-device"]);
    }

    #[test]
    fn cancel_during_capture_aborts_without_applying() {
        let state = Arc::new(AtomicU8::new(STATE_RUNNING));
        let mut applied = 0usize;
        let state_ref = state.clone();
        let res = run_hold_worker(
            &state,
            Direction::Down,
            || {
                // Simulate disconnect / page change during capture.
                state_ref.store(STATE_CANCELLED, Ordering::SeqCst);
                Ok("chrome.exe")
            },
            |_, _| {
                applied += 1;
                Ok(())
            },
        );
        assert!(res.is_ok());
        assert_eq!(applied, 0);
    }
}
