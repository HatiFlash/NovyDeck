use crate::deck::{output_report, vendor_conflict, vendor_running, Deck};
use crate::devices::checkup::{Pattern, Speed};
use crate::devices::report::{self, Report};
use crate::devices::{DeckFix, InputEvent, MAX_INPUTS};
#[cfg(test)]
use crate::key_render::jpeg as render_key;
use crate::{model::Config, Event};
#[cfg(test)]
use ab_glyph::FontArc;
use anyhow::Result;
use hidapi::HidApi;
use std::{path::PathBuf, sync::Arc};
use std::{
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    time::{Duration, Instant},
};

/// Écart minimal entre deux images animées, quel que soit le deck : 250 images/s au plus.
const MIN_IMAGE_GAP: Duration = Duration::from_millis(4);

/// Image à montrer maintenant et prochaine échéance. Une touche en retard saute des images : son
/// animation garde sa vitesse au lieu de passer au ralenti.
fn frame_in_time(
    now: Instant,
    due: Instant,
    next: usize,
    delay: impl Fn(usize) -> Duration,
    count: usize,
) -> (usize, Instant) {
    let (mut index, mut at) = (next % count, due);
    for _ in 0..count {
        let end = at + delay(index);
        if end > now {
            return (index, end);
        }
        at = end;
        index = (index + 1) % count;
    }
    // Plus d'un tour de retard (deck occupé, page appliquée) : on repart de maintenant.
    (index, now + delay(index))
}

/// Pure decision: no upload during apply, one frame per turn, fair round-robin.
fn next_animation_frame<const N: usize>(
    now: Instant,
    applying: bool,
    enabled: bool,
    fps: u8,
    lengths: &[usize; N],
    due: &[Instant; N],
    last_per_key: &[Instant; N],
    last_global: Instant,
    cursor: usize,
) -> Option<usize> {
    // Preserve the legacy 34 ms global HID barrier for saved preferences up to 15 fps.
    // Au-delà, la cadence vaut pour chaque touche : partagée, 12 touches animées tomberaient à 5
    // images/s. Le deck règle le débit total, l'envoi d'une image attend qu'il l'ait reçue.
    let global_interval = if fps <= 15 {
        Duration::from_millis(34)
    } else {
        MIN_IMAGE_GAP
    };
    if applying || !enabled || now.saturating_duration_since(last_global) < global_interval {
        return None;
    }
    let interval = Duration::from_millis(1000 / fps.max(1) as u64);
    (0..N).map(|n| (cursor + n) % N).find(|&i| {
        lengths[i] > 1
            && now >= due[i]
            && now.saturating_duration_since(last_per_key[i]) >= interval
    })
}

pub enum Command {
    Connect(Config, u64),
    Update(Config, u64),
    /// A page navigation will immediately replace the initialized faces with a pop.
    UpdatePop(Config, u64),
    Brightness(u8),
    KeyImage(usize, Vec<u8>),
    BootBatch(u64, usize, Vec<(usize, Vec<u8>)>),
    PageCancel(u64),
    /// A planned pop was abandoned; allow queued static faces to repaint.
    PageAbort(u64),
    PageBatch(u64, usize, Vec<(usize, Vec<u8>)>),
    /// Producer-side summary after the final acknowledged HID batch.
    PageTransitionSummary(u64, usize, usize, &'static str, u8, usize, usize, u128),
    Disconnect,
    TestStart,
    TestStop,
    TestBrightness,
    /// Mire à afficher pendant le test.
    TestPattern(Pattern),
    /// Corrections du diagnostic guidé, appliquées tout de suite.
    Fixes(Vec<DeckFix>),
}
pub fn spawn(
    tx: Sender<Event>,
    config_path: PathBuf,
    ctx: eframe::egui::Context,
) -> Sender<Command> {
    let (cmd, rx) = mpsc::channel();
    std::thread::spawn(move || worker(rx, tx, config_path, ctx));
    cmd
}
fn send_input(tx: &Sender<Event>, ctx: &eframe::egui::Context, event: Event) {
    if tx.send(event).is_ok() {
        crate::pace::wake();
        ctx.request_repaint();
    }
}
#[cfg(test)]
#[test]
fn physical_input_wakes_the_ui_without_waiting_for_a_background_tick() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let ctx = eframe::egui::Context::default();
    let wakes = Arc::new(AtomicUsize::new(0));
    let count = wakes.clone();
    ctx.set_request_repaint_callback(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
    });
    let (tx, rx) = mpsc::channel();
    send_input(&tx, &ctx, Event::Key(0, Instant::now()));
    assert!(matches!(rx.try_recv(), Ok(Event::Key(0, _))));
    assert!(
        wakes.load(Ordering::SeqCst) > 0,
        "l'appui HID doit réveiller la fenêtre"
    );
}
fn take_pop_initialization(initialize_for_pop: &mut bool) -> bool {
    std::mem::take(initialize_for_pop)
}

#[cfg(test)]
#[test]
fn pop_is_consumed_before_internal_reconnect_and_test_stop() {
    let face = vec![1, 2, 3];
    for recovery in ["reconnect", "test stop"] {
        let mut initialize_for_pop = true; // UpdatePop
        assert!(take_pop_initialization(&mut initialize_for_pop));
        // Both recovery paths must apply normally, preserving the final face.
        assert!(
            !take_pop_initialization(&mut initialize_for_pop),
            "{recovery}"
        );
        assert_eq!(
            initialization_images(vec![face.clone()], false).unwrap(),
            vec![face.clone()]
        );
    }
}

fn pop_timed_out(now: Instant, started: Option<Instant>, received_batch: bool) -> bool {
    !received_batch
        && started.is_some_and(|at| now.saturating_duration_since(at) >= Duration::from_millis(500))
}

// A rendering thread can disappear after any frame; receiving one batch is not completion.
fn pop_stalled(now: Instant, started: Option<Instant>, last_batch: Option<Instant>) -> bool {
    if let Some(last) = last_batch {
        started.is_some() && now.saturating_duration_since(last) >= Duration::from_millis(500)
    } else {
        pop_timed_out(now, started, false)
    }
}

/// Attente d'un appui sur le deck, en millisecondes. Un appui réveille toujours la lecture tout de
/// suite ; ce délai borne seulement l'attente d'une image à envoyer. Rien ne bouge : 8 ms
/// suffisent, au lieu de réveiller le processeur jusqu'à 500 fois par seconde.
fn read_timeout_ms(fps: u8, moving: bool, animated: bool) -> i32 {
    match (moving, fps > 15) {
        (true, _) => 2,
        (false, true) if animated => 2,
        (false, true) => 8,
        (false, false) => 30,
    }
}
fn final_pop_batch(frame: usize, fps: u8, pop_pending: bool) -> bool {
    pop_pending && frame == crate::page_anim::pop_steps(fps)
}

