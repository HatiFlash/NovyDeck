//! Page navigation frames: one identified, acknowledged HID batch per image.
use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc::{Receiver, Sender},
    Arc,
};
use std::time::{Duration, Instant};

use crate::device::Command;
use crate::key_anim::Effect;

pub type Change = (usize, Vec<u8>, Vec<u8>);

const PAGE_DURATION: Duration = Duration::from_millis(480);

/// Leave enough samples for a visible 0 -> overshoot -> 1 pop at legacy frame rates.
/// The 12 fps preference takes about 583 ms rather than skipping the opening frames.
pub fn pop_steps(fps: u8) -> usize {
    page_steps(fps).max(8)
}

fn pop_duration(steps: usize, fps: u8) -> Duration {
    PAGE_DURATION.max(Duration::from_micros(
        1_000_000 / u64::from(fps.max(1)) * steps.saturating_sub(1) as u64,
    ))
}

/// One batch per scheduled frame; the final frame always contains the original JPEG bytes.
pub fn page_steps(fps: u8) -> usize {
    ((u64::from(fps.clamp(1, 60)) * PAGE_DURATION.as_millis() as u64 + 999) / 1000).max(2) as usize
}

/// Start in the top-left corner, 25 ms later per diagonal; finish together.
fn pop_progress(index: usize, cols: usize, frame: usize, steps: usize) -> f32 {
    let delay = 25 * (index % cols + index / cols);
    let total = PAGE_DURATION.as_millis() as usize;
    let elapsed = total * frame.saturating_sub(1) / steps.saturating_sub(1).max(1);
    (elapsed.saturating_sub(delay) as f32 / total.saturating_sub(delay).max(1) as f32)
        .clamp(0.0, 1.0)
}

/// The legacy key-level pop starts at 40%; page navigation needs a true zero.
fn page_scale(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    let q = p - 1.0;
    1.0 + 2.70158 * q.powi(3) + 1.70158 * q.powi(2) + 0.07 * (std::f32::consts::PI * p).sin()
}

pub fn first_pop_scale() -> f32 {
    page_scale(0.0)
}

