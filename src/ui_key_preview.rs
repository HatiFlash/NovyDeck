use super::*;
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq)]
struct Signature {
    face_version: u64,
    label: String,
    runtime_badge: Option<String>,
    level: Option<u32>,
    title_size: u8,
    icon_scale: u8,
    icon_tile: Option<[u8; 3]>,
    color: [u8; 3],
    background: bool,
    label_overlay: bool,
    image: String,
    icon_style: crate::model::IconStyle,
    kind: usize,
    /// Actions, plugin et choix d'icône : le pictogramme par défaut en dépend.
    content: u64,
    brightness: Option<u8>,
    widget: Option<crate::widgets::Reading>,
    animated_on: bool,
    size: u32,
    file: Option<(u64, Option<std::time::SystemTime>)>,
}
impl Signature {
    fn new(key: &Key, size: u32, face: Option<&PluginFace>) -> Self {
        Self {
            face_version: face.map_or(0, |f| f.version),
            label: key.title().to_owned(),
            runtime_badge: key.runtime_badge.clone(),
            level: key.runtime_level.map(|level| level.round() as u32),
            title_size: key.title_size,
            icon_scale: key.icon_scale,
            icon_tile: key.icon_tile,
            color: key.color,
            background: key.background,
            label_overlay: key.label_overlay,
            image: key.image.clone(),
            icon_style: crate::base_icons::style(),
            kind: crate::icons::kind(key),
            content: content(key),
            brightness: key.runtime_brightness,
            widget: crate::widgets::of(key).map(crate::widgets::reading),
            animated_on: key.runtime_animated_on,
            size,
            file: if key.image.is_empty() {
                None
            } else {
                std::fs::metadata(&key.image)
                    .ok()
                    .map(|m| (m.len(), m.modified().ok()))
            },
        }
    }
}
/// Empreinte des actions, calculée au fil de l'écriture (aucun texte n'est alloué).
fn content(key: &Key) -> u64 {
    use std::hash::Hasher;
    struct Sink(std::collections::hash_map::DefaultHasher);
    impl std::io::Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.write(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut sink = Sink(Default::default());
    let _ = serde_json::to_writer(
        &mut sink,
        &(
            &key.steps,
            &key.audio_icon,
            key.display_kind,
            &key.plugin,
            &key.plugin_state,
        ),
    );
    sink.0.finish()
}
impl Signature {
    /// Entièrement décrite par sa signature, sans animation.
    fn fixed(&self) -> bool {
        self.face_version == 0 && !self.image.to_ascii_lowercase().ends_with(".gif")
    }
}
type Frames = Vec<(egui::ColorImage, Duration)>;
struct Cached {
    signature: Signature,
    texture: Result<egui::TextureHandle, String>,
    animation: Frames,
    started: Instant,
    selected: Option<usize>,
    changed: Instant,
    loading: bool,
    /// Changement de page pendant lequel cette face est arrivée.
    turn: u64,
    /// Aucune valeur en direct (icône d'application, luminosité) dans cette face.
    fixed: bool,
    /// Face remplacée, encore visible pendant un changement de page.
    previous: Option<egui::TextureHandle>,
    /// Arrivée de cette face.
    born: Instant,
}
/// Image d'une animation en cours sur le deck, montrée aussi dans la fenêtre.
struct Live {
    /// Pas encore décodée : rien n'est calculé si la touche n'est pas à l'écran.
    jpeg: Option<Vec<u8>>,
    texture: Option<egui::TextureHandle>,
    at: Instant,
}
/// Après la dernière image, qui est la face au repos, l'aperçu normal reprend la main.
const LIVE: Duration = Duration::from_millis(1500);
/// Attente de la première image : l'ancienne face reste, sinon l'aperçu sauterait à la fin.
const LIVE_START: Duration = Duration::from_millis(150);
pub(super) struct Cache {
    entries: HashMap<usize, Cached>,
    live: HashMap<usize, Live>,
    /// Animations demandées, dont la première image n'est pas encore arrivée.
    expected: std::cell::RefCell<HashMap<usize, Instant>>,
    tx: Sender<(usize, Signature, Frames)>,
    rx: Receiver<(usize, Signature, Frames)>,
    next_repaint: Option<Duration>,
    diagnostic: (u32, u32, u32, u32),
    /// Faces fixes déjà rendues, la plus récente à la fin : revenir sur une page est immédiat.
    recent: VecDeque<(Signature, egui::TextureHandle)>,
    /// Page affichée, et ses faces rendues d'avance sur plusieurs cœurs.
    page: Option<(usize, String)>,
    turn: u64,
    ready: HashMap<usize, (Signature, Result<image::RgbImage, String>)>,
}
/// Quatre pages de 15 touches (64 Ko de texture chacune).
const RECENT: usize = 60;
impl Default for Cache {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            entries: HashMap::new(),
            live: HashMap::new(),
            expected: Default::default(),
            tx,
            rx,
            next_repaint: None,
            diagnostic: (0, 0, 0, 0),
            recent: VecDeque::new(),
            page: None,
            turn: 0,
            ready: HashMap::new(),
        }
    }
}
/// Valeurs reçues en cours de route, absentes de la signature.
fn live(key: &Key) -> bool {
    key.runtime_app_icon.is_some() || key.runtime_brightness.is_some()
}
fn selected_frame(frames: &Frames, elapsed: Duration) -> (usize, Duration) {
    let cycle: u128 = frames
        .iter()
        .map(|(_, delay)| delay.as_millis().max(80))
        .sum();
    let mut ms = elapsed.as_millis() % cycle.max(1);
    for (i, (_, delay)) in frames.iter().enumerate() {
        let span = delay.as_millis().max(80);
        if ms < span {
            return (i, Duration::from_millis((span - ms) as u64));
        }
        ms -= span;
    }
    (0, Duration::from_millis(80))
}
/// Délai avant le prochain repaint : temps restant jusqu'à la prochaine frame réelle du GIF
/// (plancher 20 ms). Sans GIF visible, `next_repaint` reste `None` et rien n'est demandé.
fn repaint_delay(remaining: Duration) -> Duration {
    remaining.max(Duration::from_millis(20))
}
impl Cache {
    pub(super) fn begin_frame(&mut self) {
        self.next_repaint = None;
        self.diagnostic = (0, 0, 0, 0);
        while let Ok((index, signature, frames)) = self.rx.try_recv() {
            if let Some(cached) = self.entries.get_mut(&index) {
                if cached.signature == signature {
                    cached.animation = frames;
                    cached.started = Instant::now();
                    cached.loading = false;
                }
            }
        }
    }
    pub(super) fn diagnostic_stats(&self) -> (u32, u32, u32, u32, Option<u64>) {
        let (a, b, c, d) = self.diagnostic;
        (
            a,
            b,
            c,
            d,
            self.next_repaint
                .map(|x| repaint_delay(x).as_millis() as u64),
        )
    }
    pub(super) fn end_frame(&self, ctx: &egui::Context) {
        if let Some(delay) = self.next_repaint {
            ctx.request_repaint_after(repaint_delay(delay));
        }
    }
    /// Face à montrer sous la nouvelle pendant un changement de page : celle qu'elle vient de
    /// remplacer, ou elle-même si la touche est identique sur les deux pages.
    pub(super) fn previous(&self, index: usize) -> Option<&egui::TextureHandle> {
        let entry = self.entries.get(&index)?;
        if entry.turn == self.turn {
            entry.previous.as_ref()
        } else {
            entry.texture.as_ref().ok()
        }
    }
    /// Image actuellement montrée pour cette touche.
    pub(super) fn shown(&self, index: usize) -> Option<egui::TextureHandle> {
        self.entries.get(&index)?.texture.as_ref().ok().cloned()
    }
    /// `true` la première fois qu'une page est affichée après une autre.
    pub(super) fn page_changed(&mut self, profile: usize, page: &str) -> bool {
        if self
            .page
            .as_ref()
            .is_some_and(|(p, id)| *p == profile && id == page)
        {
            return false;
        }
        self.page = Some((profile, page.to_owned()));
        self.live.clear();
        self.expected.borrow_mut().clear();
        self.turn += 1;
        true
    }
    /// Une animation vient d'être demandée pour cette touche.
    pub(super) fn expect(&self, index: usize) {
        self.expected.borrow_mut().insert(index, Instant::now());
    }
    /// Image d'animation envoyée au deck, tournée comme lui.
    pub(super) fn play(&mut self, index: usize, jpeg: &[u8]) {
        let texture = self.live.remove(&index).and_then(|live| live.texture);
        self.live.insert(
            index,
            Live {
                jpeg: Some(jpeg.to_vec()),
                texture,
                at: Instant::now(),
            },
        );
    }
    /// Face à montrer pendant une animation, à la place de l'aperçu fixe.
    fn animated(&mut self, ctx: &egui::Context, index: usize) -> Option<egui::TextureHandle> {
        let entry = self.entries.get(&index)?;
        let born = entry.born;
        let started = self.expected.borrow().get(&index).copied();
        // Une face changée par cette animation attend sa première image.
        let starting = started.is_some_and(|at| at.elapsed() < LIVE_START);
        let live = self.live.get_mut(&index);
        // Un GIF choisi par l'utilisateur reprend dès que l'animation se tait.
        let keep = if entry.animation.is_empty() {
            LIVE
        } else {
            LIVE_START
        };
        match live {
            Some(live) if live.at.elapsed() < keep && (live.at >= born || starting) => {
                if let Some(jpeg) = live.jpeg.take() {
                    let image = image::load_from_memory(&jpeg).ok()?.into_rgb8();
                    let image = image::imageops::rotate180(&image);
                    let size = [image.width() as usize, image.height() as usize];
                    let image = egui::ColorImage::from_rgb(size, &image);
                    match &mut live.texture {
                        Some(texture) => texture.set(image, egui::TextureOptions::LINEAR),
                        None => {
                            live.texture = Some(ctx.load_texture(
                                format!("lcd-live-{index}"),
                                image,
                                egui::TextureOptions::LINEAR,
                            ));
                        }
                    }
                }
                let left = keep.saturating_sub(live.at.elapsed());
                self.next_repaint = Some(self.next_repaint.map_or(left, |old| old.min(left)));
                live.texture.clone()
            }
            _ if starting && started.is_some_and(|at| born >= at) => {
                self.next_repaint = Some(LIVE_START / 4);
                entry.previous.clone()
            }
            _ => None,
        }
    }
    /// Rend ensemble, sur plusieurs cœurs, les faces d'une page qui ne sont pas déjà connues :
    /// l'image qui suit n'attend que la plus lente au lieu de leur somme.
    pub(super) fn prepare(&mut self, keys: Vec<(usize, Key)>, size: u32) {
        self.ready.clear();
        let missing: Vec<_> = keys
            .into_iter()
            .filter_map(|(index, key)| {
                let signature = Signature::new(&key, size, None);
                let known = self
                    .entries
                    .get(&index)
                    .is_some_and(|entry| entry.signature == signature)
                    || self.recent.iter().any(|(known, _)| *known == signature);
                (!known).then_some((index, key, signature))
            })
            .collect();
        let workers = std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(8)
            .min(missing.len());
        if workers < 2 {
            return;
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let (tx, rx) = mpsc::channel();
        std::thread::scope(|scope| {
            for _ in 0..workers {
                let (tx, next, missing) = (tx.clone(), &next, &missing);
                scope.spawn(move || {
                    while let Some((index, key, signature)) =
                        missing.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                    {
                        let image =
                            crate::key_render::preview(key, size).map_err(|e| e.to_string());
                        let _ = tx.send((*index, (signature.clone(), image)));
                    }
                });
            }
        });
        drop(tx);
        self.ready.extend(rx);
    }
    /// Garde une face fixe remplacée ; une image animée ou de plugin change, elle n'est pas gardée.
    fn retire(&mut self, index: usize) -> Option<egui::TextureHandle> {
        let old = self.entries.remove(&index)?;
        let texture = old.texture.ok()?;
        if old.signature.fixed() && old.fixed {
            self.recent.push_back((old.signature, texture.clone()));
            if self.recent.len() > RECENT {
                self.recent.pop_front();
            }
        }
        Some(texture)
    }
    pub(super) fn texture(
        &mut self,
        ctx: &egui::Context,
        index: usize,
        key: &Key,
        size: u32,
        face: Option<&PluginFace>,
    ) -> Result<egui::TextureHandle, String> {
        let signature = Signature::new(key, size, face);
        if self
            .entries
            .get(&index)
            .is_none_or(|c| c.signature != signature)
        {
            self.diagnostic.1 += 1;
            self.diagnostic.2 += 1; // first load or signature change (no asset path recorded)
            let previous = self.retire(index);
            let fixed = signature.fixed() && !live(key);
            let known = fixed
                .then(|| {
                    self.recent
                        .iter()
                        .position(|(known, _)| *known == signature)
                })
                .flatten()
                .and_then(|at| self.recent.remove(at));
            let ready = self
                .ready
                .remove(&index)
                .filter(|(ready, _)| *ready == signature);
            let render = || -> anyhow::Result<image::RgbImage> {
                if let Some(face) = face {
                    let jpeg = crate::key_render::for_plugin(
                        key,
                        size,
                        &crate::key_render::font()?,
                        face.image_bytes.as_deref(),
                        face.flash
                            .filter(|(_, when)| when.elapsed() < Duration::from_secs(1))
                            .map(|(ok, _)| ok),
                    )?;
                    return Ok(image::imageops::rotate180(
                        &image::load_from_memory(&jpeg)?.into_rgb8(),
                    ));
                }
                crate::key_render::preview(key, size)
            };
            let texture = match known {
                Some((_, texture)) => Ok(texture),
                None => ready
                    .map_or_else(|| render().map_err(|e| e.to_string()), |(_, image)| image)
                    .map(|image| {
                        ctx.load_texture(
                            format!("lcd-preview-{index}"),
                            egui::ColorImage::from_rgb([size as usize, size as usize], &image),
                            egui::TextureOptions::LINEAR,
                        )
                    }),
            };
            let loading = face.is_none()
                && key.image.to_ascii_lowercase().ends_with(".gif")
                && texture.is_ok();
            self.entries.insert(
                index,
                Cached {
                    signature: signature.clone(),
                    texture,
                    animation: Vec::new(),
                    started: Instant::now(),
                    selected: None,
                    changed: Instant::now() - Duration::from_millis(80),
                    loading,
                    turn: self.turn,
                    fixed,
                    previous,
                    born: Instant::now(),
                },
            );
            if loading {
                let tx = self.tx.clone();
                let key = key.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let frames = crate::key_render::font()
                        .and_then(|font| crate::key_render::animated(&key, size, &font))
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(|frame| {
                            let upright = image::load_from_memory(&frame.jpeg).ok()?.into_rgb8();
                            let upright = image::imageops::rotate180(&upright);
                            Some((
                                egui::ColorImage::from_rgb(
                                    [size as usize, size as usize],
                                    &upright,
                                ),
                                frame.delay,
                            ))
                        })
                        .collect();
                    let _ = tx.send((index, signature, frames));
                    ctx.request_repaint();
                });
            }
        } else {
            self.diagnostic.0 += 1;
        }
        let cached = self.entries.get_mut(&index).expect("inserted above");
        if !cached.animation.is_empty() {
            let (selected, remaining) = selected_frame(&cached.animation, cached.started.elapsed());
            let until_change = Duration::from_millis(80).saturating_sub(cached.changed.elapsed());
            if cached.selected != Some(selected) && until_change.is_zero() {
                if let Ok(texture) = &mut cached.texture {
                    texture.set(
                        cached.animation[selected].0.clone(),
                        egui::TextureOptions::LINEAR,
                    );
                    cached.selected = Some(selected);
                    cached.changed = Instant::now();
                    self.diagnostic.3 += 1;
                }
            }
            let delay = if until_change.is_zero() {
                remaining
            } else {
                remaining.max(until_change)
            };
            self.next_repaint = Some(self.next_repaint.map_or(delay, |old| old.min(delay)));
        }
        let texture = cached.texture.clone();
        match self.animated(ctx, index) {
            Some(live) => Ok(live),
            None => texture,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Une page déjà vue revient sans nouveau rendu, et une page neuve arrive d'un bloc.
    #[test]
    fn a_known_page_is_not_rendered_again() {
        let ctx = egui::Context::default();
        let mut cache = Cache::default();
        let page = |label: &str| {
            (0..4)
                .map(|i| Key {
                    label: format!("{label}{i}"),
                    ..Key::default()
                })
                .collect::<Vec<_>>()
        };
        let mut show = |name: &str, cache: &mut Cache| {
            let keys = page(name);
            let mut ids = Vec::new();
            let output = ctx.run(Default::default(), |ctx| {
                ids.clear();
                cache.begin_frame();
                if cache.page_changed(0, name) {
                    cache.prepare(keys.iter().cloned().enumerate().collect(), 126);
                }
                for (i, key) in keys.iter().enumerate() {
                    ids.push(cache.texture(ctx, i, key, 126, None).unwrap().id());
                }
                assert!(cache.ready.is_empty(), "chaque face préparée est utilisée");
                cache.end_frame(ctx);
            });
            let loaded = ids
                .iter()
                .filter(|id| output.textures_delta.set.iter().any(|(set, _)| set == *id))
                .count();
            (ids, loaded)
        };
        let (first, loaded) = show("a", &mut cache);
        assert_eq!(loaded, 4);
        let (second, loaded) = show("b", &mut cache);
        assert_eq!(loaded, 4);
        assert_eq!(cache.previous(2).unwrap().id(), first[2]);
        let (back, loaded) = show("a", &mut cache);
        assert_eq!((&back, loaded), (&first, 0));
        assert_eq!(cache.previous(0).unwrap().id(), second[0]);
        // Touche identique sur la page suivante : elle ne bouge pas.
        assert!(cache.page_changed(0, "c"));
        assert_eq!(cache.previous(0).unwrap().id(), first[0]);
    }
    #[test]
    fn animation_keeps_one_texture_and_bounds_repaint() {
        let ctx = egui::Context::default();
        let mut cache = Cache::default();
        let key = Key::default();
        let mut first_id = None;
        let first = ctx.run(Default::default(), |ctx| {
            cache.begin_frame();
            let texture = cache.texture(ctx, 0, &key, 126, None).unwrap();
            cache.end_frame(ctx);
            first_id = Some(texture.id());
        });
        assert_eq!(
            first
                .textures_delta
                .set
                .iter()
                .filter(|(id, _)| Some(*id) == first_id)
                .count(),
            1
        );
        let image = egui::ColorImage::new([126, 126], egui::Color32::RED);
        cache.entries.get_mut(&0).unwrap().animation = vec![
            (image.clone(), Duration::from_millis(20)),
            (image, Duration::from_millis(20)),
        ];
        let mut second_id = None;
        let second = ctx.run(Default::default(), |ctx| {
            cache.begin_frame();
            let texture = cache.texture(ctx, 0, &key, 126, None).unwrap();
            cache.end_frame(ctx);
            second_id = Some(texture.id());
        });
        assert_eq!(first_id, second_id);
        assert_eq!(
            second
                .textures_delta
                .set
                .iter()
                .filter(|(id, _)| Some(*id) == second_id)
                .count(),
            1
        );
        let third = ctx.run(Default::default(), |ctx| {
            cache.begin_frame();
            let _ = cache.texture(ctx, 0, &key, 126, None).unwrap();
            cache.end_frame(ctx);
        });
        assert!(third
            .textures_delta
            .set
            .iter()
            .all(|(id, _)| Some(*id) != first_id));
        assert!(cache.next_repaint.is_some());
        assert_eq!(
            repaint_delay(Duration::from_millis(5)),
            Duration::from_millis(20)
        );
        assert_eq!(
            repaint_delay(Duration::from_millis(63)),
            Duration::from_millis(63)
        );
        assert_eq!(
            selected_frame(&cache.entries[&0].animation, Duration::from_millis(79)).0,
            0
        );
        assert_eq!(
            selected_frame(&cache.entries[&0].animation, Duration::from_millis(80)).0,
            1
        );
    }
}
