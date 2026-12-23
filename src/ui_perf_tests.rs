//! Banc de mesure (à la demande : `NOVYDECK_PERF=1`) : temps d'image et de tick, sans seuil,
//! pour comparer deux versions sur la même machine.
use super::*;

const SIZE: Vec2 = Vec2::new(1366.0, 768.0);

fn enabled() -> bool {
    std::env::var_os("NOVYDECK_PERF").is_some()
}
fn ms(run: impl FnOnce()) -> f64 {
    let start = Instant::now();
    run();
    start.elapsed().as_secs_f64() * 1000.0
}
fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}
/// Deux pages de 15 touches ordinaires.
fn two_pages() -> Harness {
    let mut h = Harness::new();
    let commands = ["play_pause", "next", "previous", "volume_up", "volume_down"];
    let mut pages = Vec::new();
    for (p, id) in ["perf-a", "perf-b"].into_iter().enumerate() {
        let mut page = crate::model::Page::new(id.into(), id.into(), false);
        page.keys = (0..15)
            .map(|i| Key {
                label: format!("{id} {i}"),
                background: true,
                color: [40 + 8 * i as u8, 60 + 90 * p as u8, 120],
                steps: vec![Step::Media {
                    command: commands[(i + p) % commands.len()].into(),
                }],
                ..Key::default()
            })
            .collect();
        pages.push(page);
    }
    let active = h.app.config.active;
    h.app.config.profiles[active].pages = pages;
    h.app.config.page = "perf-a".into();
    h.app.applied = h.app.config.clone();
    h
}

#[test]
fn perf_report() {
    if !enabled() {
        return;
    }
    let mut lines = Vec::new();
    let mut h = two_pages();
    h.warm(SIZE);
    let idle: Vec<f64> = (0..60)
        .map(|_| ms(|| drop(h.frame(SIZE, vec![]))))
        .collect();
    lines.push(format!(
        "page principale, image au repos : {:.2} ms",
        median(idle)
    ));
    let (mut first, mut back) = (Vec::new(), Vec::new());
    for round in 0..6 {
        h.app.config.page = if round % 2 == 0 { "perf-b" } else { "perf-a" }.into();
        let time = ms(|| drop(h.frame(SIZE, vec![])));
        if round == 0 {
            first.push(time)
        } else {
            back.push(time)
        }
        h.warm(SIZE);
    }
    lines.push(format!(
        "changement de page, première image (1re visite) : {:.2} ms",
        median(first)
    ));
    lines.push(format!(
        "changement de page, première image (retour) : {:.2} ms",
        median(back)
    ));
    for count in [10, 60] {
        let mut h = Harness::new();
        h.app.show_workflow = true;
        h.app.config.keys_mut()[0].steps = (0..count)
            .map(|i| {
                if i % 5 == 4 {
                    Step::Repeat {
                        count: 2,
                        steps: vec![Step::Delay { ms: 100 + i }],
                    }
                } else {
                    Step::Delay { ms: 100 + i }
                }
            })
            .collect();
        h.warm(SIZE);
        let frames: Vec<f64> = (0..40)
            .map(|_| ms(|| drop(h.frame(SIZE, vec![]))))
            .collect();
        lines.push(format!(
            "Atelier, {count} blocs : {:.2} ms par image",
            median(frames)
        ));
    }
    let h = two_pages();
    let state = std::sync::Mutex::new(h.app);
    let ticks: Vec<f64> = (0..200)
        .map(|_| ms(|| super::super::run_tick(&state)))
        .collect();
    lines.push(format!(
        "tick de fond : médiane {:.3} ms, total de 200 : {:.1} ms",
        median(ticks.clone()),
        ticks.iter().sum::<f64>()
    ));
    lines.extend(details());
    for line in lines {
        println!("PERF {line}");
    }
}

/// Coût des étapes d'une touche, pour savoir où va le temps.
fn details() -> Vec<String> {
    let mut lines = Vec::new();
    let mut h = two_pages();
    h.warm(SIZE);
    let mut each = |name: &str, count: usize, run: &mut dyn FnMut(&mut App)| {
        let samples = (0..count).map(|_| ms(|| run(&mut h.app))).collect();
        lines.push(format!("  {name} : {:.3} ms", median(samples)));
    };
    each("police", 9, &mut |_| drop(crate::key_render::font()));
    each("rendu d'une touche", 9, &mut |app| {
        drop(crate::key_render::preview(&app.presented_key(1), 126))
    });
    each("15 × presented_key", 9, &mut |app| {
        for i in 0..15 {
            drop(app.presented_key(i));
        }
    });
    each("15 × métadonnées de fichier", 9, &mut |app| {
        for _ in 0..15 {
            let _ = std::fs::metadata(&app.path);
        }
    });
    each("15 × validation", 9, &mut |app| {
        for key in app.config.keys() {
            let _ = crate::model::validate_key_in_profile(
                key,
                &app.config,
                &app.config.profiles[app.config.active],
            );
        }
    });
    each("copie de la configuration", 9, &mut |app| {
        drop(app.config.clone())
    });
    each("liste des modèles", 9, &mut |_| {
        drop(crate::catalog::presets())
    });
    each("actions de la bibliothèque", 9, &mut |_| {
        for i in 0..crate::automation::NAMES.len() {
            drop(crate::catalog::library_action(i, "x"));
        }
    });
    each("chemins des icônes de la bibliothèque", 9, &mut |_| {
        for i in 0..crate::automation::NAMES.len() {
            let key = crate::catalog::library_action(i, "x");
            drop(
                crate::key_icons::animated_default(&key)
                    .and_then(|icon| icon.path(icon.rest(false))),
            );
        }
    });
    // Sections de l'image complète.
    let mut h = two_pages();
    h.warm(SIZE);
    for (name, run) in [
        (
            "header",
            (|a: &mut App, c: &egui::Context| a.header(c)) as fn(&mut App, &egui::Context),
        ),
        ("footer", |a, c| a.footer(c)),
        ("sidebar", |a, c| a.sidebar(c)),
        ("catalog", |a, c| a.catalog(c)),
        ("editor", |a, c| a.editor(c)),
        ("deck", |a, c| a.deck(c)),
        ("housekeeping", |a, _| a.housekeeping()),
        ("extras", |a, c| a.extras(c)),
        ("windows", |a, c| a.windows(c)),
    ] {
        let app = &mut h.app;
        let mut samples = Vec::new();
        for _ in 0..9 {
            let _ = h.ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
                    ..Default::default()
                },
                |ctx| samples.push(ms(|| run(app, ctx))),
            );
        }
        lines.push(format!("  section {name} : {:.2} ms", median(samples)));
    }
    lines
}

/// Pellicule d'un changement de page (avec `NOVYDECK_PERF` et `NOVYDECK_UI_OUTPUT`).
#[test]
fn page_change_filmstrip() {
    let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT").filter(|_| enabled()) else {
        return;
    };
    let mut h = two_pages();
    h.app.preferences.reduce_motion = false;
    for _ in 0..12 {
        h.warm(SIZE);
    }
    h.app.config.page = "perf-b".into();
    for step in 0..9 {
        let output = h.frame(SIZE, vec![]);
        let path = PathBuf::from(&dir).join(format!("page-{step}.png"));
        h.png(SIZE, output, &path);
    }
}
