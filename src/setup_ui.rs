//! Fenêtre d'installation : une seule scène, un seul bouton. L'installateur (Inno Setup) la lance
//! depuis une copie temporaire de NovyDeck, puis elle relance l'installateur en silence et suit
//! son avancement. Rien ici ne touche aux données de l'utilisateur.
use crate::{
    i18n::{tr, trf},
    motion::ease_out,
    setup_deck::{Deck, Mood},
    theme::{self, mix},
};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Id, Key, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2, ViewportCommand,
};
use std::{path::PathBuf, process::Child};

pub const SIZE: Vec2 = vec2(980.0, 620.0);
const LEFT: f32 = 56.0;
const WIDE: f32 = 356.0;
/// L'installateur classique prend la main sur tout autre code de sortie.
const HANDLED: i32 = 0;

const GROUND: Color32 = Color32::from_rgb(11, 15, 23);
const LINE: Color32 = Color32::from_rgb(38, 48, 66);
const INK: Color32 = Color32::from_rgb(239, 243, 249);
const SOFT: Color32 = Color32::from_rgb(169, 180, 197);
const DIM: Color32 = Color32::from_rgb(120, 133, 154);

/// Ce que l'installateur transmet : `--setup <installateur> --dir <dossier> [--update] [--answered]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    pub setup: PathBuf,
    pub dir: PathBuf,
    /// NovyDeck est déjà installé.
    pub update: bool,
    /// La question des statistiques a déjà sa réponse.
    pub answered: bool,
}
impl Order {
    pub fn parse(args: impl IntoIterator<Item = std::ffi::OsString>) -> Option<Self> {
        let mut args = args.into_iter();
        let (mut order, mut asked) = (Self::default(), false);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--setup") => {
                    order.setup = args.next()?.into();
                    asked = true;
                }
                Some("--dir") => order.dir = args.next()?.into(),
                Some("--update") => order.update = true,
                Some("--answered") => order.answered = true,
                _ => {}
            }
        }
        (asked && order.setup.is_file()).then_some(order)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Welcome,
    Installing,
    Done,
    Failed,
}
pub struct Setup {
    order: Order,
    dir: PathBuf,
    desktop: bool,
    count: bool,
    more: bool,
    pub phase: Phase,
    since: f64,
    began: Option<f64>,
    /// Avancement annoncé par l'installateur, puis celui montré, qui le rattrape en douceur.
    pub real: f32,
    shown: f32,
    last: f64,
    deck: Option<Deck>,
    child: Option<Child>,
    progress: Option<tempfile::TempDir>,
    ended: Option<bool>,
    blocked: bool,
    looked: f64,
    calm: bool,
}
impl Setup {
    pub fn new(order: Order) -> Self {
        Self {
            dir: order.dir.clone(),
            order,
            desktop: true,
            count: true,
            more: false,
            phase: Phase::Welcome,
            since: 0.0,
            began: None,
            real: 0.0,
            shown: 0.0,
            last: 0.0,
            deck: None,
            child: None,
            progress: None,
            ended: None,
            blocked: false,
            looked: -1.0,
            calm: !crate::motion::system_animations(),
        }
    }
    fn go(&mut self, phase: Phase, now: f64) {
        (self.phase, self.since) = (phase, now);
    }
    /// Arguments de l'installation silencieuse.
    fn arguments(&self, progress: &std::path::Path) -> Vec<String> {
        let mut out: Vec<String> = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
            .map(String::from)
            .into();
        if !self.order.update || self.dir != self.order.dir {
            out.push(format!("/DIR={}", self.dir.display()));
        }
        if !self.order.update {
            let icon = if self.desktop {
                "desktopicon"
            } else {
                "!desktopicon"
            };
            out.push(format!("/MERGETASKS={icon}"));
        }
        if !self.order.answered {
            out.push(format!("/STATS={}", u8::from(self.count)));
        }
        out.push(format!("/PROGRESS={}", progress.display()));
        out
    }
    fn install(&mut self, now: f64) {
        self.go(Phase::Installing, now);
        (self.real, self.shown, self.ended) = (0.0, 0.0, None);
        if cfg!(test) {
            return;
        }
        let started = tempfile::Builder::new()
            .prefix("novydeck-setup-")
            .tempdir()
            .and_then(|dir| {
                let args = self.arguments(&dir.path().join("progress"));
                self.progress = Some(dir);
                std::process::Command::new(&self.order.setup)
                    .args(args)
                    .spawn()
            });
        match started {
            Ok(child) => self.child = Some(child),
            Err(_) => self.go(Phase::Failed, now),
        }
    }
    fn follow(&mut self, now: f64) {
        if let Some(dir) = &self.progress {
            let read = std::fs::read_to_string(dir.path().join("progress")).ok();
            if let Some(value) = read.and_then(|text| text.trim().parse::<f32>().ok()) {
                self.real = self.real.max((value / 100.0).clamp(0.0, 1.0));
            }
        }
        if let Some(Ok(Some(status))) = self.child.as_mut().map(Child::try_wait) {
            self.child = None;
            self.ended = Some(status.success());
        }
        if self.ended == Some(false) {
            self.go(Phase::Failed, now);
            return;
        }
        let aim = if self.ended == Some(true) {
            1.0
        } else {
            self.real * 0.97
        };
        let dt = (now - self.last).clamp(0.0, 0.1) as f32;
        // Assez lent pour que chaque touche se voie, assez rapide pour ne pas faire attendre.
        let step = (aim - self.shown) * (1.0 - (-5.0 * dt).exp());
        self.shown = (self.shown + step.clamp(0.0, 0.45 * dt)).min(aim);
        if self.ended == Some(true) && self.shown > 0.995 && now - self.since > 1.6 {
            self.shown = 1.0;
            self.go(Phase::Done, now);
        }
    }
    pub fn finish(&mut self) {
        (self.real, self.ended) = (1.0, Some(true));
    }
    fn close(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
    fn launch(&mut self, ctx: &egui::Context) {
        if !cfg!(test) {
            let _ = std::process::Command::new(self.dir.join("novydeck.exe"))
                .current_dir(&self.dir)
                .spawn();
        }
        self.close(ctx);
    }

    pub fn frame(&mut self, ctx: &egui::Context) {
        // Petit écran ou fort agrandissement : toute la scène rapetisse, rien ne se chevauche.
        let zoom = fitting(ctx.screen_rect().size() * ctx.zoom_factor());
        if (zoom - ctx.zoom_factor()).abs() > 0.005 {
            ctx.set_zoom_factor(zoom);
        }
        let now = ctx.input(|i| i.time);
        let born = *self.began.get_or_insert(now);
        if self.last == 0.0 {
            (self.last, self.since) = (now, now);
        }
        if self.phase == Phase::Installing {
            self.follow(now);
        }
        // Un NovyDeck ouvert garde ses fichiers : on le dit, et on repart dès qu'il est fermé.
        if self.phase == Phase::Welcome && now - self.looked > 0.6 {
            self.looked = now;
            self.blocked = !cfg!(test) && crate::is_running();
        }
        let age = if self.calm { 99.0 } else { (now - born) as f32 };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(GROUND))
            .show(ctx, |ui| {
                let area = ui.max_rect();
                // Toute la fenêtre se déplace, sauf ses boutons.
                let ground = ui.interact(area, Id::new("setup_move"), Sense::click_and_drag());
                if ground.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                let deck = self.deck.get_or_insert_with(|| Deck::new(ctx, now));
                deck.calm = self.calm;
                deck.set(
                    match self.phase {
                        Phase::Welcome => Mood::Welcome,
                        Phase::Installing => Mood::Filling(self.shown),
                        Phase::Done => Mood::Done,
                        Phase::Failed => Mood::Sad,
                    },
                    now,
                );
                deck.paint(
                    ui.painter(),
                    pos2(area.right() - 280.0, area.center().y + 10.0),
                    0.95,
                    now,
                );
                self.header(ui, area, age);
                match self.phase {
                    Phase::Welcome => self.welcome(ui, area, age, now),
                    Phase::Installing => self.installing(ui, area, now),
                    Phase::Done => self.done(ui, area, now),
                    Phase::Failed => self.failed(ui, area, now),
                }
                ui.painter()
                    .rect_stroke(area, 0.0, Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
            });
        self.last = now;
        if self.calm && self.phase != Phase::Installing {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        } else {
            ctx.request_repaint();
        }
    }
    fn header(&mut self, ui: &mut Ui, area: Rect, age: f32) {
        let t = ease_out((age - 0.1) / 0.5);
        let logo = theme::intro_logo_texture(ui.ctx());
        let at = area.min + vec2(LEFT, 42.0);
        ui.painter().image(
            logo.id(),
            Rect::from_min_size(at + vec2(-3.0, -4.0), Vec2::splat(40.0)),
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE.gamma_multiply(t),
        );
        text(
            ui.painter(),
            at + vec2(48.0, 5.0),
            "NovyDeck",
            theme::strong(18.0),
            INK,
            t,
        );
        // Fermer s'efface pendant la copie : l'installation ne s'arrête pas à moitié.
        if self.phase == Phase::Installing {
            return;
        }
        let spot = Rect::from_center_size(
            pos2(area.right() - 34.0, area.top() + 34.0),
            Vec2::splat(34.0),
        );
        let cross = ui.interact(spot, Id::new("setup_close"), Sense::click());
        let warm = ui.ctx().animate_bool(cross.id, cross.hovered());
        ui.painter()
            .rect_filled(spot, 10.0, LINE.gamma_multiply(warm));
        let ink = Stroke::new(1.6_f32, mix(DIM, INK, warm));
        let r = 5.0;
        for way in [vec2(r, r), vec2(r, -r)] {
            ui.painter()
                .line_segment([spot.center() - way, spot.center() + way], ink);
        }
        if cross.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
            self.close(ui.ctx());
        }
    }
    fn welcome(&mut self, ui: &mut Ui, area: Rect, age: f32, now: f64) {
        let x = area.left() + LEFT;
        let mut y = area.top() + 132.0;
        let show = |delay: f32| ease_out((age - delay) / 0.6);
        let title = if self.order.update {
            tr("Une nouvelle version t’attend.")
        } else {
            tr("Ton deck,\nenfin à toi.")
        };
        y += rise(
            ui.painter(),
            pos2(x, y),
            title,
            theme::strong(44.0),
            INK,
            show(0.35),
        ) + 14.0;
        let about = if self.order.update {
            tr("Tes profils, tes touches et tes plugins restent en place.")
        } else {
            tr("Des touches qui font ce que tu veux. Sans compte, sans abonnement.")
        };
        y += rise(
            ui.painter(),
            pos2(x, y),
            about,
            FontId::proportional(16.0),
            SOFT,
            show(0.45),
        ) + 30.0;

        let t = show(0.55);
        let label = match (self.blocked, self.order.update) {
            (true, _) => tr("Ferme d’abord NovyDeck"),
            (_, true) => tr("Mettre à jour"),
            _ => tr("Installer"),
        };
        let enter = ui.input(|i| i.key_pressed(Key::Enter)) && ui.memory(|m| m.focused().is_none());
        if big_button(ui, pos2(x, y), label, !self.blocked, t) || enter && !self.blocked {
            self.install(now);
        }
        if !self.order.update {
            let at = pos2(x + 212.0, y + 27.0);
            let word = if self.more {
                tr("Moins d’options")
            } else {
                tr("Options")
            };
            if link(ui, at, word, t) {
                self.more = !self.more;
            }
        }
        y += 54.0 + 26.0;
        let open = ui
            .ctx()
            .animate_bool_with_time(Id::new("setup_more"), self.more, 0.22);
        if open > 0.0 {
            let t = ease_out(open);
            self.options(ui, pos2(x, y), t);
        }
        y += 92.0 * open;
        if !self.order.answered {
            self.question(ui, pos2(x, y), show(0.7));
        }
    }
    /// Dossier et raccourci, seulement pour qui les cherche.
    fn options(&mut self, ui: &mut Ui, at: Pos2, t: f32) {
        let p = ui.painter().clone();
        let font = FontId::proportional(14.0);
        let folder = fit(&p, &self.dir.display().to_string(), &font, WIDE - 92.0);
        text(&p, at + vec2(0.0, 2.0), &folder, font.clone(), SOFT, t);
        if t > 0.9 {
            if link(ui, at + vec2(WIDE - 62.0, 12.0), tr("Changer"), t) {
                if let Some(dir) = (!cfg!(test))
                    .then(|| rfd::FileDialog::new().pick_folder())
                    .flatten()
                {
                    self.dir = inside(dir);
                }
            }
            row(
                ui,
                at + vec2(0.0, 36.0),
                "setup_desktop",
                tr("Icône sur le Bureau"),
                &mut self.desktop,
                t,
            );
        }
    }
    fn question(&mut self, ui: &mut Ui, at: Pos2, t: f32) {
        ui.painter().line_segment(
            [at, at + vec2(WIDE * t, 0.0)],
            Stroke::new(1.0_f32, LINE.gamma_multiply(t)),
        );
        let at = at + vec2(0.0, 18.0);
        row(
            ui,
            at,
            "setup_count",
            tr("Compter mon installation et mon deck"),
            &mut self.count,
            t,
        );
        rise(
            ui.painter(),
            at + vec2(0.0, 28.0),
            tr("Pour savoir combien vous êtes et quels decks améliorer d’abord. Une fois par mois : « un utilisateur de plus » et le modèle de ton deck. Rien d’autre."),
            FontId::proportional(13.0),
            DIM,
            t,
        );
    }
    fn installing(&mut self, ui: &mut Ui, area: Rect, now: f64) {
        let t = self.arrive(now);
        let at = area.min + vec2(LEFT, 200.0);
        let p = ui.painter();
        let percent = format!("{}", (self.shown * 100.0).round() as u32);
        let wide = text(
            p,
            at - vec2(5.0, 0.0),
            &percent,
            theme::strong(112.0),
            INK,
            t,
        );
        text(
            p,
            at + vec2(wide + 4.0, 66.0),
            "%",
            theme::strong(36.0),
            DIM,
            t,
        );
        let word = if self.shown < 0.06 {
            tr("On prépare la place…")
        } else if self.shown < 0.9 {
            tr("Tes touches s’allument une à une…")
        } else {
            tr("Derniers réglages…")
        };
        rise(
            p,
            at + vec2(0.0, 150.0),
            word,
            FontId::proportional(17.0),
            SOFT,
            t,
        );
    }
    fn done(&mut self, ui: &mut Ui, area: Rect, now: f64) {
        let t = self.arrive(now);
        let x = area.left() + LEFT;
        let mut y = area.top() + 196.0;
        y += rise(
            ui.painter(),
            pos2(x, y),
            tr("C’est prêt."),
            theme::strong(52.0),
            INK,
            t,
        ) + 12.0;
        let about = tr("Branche ton deck : NovyDeck le reconnaît tout seul.");
        y += rise(
            ui.painter(),
            pos2(x, y),
            about,
            FontId::proportional(16.0),
            SOFT,
            t,
        ) + 32.0;
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        if big_button(ui, pos2(x, y), tr("Ouvrir NovyDeck"), true, t) || enter {
            self.launch(ui.ctx());
        }
        if link(ui, pos2(x + 212.0, y + 27.0), tr("Plus tard"), t) {
            self.close(ui.ctx());
        }
    }
    fn failed(&mut self, ui: &mut Ui, area: Rect, now: f64) {
        let t = self.arrive(now);
        let x = area.left() + LEFT;
        let mut y = area.top() + 178.0;
        y += rise(
            ui.painter(),
            pos2(x, y),
            tr("L’installation n’a pas pu se terminer."),
            theme::strong(34.0),
            INK,
            t,
        ) + 14.0;
        let about = tr("Vérifie que NovyDeck est fermé et qu’il reste de la place sur le disque, puis réessaie. Tes données ne sont pas touchées.");
        y += rise(
            ui.painter(),
            pos2(x, y),
            about,
            FontId::proportional(16.0),
            SOFT,
            t,
        ) + 32.0;
        if big_button(ui, pos2(x, y), tr("Réessayer"), true, t) {
            self.install(now);
        }
    }
    fn arrive(&self, now: f64) -> f32 {
        if self.calm {
            1.0
        } else {
            ease_out(((now - self.since) as f32 - 0.08) / 0.5)
        }
    }
}