fn note_pop_batch(
    frame: usize,
    fps: u8,
    now: Instant,
    pop_init_at: &mut Option<Instant>,
    pop_final_faces: &mut Option<Vec<(usize, Vec<u8>)>>,
    last_pop_batch_at: &mut Option<Instant>,
) {
    if pop_init_at.is_some() {
        *last_pop_batch_at = Some(now);
        if final_pop_batch(frame, fps, true) {
            *pop_init_at = None;
            *pop_final_faces = None;
            *last_pop_batch_at = None;
        }
    }
}

fn pop_recovery_due(
    now: Instant,
    started: Option<Instant>,
    last_batch: Option<Instant>,
    test_running: bool,
    update: bool,
) -> bool {
    !test_running && !update && pop_stalled(now, started, last_batch)
}

fn reset_pop(
    pop_init_at: &mut Option<Instant>,
    pop_final_faces: &mut Option<Vec<(usize, Vec<u8>)>>,
    last_pop_batch_at: &mut Option<Instant>,
) {
    *pop_init_at = None;
    *pop_final_faces = None;
    *last_pop_batch_at = None;
}

#[cfg(test)]
#[test]
fn orphaned_pop_releases_final_faces_after_500ms_without_batch() {
    let at = Instant::now();
    assert!(!pop_timed_out(
        at + Duration::from_millis(499),
        Some(at),
        false
    ));
    assert!(pop_timed_out(
        at + Duration::from_millis(500),
        Some(at),
        false
    ));
    assert!(!pop_timed_out(
        at + Duration::from_millis(501),
        Some(at),
        true
    ));
    assert!(!pop_timed_out(at + Duration::from_millis(501), None, false));
}

#[cfg(test)]
#[test]
fn render_failure_final_batch_unblocks_incremental_faces() {
    let at = Instant::now();
    let mut pending = Some(at);
    let mut final_faces = Some(vec![(0, vec![7, 8])]);
    let mut last_batch = None;
    let steps = crate::page_anim::pop_steps(12);
    note_pop_batch(
        steps,
        12,
        at + Duration::from_millis(20),
        &mut pending,
        &mut final_faces,
        &mut last_batch,
    );
    assert!(pending.is_none(), "KeyImage must no longer be blocked");
    assert!(
        final_faces.is_none(),
        "the final batch already owns the faces"
    );
    assert!(last_batch.is_none());
}

#[cfg(test)]
#[test]
fn dead_producer_after_first_frame_restores_faces_and_unblocks_key_images() {
    let at = Instant::now();
    let mut pending = Some(at);
    let originals = vec![(0, vec![7, 8]), (1, vec![4, 5])];
    let mut final_faces = Some(originals.clone());
    let mut last_batch = None;
    let first = at + Duration::from_millis(50);
    note_pop_batch(
        1,
        12,
        first,
        &mut pending,
        &mut final_faces,
        &mut last_batch,
    );
    assert!(pending.is_some());
    assert!(!pop_recovery_due(
        first + Duration::from_millis(499),
        pending,
        last_batch,
        false,
        false
    ));
    assert!(pop_recovery_due(
        first + Duration::from_millis(500),
        pending,
        last_batch,
        false,
        false
    ));
    let restored = final_faces.take().unwrap();
    pending = None;
    assert_eq!(restored, originals);
    assert!(pending.is_none(), "queued KeyImage is now eligible");
}

#[cfg(test)]
#[test]
fn test_and_update_never_restore_pop_faces() {
    let at = Instant::now();
    let expired = at + Duration::from_millis(501);
    assert!(!pop_recovery_due(expired, Some(at), None, true, false));
    assert!(!pop_recovery_due(expired, Some(at), None, false, true));
    assert!(pop_recovery_due(expired, Some(at), None, false, false));
    // TestStart clears the same pending state before any test images are uploaded.
    let mut pending = Some(at);
    let mut faces = Some(vec![(0, vec![9])]);
    let mut last_batch = None;
    reset_pop(&mut pending, &mut faces, &mut last_batch);
    assert!(!pop_recovery_due(
        expired, pending, last_batch, false, false
    ));
    assert!(faces.is_none());
}

pub fn initialization_images(images: Vec<Vec<u8>>, pop: bool) -> Result<Vec<Vec<u8>>> {
    if !pop {
        return Ok(images);
    }
    images
        .iter()
        .map(|jpeg| {
            let (width, height) = image::ImageReader::new(std::io::Cursor::new(jpeg))
                .with_guessed_format()?
                .into_dimensions()?;
            Ok(crate::page_anim::initial_frame(width, height)?)
        })
        .collect()
}