fn blank_frame(width: u32, height: u32) -> image::ImageResult<Vec<u8>> {
    let face = image::RgbImage::new(width, height);
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        face.as_raw(),
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

/// Identical blank pixels for initialization and the first acknowledged HID batch.
pub fn initial_frame(width: u32, height: u32) -> image::ImageResult<Vec<u8>> {
    blank_frame(width, height)
}

fn page_pop_frame(face: &image::RgbImage, progress: f32) -> image::ImageResult<Vec<u8>> {
    let (width, height) = face.dimensions();
    if progress <= 0.0 {
        return blank_frame(width, height);
    }
    let scale = page_scale(progress);
    let w = (width as f32 * scale).round().max(1.0) as u32;
    let h = (height as f32 * scale).round().max(1.0) as u32;
    let resized = image::imageops::resize(face, w, h, image::imageops::FilterType::Triangle);
    let mut out = image::RgbImage::new(width, height);
    let left = (width as i32 - w as i32) / 2;
    let top = (height as i32 - h as i32) / 2;
    for (x, y, pixel) in resized.enumerate_pixels() {
        let (dx, dy) = (left + x as i32, top + y as i32);
        if dx >= 0 && dy >= 0 && dx < width as i32 && dy < height as i32 {
            out.put_pixel(dx as u32, dy as u32, *pixel);
        }
    }
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88).encode(
        out.as_raw(),
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

fn next_frame(
    frame: usize,
    steps: usize,
    elapsed: Duration,
    interval: Duration,
    ack: bool,
) -> usize {
    if !ack {
        return steps; // Safety timeout: never leave a partial transition on the deck.
    }
    let elapsed_frames = (elapsed.as_nanos() / interval.as_nanos().max(1)) as usize;
    frame
        .saturating_add(1)
        .max(elapsed_frames.saturating_add(1))
        .min(steps)
}

pub fn spawn(
    generation: u64,
    current: Arc<AtomicU64>,
    changes: Vec<Change>,
    effect: Effect,
    steps: usize,
    fps: u8,
    device: Sender<Command>,
    ack: Receiver<usize>,
) {
    spawn_grid(
        generation, current, changes, effect, steps, fps, 0, device, ack,
    );
}

/// If rendering fails, send all destination faces in one acknowledged HID batch.
fn send_final_on_error(
    generation: u64,
    current: &AtomicU64,
    changes: &[Change],
    steps: usize,
    device: &Sender<Command>,
) {
    if current.load(Ordering::Acquire) == generation {
        let images = changes
            .iter()
            .map(|(index, _, target)| (*index, target.clone()))
            .collect();
        if device
            .send(Command::PageBatch(generation, steps, images))
            .is_ok()
        {
            let _ = device.send(Command::PageAbort(generation));
        }
    }
}

/// A nonzero column count selects the deck-wide pop (all rendering stays off the UI thread).
#[allow(clippy::too_many_arguments)]
pub fn spawn_grid(
    generation: u64,
    current: Arc<AtomicU64>,
    changes: Vec<Change>,
    effect: Effect,
    steps: usize,
    fps: u8,
    cols: usize,
    device: Sender<Command>,
    ack: Receiver<usize>,
) {
    std::thread::spawn(move || {
        let _precise = crate::pace::Precise::new();
        // Derive the frame to send from elapsed wall time (including rendering + HID ack).
        let interval = if cols > 0 && steps > 1 {
            pop_duration(steps, fps) / (steps - 1) as u32
        } else {
            Duration::from_micros(1_000_000 / u64::from(fps.max(1)))
        };
        // Never decode all destination faces before dispatching the opening blank batch.
        let mut decoded: Option<Vec<image::ImageResult<image::RgbImage>>> = None;
        // Encode only the next batch needed: skipped frames cost no JPEG work.
        // The last batch carries the exact destination bytes, without recompression.
        let started = Instant::now();
        let mut frame = 1;
        let mut sent = 0;
        let mut batches = 0;
        let mut acks = 0;
        let mut outcome = "fin_normale";
        while frame <= steps && current.load(Ordering::Acquire) == generation {
            let images = if cols > 0 && steps > 1 {
                let mut images = Vec::with_capacity(changes.len());
                for (ordinal, (index, _, target)) in changes.iter().enumerate() {
                    if current.load(Ordering::Acquire) != generation {
                        return;
                    }
                    let jpeg = if frame == steps {
                        target.clone()
                    } else if frame == 1 {
                        let Some(jpeg) = image::ImageReader::new(std::io::Cursor::new(target))
                            .with_guessed_format()
                            .ok()
                            .and_then(|reader| reader.into_dimensions().ok())
                            .and_then(|(w, h)| initial_frame(w, h).ok())
                        else {
                            send_final_on_error(generation, &current, &changes, steps, &device);
                            return; // A failed opening frame must still restore all faces.
                        };
                        jpeg
                    } else {
                        let Some(jpeg) = decoded
                            .as_ref()
                            .and_then(|faces: &Vec<_>| faces.get(ordinal))
                            .and_then(|face: &image::ImageResult<image::RgbImage>| {
                                face.as_ref().ok()
                            })
                            .and_then(|face| {
                                page_pop_frame(face, pop_progress(*index, cols, frame, steps)).ok()
                            })
                        else {
                            send_final_on_error(generation, &current, &changes, steps, &device);
                            return; // Failed interpolation must restore the exact destination.
                        };
                        jpeg
                    };
                    images.push((*index, jpeg));
                }
                images
            } else {
                changes
                    .iter()
                    .map(|(index, from, target)| {
                        let jpeg = if frame == steps {
                            target.clone()
                        } else {
                            let p = crate::key_anim::Easing::EaseInOut
                                .sample(frame as f32 / steps as f32);
                            crate::key_render::transition_frame(from, target, effect, p)
                                .unwrap_or_else(|_| target.clone())
                        };
                        (*index, jpeg)
                    })
                    .collect()
            };
            if current.load(Ordering::Acquire) != generation
                || device
                    .send(Command::PageBatch(generation, frame, images))
                    .is_err()
            {
                return;
            }
            sent += changes.len();
            batches += 1;
            if frame == steps {
                if cols > 0 {
                    if ack.recv_timeout(Duration::from_millis(500)).ok() == Some(frame) {
                        acks += 1;
                    } else {
                        outcome = "repli_500_ms";
                    }
                }
                break;
            }
            let acknowledged = ack.recv_timeout(Duration::from_millis(500)).ok() == Some(frame);
            if acknowledged {
                acks += 1;
            } else {
                outcome = "repli_500_ms";
            }
            if cols > 0 && frame == 1 && acknowledged {
                decoded = Some(
                    changes
                        .iter()
                        .map(|(_, _, target)| {
                            image::load_from_memory(target).map(|img| img.to_rgb8())
                        })
                        .collect::<Vec<_>>(),
                );
            }
            let next = next_frame(frame, steps, started.elapsed(), interval, acknowledged);
            if acknowledged && next == frame + 1 {
                std::thread::sleep(
                    (started + interval * frame as u32).saturating_duration_since(Instant::now()),
                );
            }
            frame = next;
        }
        if current.load(Ordering::Acquire) != generation {
            return; // A newer transition owns the deck; never enqueue stale commands.
        }
        if cols > 0 {
            let _ = device.send(Command::PageTransitionSummary(
                generation,
                sent,
                acks,
                outcome,
                fps,
                steps,
                batches,
                started.elapsed().as_millis(),
            ));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_failure_sends_all_exact_final_faces() {
        let changes = vec![(0, vec![1], vec![3, 4]), (2, vec![2], vec![9, 8, 7])];
        let (device, commands) = std::sync::mpsc::channel();
        let (_acks, rx) = std::sync::mpsc::channel();
        spawn_grid(
            7,
            Arc::new(AtomicU64::new(7)),
            changes,
            Effect::NavNext,
            8,
            12,
            3,
            device,
            rx,
        );
        assert!(matches!(
            commands.recv_timeout(Duration::from_secs(2)),
            Ok(Command::PageBatch(7, 8, images))
                if images == vec![(0, vec![3, 4]), (2, vec![9, 8, 7])]
        ));
    }

    #[test]
    fn failed_render_does_not_send_stale_final_batch() {
        let (device, commands) = std::sync::mpsc::channel();
        send_final_on_error(7, &AtomicU64::new(8), &[(0, vec![1], vec![2])], 8, &device);
        assert!(commands.try_recv().is_err());
    }

    #[test]
    fn failed_render_sends_abort_after_exact_final_batch() {
        let changes = vec![(0, vec![1], vec![3, 4])];
        let (device, commands) = std::sync::mpsc::channel();
        send_final_on_error(7, &AtomicU64::new(7), &changes, 8, &device);
        assert!(matches!(
            commands.recv_timeout(Duration::from_secs(1)),
            Ok(Command::PageBatch(7, 8, images)) if images == vec![(0, vec![3, 4])]
        ));
        assert!(matches!(commands.try_recv(), Ok(Command::PageAbort(7))));
    }

    #[test]
    fn navigation_pop_starts_at_zero_and_finishes_with_exact_bytes_at_all_frame_rates() {
        let face = image::RgbImage::from_pixel(32, 32, image::Rgb([200, 80, 20]));
        let mut final_jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut final_jpeg)
            .encode(face.as_raw(), 32, 32, image::ExtendedColorType::Rgb8)
            .unwrap();
        assert!(first_pop_scale().abs() < 0.001);
        assert!((page_scale(1.0) - 1.0).abs() < 0.001);
        for fps in [12, 30, 60] {
            let steps = pop_steps(fps);
            assert!(steps >= 8);
            assert!(pop_duration(steps, fps) >= PAGE_DURATION);
            let (device, commands) = std::sync::mpsc::channel();
            let (acks, rx) = std::sync::mpsc::channel();
            spawn_grid(
                7,
                Arc::new(AtomicU64::new(7)),
                vec![(0, final_jpeg.clone(), final_jpeg.clone())],
                Effect::NavNext,
                steps,
                fps,
                5,
                device,
                rx,
            );
            let blank = initial_frame(32, 32).unwrap();
            let mut first = true;
            loop {
                match commands.recv_timeout(Duration::from_secs(3)).unwrap() {
                    Command::PageBatch(7, frame, images) => {
                        if first {
                            assert_eq!(frame, 1);
                            assert_eq!(images, vec![(0, blank.clone())]);
                            assert_ne!(images[0].1, final_jpeg);
                            first = false;
                        }
                        if frame == steps {
                            assert_eq!(images, vec![(0, final_jpeg.clone())]);
                            acks.send(frame).unwrap();
                            break;
                        }
                        acks.send(frame).unwrap();
                    }
                    _ => panic!("unexpected command during navigation pop"),
                }
            }
        }
    }

    #[test]
    fn page_step_counts_for_480_ms() {
        assert_eq!(page_steps(12), 6);
        assert_eq!(page_steps(30), 15);
        assert_eq!(page_steps(60), 29);
    }

    #[test]
    fn slow_ack_skips_intermediate_frames_but_sends_exact_final_bytes() {
        let steps = page_steps(60);
        let interval = PAGE_DURATION / (steps - 1) as u32;
        let final_jpeg = vec![255, 216, 11, 42, 255, 217];
        let encoded: Vec<_> = (1..=steps)
            .map(|step| {
                if step == steps {
                    final_jpeg.clone()
                } else {
                    vec![step as u8]
                }
            })
            .collect();
        // A fake clock: each acknowledged HID upload takes 110 ms.
        let mut elapsed = Duration::ZERO;
        let mut frame = 1;
        let mut sent = vec![frame];
        while frame < steps {
            elapsed += Duration::from_millis(110);
            frame = next_frame(frame, steps, elapsed, interval, true);
            sent.push(frame);
        }
        assert!(sent.len() < steps, "a slow deck must skip frames: {sent:?}");
        assert_eq!(sent.last().copied(), Some(steps));
        assert_eq!(encoded[frame - 1], final_jpeg);
        assert!(elapsed <= PAGE_DURATION + Duration::from_millis(110));
    }

    #[test]
    fn diagonal_pop_delay_on_five_by_three_and_three_by_two() {
        for (cols, rows) in [(5, 3), (3, 2)] {
            let first = pop_progress(0, cols, 3, 7);
            let diagonal = pop_progress(cols + 1, cols, 3, 7);
            let last = pop_progress(cols * rows - 1, cols, 3, 7);
            assert!(first > diagonal && diagonal > last);
            assert_eq!(pop_progress(0, cols, 1, 7), 0.0);
            assert_eq!(pop_progress(cols * rows - 1, cols, 7, 7), 1.0);
        }
    }

    #[test]
    fn pop_final_batch_preserves_actual_faces_without_recompression() {
        for size in [85, 126] {
            let face = image::RgbImage::from_pixel(size, size, image::Rgb([170, 90, 30]));
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
                .encode(face.as_raw(), size, size, image::ExtendedColorType::Rgb8)
                .unwrap();
            let (device, commands) = std::sync::mpsc::channel();
            let (acks, rx) = std::sync::mpsc::channel();
            spawn_grid(
                1,
                Arc::new(AtomicU64::new(1)),
                vec![(0, jpeg.clone(), jpeg.clone())],
                Effect::NavNext,
                2,
                12,
                3,
                device,
                rx,
            );
            assert!(matches!(
                commands.recv_timeout(Duration::from_secs(2)).unwrap(),
                Command::PageBatch(1, 1, _)
            ));
            acks.send(1).unwrap();
            match commands.recv_timeout(Duration::from_secs(2)).unwrap() {
                Command::PageBatch(1, 2, images) => assert_eq!(images, vec![(0, jpeg)]),
                _ => panic!("final batch must preserve original JPEG bytes"),
            }
        }
    }

    #[test]
    fn complete_batch_and_real_final_faces() {
        let current = Arc::new(AtomicU64::new(1));
        let (device, commands) = std::sync::mpsc::channel();
        let (acks, rx) = std::sync::mpsc::channel();
        let changes = vec![(0, vec![1], vec![3]), (2, vec![2], vec![4])];
        // One step means the actual final faces must be delivered together.
        spawn(1, current, changes, Effect::NavNext, 1, 12, device, rx);
        match commands.recv_timeout(Duration::from_secs(2)).unwrap() {
            Command::PageBatch(1, 1, images) => {
                assert_eq!(images, vec![(0, vec![3]), (2, vec![4])])
            }
            _ => panic!("expected one complete final batch"),
        }
        drop(acks);
    }

    #[test]
    fn delayed_ack_thins_and_missing_ack_goes_to_final() {
        let interval = Duration::from_millis(83);
        assert_eq!(
            next_frame(1, 8, Duration::from_millis(250), interval, true),
            4
        );
        assert_eq!(
            next_frame(1, 8, Duration::from_millis(500), interval, false),
            8
        );
        assert_eq!(next_frame(7, 8, Duration::ZERO, interval, true), 8);
    }

    #[test]
    fn no_ack_still_sends_real_final_faces() {
        let current = Arc::new(AtomicU64::new(7));
        let (device, commands) = std::sync::mpsc::channel();
        let (_acks, rx) = std::sync::mpsc::channel();
        spawn(
            7,
            current,
            vec![(3, vec![1], vec![9])],
            Effect::NavBack,
            4,
            12,
            device,
            rx,
        );
        assert!(matches!(
            commands.recv_timeout(Duration::from_secs(2)),
            Ok(Command::PageBatch(7, 1, _))
        ));
        match commands.recv_timeout(Duration::from_secs(2)).unwrap() {
            Command::PageBatch(7, 4, images) => assert_eq!(images, vec![(3, vec![9])]),
            _ => panic!("timeout must select final faces"),
        }
    }

    #[test]
    fn newer_navigation_cancels_old_producer() {
        let current = Arc::new(AtomicU64::new(1));
        let (device, commands) = std::sync::mpsc::channel();
        let (_acks, rx) = std::sync::mpsc::channel();
        spawn(
            1,
            current.clone(),
            vec![(0, vec![1], vec![2])],
            Effect::NavNext,
            8,
            12,
            device,
            rx,
        );
        let _ = commands.recv_timeout(Duration::from_secs(2)).unwrap();
        current.store(2, Ordering::Release);
        assert!(commands.recv_timeout(Duration::from_millis(650)).is_err());
    }

    #[test]
    fn folder_open_and_close_are_complete_batches() {
        let current = Arc::new(AtomicU64::new(1));
        let (device, commands) = std::sync::mpsc::channel();
        let base = vec![vec![1], vec![2], vec![3]];
        let folder = vec![vec![4], vec![5], vec![6]];
        for (generation, from, to) in [(1, &base, &folder), (2, &folder, &base)] {
            current.store(generation, Ordering::Release);
            let changes = from
                .iter()
                .zip(to.iter())
                .enumerate()
                .map(|(index, (a, b))| (index, a.clone(), b.clone()))
                .collect();
            let (_ack_tx, ack) = std::sync::mpsc::channel();
            spawn(
                generation,
                current.clone(),
                changes,
                Effect::NavNext,
                1,
                12,
                device.clone(),
                ack,
            );
            match commands.recv_timeout(Duration::from_secs(2)).unwrap() {
                Command::PageBatch(id, 1, images) => {
                    assert_eq!(id, generation);
                    assert_eq!(images, to.iter().cloned().enumerate().collect::<Vec<_>>());
                }
                _ => panic!("folder faces must be delivered in one final batch"),
            }
        }
    }

    #[test]
    fn folder_frames_wait_for_ack_before_sending_final_faces() {
        let current = Arc::new(AtomicU64::new(1));
        let (device, commands) = std::sync::mpsc::channel();
        for (generation, from, to) in [(1, vec![1, 2], vec![3, 4]), (2, vec![3, 4], vec![1, 2])] {
            current.store(generation, Ordering::Release);
            let (ack_tx, ack_rx) = std::sync::mpsc::channel();
            let changes = from
                .iter()
                .zip(to.iter())
                .enumerate()
                .map(|(index, (a, b))| (index, vec![*a], vec![*b]))
                .collect();
            spawn(
                generation,
                current.clone(),
                changes,
                Effect::NavNext,
                2,
                12,
                device.clone(),
                ack_rx,
            );
            assert!(matches!(
                commands.recv_timeout(Duration::from_secs(2)),
                Ok(Command::PageBatch(id, 1, images)) if id == generation && images.len() == 2
            ));
            assert!(commands.recv_timeout(Duration::from_millis(100)).is_err());
            ack_tx.send(1).unwrap();
            assert!(matches!(
                commands.recv_timeout(Duration::from_secs(2)),
                Ok(Command::PageBatch(id, 2, images))
                    if id == generation && images == to.into_iter().enumerate().map(|(i, b)| (i, vec![b])).collect::<Vec<_>>()
            ));
        }
    }

    #[test]
    fn folder_open_during_page_transition_cancels_old_frames() {
        let current = Arc::new(AtomicU64::new(1));
        let (device, commands) = std::sync::mpsc::channel();
        let (_page_ack, page_rx) = std::sync::mpsc::channel();
        spawn(
            1,
            current.clone(),
            vec![(0, vec![1], vec![2])],
            Effect::NavNext,
            8,
            12,
            device.clone(),
            page_rx,
        );
        assert!(matches!(
            commands.recv_timeout(Duration::from_secs(2)),
            Ok(Command::PageBatch(1, 1, _))
        ));
        current.store(2, Ordering::Release);
        let (_folder_ack, folder_rx) = std::sync::mpsc::channel();
        spawn(
            2,
            current,
            vec![(0, vec![2], vec![3]), (1, vec![4], vec![5])],
            Effect::NavNext,
            1,
            12,
            device,
            folder_rx,
        );
        assert!(
            matches!(commands.recv_timeout(Duration::from_secs(2)), Ok(Command::PageBatch(2, 1, images)) if images == vec![(0, vec![3]), (1, vec![5])])
        );
        assert!(commands.recv_timeout(Duration::from_millis(650)).is_err());
    }
}
