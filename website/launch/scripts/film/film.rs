// Studio des clips du site : la vraie interface, rendue hors écran à 60 images/s,
// pilotée par un script texte. NOVYDECK_FILM=<script>, NOVYDECK_FILM_OUT=<dossier>, NOVYDECK_FILM_LANG=fr|en.
use std::sync::Arc;
type Tex = HashMap<egui::TextureId, Arc<egui::ColorImage>>;
struct Snap { prims: Arc<Vec<egui::ClippedPrimitive>>, tex: Arc<Tex>, hash: u64, cam: [f32; 3], cur: egui::Pos2, down: bool, ring: f32, ghost: bool, mouse: bool }
/// Annotations du studio : pastille de texte, projecteur, doigt sur la touche, niveau du volume.
#[derive(Default)]
struct Notes { cap: Option<(String, egui::Pos2)>, capa: f32, next: Option<Option<(String, egui::Pos2)>>, dim: Option<Rect>, dima: f32, dimon: bool, finger: Option<egui::Pos2>, fa: f32, fon: bool, press: f32, held: f32, down: bool, level: Option<f32>, la: f32, lon: bool, lpos: egui::Pos2, up: bool, flip: f32 }
struct Film { live: bool, notes: Notes, mouse: bool, full: bool, h: Harness, size: Vec2, n: u64, t0: Instant, cur: egui::Pos2, cam: [f32; 3], down: bool, ring: f32, ghost: bool, tex: Tex, texv: Arc<Tex>, snaps: Vec<Snap>, shapes: Vec<egui::epaint::ClippedShape>, rec: bool, hover: Option<PathBuf> }
const PPP: f32 = 2.0;
/// Taille de la souris, en pour cent : plus grande quand le clip est affiché en petit.
static FILM_CURSOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);
fn ease(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * t * (10.0 - 15.0 * t + 6.0 * t * t) }
fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, egui::Pos2)> {
    fn walk(s: &egui::Shape, clip: Rect, out: &mut Vec<(String, egui::Pos2)>) {
        match s {
            egui::Shape::Text(t) => { let c = t.pos + t.galley.rect.center().to_vec2(); if clip.contains(c) { out.push((t.galley.job.text.clone(), c)); } }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    for s in shapes { walk(&s.shape, s.clip_rect, &mut out); }
    out
}
impl Notes {
    fn draw(&mut self, ctx: &egui::Context) {
        let to = |v: &mut f32, on: bool, t: f32| { let d = 1.0 / 60.0 / t; *v = if on { (*v + d).min(1.0) } else { (*v - d).max(0.0) }; };
        if let Some(n) = &self.next { if self.capa <= 0.0 { self.cap = n.clone(); self.next = None; } }
        to(&mut self.capa, self.next.is_none() && self.cap.is_some(), 0.14);
        to(&mut self.dima, self.dimon, 0.35); to(&mut self.fa, self.fon, 0.22); to(&mut self.la, self.lon, 0.22); to(&mut self.press, self.down, 0.09);
        self.held = if self.down { self.held + 1.0 / 60.0 } else { 0.0 };
        FILM_PRESS.lock().unwrap().1 = 1.0 - 0.07 * ease(self.press);
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Debug, egui::Id::new("studio")));
        let mul = |c: Color32, a: f32| c.gamma_multiply(ease(a));
        if let (Some(r), true) = (self.dim, self.dima > 0.0) { p.rect_stroke(r, 15.0, egui::Stroke::new(1600.0, mul(Color32::from_rgba_unmultiplied(4, 7, 14, 205), self.dima)), egui::StrokeKind::Outside); }
        if let (Some(v), true) = (self.level, self.la > 0.0) {
            let (w, c) = (172.0, self.lpos); let bar = Rect::from_center_size(c, vec2(w, 9.0));
            p.rect_filled(bar, 4.5, mul(Color32::from_rgb(52, 60, 76), self.la));
            p.rect_filled(Rect::from_min_size(bar.min, vec2(w * v / 100.0, 9.0)), 4.5, mul(Color32::WHITE, self.la));
            self.flip = (self.flip + 1.0 / 60.0 / 0.3).min(1.0); let g = bar.left_center() - vec2(30.0, 0.0); let pop = 1.0 + 0.35 * (self.flip * std::f32::consts::PI).sin();
            p.circle_filled(g, 17.0 * pop, mul(Color32::from_rgb(255, 210, 63), self.la)); let k = egui::Stroke::new(3.6, mul(Color32::from_rgb(11, 15, 23), self.la)); let q = 7.5 * pop;
            p.line_segment([g - vec2(q, 0.0), g + vec2(q, 0.0)], k); if self.up { p.line_segment([g - vec2(0.0, q), g + vec2(0.0, q)], k); }
            p.text(bar.right_center() + vec2(12.0, 0.0), egui::Align2::LEFT_CENTER, format!("{v:.0} %"), egui::FontId::proportional(19.0), mul(Color32::WHITE, self.la));
        }
        if let (Some(c), true) = (self.finger, self.fa > 0.0) {
            let q = ease(self.press); let r = 21.0 - 4.0 * q;
            if self.held > 0.0 { let t = (self.held % 0.7) / 0.7; p.circle_stroke(c, 17.0 + 24.0 * t, egui::Stroke::new(2.0, mul(Color32::WHITE, 1.0).gamma_multiply(0.8 * (1.0 - t)))); }
            p.circle_filled(c, r, mul(Color32::WHITE, self.fa).gamma_multiply(0.38 + 0.34 * q));
            p.circle_stroke(c, r, egui::Stroke::new(2.0, mul(Color32::WHITE, self.fa)));
        }
        if let Some((t, c)) = &self.cap {
            let ink = mul(Color32::from_rgb(11, 15, 23), self.capa);
            let g = p.layout_no_wrap(t.clone(), theme::strong(19.0), ink);
            let r = Rect::from_center_size(*c + vec2(0.0, 6.0 * (1.0 - ease(self.capa))), g.size() + vec2(28.0, 16.0));
            p.rect_filled(r, 12.0, mul(Color32::from_rgb(255, 210, 63), self.capa));
            p.galley(r.center() - g.size() / 2.0, g, ink);
        }
    }
}
impl Film {
    /// Appui sur la touche du deck : même seuil (300 ms), même cadence et même inversion que l'application.
    fn press(&mut self, k: usize, secs: f32) {
        FILM_PRESS.lock().unwrap().0 = k; self.notes.down = true;
        let up = self.h.app.config.keys()[k].switch_direction_up.unwrap();
        let t0 = Instant::now(); let wait = crate::volume_hold::SWITCH_THRESHOLD; let mut hold = crate::volume_hold::VolumeHold::default(); let mut on = false;
        for i in 0..(secs * 60.0) as u64 {
            let at = Duration::from_micros(i * 1_000_000 / 60);
            if at >= wait { let d = if up { crate::volume_hold::Direction::Up } else { crate::volume_hold::Direction::Down };
                let n = if !on { on = true; hold.down(t0 + wait, d); 1 } else if hold.tick(t0 + at).is_some() { crate::volume_hold::repeat_count(at - wait) } else { 0 };
                if let Some(l) = &mut self.notes.level { for _ in 0..n { *l = d.apply(*l as u8) as f32; } } self.level(k); }
            self.tick(vec![], vec![]);
        }
        self.notes.down = false;
        if crate::volume_hold::switch_release(Duration::from_secs_f32(secs)) == crate::volume_hold::SwitchRelease::Reverse {
            let app = &mut self.h.app; app.applied = app.config.clone();
            assert!(reverse_single_key(&mut app.config, &mut app.applied, k)); app.key_previews = Default::default(); self.notes.up = !up; self.notes.flip = 0.0;
        }
        self.tick(vec![], vec![]);
    }
    fn level(&mut self, k: usize) {
        let Some(l) = self.notes.level else { return }; let app = &mut self.h.app;
        let id = crate::engine::identity(&app.config.profiles[app.config.active].name, &app.config.page, k);
        app.volume_levels.insert(id, (l, Some(false)));
    }
    fn tick(&mut self, mut events: Vec<Input>, dropped: Vec<egui::DroppedFile>) {
        self.n += 1;
        let due = self.t0 + Duration::from_micros(self.n * 1_000_000 / 60);
        if let Some(d) = due.checked_duration_since(Instant::now()) { std::thread::sleep(d); }
        events.insert(0, Input::PointerMoved(self.cur));
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, self.size)), time: Some(self.n as f64 / 60.0), predicted_dt: 1.0 / 60.0, events, focused: true, dropped_files: dropped,
            hovered_files: self.hover.iter().map(|p| egui::HoveredFile { path: Some(p.clone()), ..Default::default() }).collect(), ..Default::default()
        };
        let app = &mut self.h.app; let notes = &mut self.notes;
        if self.live { readme_tests::synced(&mut app.gate); }
        if self.full { for k in app.config.keys_mut() { k.background = false; k.label.clear(); } }
        let out = self.h.ctx.run(input, |ctx| { app.frame(ctx); notes.draw(ctx); });
        let changed = !out.textures_delta.set.is_empty();
        for (id, delta) in &out.textures_delta.set {
            let image = match &delta.image { egui::ImageData::Color(c) => (**c).clone(), egui::ImageData::Font(f) => egui::ColorImage { size: f.size, pixels: f.srgba_pixels(None).collect() } };
            if let Some([x, y]) = delta.pos {
                let t = Arc::make_mut(self.tex.get_mut(id).unwrap());
                for r in 0..image.size[1] { for c in 0..image.size[0] { t[(x + c, y + r)] = image[(c, r)]; } }
            } else { self.tex.insert(*id, Arc::new(image)); }
        }
        if changed { self.texv = Arc::new(self.tex.clone()); }
        if self.rec {
            let prims = self.h.ctx.tessellate(out.shapes.clone(), out.pixels_per_point);
            use std::hash::{Hash, Hasher};
            let mut hs = std::collections::hash_map::DefaultHasher::new();
            for p in &prims { if let egui::epaint::Primitive::Mesh(m) = &p.primitive {
                for v in &m.vertices { v.pos.x.to_bits().hash(&mut hs); v.pos.y.to_bits().hash(&mut hs); v.uv.x.to_bits().hash(&mut hs); v.uv.y.to_bits().hash(&mut hs); v.color.to_array().hash(&mut hs); }
                p.clip_rect.max.y.to_bits().hash(&mut hs);
            } }
            (Arc::as_ptr(&self.texv) as usize).hash(&mut hs);
            let hash = hs.finish();
            let prims = match self.snaps.last() { Some(l) if l.hash == hash => l.prims.clone(), _ => Arc::new(prims) };
            self.snaps.push(Snap { prims, tex: self.texv.clone(), hash, cam: self.cam, cur: self.cur, down: self.down, ring: self.ring, ghost: self.ghost, mouse: self.mouse });
        }
        if self.ring >= 0.0 { self.ring += 1.0 / 60.0; if self.ring > 0.45 { self.ring = -1.0; } }
        self.shapes = out.shapes;
    }
    fn target(&self, s: &str) -> Option<egui::Pos2> {
        let (body, off) = match s.rsplit_once('+') { Some((b, o)) if o.contains(',') => (b, o), _ => (s, "0,0") };
        let mut it = off.split(',').map(|v| v.parse::<f32>().unwrap_or(0.0));
        let off = vec2(it.next().unwrap_or(0.0), it.next().unwrap_or(0.0));
        let (kind, v) = body.split_once(':')?;
        let p = match kind {
            "p" => { let mut i = v.split(',').map(|v| v.parse::<f32>().unwrap()); pos2(i.next()?, i.next()?) }
            "k" => { let i: usize = v.parse().ok()?; self.h.app.drop_targets.iter().find(|(_, k)| *k == i)?.0.center() }
            _ => {
                let (name, nth) = match v.rsplit_once('#') { Some((a, n)) => (a, n.parse().unwrap_or(0)), None => (v, 0) };
                let tr = crate::i18n::tr(Box::leak(name.to_string().into_boxed_str())).to_string();
                let all = texts(&self.shapes);
                let mut exact: Vec<_> = all.iter().filter(|(t, _)| *t == tr).collect();
                if exact.is_empty() { exact = all.iter().filter(|(t, _)| t.starts_with(&tr)).collect(); }
                exact.get(nth)?.1
            }
        };
        Some(p + off)
    }
    fn go(&mut self, to: egui::Pos2, dur: f32) {
        let a = self.cur; let d = to - a; let n = (dur * 60.0).round().max(1.0) as i32;
        for i in 1..=n { let e = ease(i as f32 / n as f32); let bow = (e * std::f32::consts::PI).sin() * 0.05; self.cur = a + d * e + vec2(-d.y, d.x) * bow; self.tick(vec![], vec![]); }
    }
}
#[test]
#[ignore = "produit les clips du site"]
fn film() {
    let env = |k: &str| std::env::var(k).expect(k);
    let out = PathBuf::from(env("NOVYDECK_FILM_OUT")); std::fs::create_dir_all(&out).unwrap();
    let lang = env("NOVYDECK_FILM_LANG"); let lang: &'static str = Box::leak(lang.into_boxed_str());
    crate::i18n::set_language(lang);
    let mut h = demo_harness();
    crate::i18n::set_language(lang);
    h.app.preferences.reduce_motion = false;
    theme::apply(&h.ctx, true);
    h.ctx.set_pixels_per_point(PPP);
    let size = vec2(1280.0, 800.0);
    let mut f = Film { live: false, notes: Notes::default(), mouse: true, full: false, h, size, n: 0, t0: Instant::now(), cur: pos2(900.0, 860.0), cam: [640.0, 400.0, 1.0], down: false, ring: -1.0, ghost: false, tex: HashMap::new(), texv: Default::default(), snaps: vec![], shapes: vec![], rec: false, hover: None };
    let mut ghost = None;
    for (ln, line) in std::fs::read_to_string(env("NOVYDECK_FILM")).unwrap().replace("@faces", &std::env::var("NOVYDECK_FILM_FACES").unwrap_or_default()).lines().enumerate() {
        let line = line.trim(); if line.is_empty() || line.starts_with('#') { continue; }
        let a: Vec<&str> = line.split('|').collect();
        let num = |i: usize, d: f32| a.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
        let find = |f: &Film, s: &str| f.target(s).unwrap_or_else(|| panic!("ligne {} : « {s} » introuvable dans {:?}", ln + 1, texts(&f.shapes).iter().map(|t| &t.0).collect::<Vec<_>>()));
        match a[0] {
            "warm" => for _ in 0..(num(1, 1.0) * 60.0) as i32 { f.tick(vec![], vec![]); },
            "full" => f.full = true,
            "ios" => { f.h.app.config.icon_style = crate::model::IconStyle::Ios; crate::base_icons::set_style(crate::model::IconStyle::Ios); }
            "names" => { let i = f.h.app.config.active; f.h.app.config.profiles[i].name = a[1].into(); f.h.app.config.profiles[0].name = a[2].into(); }
            "rec" => f.rec = true,
            "cut" => f.rec = false,
            "at" => f.cur = find(&f, a[1]),
            "go" => { let p = find(&f, a[1]); let d = (0.34 + (p - f.cur).length() / 1100.0).min(1.05); f.go(p, num(2, d)); }
            "down" => { f.down = true; f.ring = 0.0; let p = f.cur; f.tick(vec![button(p, true)], vec![]); }
            "up" => { f.down = false; let p = f.cur; f.tick(vec![button(p, false)], vec![]); }
            "click" => { let p = f.cur; f.down = true; f.ring = 0.0; f.tick(vec![button(p, true)], vec![]); for _ in 0..5 { f.tick(vec![], vec![]); } f.down = false; f.tick(vec![button(p, false)], vec![]); }
            "wait" => for _ in 0..(num(1, 0.5) * 60.0) as i32 { f.tick(vec![], vec![]); },
            "wheel" => { let n = (num(2, 0.6) * 60.0) as i32; for _ in 0..n { f.tick(vec![Input::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, num(1, -100.0) / n as f32), modifiers: Modifiers::NONE }], vec![]); } }
            // zoom|cible|échelle|durée : la souris reste en place
            "zoom" => { let c = find(&f, a[1]); let s = num(2, 1.0); let to = [c.x.clamp(640.0 / s, 1280.0 - 640.0 / s), c.y.clamp(400.0 / s, 800.0 - 400.0 / s), s]; let from = f.cam; let n = (num(3, 0.9) * 60.0).max(1.0) as i32;
                for i in 1..=n { let e = ease(i as f32 / n as f32); for k in 0..3 { f.cam[k] = from[k] + (to[k] - from[k]) * e; } f.tick(vec![], vec![]); } }
            // gozoom|cible souris|cible caméra|échelle|durée : les deux ensemble
            "gozoom" => { let p = find(&f, a[1]); let c = find(&f, a[2]); let s = num(3, 1.0); let to = [c.x.clamp(640.0 / s, 1280.0 - 640.0 / s), c.y.clamp(400.0 / s, 800.0 - 400.0 / s), s]; let from = f.cam; let o = f.cur; let n = (num(4, 1.0) * 60.0) as i32;
                for i in 1..=n { let e = ease(i as f32 / n as f32); for k in 0..3 { f.cam[k] = from[k] + (to[k] - from[k]) * e; } f.cur = o + (p - o) * e; f.tick(vec![], vec![]); } }
            // cap|texte|cible (vide : la pastille s'efface) ; spot|touche ; finger|touche ; press|touche|secondes ; vol|touche|niveau|cible
            "cap" => { let n = if a.len() < 3 || a[1].is_empty() { None } else { Some((a[1].to_string(), find(&f, a[2]))) }; f.notes.next = Some(n); }
            "spot" => { f.notes.dimon = a.len() > 1; if a.len() > 1 { let i = num(1, 0.0) as usize; let j = num(2, i as f32) as usize; f.notes.dim = f.h.app.drop_targets.iter().filter(|(_, k)| *k == i || *k == j).map(|(r, _)| r.expand(3.0)).reduce(|a, b| a.union(b)); } }
            "finger" => { f.notes.fon = a.len() > 1; if a.len() > 1 { f.notes.finger = Some(find(&f, a[1])); } }
            "press" => f.press(num(1, 0.0) as usize, num(2, 0.15)),
            "vol" => { f.notes.level = Some(num(2, 50.0)); let k = num(1, 0.0) as usize; f.level(k); f.notes.up = f.h.app.config.keys()[k].switch_direction_up.unwrap_or(true); f.notes.flip = 1.0; f.notes.lon = a.len() > 3; if a.len() > 3 { f.notes.lpos = find(&f, a[3]); } }
            "mouse" => f.mouse = a[1] == "on",
            "hd" => FILM_HD.store(true, std::sync::atomic::Ordering::Relaxed),
            "rclick" => { let p = f.cur; f.ring = 0.0; for d in [true, false] { f.tick(vec![Input::PointerButton { pos: p, button: egui::PointerButton::Secondary, pressed: d, modifiers: Modifiers::NONE }], vec![]); } }
            "select" => f.h.app.selected = num(1, 0.0) as usize,
            "key" => { let k = serde_json::from_str(&a[2..].join("|")).unwrap_or_else(|e| panic!("ligne {}: {e}", ln + 1)); f.h.app.config.keys_mut()[num(1, 0.0) as usize] = k; }
            "sync" => f.h.app.applied = f.h.app.config.clone(),
            "workflow" => { f.h.app.show_workflow = true; f.h.app.preferences.workshop_advanced = false; }
            "ghost" => { ghost = Some(image::open(a[1]).unwrap().to_rgba8()); f.ghost = true; }
            "hover" => f.hover = Some(a[1].into()),
            "drop" => { f.hover = None; f.ghost = false; let file = egui::DroppedFile { path: Some(a[1].into()), ..Default::default() }; f.tick(vec![], vec![file]); }
            // Capture nette de la fenêtre entière, sans la souris : shot|nom
            "shot" => { let was = f.rec; f.rec = true; f.tick(vec![], vec![]); f.rec = was; paint(&f.snaps.pop().unwrap()).save(out.join(format!("{}.png", a[1]))).unwrap(); }
            // Deck simulé, sans bulles d'aide devant les touches : connect
            "connect" => { readme_tests::connect(&mut f.h, "fifine_d6"); f.live = true; f.h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 1e6); }
            "cursor" => FILM_CURSOR.store(num(1, 100.0) as u32, std::sync::atomic::Ordering::Relaxed),
            "dump" => { let t = texts(&f.shapes).iter().map(|(t, p)| format!("{:.0},{:.0} {t}", p.x, p.y)).collect::<Vec<_>>().join("\n"); std::fs::write(out.join(format!("{}.txt", a[1])), t).unwrap();
                let was = f.rec; f.rec = true; f.tick(vec![], vec![]); f.rec = was; let s = f.snaps.pop().unwrap(); let ui = paint(&s); shoot(sample(&ui, &s, 1280, 800), &s, None, 1280, 800).save(out.join(format!("{}.png", a[1]))).unwrap(); }
            other => panic!("ligne {} : commande {other}", ln + 1),
        }
    }
    let snaps = f.snaps; if snaps.is_empty() { return; }
    // Une peinture par état distinct de l'interface, puis caméra et souris par image.
    let mut groups: Vec<(usize, usize)> = vec![];
    for i in 0..snaps.len() { match groups.last_mut() { Some(g) if snaps[g.0].hash == snaps[i].hash => g.1 = i + 1, _ => groups.push((i, i + 1)) } }
    eprintln!("{} images, {} états", snaps.len(), groups.len());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| { for _ in 0..4 { sc.spawn(|| loop {
        let g = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some(&(a, b)) = groups.get(g) else { break };
        let ui = paint(&snaps[a]);
        let mut base: Option<([f32; 3], image::RgbaImage)> = None;
        for i in a..b { if base.as_ref().is_none_or(|(c, _)| *c != snaps[i].cam) { base = Some((snaps[i].cam, sample(&ui, &snaps[i], 1600, 1000))); } let im = shoot(base.as_ref().unwrap().1.clone(), &snaps[i], ghost.as_ref(), 1600, 1000); std::fs::write(out.join(format!("{i:05}.rgba")), im.as_raw()).unwrap(); }
    }); } });
}
fn paint(s: &Snap) -> image::RgbaImage {
    let (w, h) = ((1280.0 * PPP) as i32, (800.0 * PPP) as i32);
    let mut img = image::RgbaImage::from_pixel(w as u32, h as u32, image::Rgba([24, 26, 31, 255]));
    let buf: &mut [u8] = &mut img;
    for p in s.prims.iter() {
        let egui::epaint::Primitive::Mesh(m) = &p.primitive else { continue }; let Some(tx) = s.tex.get(&m.texture_id) else { continue };
        let (cx0, cy0) = ((p.clip_rect.min.x * PPP).round().max(0.0) as i32, (p.clip_rect.min.y * PPP).round().max(0.0) as i32);
        let (cx1, cy1) = (((p.clip_rect.max.x * PPP).round() as i32).min(w), ((p.clip_rect.max.y * PPP).round() as i32).min(h));
        let (tw, th) = (tx.size[0], tx.size[1]);
        for t in m.indices.chunks_exact(3) {
            let v = [m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]];
            // Sommets calés au 1/64 px et arêtes en entiers : aucune couture entre 2 triangles voisins.
            let mut q: Vec<(i64, i64)> = v.iter().map(|v| ((v.pos.x * PPP * 64.0).round() as i64, (v.pos.y * PPP * 64.0).round() as i64)).collect();
            let mut area = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[1].1 - q[0].1) * (q[2].0 - q[0].0); if area == 0 { continue; }
            let mut v = v; if area < 0 { v.swap(1, 2); q.swap(1, 2); area = -area; }
            let lo = |k: fn(&(i64, i64)) -> i64| q.iter().map(k).min().unwrap(); let hi = |k: fn(&(i64, i64)) -> i64| q.iter().map(k).max().unwrap();
            let ymin = (lo(|p| p.1).div_euclid(64)).max(cy0 as i64) as i32; let ymax = (hi(|p| p.1).div_euclid(64) + 1).min(cy1 as i64) as i32;
            let xmin = (lo(|p| p.0).div_euclid(64)).max(cx0 as i64); let xmax = (hi(|p| p.0).div_euclid(64) + 1).min(cx1 as i64);
            // e(x) = a·x + c ≥ 0 pour chaque arête ; une arête partagée n'appartient qu'à 1 triangle
            let edge = |a: (i64, i64), b: (i64, i64)| { let (dx, dy) = (b.0 - a.0, b.1 - a.1); (dx, dy, a, if dy < 0 || (dy == 0 && dx > 0) { 0 } else { 1 }) };
            let ed = [edge(q[1], q[2]), edge(q[2], q[0]), edge(q[0], q[1])];
            let flat = v[0].uv == v[1].uv && v[1].uv == v[2].uv; let c: Vec<[f32; 4]> = v.iter().map(|v| v.color.to_array().map(|x| x as f32)).collect();
            for y in ymin..ymax { let py = y as i64 * 64 + 32; let (mut x0, mut x1) = (xmin, xmax);
                for (dx, dy, a, bias) in ed { let k = -dy * 64; let c = dx * (py - a.1) - dy * (32 - a.0) - bias;
                    if k > 0 { x0 = x0.max((-c + k - 1).div_euclid(k)); } else if k < 0 { x1 = x1.min(c.div_euclid(-k) + 1); } else if c < 0 { x1 = x0; } }
                for x in x0..x1 { let px = x * 64 + 32; let x = x as i32;
                let bar = |(dx, dy, a, _): (i64, i64, (i64, i64), i64)| (dx * (py - a.1) - dy * (px - a.0)) as f64 / area as f64;
                let (wa, wb) = (bar(ed[0]) as f32, bar(ed[1]) as f32); let wc = 1.0 - wa - wb;
                let tex = if flat { let u = (v[0].uv.x * tw as f32) as usize; let k = (v[0].uv.y * th as f32) as usize; tx[(u.min(tw - 1), k.min(th - 1))].to_array().map(|x| x as f32) } else {
                    let ux = v[0].uv.x * wa + v[1].uv.x * wb + v[2].uv.x * wc; let uy = v[0].uv.y * wa + v[1].uv.y * wb + v[2].uv.y * wc;
                    let fx = (ux * tw as f32 - 0.5).clamp(0.0, (tw - 1) as f32); let fy = (uy * th as f32 - 0.5).clamp(0.0, (th - 1) as f32);
                    let (x0, y0) = (fx as usize, fy as usize); let (x1, y1) = ((x0 + 1).min(tw - 1), (y0 + 1).min(th - 1)); let (dx, dy) = (fx - x0 as f32, fy - y0 as f32);
                    let mut o = [0.0f32; 4]; for (a, b, w) in [(x0, y0, (1.0 - dx) * (1.0 - dy)), (x1, y0, dx * (1.0 - dy)), (x0, y1, (1.0 - dx) * dy), (x1, y1, dx * dy)] { let t = tx[(a, b)].to_array(); for k in 0..4 { o[k] += t[k] as f32 * w; } } o };
                let i = ((y * w + x) * 4) as usize; let mut s4 = [0.0f32; 4]; for k in 0..4 { s4[k] = (c[0][k] * wa + c[1][k] * wb + c[2][k] * wc) * tex[k] / 255.0; }
                let inv = 1.0 - s4[3] / 255.0; for k in 0..3 { buf[i + k] = (s4[k] + buf[i + k] as f32 * inv + 0.5).clamp(0.0, 255.0) as u8; }
            } }
        }
    }
    img
}
/// Caméra (cadrage + échelle), puis souris nette par-dessus.
fn sample(ui: &image::RgbaImage, s: &Snap, w: u32, h: u32) -> image::RgbaImage {
    let (uw, uh) = (ui.width() as i32, ui.height() as i32); let src: &[u8] = ui;
    let k = 1280.0 / w as f32 / s.cam[2]; let ox = s.cam[0] - w as f32 * k / 2.0; let oy = s.cam[1] - h as f32 * k / 2.0; let r = k * PPP;
    let mut im = image::RgbaImage::new(w, h);
    let n = if r > 1.05 { 2 } else { 1 };
    for y in 0..h { for x in 0..w { let mut o = [0.0f32; 3];
        for j in 0..n { for i in 0..n {
            let fx = ((ox + (x as f32 + (i as f32 + 0.5) / n as f32) * k) * PPP - 0.5).clamp(0.0, (uw - 1) as f32); let fy = ((oy + (y as f32 + (j as f32 + 0.5) / n as f32) * k) * PPP - 0.5).clamp(0.0, (uh - 1) as f32);
            let (x0, y0) = (fx as i32, fy as i32); let (x1, y1) = ((x0 + 1).min(uw - 1), (y0 + 1).min(uh - 1)); let (dx, dy) = (fx - x0 as f32, fy - y0 as f32);
            for (a, b, q) in [(x0, y0, (1.0 - dx) * (1.0 - dy)), (x1, y0, dx * (1.0 - dy)), (x0, y1, (1.0 - dx) * dy), (x1, y1, dx * dy)] { let p = ((b * uw + a) * 4) as usize; for c in 0..3 { o[c] += src[p + c] as f32 * q; } }
        } }
        let d = (n * n) as f32; im.put_pixel(x, y, image::Rgba([(o[0] / d + 0.5) as u8, (o[1] / d + 0.5) as u8, (o[2] / d + 0.5) as u8, 255]));
    } }
    im
}
fn shoot(mut im: image::RgbaImage, s: &Snap, ghost: Option<&image::RgbaImage>, w: u32, h: u32) -> image::RgbaImage {
    let k = 1280.0 / w as f32 / s.cam[2]; let ox = s.cam[0] - w as f32 * k / 2.0; let oy = s.cam[1] - h as f32 * k / 2.0;
    let mx = (s.cur.x - ox) / k; let my = (s.cur.y - oy) / k; let u = w as f32 / 1280.0 * s.cam[2].sqrt();
    let mut blend = |x: i32, y: i32, c: [f32; 3], a: f32| if a > 0.0 && x >= 0 && y >= 0 && x < w as i32 && y < h as i32 { let p = im.get_pixel_mut(x as u32, y as u32); for i in 0..3 { p.0[i] = (p.0[i] as f32 * (1.0 - a) + c[i] * a + 0.5) as u8; } };
    if s.ring >= 0.0 { let t = s.ring / 0.45; let rad = (8.0 + 26.0 * (1.0 - (1.0 - t) * (1.0 - t))) * u; let al = 0.8 * (1.0 - t); let b = rad as i32 + 4;
        for y in -b..=b { for x in -b..=b { let d = ((x * x + y * y) as f32).sqrt(); let a = (1.0 - ((d - rad).abs() - 1.3 * u).max(0.0)).clamp(0.0, 1.0) * al; blend(mx as i32 + x, my as i32 + y, [110.0, 165.0, 255.0], a); } } }
    if let (true, Some(g)) = (s.ghost, ghost) { let side = (58.0 * u) as i32; for y in 0..side { for x in 0..side { let p = g.get_pixel(((x as f32 + 0.5) / side as f32 * g.width() as f32) as u32, ((y as f32 + 0.5) / side as f32 * g.height() as f32) as u32).0; blend(mx as i32 + x + (6.0 * u) as i32, my as i32 + y + (10.0 * u) as i32, [p[0] as f32, p[1] as f32, p[2] as f32], p[3] as f32 / 255.0 * 0.92); } } }
    if !s.mouse { return im; }
    // flèche classique, suréchantillonnée 4×4
    let sc = u * if s.down { 1.18 } else { 1.32 } * FILM_CURSOR.load(std::sync::atomic::Ordering::Relaxed) as f32 / 100.0; let poly = [(0.0f32, 0.0f32), (0.0, 17.0), (3.9, 13.3), (6.4, 19.2), (9.0, 18.1), (6.5, 12.3), (11.9, 12.3)];
    let dist = |px: f32, py: f32| { let mut d = f32::MAX; let mut inside = false; let n = poly.len(); for i in 0..n { let (a, b) = (poly[i], poly[(i + 1) % n]); let (ex, ey) = (b.0 - a.0, b.1 - a.1); let t = (((px - a.0) * ex + (py - a.1) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0); d = d.min(((px - a.0 - ex * t).powi(2) + (py - a.1 - ey * t).powi(2)).sqrt()); if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0 { inside = !inside; } } if inside { -d } else { d } };
    for y in -(6.0 * sc) as i32..(28.0 * sc) as i32 { for x in -(6.0 * sc) as i32..(22.0 * sc) as i32 {
        let px = (x as f32 + 0.5 - mx.fract()) / sc; let py = (y as f32 + 0.5 - my.fract()) / sc; let (sx, sy) = (mx.floor() as i32 + x, my.floor() as i32 + y);
        blend(sx, sy, [0.0; 3], 0.42 * (1.0 - dist(px - 0.8, py - 1.8) / 3.6).clamp(0.0, 1.0).powi(2));
        let d = dist(px, py) * sc; blend(sx, sy, [12.0, 14.0, 20.0], (1.25 * sc - d + 0.5).clamp(0.0, 1.0)); blend(sx, sy, [255.0; 3], (0.5 - d).clamp(0.0, 1.0));
    } }
    im
}
