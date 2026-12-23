//! Widgets dessinés par NovyDeck : heure, date et état du PC, sans aucun plugin.
//!
//! Un seul fil les relit, et seulement si la page affichée en contient. Il ne prévient
//! l'interface que lorsque le texte affiché change : une touche immobile ne coûte rien.
use crate::i18n::tr;
use crate::model::{Key, Step};
use crate::Event;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

pub const KINDS: [&str; 6] = ["clock", "date", "cpu", "ram", "disk", "battery"];

/// Ce qu'un widget affiche.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub text: String,
    /// Ligne discrète sous la valeur.
    pub caption: String,
    /// Jauge de 0 à 100 ; absente pour l'heure et la date.
    pub level: Option<u8>,
    /// Niveau qui mérite l'attention : presque plein, ou batterie presque vide.
    pub alert: bool,
}

/// Widget dessiné sur cette touche : son premier bloc, sauf si une image le remplace.
pub fn of(key: &Key) -> Option<&str> {
    if !key.image.is_empty() || key.display_kind.is_some() || key.plugin.is_some() {
        return None;
    }
    match key.steps.first()? {
        Step::Widget { widget } => Some(widget),
        _ => None,
    }
}
pub fn name(widget: &str) -> &'static str {
    match widget {
        "clock" => "Widget : heure",
        "date" => "Widget : date",
        "cpu" => "Widget : processeur",
        "ram" => "Widget : mémoire",
        "disk" => "Widget : disque",
        _ => "Widget : batterie",
    }
}
/// Nom court, pour une liste où le mot « widget » est déjà écrit.
pub fn short(widget: &str) -> &'static str {
    match widget {
        "clock" => tr("Heure"),
        "date" => tr("Date"),
        "cpu" => tr("Processeur"),
        "ram" => tr("Mémoire"),
        "disk" => tr("Disque"),
        _ => tr("Batterie"),
    }
}
fn weekday(day: u16) -> &'static str {
    match day {
        0 => tr("dim."),
        1 => tr("lun."),
        2 => tr("mar."),
        3 => tr("mer."),
        4 => tr("jeu."),
        5 => tr("ven."),
        _ => tr("sam."),
    }
}
fn month(month: u16) -> &'static str {
    match month {
        1 => tr("janv."),
        2 => tr("févr."),
        3 => tr("mars"),
        4 => tr("avr."),
        5 => tr("mai"),
        6 => tr("juin"),
        7 => tr("juil."),
        8 => tr("août"),
        9 => tr("sept."),
        10 => tr("oct."),
        11 => tr("nov."),
        _ => tr("déc."),
    }
}
/// (jour de la semaine, jour, mois, heure, minute)
type Moment = (u16, u16, u16, u16, u16);
fn clock((week, day, m, hour, minute): Moment) -> Reading {
    Reading {
        text: format!("{hour:02}:{minute:02}"),
        caption: format!("{} {day} {}", weekday(week), month(m)),
        ..Reading::default()
    }
}
fn date((week, day, m, ..): Moment) -> Reading {
    Reading {
        text: day.to_string(),
        caption: format!("{} · {}", weekday(week), month(m)),
        ..Reading::default()
    }
}
fn gauge(widget: &str, level: Option<u8>) -> Reading {
    Reading {
        text: level.map_or("–".into(), |level| format!("{level} %")),
        caption: match widget {
            "cpu" => tr("Processeur"),
            "ram" => tr("Mémoire"),
            "disk" => "C:",
            _ => tr("Batterie"),
        }
        .into(),
        level: Some(level.unwrap_or(0)),
        alert: level.is_some_and(|level| {
            if widget == "battery" {
                level <= 15
            } else {
                level >= 90
            }
        }),
    }
}
/// Exemple montré dans la bibliothèque, avant toute mesure.
pub fn sample(widget: &str) -> Reading {
    let moment = (3, 23, 12, 10, 42);
    match widget {
        "clock" => clock(moment),
        "date" => date(moment),
        "cpu" => gauge(widget, Some(24)),
        "ram" => gauge(widget, Some(61)),
        "disk" => gauge(widget, Some(48)),
        _ => gauge(widget, Some(82)),
    }
}

static WATCHED: AtomicU8 = AtomicU8::new(0);
static READINGS: Mutex<[Option<Reading>; KINDS.len()]> = Mutex::new([const { None }; KINDS.len()]);
static WAKE: (Mutex<()>, Condvar) = (Mutex::new(()), Condvar::new());