#[cfg(test)]
#[test]
fn pop_initialization_never_uploads_final_faces_and_static_path_is_unchanged() {
    let face = image::RgbImage::from_pixel(32, 32, image::Rgb([234, 123, 45]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode(face.as_raw(), 32, 32, image::ExtendedColorType::Rgb8)
        .unwrap();
    let originals = vec![jpeg.clone(), jpeg.clone()];
    assert_eq!(
        initialization_images(originals.clone(), false).unwrap(),
        originals
    );
    let blank = crate::page_anim::initial_frame(32, 32).unwrap();
    assert_ne!(blank, jpeg);
    assert_eq!(
        initialization_images(originals, true).unwrap(),
        vec![blank; 2]
    );
}

/// Affiche une mire sur chaque écran du deck et mesure le débit.
fn show_pattern(d: &Deck, pattern: Pattern) -> Result<Speed> {
    if pattern == Pattern::Numbers {
        return show_test_images(d);
    }
    let mut speed = Speed::default();
    let started = Instant::now();
    let mut beat = Instant::now();
    for step in 0.. {
        for idx in 0..d.model.displays() {
            let side = d.model.image.width.max(60) as u32;
            let Some(image) = pattern.image(idx, side, step) else {
                continue;
            };
            // Les images de NovyDeck partent tournées d'un demi-tour, comme sur le D6.
            let image = image::imageops::rotate180(&image);
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 92).encode(
                &image,
                side,
                side,
                image::ExtendedColorType::Rgb8,
            )?;
            send_timed(d, idx, &jpeg, &mut speed)?;
            if d.keepalive_every()
                .is_some_and(|every| beat.elapsed() >= every)
            {
                d.keepalive()?;
                beat = Instant::now();
            }
        }
        if pattern != Pattern::Motion || started.elapsed() >= Duration::from_millis(2500) {
            break;
        }
    }
    speed.ms = started.elapsed().as_millis() as u32;
    Ok(speed)
}
fn send_timed(d: &Deck, idx: usize, jpeg: &[u8], speed: &mut Speed) -> Result<()> {
    let sent = Instant::now();
    d.set_key_image(idx, jpeg)?;
    speed.slowest = speed.slowest.max(sent.elapsed().as_millis() as u32);
    speed.images += 1;
    Ok(())
}
/// Numérote chaque écran du deck pour le test matériel.
fn show_test_images(d: &Deck) -> Result<Speed> {
    let font = crate::key_render::font()?;
    let mut speed = Speed::default();
    let started = Instant::now();
    for idx in 0..d.model.displays() {
        let mut key = crate::model::Key::default();
        key.label = d.model.badge(idx).trim_start_matches('0').to_owned();
        key.title_size = 46;
        key.color = match d.model.surface(idx) {
            // Une couleur par zone : on voit où chacune s'arrête.
            Some(_) => {
                let zone = idx - d.model.keys as usize;
                crate::devices::checkup::SIDES[zone % crate::devices::checkup::SIDES.len()]
            }
            None => [20, 56, 90],
        };
        key.background = true;
        let image = crate::key_render::jpeg(&key, d.model.image.width.max(60) as u32, &font)?;
        send_timed(d, idx, &image, &mut speed)?;
    }
    speed.ms = started.elapsed().as_millis() as u32;
    Ok(speed)
}

fn worker(
    rx: Receiver<Command>,
    tx: Sender<Event>,
    config_path: PathBuf,
    ctx: eframe::egui::Context,
) {
    // Rapport dès le démarrage, même si le D6 n’est pas connecté.
    // One report file per session: retries append to it instead of rotating the first connection away.
    let session_report: Option<Arc<Report>> = match Report::start(&config_path) {
        Ok(report) => {
            match HidApi::new() {
                Ok(api) => report.inventory(&api),
                Err(e) => report.log(&format!("Inventaire HID indisponible : {e}")),
            }
            Some(Arc::new(report))
        }
        Err(_) => {
            let _ = tx.send(Event::Log(
                "Rapport périphérique : création impossible".into(),
            ));
            None
        }
    };
    let mut attempts = 0u32;
    let mut test_running = false;
    let mut pattern = Pattern::default();
    let mut test_brightness_at: Option<Instant> = None;
    let mut wanted = false;
    let mut config = Config::default();
    let mut revision = 0;
    let mut initialize_for_pop = false;
    let mut pop_init_at: Option<Instant> = None;
    let mut pop_final_faces: Option<Vec<(usize, Vec<u8>)>> = None;
    let mut last_pop_batch_at: Option<Instant> = None;
    let mut first_pop_delay: Option<(u64, u128)> = None;
    let mut deck: Option<Deck> = None;
    let mut fixes: Vec<DeckFix> = Vec::new();
    let mut retry = Instant::now();
    let mut beat = Instant::now();
    let mut vendor_check = Instant::now();
    let mut last_press = [Instant::now() - Duration::from_secs(1); MAX_INPUTS];
    let mut first_side_press = 0u64;
    let (animation_tx, animation_rx) =
        mpsc::channel::<(u64, Vec<Vec<crate::key_render::AnimatedFrame>>)>();
    let mut animation_generation = 0u64;
    let mut animations: Vec<Vec<crate::key_render::AnimatedFrame>> = Vec::new();
    let mut next_frame = [1usize; MAX_INPUTS];
    let mut due = [Instant::now(); MAX_INPUTS];
    let mut last_frame = Instant::now() - Duration::from_secs(1);
    let mut last_per_key = [Instant::now() - Duration::from_secs(1); MAX_INPUTS];
    let mut cursor = 0usize;
    let mut key_images: [Option<Vec<u8>>; MAX_INPUTS] = std::array::from_fn(|_| None);
    let mut boot_batch: Option<(u64, usize, Vec<(usize, Vec<u8>)>)> = None;
    let mut page_batch: Option<(u64, usize, Vec<(usize, Vec<u8>)>)> = None;
    let mut page_generation = 0u64;
    let mut last_key_image = Instant::now() - Duration::from_secs(1);
    let mut precise = None;
    loop {
        let mut update = false;
        let mut brightness = None;
        loop {
            match rx.try_recv() {
                Ok(Command::TestStart) => {
                    if let Some(d) = &deck {
                        test_running = true;
                        initialize_for_pop = false;
                        reset_pop(
                            &mut pop_init_at,
                            &mut pop_final_faces,
                            &mut last_pop_batch_at,
                        );
                        test_brightness_at = None;
                        pattern = Pattern::Numbers;
                        let result = show_pattern(d, pattern);
                        match result {
                            Ok(speed) => {
                                let _ = tx.send(Event::HardwareTestIdentity(d.identity()));
                                let _ = tx.send(Event::HardwareTestSpeed(speed));
                                let _ = tx.send(Event::HardwareTestStatus(
                                    "Images numérotées : OK. Appuie sur les touches dans l’ordre."
                                        .into(),
                                ));
                            }
                            Err(e) => {
                                test_running = false;
                                update = true;
                                let _ = tx.send(Event::HardwareTestStatus(format!(
                                    "Images numérotées : ÉCHEC — {e}"
                                )));
                            }
                        }
                    } else {
                        let _ = tx.send(Event::HardwareTestStatus(
                            "ÉCHEC : périphérique non connecté".into(),
                        ));
                    }
                }
                Ok(Command::TestPattern(wanted)) => {
                    if let Some(d) = deck.as_ref().filter(|_| test_running) {
                        pattern = wanted;
                        match show_pattern(d, pattern) {
                            Ok(speed) => {
                                d.note(&format!("Mire {pattern:?} : {speed:?}"));
                                if pattern == Pattern::Motion {
                                    let _ = tx.send(Event::HardwareTestSpeed(speed));
                                }
                            }
                            Err(e) => {
                                let _ = tx.send(Event::HardwareTestStatus(format!(
                                    "Mire {pattern:?} refusée : {e}"
                                )));
                            }
                        }
                    }
                }
                Ok(Command::TestBrightness) => {
                    if test_running {
                        if let Some(d) = &deck {
                            match d.set_brightness(30) {
                                Ok(()) => {
                                    test_brightness_at = Some(Instant::now());
                                    let _ = tx.send(Event::HardwareTestStatus(
                                        "Luminosité 30 % : commande OK".into(),
                                    ));
                                }
                                Err(e) => {
                                    let _ = tx.send(Event::HardwareTestStatus(format!(
                                        "ÉCHEC luminosité 30 % : {e}"
                                    )));
                                }
                            }
                        }
                    }
                }
                Ok(Command::Fixes(list)) => {
                    fixes = list;
                    let Some(d) = &deck else {
                        retry = Instant::now();
                        continue;
                    };
                    let fix = fixes
                        .iter()
                        .find(|fix| (fix.vid, fix.pid) == d.usb)
                        .cloned()
                        .unwrap_or_default();
                    let model = fix
                        .forced()
                        .map_or_else(|| fix.model.clone(), |forced| forced.id.to_owned());
                    let forced_before = !d.fix.borrow().model.is_empty();
                    if !model.is_empty() && model != d.model.id || model.is_empty() && forced_before
                    {
                        // Autre pilote : le deck est rouvert avec lui.
                        test_running = false;
                        deck = None;
                        key_images.fill(None);
                        retry = Instant::now();
                        continue;
                    }
                    let redraw = fix.redraws(&d.fix.borrow());
                    d.note(&format!("Correction du diagnostic : {fix:?}"));
                    let shrunk = fix.side != d.fix.borrow().side;
                    d.set_fix(fix);
                    if shrunk {
                        if let Err(e) = d.clear() {
                            d.note(&format!("Effacement après correction : {e}"));
                        }
                    }
                    if redraw && test_running {
                        if let Err(e) = show_pattern(d, pattern) {
                            d.note(&format!("Images du test après correction : {e}"));
                        }
                    } else if redraw {
                        update = true;
                    }
                }
                Ok(Command::TestStop) => {
                    if test_running {
                        test_running = false;
                        if let Some(d) = &deck {
                            d.state.clear();
                        }
                        test_brightness_at = None;
                        update = true;
                        initialize_for_pop = false;
                        let _ = tx.send(Event::HardwareTestStatus(
                            "Test arrêté ; affichage normal restauré".into(),
                        ));
                    }
                }
                Ok(Command::Connect(c, r)) => {
                    initialize_for_pop = false;
                    pop_init_at = None;
                    last_pop_batch_at = None;
                    first_pop_delay = None;
                    test_running = false;
                    config = c;
                    revision = r;
                    wanted = true;
                    update = true;
                    retry = Instant::now();
                }
                Ok(Command::Update(c, r)) => {
                    initialize_for_pop = false;
                    pop_init_at = None;
                    last_pop_batch_at = None;
                    first_pop_delay = None;
                    config = c;
                    revision = r;
                    update = !test_running;
                }
                Ok(Command::UpdatePop(c, r)) => {
                    initialize_for_pop = !test_running;
                    config = c;
                    revision = r;
                    update = !test_running;
                }
                Ok(Command::Brightness(value)) => brightness = Some(value.min(100)),
                Ok(Command::KeyImage(index, jpeg)) => {
                    if index < MAX_INPUTS && jpeg.len() <= 100_000 {
                        key_images[index] = Some(jpeg);
                        last_key_image = Instant::now();
                    }
                }
                Ok(Command::BootBatch(generation, frame, images)) => {
                    if deck
                        .as_ref()
                        .is_some_and(|d| valid_boot_batch(&images, d.model.keys as usize))
                    {
                        boot_batch = Some((generation, frame, images));
                        last_key_image = Instant::now();
                    } else {
                        boot_batch = None;
                        send_input(&tx, &ctx, Event::BootBatchFailed(generation));
                    }
                }
                Ok(Command::PageCancel(generation)) => {
                    if generation > page_generation {
                        page_generation = generation;
                        page_batch = None;
                        key_images.fill(None);
                    }
                }
                Ok(Command::PageAbort(generation)) => {
                    if generation == page_generation {
                        pop_init_at = None;
                        pop_final_faces = None;
                        last_pop_batch_at = None;
                        first_pop_delay = None;
                    }
                }
                Ok(Command::PageBatch(generation, frame, images)) => {
                    if page_batch_matches(page_generation, generation, &images) {
                        note_pop_batch(
                            frame,
                            config.animation_fps,
                            Instant::now(),
                            &mut pop_init_at,
                            &mut pop_final_faces,
                            &mut last_pop_batch_at,
                        );
                        page_generation = generation;
                        page_batch = Some((generation, frame, images));
                        last_key_image = Instant::now();
                    }
                }
                Ok(Command::PageTransitionSummary(
                    generation,
                    sent,
                    acks,
                    outcome,
                    fps,
                    steps,
                    batches,
                    duration_ms,
                )) => {
                    if let Some(report) = &session_report {
                        let effective = if duration_ms == 0 {
                            0.0
                        } else {
                            batches as f64 * 1000.0 / duration_ms as f64
                        };
                        let init_to_first_ms = first_pop_delay
                            .filter(|(id, _)| *id == generation)
                            .map_or(0, |(_, delay)| delay);
                        report.log(&format!(
                            "Transition page génération={generation} images_envoyées={sent} acks_reçus={acks} issue={outcome} fps_cible={fps} étapes_prévues={steps} étapes_envoyées={batches} durée_ms={duration_ms} fps_effective={effective:.1} init_vers_première_ms={init_to_first_ms} première_échelle={:.3}",
                            crate::page_anim::first_pop_scale()
                        ));
                    }
                    if generation == page_generation {
                        reset_pop(
                            &mut pop_init_at,
                            &mut pop_final_faces,
                            &mut last_pop_batch_at,
                        );
                        first_pop_delay = None;
                    }
                }
                Ok(Command::Disconnect) => {
                    page_batch = None;
                    wanted = false;
                    test_running = false;
                    deck = None;
                    key_images.fill(None);
                    boot_batch = None;
                    let _ = tx.send(Event::Device(
                        false,
                        crate::i18n::tr("Périphérique déconnecté de NovyDeck").into(),
                    ));
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if wanted && deck.is_none() && Instant::now() >= retry {
            retry = Instant::now() + Duration::from_secs(3);
            attempts += 1;
            // Detailed trace for the first attempts, then a periodic one, to keep the log readable.
            let report = if attempts <= 3 || attempts % 20 == 0 {
                if let Some(r) = &session_report {
                    r.log(&format!("--- Tentative de connexion n°{attempts} ---"));
                }
                session_report.clone()
            } else {
                None
            };
            let result = Deck::open_with_report(report.clone(), &fixes);
            match result {
                Ok(d) => {
                    if let Some(r) = &report {
                        r.log(&format!("Ouverture {} OK ; version firmware non disponible via le protocole connu", d.model.name));
                    }
                    let model = d.model;
                    crate::model::extend_for_device(&mut config, model.inputs());
                    first_side_press = 0;
                    if model.inputs() > model.keys as usize {
                        d.note(&format!(
                            "Commandes au-delà de la grille : {} écran(s) annexe(s), {} commande(s) sans écran",
                            model.surfaces().len(),
                            model.controls().len()
                        ));
                    }
                    if model.press_only() {
                        d.note("Ce deck n’annonce pas les relâchements : appui long indisponible");
                    }
                    let _ = tx.send(Event::DeviceUsb(d.usb.0, d.usb.1));
                    let _ = tx.send(Event::DeviceModel {
                        name: model.name.to_owned(),
                        keys: model.keys,
                        rows: model.rows,
                        cols: model.cols,
                        experimental: !model.verified,
                    });
                    deck = Some(d);
                    attempts = 0;
                    // A fresh HID connection always renders the configured final faces.
                    initialize_for_pop = false;
                    update = true;
                    beat = Instant::now();
                    vendor_check = Instant::now();
                }
                Err(e) => {
                    if let Some(r) = &report {
                        r.log(&format!(
                            "Ouverture périphérique échouée : {e:#} ; code Windows : {:?}",
                            std::io::Error::last_os_error().raw_os_error()
                        ));
                    }
                    let _ = tx.send(Event::Device(
                        false,
                        format!("{} · {e}", crate::i18n::tr("En attente")),
                    ));
                }
            }
        }
        let mut failed = None;
        if update || deck.is_none() {
            boot_batch = None;
            page_batch = None;
            animations.clear();
            animation_generation = animation_generation.wrapping_add(1);
        }
        if let Some(d) = &deck {
            if update && !test_running {
                if config.keys().len() < d.model.inputs() {
                    crate::model::extend_for_device(&mut config, d.model.inputs());
                }
                let pop = take_pop_initialization(&mut initialize_for_pop);
                match d.apply_with_pop(&config, pop) {
                    Ok((warnings, first_delay, final_faces)) => {
                        pop_init_at = first_delay.map(|_| Instant::now());
                        pop_final_faces = final_faces;
                        last_pop_batch_at = None;
                        first_pop_delay =
                            first_delay.map(|delay| (page_generation.wrapping_add(1), delay));
                        // Old incremental frames belong to the previous HID image generation.
                        // The UI replays current faces on Event::Applied.
                        key_images.fill(None);
                        let _ = tx.send(Event::Device(
                            true,
                            crate::i18n::trf(
                                "{model}{state} connecté · {keys} touches ({rows} × {cols}) · rapports {bytes} octets",
                                &[
                                    ("model", &d.model.name),
                                    (
                                        "state",
                                        &if d.model.verified {
                                            String::new()
                                        } else {
                                            format!(" ({})", crate::i18n::tr("expérimental"))
                                        },
                                    ),
                                    ("keys", &d.model.keys),
                                    ("rows", &d.model.rows),
                                    ("cols", &d.model.cols),
                                    ("bytes", &d.packet),
                                ],
                            ),
                        ));
                        let _ = tx.send(Event::Applied(revision));
                        if config.d6_animations
                            && config
                                .keys()
                                .iter()
                                .any(|k| k.image.to_ascii_lowercase().ends_with(".gif"))
                        {
                            let generation = animation_generation;
                            let c = config.clone();
                            let keys = d.model.displays();
                            let reply = animation_tx.clone();
                            std::thread::spawn(move || {
                                let rendered = crate::key_render::font()
                                    .ok()
                                    .map(|font| {
                                        c.keys()
                                            .iter()
                                            .take(keys)
                                            .map(|key| {
                                                crate::key_render::animated(
                                                    key,
                                                    c.image_size,
                                                    &font,
                                                )
                                                .unwrap_or_default()
                                            })
                                            .collect::<Vec<_>>()
                                    })
                                    .unwrap_or_default();
                                let _ = reply.send((generation, rendered));
                            });
                        }
                        for warning in warnings {
                            let _ = tx.send(Event::Log(warning));
                        }
                    }
                    Err(e) => failed = Some(e.to_string()),
                }
            }
            if failed.is_none() {
                if let Some(value) = brightness.filter(|_| !test_running) {
                    if let Err(e) = d.set_brightness(value) {
                        failed = Some(e.to_string());
                    }
                }
            }
            while let Ok((generation, rendered)) = animation_rx.try_recv() {
                if generation == animation_generation {
                    animations = rendered;
                    next_frame = [1; MAX_INPUTS];
                    due = [Instant::now(); MAX_INPUTS];
                }
            }
            if failed.is_none() && test_running {
                if let Some(at) = test_brightness_at {
                    if at.elapsed() >= Duration::from_millis(900) {
                        match d.set_brightness(100) {
                            Ok(()) => {
                                let _=tx.send(Event::HardwareTestStatus("Luminosité 30 % / 100 % : commandes OK (effet visuel à confirmer)".into()));
                            }
                            Err(e) => failed = Some(format!("Test luminosité 100 % : {e}")),
                        }
                        test_brightness_at = None;
                    }
                }
            }
            if failed.is_none() && vendor_check.elapsed() >= Duration::from_secs(8) {
                if let Some(app) = vendor_conflict(d.model) {
                    failed = Some(format!(
                        "{} a été relancé : connexion suspendue pour éviter les conflits",
                        app.name()
                    ));
                }
                vendor_check = Instant::now();
            }
            if failed.is_none()
                && d.keepalive_every()
                    .is_some_and(|every| beat.elapsed() >= every)
            {
                if let Err(e) = d.keepalive() {
                    failed = Some(e.to_string());
                }
                beat = Instant::now();
            }
            if failed.is_none() {
                let mut data = [0u8; 2048];
                // Une image de touche vient d'arriver : la suivante ne doit pas attendre 30 ms.
                let moving = last_key_image.elapsed() < Duration::from_millis(250);
                crate::pace::Precise::hold(&mut precise, moving);
                let animated = config.d6_animations && animations.iter().any(|a| !a.is_empty());
                // Une image déjà due part tout de suite ; la lecture des appuis reste faite avant.
                let ready = animated
                    && !update
                    && next_animation_frame(
                        Instant::now(),
                        false,
                        !test_running,
                        config.animation_fps,
                        &std::array::from_fn(|i| animations.get(i).map_or(0, Vec::len)),
                        &due,
                        &last_per_key,
                        last_frame,
                        cursor,
                    )
                    .is_some();
                let wait = if ready {
                    0
                } else {
                    read_timeout_ms(config.animation_fps, moving, animated)
                };
                match d.read(&mut data, wait) {
                    Ok(n) if n > 0 => {
                        if let Some(r) = &d.log {
                            if d.inputs.get() < 20 {
                                r.log(&format!(
                                    "Entrée HID #{}{} : {}",
                                    d.inputs.get() + 1,
                                    if data.starts_with(b"ACK") || data.starts_with(b"\0ACK") {
                                        " (réponse/ACK)"
                                    } else {
                                        ""
                                    },
                                    report::hex(&data[..n])
                                ));
                                d.inputs.set(d.inputs.get() + 1);
                            }
                        }
                        if test_running && !data.starts_with(b"ACK") && !data.starts_with(b"\0ACK")
                        {
                            d.note(&format!("Test entrée brute : {}", report::hex(&data[..n])));
                        }
                        let events = d.decode(&data[..n], test_running);
                        if test_running
                            && events.is_empty()
                            && crate::devices::mirabox::unknown_input(d.model, &data[..n])
                        {
                            let raw = crate::devices::fix::code(&data[..n]).to_vec();
                            send_input(&tx, &ctx, Event::HardwareTestUnknown(raw));
                        }
                        // Les accusés de réception des images ne disent rien des touches.
                        if test_running
                            && (!events.is_empty()
                                || d.model.family != crate::devices::Family::Mirabox
                                || crate::devices::mirabox::unknown_input(d.model, &data[..n]))
                        {
                            let raw = crate::devices::fix::code(&data[..n]).to_vec();
                            let events = events
                                .iter()
                                .map(|&InputEvent(k, down)| {
                                    let flip = config.flip_input_rows && d.model.is_d6();
                                    InputEvent(
                                        if flip && k < 15 { display_index(k) } else { k },
                                        down,
                                    )
                                })
                                .collect();
                            send_input(&tx, &ctx, Event::HardwareTestInput(raw, events));
                        }
                        for InputEvent(mut k, down) in events {
                            if k >= d.model.inputs() || k >= config.keys().len() {
                                continue;
                            }
                            if config.flip_input_rows && d.model.is_d6() {
                                k = display_index(k);
                            }
                            if down && first_side_press & (1 << k) == 0 {
                                first_side_press |= 1 << k;
                                if k >= d.model.keys as usize {
                                    d.note(&format!(
                                        "Premier appui {} : {}",
                                        d.model.badge(k),
                                        report::hex(&data[..n.min(16)])
                                    ));
                                }
                            }
                            // Un cran de molette n'est jamais un rebond.
                            let momentary = d
                                .model
                                .control(k)
                                .is_some_and(|control| control.is_momentary());
                            if down && test_running {
                                d.note(&format!(
                                    "Test appui : brut={} ; index décodé={}",
                                    report::hex(&data[..n]),
                                    k + 1
                                ));
                                send_input(
                                    &tx,
                                    &ctx,
                                    Event::HardwareTestPress(report::hex(&data[..n]), k),
                                );
                            } else if test_running { /* Relâchement ignoré pendant le test. */
                            } else if down {
                                if momentary
                                    || last_press[k].elapsed() >= Duration::from_millis(150)
                                {
                                    last_press[k] = Instant::now();
                                    send_input(&tx, &ctx, Event::Key(k, Instant::now()));
                                }
                            } else {
                                send_input(&tx, &ctx, Event::KeyRelease(k, Instant::now()));
                            }
                        }
                    }
                    Err(e) => failed = Some(e.to_string()),
                    _ => {}
                }
            }
            // An orphaned pop must not block incremental faces forever. Restore the
            // exact final faces prepared by this apply if the producer stops mid-transition.
            if failed.is_none()
                && pop_recovery_due(
                    Instant::now(),
                    pop_init_at,
                    last_pop_batch_at,
                    test_running,
                    update,
                )
            {
                pop_init_at = None;
                last_pop_batch_at = None;
                first_pop_delay = None;
                page_batch = None;
                if let Some(faces) = pop_final_faces.take() {
                    if let Err(e) = d.upload(faces) {
                        failed = Some(e.to_string());
                    }
                }
            }
            // Pending runtime faces are replayed after a complete apply, never interleaved.
            if failed.is_none() && !update && !test_running {
                if let Some((generation, frame, images)) = boot_batch.take() {
                    if let Err(e) = d.upload(images) {
                        failed = Some(e.to_string());
                    } else {
                        send_input(&tx, &ctx, Event::BootBatchSent(generation, frame));
                    }
                }
                if failed.is_none() {
                    if let Some((generation, frame, images)) = page_batch.take() {
                        let already_initialized =
                            frame == 1 && first_pop_delay.is_some_and(|(id, _)| id == generation);
                        if let Err(e) = if already_initialized {
                            Ok(())
                        } else {
                            d.upload(images)
                        } {
                            failed = Some(e.to_string());
                        } else {
                            send_input(&tx, &ctx, Event::PageBatchSent(generation, frame));
                        }
                    }
                }
                if failed.is_none() && pop_init_at.is_none() {
                    if let Some(index) = key_images.iter().position(Option::is_some) {
                        if let Some(jpeg) = key_images[index].take() {
                            if let Err(e) = d.set_key_image(index, &jpeg) {
                                failed = Some(e.to_string());
                            }
                        }
                    }
                }
            }
            // Read HID before every animation frame; uploads never preempt a full apply.
            let now = Instant::now();
            let lengths = std::array::from_fn(|i| animations.get(i).map_or(0, Vec::len));
            if let Some(index) = next_animation_frame(
                now,
                update || failed.is_some(),
                config.d6_animations && !test_running,
                config.animation_fps,
                &lengths,
                &due,
                &last_per_key,
                last_frame,
                cursor,
            ) {
                let frames = &animations[index];
                let (shown, next_at) = frame_in_time(
                    now,
                    due[index],
                    next_frame[index],
                    |i| frames[i].delay,
                    frames.len(),
                );
                match d.set_key_image(index, &frames[shown].jpeg) {
                    Ok(()) => {
                        due[index] = next_at;
                        last_per_key[index] = now;
                        next_frame[index] = shown + 1;
                        cursor = (index + 1) % MAX_INPUTS;
                        last_frame = now;
                    }
                    Err(e) => failed = Some(e.to_string()),
                }
            }
        } else {
            std::thread::sleep(Duration::from_millis(50));
        }
        if let Some(error) = failed {
            if test_running {
                let _ = tx.send(Event::HardwareTestStatus(format!(
                    "ÉCHEC périphérique : {error}"
                )));
                test_running = false;
                test_brightness_at = None;
            }
            if let Some(d) = &deck {
                d.note(&format!("Connexion interrompue : {error}"));
            }
            deck = None;
            let _ = tx.send(Event::Device(
                false,
                crate::i18n::trf("Connexion interrompue · {error}", &[("error", &error)]),
            ));
        }
    }
}
fn page_batch_matches(current: u64, generation: u64, images: &[(usize, Vec<u8>)]) -> bool {
    generation >= current && valid_page_batch(images)
}

#[cfg(test)]
#[test]
fn page_batch_rejects_stale_ids_and_incomplete_or_duplicate_keys() {
    let complete = vec![(0, vec![1]), (2, vec![2])];
    assert!(page_batch_matches(5, 5, &complete));
    assert!(!page_batch_matches(6, 5, &complete));
    assert!(!page_batch_matches(5, 5, &[]));
    assert!(!page_batch_matches(5, 5, &[(0, vec![1]), (0, vec![2])]));
}

#[cfg(test)]
#[test]
fn page_batch_from_ui_accepts_first_early_exit_and_animated_folder() {
    use std::sync::{atomic::AtomicU64, mpsc, Arc};

    let current = Arc::new(AtomicU64::new(1));
    let (device, commands) = mpsc::channel();
    let mut worker_generation = 0;
    for (generation, from, final_face) in [
        (1, 10, 20), // First transition, with no preceding PageCancel.
        (2, 20, 30), // Previous UI producer exited early and dropped its ack.
        (3, 30, 40), // Opening the animated folder must upload its actual face.
    ] {
        current.store(generation, std::sync::atomic::Ordering::Release);
        let (_ack_tx, ack_rx) = mpsc::channel();
        crate::page_anim::spawn(
            generation,
            current.clone(),
            vec![(0, vec![from], vec![final_face])],
            crate::key_anim::Effect::NavNext,
            1,
            12,
            device.clone(),
            ack_rx,
        );
        let Command::PageBatch(id, 1, images) = commands
            .recv_timeout(Duration::from_secs(2))
            .expect("UI must produce its final batch")
        else {
            panic!("expected a final page batch");
        };
        assert!(page_batch_matches(worker_generation, id, &images));
        worker_generation = id;
        assert_eq!(images, vec![(0, vec![final_face])]);
        if generation > 1 {
            assert!(!page_batch_matches(
                worker_generation,
                generation - 1,
                &images
            ));
        }
    }
}

fn valid_boot_batch(images: &[(usize, Vec<u8>)], keys: usize) -> bool {
    keys > 0
        && keys <= MAX_INPUTS
        && images.len() == keys
        && valid_page_batch(images)
        && images
            .iter()
            .enumerate()
            .all(|(index, (key, _))| *key == index)
}

#[cfg(test)]
#[test]
fn boot_batch_accepts_other_grids_but_not_partial_or_invalid_batches() {
    assert!(valid_boot_batch(&[(0, vec![1]), (1, vec![2])], 2));
    assert!(!valid_boot_batch(&[(0, vec![1])], 2));
    assert!(!valid_boot_batch(&[(1, vec![1]), (0, vec![2])], 2));
    assert!(!valid_boot_batch(&[(0, vec![1]), (0, vec![2])], 2));
    assert!(!valid_boot_batch(&[(0, vec![1])], MAX_INPUTS + 1));
}

fn valid_page_batch(images: &[(usize, Vec<u8>)]) -> bool {
    let mut seen = [false; MAX_INPUTS];
    !images.is_empty()
        && images.iter().all(|(index, jpeg)| {
            if *index >= seen.len() || jpeg.len() > 100_000 || seen[*index] {
                return false;
            }
            seen[*index] = true;
            true
        })
}

pub fn display_index(k: usize) -> usize {
    (2 - k / 5) * 5 + k % 5
}
pub fn decode_press(data: &[u8]) -> Option<usize> {
    decode_input(data).and_then(|(index, down)| down.then_some(index))
}
pub fn decode_input(data: &[u8]) -> Option<(usize, bool)> {
    let d = if data.first() == Some(&0) {
        &data[1..]
    } else {
        data
    };
    if d.len() < 11
        || &d[..3] != b"ACK"
        || &d[5..7] != b"OK"
        || !(1..=15).contains(&d[9])
        || !matches!(d[10], 0 | 1)
    {
        return None;
    }
    Some((d[9] as usize - 1, d[10] == 1))
}
pub fn diagnostic() {
    let result = (|| -> Result<serde_json::Value> {
        let api = HidApi::new()?;
        let mut entries = Vec::new();
        for info in api
            .device_list()
            .filter(|d| d.vendor_id() == 0x3142 && d.product_id() == 0x0060)
        {
            let mut v = serde_json::json!({"vid":"3142", "pid":"0060", "usage_page":info.usage_page(), "usage":info.usage(), "interface":info.interface_number(), "product":info.product_string()});
            if info.usage_page() >= 0xFF00 {
                match info.open_device(&api).and_then(|h| {
                    let mut b = [0; 4096];
                    h.get_report_descriptor(&mut b).map(|n| b[..n].to_vec())
                }) {
                    Ok(desc) => {
                        v["descriptor"] = serde_json::json!(desc);
                        v["output"] = serde_json::json!(output_report(&desc)
                            .map(|(n, r)| format!("{n} bytes, report id {r}"))
                            .unwrap_or_else(|e| e.to_string()));
                    }
                    Err(e) => v["error"] = serde_json::json!(e.to_string()),
                }
            }
            entries.push(v);
        }
        Ok(
            serde_json::json!({"vendor_app_running":vendor_running(), "devices": entries, "read_only":true}),
        )
    })();
    let value = result.unwrap_or_else(|e| serde_json::json!({"error":e.to_string()}));
    let path = std::env::current_exe()
        .unwrap()
        .with_file_name("diagnostic.json");
    let _ = std::fs::write(path, serde_json::to_vec_pretty(&value).unwrap());
}

// Explicit opt-in integration test: numbered screens and input capture only.
// No action engine is created, so pressing a key cannot affect other apps.
pub fn hardware_test() {
    let path = std::env::current_exe()
        .unwrap()
        .with_file_name("hardware-test.json");
    let mut report =
        serde_json::json!({"state":"starting","actions_enabled":false,"presses":[],"packets":[]});
    let result = (|| -> Result<()> {
        anyhow::ensure!(!vendor_running(), "FIFINE est encore en cours d’exécution");
        let deck = Deck::open()?;
        let mut config = Config::default();
        if std::env::args().any(|a| a == "--112") {
            config.image_size = 112;
        }
        for (idx, key) in config.profiles[0].keys.iter_mut().enumerate() {
            key.label = format!("TEST {:02}", idx + 1);
            key.steps.clear();
            key.color = match idx / 5 {
                0 => [92, 64, 180],
                1 => [25, 110, 105],
                _ => [150, 70, 45],
            };
        }
        deck.apply(&config)?;
        report["state"] = serde_json::json!("listening");
        report["output_packet_bytes"] = serde_json::json!(deck.packet);
        report["image_size"] = serde_json::json!(config.image_size);
        std::fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
        let start = Instant::now();
        let mut beat = Instant::now();
        while start.elapsed() < Duration::from_secs(180) {
            let mut data = [0u8; 2048];
            let n = deck.read(&mut data, 50)?;
            if n > 0 {
                if report["packets"].as_array().unwrap().len() < 100 {
                    report["packets"]
                        .as_array_mut()
                        .unwrap()
                        .push(serde_json::json!(data[..n.min(32)].to_vec()));
                }
                if let Some(k) = decode_press(&data[..n]) {
                    report["presses"]
                        .as_array_mut()
                        .unwrap()
                        .push(serde_json::json!({"key":k+1,"time_ms":start.elapsed().as_millis()}));
                }
                std::fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
                if report["presses"].as_array().unwrap().len() >= 3 {
                    break;
                }
            }
            if beat.elapsed() > Duration::from_secs(8) {
                deck.keepalive()?;
                beat = Instant::now();
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => report["state"] = serde_json::json!("completed"),
        Err(e) => {
            report["state"] = serde_json::json!("error");
            report["error"] = serde_json::json!(e.to_string());
        }
    }
    let _ = std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap());
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_idle_deck_wakes_the_processor_less_often() {
        assert_eq!(read_timeout_ms(60, true, false), 2);
        assert_eq!(read_timeout_ms(60, false, true), 2);
        assert_eq!(read_timeout_ms(60, false, false), 8);
        assert_eq!(read_timeout_ms(12, true, true), 2);
        assert_eq!(read_timeout_ms(12, false, true), 30);
    }
    #[test]
    fn audio_states_produce_distinct_lcd_jpegs_even_with_an_old_static_image() {
        let mut key = crate::audio::tests::key();
        if let crate::model::Step::AudioSwitch {
            first_label,
            second_label,
            ..
        } = &mut key.steps[0]
        {
            *first_label = "Audio".into();
            *second_label = "Audio".into();
        }
        let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
        let font = FontArc::try_from_vec(
            std::fs::read(std::path::PathBuf::from(windir).join("Fonts/segoeui.ttf")).unwrap(),
        )
        .unwrap();
        let a = crate::audio::present_key(
            &key,
            &crate::audio::Snapshot {
                output: "headset".into(),
                ..Default::default()
            },
        );
        let b = crate::audio::present_key(
            &key,
            &crate::audio::Snapshot {
                output: "speakers".into(),
                ..Default::default()
            },
        );
        let a = render_key(&a, 126, &font).unwrap();
        let b = render_key(&b, 126, &font).unwrap();
        assert_ne!(a, b);
        assert_eq!(image::load_from_memory(&a).unwrap().width(), 126);
        let dir = tempfile::tempdir().unwrap();
        let svg = dir.path().join("custom.svg");
        std::fs::write(&svg,br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32" fill="#00ff00"/></svg>"##).unwrap();
        if let crate::model::Step::AudioSwitch { first_icon, .. } = &mut key.steps[0] {
            *first_icon = svg.to_string_lossy().into_owned();
        }
        let custom = crate::audio::present_key(
            &key,
            &crate::audio::Snapshot {
                output: "headset".into(),
                ..Default::default()
            },
        );
        let bitmap = image::load_from_memory(&render_key(&custom, 126, &font).unwrap())
            .unwrap()
            .to_rgb8();
        let pixel = bitmap.get_pixel(63, 63);
        assert!(pixel[1] > 200 && pixel[0] < 30);
    }
    #[test]
    fn display_rows_and_input_are_independent() {
        assert_eq!(display_index(0), 10);
        assert_eq!(display_index(14), 4);
        for k in 0..15 {
            assert_eq!(display_index(display_index(k)), k);
        }
    }
    #[test]
    fn decoder_ignores_refresh_release_and_bad_packets() {
        let mut data = [0; 12];
        data[..3].copy_from_slice(b"ACK");
        data[5..7].copy_from_slice(b"OK");
        assert_eq!(decode_press(&data), None);
        data[9] = 15;
        data[10] = 1;
        assert_eq!(decode_press(&data), Some(14));
        data[5..7].copy_from_slice(b"TF");
        assert_eq!(decode_press(&data), None);
        data[5..7].copy_from_slice(b"OK");
        data[10] = 2;
        assert_eq!(decode_press(&data), None);
        assert_eq!(decode_input(&data), None);
        // Captured from this Windows D6: release is 0, not 2.
        data[10] = 0;
        assert_eq!(decode_press(&data), None);
        assert_eq!(decode_input(&data), Some((14, false)));
        data[9] = 16;
        assert_eq!(decode_press(&data), None);
        assert_eq!(decode_press(&[0]), None);
    }
}

#[cfg(test)]
mod animation_scheduler_tests {
    use super::*;
    /// Simule un deck : `upload` par image, `keys` GIF de 30 images/s. Renvoie images/s par touche
    /// et vitesse de lecture (1 = normale).
    fn simulate(keys: usize, upload: Duration) -> (f32, f32) {
        let start = Instant::now();
        let delay = Duration::from_millis(33);
        let mut lengths = [0; 15];
        lengths[..keys].fill(300);
        let mut due = [start; 15];
        let mut per_key = [start - delay; 15];
        let (mut next, mut turns, mut sent) = ([0usize; 15], [0usize; 15], [0usize; 15]);
        let (mut now, mut last, mut cursor) = (start, start - delay, 0);
        let end = start + Duration::from_secs(5);
        while now < end {
            let pick =
                next_animation_frame(now, false, true, 60, &lengths, &due, &per_key, last, cursor);
            let Some(i) = pick else {
                now += Duration::from_millis(1);
                continue;
            };
            let (shown, at) = frame_in_time(now, due[i], next[i], |_| delay, 300);
            turns[i] += (shown + 300 - next[i] % 300) % 300 + 1;
            (due[i], next[i], per_key[i], last) = (at, shown + 1, now, now);
            sent[i] += 1;
            cursor = (i + 1) % 15;
            now += upload;
        }
        let slowest = *sent[..keys].iter().min().unwrap() as f32 / 5.0;
        (slowest, turns[0] as f32 * 0.033 / 5.0)
    }
    #[test]
    fn every_animated_key_stays_smooth_and_at_its_own_speed() {
        // Elgato Original : 4,4 ms par image. FIFINE D6 : 1,4 ms.
        for (keys, upload, floor) in [
            (1, 4400, 28.0),
            (6, 4400, 28.0),
            (12, 4400, 14.0),
            (15, 4400, 14.0),
            (12, 1400, 18.0),
        ] {
            let (fps, speed) = simulate(keys, Duration::from_micros(upload));
            assert!(fps >= floor, "{keys} touches : {fps} images/s");
            assert!((0.95..=1.05).contains(&speed), "{keys} touches : x{speed}");
        }
    }
    #[test]
    fn rate_limits_fairness_and_apply_barrier() {
        let now = Instant::now();
        let mut due = [now; 15];
        let mut per_key = [now - Duration::from_secs(1); 15];
        let mut lengths = [0; 15];
        lengths[0] = 3;
        lengths[1] = 2;
        let old = now - Duration::from_secs(1);
        let choose =
            |time, apply, enabled, due: &[Instant; 15], per: &[Instant; 15], global, cursor| {
                next_animation_frame(time, apply, enabled, 12, &lengths, due, per, global, cursor)
            };
        assert_eq!(choose(now, false, true, &due, &per_key, old, 0), Some(0));
        per_key[0] = now;
        due[0] = now + Duration::from_millis(84);
        assert_eq!(
            choose(
                now + Duration::from_millis(33),
                false,
                true,
                &due,
                &per_key,
                now,
                1
            ),
            None
        );
        assert_eq!(
            choose(
                now + Duration::from_millis(34),
                false,
                true,
                &due,
                &per_key,
                now,
                1
            ),
            Some(1)
        );
        assert_eq!(
            choose(
                now + Duration::from_millis(84),
                false,
                true,
                &due,
                &per_key,
                now,
                0
            ),
            Some(0)
        );
        assert_eq!(
            choose(
                now + Duration::from_millis(84),
                true,
                true,
                &due,
                &per_key,
                old,
                0
            ),
            None
        );
        assert_eq!(
            choose(
                now + Duration::from_millis(84),
                false,
                false,
                &due,
                &per_key,
                old,
                0
            ),
            None
        );
        due[1] = now;
        per_key[1] = now;
        assert_eq!(
            choose(
                now + Duration::from_millis(84),
                false,
                true,
                &due,
                &per_key,
                old,
                1
            ),
            Some(1)
        );
    }
}