/// Agrandissement qui fait tenir la scène dans la place reçue, jamais au-dessus de sa taille.
fn fitting(room: Vec2) -> f32 {
    (room.x / SIZE.x).min(room.y / SIZE.y).clamp(0.4, 1.0)
}
/// Un dossier choisi reçoit son propre sous-dossier, comme dans l'installateur classique.
fn inside(dir: PathBuf) -> PathBuf {
    let named = dir
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("NovyDeck"));
    if named {
        dir
    } else {
        dir.join("NovyDeck")
    }
}
/// Texte sur une ligne ; rend sa largeur.
fn text(p: &Painter, at: Pos2, words: &str, font: FontId, color: Color32, t: f32) -> f32 {
    p.text(at, Align2::LEFT_TOP, words, font, color.gamma_multiply(t))
        .width()
}
/// Texte à la ligne qui monte en apparaissant ; rend sa hauteur.
fn rise(p: &Painter, at: Pos2, words: &str, font: FontId, color: Color32, t: f32) -> f32 {
    let galley = p.layout(words.to_owned(), font, color, WIDE);
    let tall = galley.size().y;
    if t > 0.0 {
        let faded = color.gamma_multiply(t);
        p.galley_with_override_text_color(at + vec2(0.0, 14.0 * (1.0 - t)), galley, faded);
    }
    tall
}
/// Un long dossier garde son début et sa fin.
fn fit(p: &Painter, words: &str, font: &FontId, wide: f32) -> String {
    let size = |s: &str| p.layout_no_wrap(s.to_owned(), font.clone(), SOFT).size().x;
    if size(words) <= wide {
        return words.into();
    }
    let all: Vec<char> = words.chars().collect();
    let mut keep = all.len() - 1;
    loop {
        let (head, tail) = (keep / 2, keep - keep / 2);
        let short: String = all[..head]
            .iter()
            .chain(['…'].iter())
            .chain(&all[all.len() - tail..])
            .collect();
        if keep < 8 || size(&short) <= wide {
            return short;
        }
        keep -= 1;
    }
}
fn big_button(ui: &mut Ui, at: Pos2, words: &str, active: bool, t: f32) -> bool {
    let font = theme::strong(17.0);
    let galley = ui
        .painter()
        .layout_no_wrap(words.to_owned(), font, Color32::WHITE);
    let rect = Rect::from_min_size(at, vec2((galley.size().x + 56.0).max(188.0), 54.0));
    let id = Id::new("setup_go");
    let sense = if active {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    let warm = ui
        .ctx()
        .animate_bool_with_time(id.with("warm"), active && response.hovered(), 0.14);
    let down = ui.ctx().animate_bool_with_time(
        id.with("down"),
        response.is_pointer_button_down_on(),
        0.07,
    );
    let accent = theme::BLUE;
    let base = if active {
        mix(accent, Color32::WHITE, 0.12 * warm)
    } else {
        LINE
    };
    // Une vraie touche : elle a une épaisseur, et s'enfonce.
    let sink = 4.0 * down - 1.5 * warm * (1.0 - down) + 14.0 * (1.0 - t);
    let p = ui.painter();
    let below = rect.translate(vec2(0.0, 5.0 + 14.0 * (1.0 - t)));
    p.rect_filled(
        below,
        15.0,
        mix(base, Color32::BLACK, 0.42).gamma_multiply(t),
    );
    let face = rect.translate(vec2(0.0, sink));
    p.rect_filled(face, 15.0, base.gamma_multiply(t));
    if response.has_focus() {
        p.rect_stroke(
            face.expand(3.0),
            18.0,
            Stroke::new(2.0_f32, accent),
            StrokeKind::Outside,
        );
    }
    let ink = if active { Color32::WHITE } else { SOFT };
    let middle = face.center() - galley.size() / 2.0;
    p.galley_with_override_text_color(middle, galley, ink.gamma_multiply(t));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, active, words));
    if active && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}
