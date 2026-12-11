//! Mesure de fluidité (opt-in via `NOVYDECK_FRAME_STATS=1`) : attente du verrou `App` côté UI,
//! durée de `update`, intervalle entre frames, et tenue du verrou par `background_tick`.
//! Sans la variable, aucune horloge n'est lue et rien n'est alloué.
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

const KEEP: usize = 600;
const REPORT_EVERY: Duration = Duration::from_secs(5);
const SLOW_WAIT_MS: f32 = 4.0;

pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("NOVYDECK_FRAME_STATS").is_ok_and(|v| v == "1"))
}

#[derive(Default)]
pub struct Window {
    waits: Vec<f32>,
    updates: Vec<f32>,
    intervals: Vec<f32>,
    holds: Vec<f32>,
    /// Intervalle − (attente + update) : tessellation, peinture, présentation, attente d'événements.
    outsides: Vec<f32>,
    paints: Vec<f32>,
    presents: Vec<f32>,
    /// Repaints à l'origine des frames, par « fichier:ligne ».
    causes: BTreeMap<String, u32>,
    steps: BTreeMap<&'static str, f32>,
    /// Durée par section de `App::frame` (une valeur par image et par section).
    sections: BTreeMap<&'static str, Vec<f32>>,
}

fn push(v: &mut Vec<f32>, x: f32) {
    if v.len() >= KEEP {
        v.remove(0);
    }
    v.push(x);
}

