//! Opt-in, clock-driven volume hold cadence. The caller applies each emitted 1% delta
//! directly to audio; it must not dispatch the enclosing key's automation again.
use std::time::{Duration, Instant};

const START: Duration = Duration::from_millis(400);
const SLOW: Duration = Duration::from_millis(180);
const FAST: Duration = Duration::from_millis(60);
const ACCELERATE: Duration = Duration::from_millis(1500);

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

    /// A brief click produces exactly one 1% delta, even if polling was delayed.
    /// Releasing a held key prevents all later ticks.
    pub fn up(&mut self) -> Option<Direction> {
        let press = self.press.take()?;
        (!press.repeated).then_some(press.direction)
    }

    pub fn cancel(&mut self) {
        self.press = None;
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.press.as_ref().map(|press| press.next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_and_duplicate_down() {
        let now = Instant::now();
        let mut hold = VolumeHold::default();
        hold.down(now, Direction::Up);
        hold.down(now + Duration::from_millis(100), Direction::Down);
        assert_eq!(hold.tick(now + Duration::from_millis(399)), None);
        assert_eq!(hold.up(), Some(Direction::Up));
        assert_eq!(hold.up(), None);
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
        assert_eq!(hold.up(), None);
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
        assert_eq!(hold.up(), None);
        hold.down(now + Duration::from_secs(11), Direction::Down);
        assert_eq!(hold.up(), Some(Direction::Down));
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
        assert_eq!(hold.up(), Some(Direction::Up));
        hold.down(now + Duration::from_secs(1), Direction::Down);
        assert_eq!(
            hold.tick(now + Duration::from_secs(1) + START),
            Some(Direction::Down)
        );
        hold.cancel();
        assert_eq!(hold.up(), None);
    }
}