/// Lien discret, centré en hauteur sur `at`.
fn link(ui: &mut Ui, at: Pos2, words: &str, t: f32) -> bool {
    let font = FontId::proportional(15.0);
    let galley = ui.painter().layout_no_wrap(words.to_owned(), font, SOFT);
    let rect = Rect::from_min_size(at - vec2(0.0, galley.size().y / 2.0), galley.size());
    let response = ui.interact(
        rect.expand(8.0),
        Id::new(("setup_link", words)),
        Sense::click(),
    );
    let warm = ui
        .ctx()
        .animate_bool(response.id, response.hovered() || response.has_focus());
    let ink = mix(SOFT, Color32::WHITE, warm).gamma_multiply(t);
    ui.painter()
        .galley_with_override_text_color(rect.min, galley, ink);
    let end = rect.left() + rect.width() * ease_out(warm);
    ui.painter().line_segment(
        [
            pos2(rect.left(), rect.bottom() + 1.0),
            pos2(end, rect.bottom() + 1.0),
        ],
        Stroke::new(1.0_f32, ink.gamma_multiply(warm)),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, words));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}
/// Intitulé et interrupteur, sur toute la largeur.
fn row(ui: &mut Ui, at: Pos2, id: &str, words: &str, value: &mut bool, t: f32) {
    let rect = Rect::from_min_size(at, vec2(WIDE, 24.0));
    let mut response = ui.interact(rect, Id::new(id), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let lift = vec2(0.0, 14.0 * (1.0 - t));
    ui.painter().text(
        rect.left_center() + lift,
        Align2::LEFT_CENTER,
        words,
        FontId::proportional(14.5),
        INK.gamma_multiply(t),
    );
    let track = Rect::from_center_size(
        rect.right_center() - vec2(21.0, 0.0) + lift,
        vec2(42.0, 24.0),
    );
    if t > 0.98 {
        theme::paint_toggle(ui, track, &response, *value);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            track.expand(2.0),
            14.0,
            Stroke::new(2.0_f32, theme::BLUE),
            StrokeKind::Outside,
        );
    }
    let on = *value;
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, words));
}