/// (moyenne, p95, max) en ms ; `None` si vide.
pub fn summarize(samples: &[f32]) -> Option<(f32, f32, f32)> {
    if samples.is_empty() {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let avg = sorted.iter().sum::<f32>() / sorted.len() as f32;
    let rank = ((sorted.len() as f32 * 0.95).ceil() as usize).clamp(1, sorted.len());
    Some((avg, sorted[rank - 1], sorted[sorted.len() - 1]))
}

fn part(label: &str, samples: &[f32]) -> String {
    match summarize(samples) {
        Some((a, p, m)) => format!("{label} moy {a:.1} p95 {p:.1} max {m:.1} ms"),
        None => format!("{label} -"),
    }
}

impl Window {
    pub fn frame(&mut self, wait_ms: f32, update_ms: f32, interval_ms: Option<f32>) {
        push(&mut self.waits, wait_ms);
        push(&mut self.updates, update_ms);
        if let Some(i) = interval_ms {
            push(&mut self.intervals, i);
            push(&mut self.outsides, (i - wait_ms - update_ms).max(0.0));
        }
    }
    /// Durées de peinture et de présentation (vsync inclus) mesurées dans egui-wgpu.
    pub fn paint(&mut self, paint_ms: f32, present_ms: f32) {
        push(&mut self.paints, paint_ms);
        push(&mut self.presents, present_ms);
    }
    /// Sections de `update` d'une image : cumule par nom (une section peut apparaître deux fois).
    pub fn sections(&mut self, steps: &[(&'static str, f32)]) {
        let mut per_frame: BTreeMap<&'static str, f32> = BTreeMap::new();
        for (name, ms) in steps {
            *per_frame.entry(name).or_insert(0.0) += *ms;
        }
        for (name, ms) in per_frame {
            push(self.sections.entry(name).or_default(), ms);
        }
    }
    /// Les 5 sections les plus lentes en moyenne : « catalog moy 4.2 p95 6.0, … ».
    fn top_sections(&self) -> String {
        let mut all: Vec<(&str, f32, f32)> = self
            .sections
            .iter()
            .filter_map(|(n, v)| summarize(v).map(|(a, p, _)| (*n, a, p)))
            .collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        if all.is_empty() {
            return "-".into();
        }
        all.iter()
            .take(5)
            .map(|(n, a, p)| format!("{n} moy {a:.1} p95 {p:.1}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub fn cause(&mut self, source: String) {
        *self.causes.entry(source).or_insert(0) += 1;
    }
    /// Les 3 sources de repaint les plus fréquentes : « motion.rs:328 ×120, … ».
    fn top_causes(&self) -> String {
        let mut all: Vec<_> = self.causes.iter().collect();
        all.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        if all.is_empty() {
            return "-".into();
        }
        all.iter()
            .take(3)
            .map(|(s, n)| format!("{s} ×{n}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
    /// `steps` : (nom, durée ms) des sous-étapes d'un tick ; `hold_ms` : durée totale sous verrou.
    pub fn tick(&mut self, hold_ms: f32, steps: &[(&'static str, f32)]) {
        if hold_ms > 0.0 {
            push(&mut self.holds, hold_ms);
        }
        for (name, ms) in steps {
            let slot = self.steps.entry(name).or_insert(0.0);
            if *ms > *slot {
                *slot = *ms;
            }
        }
    }
    /// Construit la ligne de journal et vide la fenêtre ; `None` si rien à dire.
    pub fn report(&mut self) -> Option<String> {
        if self.updates.is_empty() && self.holds.is_empty() {
            return None;
        }
        let slow = self.waits.iter().filter(|w| **w > SLOW_WAIT_MS).count();
        let slowest = self
            .steps
            .iter()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(n, ms)| format!("{n} {ms:.1} ms"))
            .unwrap_or_else(|| "-".into());
        let line = format!(
            "frame-stats : {} ; {} ; {} ; {} ; {} ; {} ; repaints : {} ; sections update : {} ; verrou tick : {} ; attentes > {SLOW_WAIT_MS} ms : {slow}/{} ; étape la plus lente : {slowest}",
            part("attente verrou", &self.waits),
            part("update", &self.updates),
            part("intervalle", &self.intervals),
            part("hors update", &self.outsides),
            part("peinture", &self.paints),
            part("présentation", &self.presents),
            self.top_causes(),
            self.top_sections(),
            part("tenue", &self.holds),
            self.waits.len(),
        );
        *self = Self::default();
        Some(line)
    }
}

struct Shared {
    window: Window,
    last_report: Instant,
    last_frame: Option<Instant>,
}

fn shared() -> &'static Mutex<Shared> {
    static S: OnceLock<Mutex<Shared>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(Shared {
            window: Window::default(),
            last_report: Instant::now(),
            last_frame: None,
        })
    })
}

/// Enregistre la peinture/présentation accumulée par egui-wgpu et les sources de repaint de la frame.
pub fn record_paint(causes: impl IntoIterator<Item = String>) {
    let paint = eframe::egui_wgpu::paint_stats::take();
    let mut s = shared().lock().unwrap_or_else(|e| e.into_inner());
    if let Some((paint_ms, present_ms)) = paint {
        s.window.paint(paint_ms, present_ms);
    }
    for c in causes {
        s.window.cause(c);
    }
}

pub fn record_frame(started: Instant, locked: Instant, finished: Instant) {
    let mut s = shared().lock().unwrap_or_else(|e| e.into_inner());
    let interval = s
        .last_frame
        .map(|p| started.duration_since(p).as_secs_f32() * 1000.0);
    s.last_frame = Some(started);
    s.window.frame(
        locked.duration_since(started).as_secs_f32() * 1000.0,
        finished.duration_since(locked).as_secs_f32() * 1000.0,
        interval,
    );
}

pub fn record_sections(steps: &[(&'static str, f32)]) {
    shared()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .window
        .sections(steps);
}

pub fn record_tick(hold_ms: f32, steps: &[(&'static str, f32)]) {
    shared()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .window
        .tick(hold_ms, steps);
}

/// Appelé par le thread de tick : renvoie la ligne si 5 s se sont écoulées.
pub fn take_report() -> Option<String> {
    let mut s = shared().lock().unwrap_or_else(|e| e.into_inner());
    if s.last_report.elapsed() < REPORT_EVERY {
        return None;
    }
    s.last_report = Instant::now();
    s.window.report()
}

/// Chronomètre de sous-étapes ; inerte (aucune lecture d'horloge) quand la mesure est coupée.
pub struct StepTimer {
    on: bool,
    start: Option<Instant>,
    mark: Option<Instant>,
    pub steps: Vec<(&'static str, f32)>,
}

impl StepTimer {
    pub fn new() -> Self {
        let on = enabled();
        let now = on.then(Instant::now);
        Self {
            on,
            start: now,
            mark: now,
            steps: Vec::new(),
        }
    }
    pub fn step(&mut self, name: &'static str) {
        if !self.on {
            return;
        }
        let now = Instant::now();
        if let Some(m) = self.mark {
            self.steps
                .push((name, now.duration_since(m).as_secs_f32() * 1000.0));
        }
        self.mark = Some(now);
    }
    pub fn finish(self) {
        if let Some(start) = self.start {
            record_tick(start.elapsed().as_secs_f32() * 1000.0, &self.steps);
        }
    }
}

impl StepTimer {
    /// Fin d'une image `update` : enregistre les sections (pas un tick).
    pub fn finish_sections(self) {
        if self.start.is_some() {
            record_sections(&self.steps);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarize_gives_average_p95_and_max() {
        let v: Vec<f32> = (1..=100).map(|n| n as f32).collect();
        let (avg, p95, max) = summarize(&v).unwrap();
        assert!((avg - 50.5).abs() < 1e-3);
        assert_eq!(p95, 95.0);
        assert_eq!(max, 100.0);
        assert!(summarize(&[]).is_none());
    }

    #[test]
    fn report_counts_slow_waits_and_names_slowest_step() {
        let mut w = Window::default();
        w.frame(1.0, 5.0, None);
        w.frame(6.0, 7.0, Some(16.0));
        w.frame(9.0, 4.0, Some(17.0));
        w.tick(12.0, &[("autosave", 8.0), ("plugins", 2.0)]);
        w.tick(3.0, &[("autosave", 1.0), ("plugins", 2.5)]);
        let line = w.report().unwrap();
        assert!(line.contains("> 4 ms : 2/3"), "{line}");
        assert!(
            line.contains("étape la plus lente : autosave 8.0 ms"),
            "{line}"
        );
        assert!(w.report().is_none(), "la fenêtre est vidée après rapport");
    }

    #[test]
    fn report_aggregates_outside_paint_and_causes() {
        let mut w = Window::default();
        w.frame(1.0, 4.0, None);
        w.frame(1.0, 4.0, Some(20.0));
        w.frame(2.0, 3.0, Some(10.0));
        w.paint(8.0, 6.0);
        for s in ["motion.rs:328", "motion.rs:328", "ui.rs:10"] {
            w.cause(s.into());
        }
        assert_eq!(w.outsides, vec![15.0, 5.0]);
        assert_eq!(w.top_causes(), "motion.rs:328 ×2, ui.rs:10 ×1");
        let line = w.report().unwrap();
        assert!(line.contains("hors update moy 10.0"), "{line}");
        assert!(line.contains("peinture moy 8.0"), "{line}");
        assert!(line.contains("repaints : motion.rs:328 ×2"), "{line}");
    }

    #[test]
    fn report_lists_five_slowest_sections() {
        let mut w = Window::default();
        w.frame(0.0, 1.0, None);
        for _ in 0..2 {
            w.sections(&[
                ("a", 1.0),
                ("b", 9.0),
                ("c", 3.0),
                ("d", 4.0),
                ("e", 5.0),
                ("f", 6.0),
                ("b", 1.0),
            ]);
        }
        let line = w.report().unwrap();
        assert!(
            line.contains("sections update : b moy 10.0 p95 10.0, f moy 6.0"),
            "{line}"
        );
        assert!(!line.contains("a moy"), "{line}");
    }

    #[test]
    fn window_is_bounded() {
        let mut w = Window::default();
        for n in 0..(KEEP + 50) {
            w.frame(n as f32, 1.0, None);
        }
        assert_eq!(w.waits.len(), KEEP);
        assert_eq!(w.waits[0], 50.0);
    }

    #[test]
    fn timer_is_inert_when_disabled() {
        if !enabled() {
            let mut t = StepTimer::new();
            t.step("x");
            assert!(t.steps.is_empty());
        }
    }
}