fn position(widget: &str) -> Option<usize> {
    KINDS.iter().position(|kind| *kind == widget)
}
/// Dernière valeur lue.
pub fn reading(widget: &str) -> Reading {
    if cfg!(test) {
        return sample(widget);
    }
    position(widget)
        .and_then(|at| {
            READINGS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(at)
                .cloned()
                .flatten()
        })
        .unwrap_or_else(|| match widget {
            "clock" => clock(system::moment()),
            "date" => date(system::moment()),
            _ => gauge(widget, None),
        })
}
/// Widgets présents dans les touches affichées, sous forme de bits.
fn wanted(keys: &[Key]) -> u8 {
    keys.iter()
        .filter_map(of)
        .filter_map(position)
        .fold(0, |bits, at| bits | 1 << at)
}
/// Suit les widgets de la page affichée.
pub fn watch(keys: &[Key]) {
    let bits = wanted(keys);
    if WATCHED.swap(bits, Ordering::Relaxed) != bits {
        WAKE.1.notify_all();
    }
}
pub fn spawn(events: Sender<Event>) {
    std::thread::spawn(move || {
        let mut cpu = None;
        loop {
            let bits = WATCHED.load(Ordering::Relaxed);
            let guard = WAKE.0.lock().unwrap_or_else(|e| e.into_inner());
            if bits == 0 {
                cpu = None;
                // Aucun widget affiché : le fil dort jusqu'au prochain changement de page.
                drop(WAKE.1.wait_timeout(guard, Duration::from_secs(60)));
                continue;
            }
            drop(guard);
            let mut changed = false;
            for (at, widget) in KINDS.iter().enumerate() {
                if bits & (1 << at) == 0 {
                    continue;
                }
                let new = match *widget {
                    "clock" => clock(system::moment()),
                    "date" => date(system::moment()),
                    "cpu" => gauge(widget, system::cpu(&mut cpu)),
                    "ram" => gauge(widget, system::memory()),
                    "disk" => gauge(widget, system::disk()),
                    _ => gauge(widget, system::battery()),
                };
                let mut readings = READINGS.lock().unwrap_or_else(|e| e.into_inner());
                if readings[at].as_ref() != Some(&new) {
                    readings[at] = Some(new);
                    changed = true;
                }
            }
            if changed && events.send(Event::Widgets).is_err() {
                return;
            }
            // L'heure et la date se relisent à la seconde ; les mesures toutes les deux secondes.
            let pause = if bits & 0b11 == 0 { 2000 } else { 1000 };
            let guard = WAKE.0.lock().unwrap_or_else(|e| e.into_inner());
            drop(WAKE.1.wait_timeout(guard, Duration::from_millis(pause)));
        }
    });
}
/// Part occupée entre deux relevés (repos, total) du processeur.
fn load(before: (u64, u64), after: (u64, u64)) -> Option<u8> {
    let total = after.1.checked_sub(before.1).filter(|total| *total > 0)?;
    let idle = after.0.saturating_sub(before.0).min(total);
    Some(((total - idle) * 100 / total) as u8)
}

mod system {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::SystemInformation::{
        GetLocalTime, GlobalMemoryStatusEx, MEMORYSTATUSEX,
    };
    use windows_sys::Win32::System::Threading::GetSystemTimes;

    pub fn moment() -> super::Moment {
        let mut now = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut now) };
        (now.wDayOfWeek, now.wDay, now.wMonth, now.wHour, now.wMinute)
    }
    pub fn cpu(previous: &mut Option<(u64, u64)>) -> Option<u8> {
        const ZERO: FILETIME = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let (mut idle, mut kernel, mut user) = (ZERO, ZERO, ZERO);
        if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
            return None;
        }
        let ticks = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
        // Le temps du noyau comprend déjà le temps de repos.
        let now = (ticks(idle), ticks(kernel) + ticks(user));
        previous
            .replace(now)
            .and_then(|before| super::load(before, now))
    }
    pub fn memory() -> Option<u8> {
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        (unsafe { GlobalMemoryStatusEx(&mut status) } != 0)
            .then(|| status.dwMemoryLoad.min(100) as u8)
    }
    pub fn disk() -> Option<u8> {
        let path: Vec<u16> = "C:\\\0".encode_utf16().collect();
        let (mut total, mut free) = (0u64, 0u64);
        let read = unsafe {
            GetDiskFreeSpaceExW(path.as_ptr(), std::ptr::null_mut(), &mut total, &mut free)
        };
        (read != 0 && total > 0)
            .then(|| ((total - free.min(total)) as f64 * 100.0 / total as f64) as u8)
    }
    pub fn battery() -> Option<u8> {
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        // 255 : pas de batterie, ou niveau inconnu.
        (unsafe { GetSystemPowerStatus(&mut status) } != 0 && status.BatteryLifePercent <= 100)
            .then_some(status.BatteryLifePercent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(widget: &str) -> Key {
        Key {
            steps: vec![Step::Widget {
                widget: widget.into(),
            }],
            ..Key::default()
        }
    }
    #[test]
    fn only_displayed_widgets_are_measured() {
        assert_eq!(wanted(&[Key::default()]), 0);
        let mut hidden = key("ram");
        hidden.image = "C:\\photo.png".into();
        assert_eq!(wanted(&[key("clock"), key("cpu"), hidden]), 0b101);
        // Un widget peut aussi lancer quelque chose quand on appuie dessus.
        let mut busy = key("date");
        busy.steps.push(Step::Delay { ms: 1 });
        assert_eq!(of(&busy), Some("date"));
    }
    #[test]
    fn values_are_short_and_loads_are_bounded() {
        for widget in KINDS {
            let reading = sample(widget);
            assert!(reading.text.chars().count() <= 5, "{reading:?}");
            assert_eq!(reading.level.is_some(), !matches!(widget, "clock" | "date"));
        }
        assert_eq!(load((100, 1000), (150, 1200)), Some(75));
        assert_eq!(load((100, 1000), (100, 1000)), None);
        assert_eq!(load((100, 1000), (900, 1200)), Some(0));
        assert!(gauge("battery", Some(9)).alert && !gauge("battery", Some(80)).alert);
        assert!(gauge("disk", Some(95)).alert && !gauge("cpu", Some(9)).alert);
        assert!(system::memory().is_some() && system::disk().is_some());
        let (week, day, month, hour, minute) = system::moment();
        assert!(week < 7 && (1..=31).contains(&day) && (1..=12).contains(&month));
        assert!(hour < 24 && minute < 60);
    }
}