impl eframe::App for Setup {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.frame(ctx);
    }
}
/// Ouvre la fenêtre. Une erreur rend la main à l'installateur classique.
pub fn run(order: Order) -> i32 {
    crate::i18n::set_language(crate::i18n::resolve(""));
    let title = trf("Installer {name}", &[("name", &"NovyDeck")]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_icon(theme::window_icon())
            .with_inner_size(SIZE)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_decorations(false),
        centered: true,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let result = eframe::run_native(
        "NovyDeck-Setup",
        options,
        Box::new(|cc| {
            theme::install(&cc.egui_ctx);
            round_corners(cc);
            Ok(Box::new(Setup::new(order)))
        }),
    );
    if result.is_ok() {
        HANDLED
    } else {
        3
    }
}
/// Coins arrondis et ombre de Windows 11 ; sans effet sur Windows 10.
fn round_corners(cc: &eframe::CreationContext<'_>) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    let Ok(RawWindowHandle::Win32(handle)) = cc.window_handle().map(|h| h.as_raw()) else {
        return;
    };
    let round = DWMWCP_ROUND;
    // SAFETY : fenêtre vivante, valeur de la taille annoncée.
    unsafe {
        DwmSetWindowAttribute(
            handle.hwnd.get() as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&raw const round).cast(),
            size_of_val(&round) as u32,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Setup {
        Setup::new(Order {
            setup: "setup.exe".into(),
            dir: r"C:\Programs\NovyDeck".into(),
            ..Order::default()
        })
    }
    #[test]
    fn the_silent_installation_receives_every_choice() {
        let mut ui = setup();
        let args = ui.arguments("p".as_ref());
        assert!(args.contains(&"/MERGETASKS=desktopicon".into()));
        assert!(args.contains(&"/STATS=1".into()));
        assert!(args.contains(&r"/DIR=C:\Programs\NovyDeck".into()));
        (ui.desktop, ui.count, ui.dir) = (false, false, r"D:\Mes jeux\NovyDeck".into());
        let args = ui.arguments("p".as_ref());
        for wanted in [
            "/MERGETASKS=!desktopicon",
            "/STATS=0",
            r"/DIR=D:\Mes jeux\NovyDeck",
            "/PROGRESS=p",
        ] {
            assert!(args.contains(&wanted.into()), "{wanted}");
        }
        // Une mise à jour ne change ni les raccourcis ni une réponse déjà donnée.
        (ui.order.update, ui.order.answered) = (true, true);
        ui.dir = ui.order.dir.clone();
        let args = ui.arguments("p".as_ref()).join(" ");
        assert!(
            !args.contains("TASKS") && !args.contains("STATS") && !args.contains("DIR"),
            "{args}"
        );
    }
    #[test]
    fn the_order_needs_a_real_installer() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let args = |list: &[&std::ffi::OsStr]| Order::parse(list.iter().map(Into::into));
        let path = file.path().as_os_str();
        let order = args(&[
            "--setup".as_ref(),
            path,
            "--dir".as_ref(),
            "C:\\x".as_ref(),
            "--update".as_ref(),
        ])
        .unwrap();
        assert_eq!(
            (order.setup.as_os_str(), order.update, order.answered),
            (path, true, false)
        );
        assert_eq!(args(&["--setup".as_ref(), "absent.exe".as_ref()]), None);
        assert_eq!(args(&["--background".as_ref()]), None);
    }
    #[test]
    fn the_scene_shrinks_on_a_small_screen_only() {
        assert_eq!(fitting(SIZE), 1.0);
        assert_eq!(fitting(SIZE * 2.0), 1.0);
        let zoom = fitting(vec2(910.0, 512.0));
        assert!((SIZE * zoom).x <= 910.0 && (SIZE * zoom).y <= 512.5);
    }
    #[test]
    fn a_chosen_folder_gets_its_own_subfolder_once() {
        assert_eq!(
            inside(r"D:\Apps".into()),
            PathBuf::from(r"D:\Apps\NovyDeck")
        );
        assert_eq!(inside(r"D:\novydeck".into()), PathBuf::from(r"D:\novydeck"));
    }
    #[test]
    fn progress_only_grows_and_ends_with_the_installer() {
        let mut ui = setup();
        ui.phase = Phase::Installing;
        let mut last = 0.0;
        for step in 1..400 {
            let now = step as f64 / 60.0;
            ui.real = (now as f32 / 3.0).min(1.0);
            if step == 240 {
                assert_eq!(
                    ui.phase,
                    Phase::Installing,
                    "jamais fini avant l'installateur"
                );
                assert!(ui.shown < 1.0);
                ui.finish();
            }
            ui.follow(now);
            ui.last = now;
            assert!(ui.shown >= last);
            last = ui.shown;
        }
        assert_eq!(ui.phase, Phase::Done);
        (ui.phase, ui.ended) = (Phase::Installing, Some(false));
        ui.follow(9.0);
        assert_eq!(ui.phase, Phase::Failed);
    }
}
