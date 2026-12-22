//! Fenêtre du magasin communautaire ; aucune requête tant que l'utilisateur n'a pas consenti.
use super::plugin_management_ui::{choice, Choice, Request};
use super::plugin_store_ui::{community_state, start_community_fetch};
use super::App;
use crate::community_plugins::{self, Entry, Scan};
use crate::i18n::{tr, trf};
use crate::{
    iconset::{self, Family, Ico},
    plugins::Plugin,
    theme,
};
use eframe::egui::{self, pos2, vec2, Align, Color32, Layout, Rect, RichText, Stroke};
use std::collections::HashMap;
use std::sync::{
    mpsc::{self, Receiver},
    Mutex, OnceLock,
};

#[derive(Default)]
struct Market {
    open: bool,
    search: String,
    category: String,
    selected: Option<String>,
    /// Plugin demandé ailleurs (identifiant, nom), à ouvrir dès que la liste est chargée.
    wanted: Option<(String, String)>,
    enlarged: Option<String>,
    tab: Tab,
    shot: usize,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Discover,
    Installed,
    Updates,
}
fn market() -> &'static Mutex<Market> {
    static STATE: OnceLock<Mutex<Market>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(Market::default()))
}
pub(super) fn open() {
    market().lock().unwrap_or_else(|e| e.into_inner()).open = true;
}
pub(super) fn close() {
    market().lock().unwrap_or_else(|e| e.into_inner()).open = false;
}
/// Ouvre la fiche d'un plugin, ou la recherche de son nom s'il n'est pas au magasin.
pub(super) fn look_for(uuid: &str, name: &str) {
    let mut view = market().lock().unwrap_or_else(|e| e.into_inner());
    *view = Market {
        open: true,
        wanted: Some((uuid.into(), name.into())),
        ..Market::default()
    };
}
/// Le magasin est une page de l'application (comme l'Atelier), pas une fenêtre flottante.
pub(super) fn is_open() -> bool {
    market().lock().unwrap_or_else(|e| e.into_inner()).open
}

enum ImageSlot {
    Pending(Receiver<Option<egui::ColorImage>>),
    /// Texture et couleur dominante, qui habille la carte et la fiche.
    Ready(egui::TextureHandle, Option<Color32>),
    Failed,
}
fn images() -> &'static Mutex<HashMap<String, ImageSlot>> {
    static CACHE: OnceLock<Mutex<HashMap<String, ImageSlot>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}
#[cfg(test)]
pub(super) fn test_image_png(ctx: &egui::Context, url: &str, bytes: &[u8]) {
    let decoded = image::load_from_memory(bytes)
        .expect("PNG de test")
        .to_rgba8();
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [decoded.width() as usize, decoded.height() as usize],
        decoded.as_raw(),
    );
    images()
        .lock()
        .unwrap()
        .insert(url.into(), ready(ctx, url, image));
}
#[cfg(test)]
pub(super) fn test_close() {
    let mut view = market().lock().unwrap();
    *view = Market::default();
}
#[cfg(test)]
pub(super) fn test_view(selected: Option<&str>) {
    let mut view = market().lock().unwrap();
    view.open = true;
    view.selected = selected.map(str::to_owned);
    view.search.clear();
    view.category.clear();
    view.tab = Tab::Discover;
    view.shot = 0;
}
#[cfg(test)]
pub(super) fn test_image(ctx: &egui::Context, url: &str) {
    let image = egui::ColorImage::new([2, 2], egui::Color32::WHITE);
    images()
        .lock()
        .unwrap()
        .insert(url.into(), ready(ctx, url, image));
}
fn ready(ctx: &egui::Context, url: &str, image: egui::ColorImage) -> ImageSlot {
    let color = dominant(&image);
    ImageSlot::Ready(
        ctx.load_texture(url, image, egui::TextureOptions::LINEAR),
        color,
    )
}
/// Teinte moyenne des pixels colorés ; `None` pour une image grise ou vide.
fn dominant(image: &egui::ColorImage) -> Option<Color32> {
    let (mut sum, mut total) = ([0.0_f32; 3], 0.0_f32);
    for pixel in image.pixels.iter().step_by(7).filter(|p| p.a() > 128) {
        let channels = [pixel.r(), pixel.g(), pixel.b()].map(f32::from);
        let high = channels.iter().copied().fold(0.0, f32::max);
        let low = channels.iter().copied().fold(255.0, f32::min);
        let weight = (high - low) / 255.0;
        if weight > 0.15 {
            total += weight;
            for i in 0..3 {
                sum[i] += channels[i] * weight;
            }
        }
    }
    (total > 4.0).then(|| {
        let [r, g, b] = sum.map(|v| (v / total) as u8);
        Color32::from_rgb(r, g, b)
    })
}
/// Au plus huit téléchargements à la fois ; les images hors écran attendent d'être visibles.
const PARALLEL_IMAGES: usize = 8;
#[derive(Clone, Copy)]
struct Picture {
    id: egui::TextureId,
    size: egui::Vec2,
    color: Option<Color32>,
}
fn picture(ctx: &egui::Context, url: Option<&str>, icon: bool) -> Option<Picture> {
    let url = url?;
    let mut cache = images().lock().unwrap_or_else(|e| e.into_inner());
    if !cache.contains_key(url) {
        // Les tests n'accèdent jamais au réseau.
        if cfg!(test) {
            return None;
        }
        let running = cache
            .values()
            .filter(|slot| matches!(slot, ImageSlot::Pending(_)))
            .count();
        if running >= PARALLEL_IMAGES {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
            return None;
        }
        let (tx, rx) = mpsc::channel();
        let (address, repaint) = (url.to_owned(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(community_plugins::image(&address, icon).ok());
            repaint.request_repaint();
        });
        cache.insert(url.to_owned(), ImageSlot::Pending(rx));
    }
    let slot = cache.get_mut(url).expect("image inscrite");
    if let ImageSlot::Pending(rx) = slot {
        if let Ok(result) = rx.try_recv() {
            *slot = match result {
                Some(image) => ready(ctx, url, image),
                None => ImageSlot::Failed,
            };
        }
    }
    match slot {
        ImageSlot::Ready(texture, color) => Some(Picture {
            id: texture.id(),
            size: texture.size_vec2(),
            color: *color,
        }),
        _ => None,
    }
}
/// Couleur du plugin, tirée de son icône.
fn accent(ctx: &egui::Context, entry: &Entry) -> Color32 {
    picture(ctx, entry.icon.as_deref(), true)
        .and_then(|picture| picture.color)
        .unwrap_or(theme::palette(ctx).border_strong)
}
fn plugin_icon(ui: &egui::Ui, entry: &Entry, rect: Rect) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    match picture(ui.ctx(), entry.icon.as_deref(), true) {
        Some(icon) => theme::rounded_image(ui.painter(), icon.id, rect, rect.width() * 0.2),
        None => {
            let p = theme::palette(ui.ctx());
            ui.painter().rect_filled(rect, rect.width() * 0.2, p.raised);
            iconset::paint(
                ui.painter(),
                rect.center(),
                rect.width() * 0.58,
                Ico::Plugin,
                Family::Plugin,
                1.0,
                25,
            );
        }
    }
}
/// Touches à montrer : une seule quand le catalogue ne donne aucune image d'action.
fn key_count(entry: &Entry) -> usize {
    if entry.actions.iter().any(|action| action.icon.is_some()) {
        entry.actions.len()
    } else {
        1
    }
}
/// Une touche du deck avec l'image de l'action, ou l'icône du plugin à défaut.
fn key_tile(ui: &egui::Ui, entry: &Entry, action: Option<&community_plugins::Action>, rect: Rect) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let radius = rect.width() * 0.2;
    painter.rect_filled(
        rect.translate(vec2(0.0, 3.0)),
        radius,
        Color32::from_black_alpha(110),
    );
    painter.rect_filled(rect, radius, Color32::from_rgb(24, 27, 34));
    let lcd = rect.shrink(rect.width() * 0.07);
    let image = picture(ui.ctx(), action.and_then(|a| a.icon.as_deref()), true)
        .or_else(|| picture(ui.ctx(), entry.icon.as_deref(), true));
    match image {
        Some(image) => theme::rounded_image(painter, image.id, lcd, lcd.width() * 0.16),
        None => iconset::paint(
            painter,
            lcd.center(),
            lcd.width() * 0.5,
            Ico::Plugin,
            Family::Plugin,
            1.0,
            25,
        ),
    }
}
/// Image entière dans son cadre, sans déformation.
fn screenshot(ui: &mut egui::Ui, url: &str, size: egui::Vec2, selected: bool) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, theme::RADIUS_MD, p.sunken);
        match picture(ui.ctx(), Some(url), false) {
            Some(shot) => {
                let scale = (rect.width() / shot.size.x).min(rect.height() / shot.size.y);
                let inside = Rect::from_center_size(rect.center(), shot.size * scale);
                theme::rounded_image(ui.painter(), shot.id, inside, theme::RADIUS_MD as f32);
            }
            None => iconset::paint(
                ui.painter(),
                rect.center(),
                (rect.height() * 0.3).min(42.0),
                Ico::Picture,
                Family::Image,
                0.7,
                25,
            ),
        }
        let stroke = if selected {
            Stroke::new(2.0_f32, p.accent)
        } else {
            Stroke::new(
                1.0_f32,
                if response.hovered() {
                    p.accent
                } else {
                    p.hairline
                },
            )
        };
        ui.painter()
            .rect_stroke(rect, theme::RADIUS_MD, stroke, egui::StrokeKind::Inside);
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tr("Agrandir la capture"))
}
fn localized<'a>(fr: Option<&'a str>, en: &'a str) -> &'a str {
    if crate::i18n::current() == "fr" {
        fr.unwrap_or(en)
    } else {
        en
    }
}
fn category_name(category: &str) -> &'static str {
    match category {
        "system" => tr("Système"),
        "audio" => tr("Audio"),
        "streaming" => tr("Streaming"),
        "productivity" => tr("Productivité"),
        "smart-home" => tr("Maison connectée"),
        "communication" => tr("Communication"),
        "gaming" => tr("Jeux"),
        "utilities" => tr("Utilitaires"),
        _ => tr("Autres"),
    }
}
fn localized_list<'a>(fr: &'a [String], en: &'a [String]) -> &'a [String] {
    if crate::i18n::current() == "fr" && !fr.is_empty() {
        fr
    } else {
        en
    }
}
fn category_of(entry: &Entry) -> &'static str {
    category_name(entry.category.as_deref().unwrap_or(""))
}
const CATEGORIES: [&str; 8] = [
    "system",
    "audio",
    "streaming",
    "productivity",
    "smart-home",
    "communication",
    "gaming",
    "utilities",
];
fn matching(entry: &Entry, search: &str, category: &str) -> bool {
    let search = search.trim().to_lowercase();
    (category.is_empty() || entry.category.as_deref() == Some(category))
        && (search.is_empty()
            || [&entry.name, &entry.author, &entry.description]
                .into_iter()
                .chain(entry.summary.iter())
                .chain(entry.summary_fr.iter())
                .chain(entry.description_fr.iter())
                .chain(entry.tags.iter())
                .chain(entry.actions.iter().map(|a| &a.name))
                .chain(entry.actions.iter().filter_map(|a| a.name_fr.as_ref()))
                .any(|v| v.to_lowercase().contains(&search)))
}

/// Ce que l'utilisateur vient de demander ; appliqué une fois l'écran dessiné.
enum Act {
    Open(String),
    Install(Box<Entry>),
    Manage(Box<Request>),
}
/// Tout ce qu'il faut savoir d'un plugin pour dessiner sa carte ou sa fiche.
struct Item<'a> {
    entry: &'a Entry,
    local: Option<&'a Plugin>,
    choice: Choice,
    badges: community_plugins::Badges,
    /// Une installation ou une mise à jour est déjà en cours.
    busy: bool,
}
impl<'a> Item<'a> {
    fn new(entry: &'a Entry, installed: &'a [Plugin], scans: &[Scan], busy: bool) -> Self {
        let local = entry
            .uuid
            .as_ref()
            .and_then(|uuid| installed.iter().find(|p| &p.uuid == uuid));
        Self {
            entry,
            local,
            choice: choice(
                &entry.version,
                local.map(|p| p.version.as_str()),
                entry.compatible,
            ),
            badges: community_plugins::badges(entry, scans),
            busy,
        }
    }
    fn updatable(&self) -> bool {
        self.local.is_some() && self.choice == Choice::Update
    }
    /// Bouton principal, ou état quand il n'y a rien à faire.
    fn action(&self, ui: &mut egui::Ui, large: bool) -> Option<Act> {
        let p = theme::palette(ui.ctx());
        let label = match self.choice {
            Choice::Install => tr("Installer"),
            Choice::Update => tr("Mettre à jour"),
            Choice::Installed => {
                theme::status_badge(
                    ui,
                    if self.entry.compatible {
                        tr("À jour")
                    } else {
                        tr("Installé")
                    },
                    p.success,
                );
                return None;
            }
            Choice::Invalid => {
                let text = if self.entry.compatible {
                    tr("Version invalide")
                } else {
                    tr("Incompatible")
                };
                theme::pill(ui, text, p.warning);
                return None;
            }
        };
        let button = if large {
            theme::primary(RichText::new(label).size(15.0)).min_size(vec2(180.0, 40.0))
        } else {
            theme::primary(label)
        };
        if !ui.add_enabled(!self.busy, button).clicked() {
            return None;
        }
        Some(match self.local {
            Some(local) => Act::Manage(Box::new(Request::Update {
                entry: self.entry.clone(),
                old: local.version.clone(),
                folder: local.folder.clone(),
            })),
            None => Act::Install(Box::new(self.entry.clone())),
        })
    }
    /// Provenance et contrôles, en une ligne.
    fn trust(&self) -> (String, bool) {
        let b = self.badges;
        let mut labels = Vec::new();
        if b.official {
            labels.push(tr("Officiel"));
        }
        if b.warning {
            labels.push(tr("À vérifier"));
        }
        if b.scanned {
            labels.push(community_plugins::scan_badge());
        }
        if b.tested {
            labels.push(tr("Testé"));
        }
        if labels.is_empty() {
            labels.push(tr("Communauté"));
        }
        (labels.join(" · "), b.warning)
    }
}
fn child(ui: &mut egui::Ui, rect: Rect, layout: Layout) -> egui::Ui {
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(layout));
    inner.set_clip_rect(rect.expand(1.0).intersect(ui.clip_rect()));
    inner
}
/// Fond teinté par la couleur du plugin ; lisible dans les thèmes clairs et sombres.
fn tinted(ui: &egui::Ui, rect: Rect, radius: f32, color: Color32) {
    let p = theme::palette(ui.ctx());
    theme::rounded_gradient(
        ui.painter(),
        rect,
        radius,
        theme::mix(p.surface, color, 0.46),
        theme::mix(p.surface, color, 0.16),
    );
}

const CARD_HEIGHT: f32 = 246.0;
const CARD_BAND: f32 = 96.0;
fn card(ui: &mut egui::Ui, item: &Item, width: f32) -> Option<Act> {
    let p = theme::palette(ui.ctx());
    let entry = item.entry;
    let (rect, _) = ui.allocate_exact_size(vec2(width, CARD_HEIGHT), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    // La carte entière ouvre la fiche ; le bouton, ajouté ensuite, garde la priorité.
    let open = ui
        .interact(
            rect,
            ui.id().with(("card", &entry.id)),
            egui::Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    open.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &entry.name));
    let radius = theme::RADIUS_LG as f32;
    ui.painter().rect_filled(rect, radius, p.raised);
    let band = Rect::from_min_size(rect.min, vec2(width, CARD_BAND));
    tinted(ui, band, radius, accent(ui.ctx(), entry));
    // Le bas du bandeau est droit : il se raccorde au corps de la carte.
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(rect.left(), band.bottom() - 0.5), rect.right_bottom()),
        egui::CornerRadius {
            nw: 0,
            ne: 0,
            sw: theme::RADIUS_LG,
            se: theme::RADIUS_LG,
        },
        p.raised,
    );
    let (key, gap) = (58.0, 11.0);
    let room = (((width - 32.0 + gap) / (key + gap)).floor() as usize).clamp(1, 5);
    let total = key_count(entry);
    let shown = total.clamp(1, room);
    let start = band.center().x - (shown as f32 * (key + gap) - gap) / 2.0;
    let hidden = total.saturating_sub(shown);
    for i in 0..shown {
        let tile = Rect::from_min_size(
            pos2(start + i as f32 * (key + gap), band.center().y - key / 2.0),
            egui::Vec2::splat(key),
        );
        key_tile(ui, entry, entry.actions.get(i), tile);
        if i + 1 == shown && hidden > 0 {
            ui.painter()
                .rect_filled(tile.shrink(3.0), 8.0, Color32::from_black_alpha(215));
            ui.painter().text(
                tile.center(),
                egui::Align2::CENTER_CENTER,
                format!("+{}", hidden + 1),
                theme::strong(16.0),
                Color32::WHITE,
            );
        }
    }
    let inner = Rect::from_min_max(
        pos2(rect.left() + 14.0, band.bottom() + 12.0),
        rect.right_bottom() - vec2(14.0, 12.0),
    );
    let icon = Rect::from_min_size(inner.min, egui::Vec2::splat(38.0));
    plugin_icon(ui, entry, icon);
    let mut title = child(
        ui,
        Rect::from_min_max(
            pos2(icon.right() + 10.0, inner.top()),
            pos2(inner.right(), icon.bottom()),
        ),
        Layout::top_down(Align::Min),
    );
    title.spacing_mut().item_spacing.y = 1.0;
    title.add(
        egui::Label::new(
            RichText::new(&entry.name)
                .font(theme::strong(15.0))
                .color(p.ink),
        )
        .truncate()
        .selectable(false),
    );
    title.add(
        egui::Label::new(
            RichText::new(format!("{} · {}", entry.author, category_of(entry)))
                .size(12.0)
                .color(p.text_tertiary),
        )
        .truncate()
        .selectable(false),
    );
    let mut text = child(
        ui,
        Rect::from_min_max(
            pos2(inner.left(), icon.bottom() + 9.0),
            pos2(inner.right(), icon.bottom() + 47.0),
        ),
        Layout::top_down(Align::Min),
    );
    let summary = localized(
        entry.summary_fr.as_deref(),
        entry.summary.as_deref().unwrap_or(&entry.description),
    );
    let mut job = egui::text::LayoutJob::simple(
        summary.to_owned(),
        egui::FontId::proportional(13.0),
        p.text_secondary,
        inner.width(),
    );
    job.wrap.max_rows = 2;
    text.add(egui::Label::new(job).selectable(false));
    let bottom = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 36.0), inner.max);
    let mut foot = child(ui, bottom, Layout::right_to_left(Align::Center));
    let act = item.action(&mut foot, false);
    foot.with_layout(Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let (trust, warning) = item.trust();
        ui.add(
            egui::Label::new(RichText::new(&trust).size(12.0).color(if warning {
                p.warning
            } else {
                p.success
            }))
            .truncate()
            .selectable(false),
        )
        .on_hover_text(&trust);
        let version = match item.local {
            Some(local) => trf("Installée : {version}", &[("version", &local.version)]),
            None => trf("Disponible : {version}", &[("version", &entry.version)]),
        };
        ui.add(
            egui::Label::new(RichText::new(version).size(12.0).color(p.text_tertiary))
                .truncate()
                .selectable(false),
        );
    });
    ui.painter().rect_stroke(
        rect,
        radius,
        if open.hovered() || open.has_focus() {
            Stroke::new(1.5_f32, p.accent)
        } else {
            Stroke::new(1.0_f32, p.hairline)
        },
        egui::StrokeKind::Inside,
    );
    act.or_else(|| open.clicked().then(|| Act::Open(entry.id.clone())))
}
fn grid(ui: &mut egui::Ui, items: &[Item]) -> Option<Act> {
    let (available, gap) = (ui.available_width(), 14.0);
    let cols = (((available + gap) / (300.0 + gap)).floor() as usize).clamp(1, 5);
    let width = ((available - (cols - 1) as f32 * gap) / cols as f32).floor();
    let mut act = None;
    for row in items.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for item in row {
                act = card(ui, item, width).or(act.take());
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
    act
}

/// Bandeau d'accueil : le plugin officiel le plus fourni que l'utilisateur n'a pas encore.
fn featured<'a, 'b>(items: &'b [Item<'a>]) -> Option<&'b Item<'a>> {
    items
        .iter()
        .filter(|i| i.badges.official && !i.badges.warning && i.choice == Choice::Install)
        .max_by_key(|i| (i.entry.actions.len(), std::cmp::Reverse(&i.entry.name)))
}
fn header_text(ui: &mut egui::Ui, item: &Item, title: f32) {
    let p = theme::palette(ui.ctx());
    let entry = item.entry;
    ui.add(
        egui::Label::new(
            RichText::new(&entry.name)
                .font(theme::strong(title))
                .color(p.ink),
        )
        .wrap()
        .selectable(false),
    );
    ui.label(
        RichText::new(format!("{} · {}", entry.author, category_of(entry))).color(p.text_secondary),
    );
    ui.add_space(4.0);
    let summary = localized(
        entry.summary_fr.as_deref(),
        entry.summary.as_deref().unwrap_or(&entry.description),
    );
    ui.add(egui::Label::new(RichText::new(summary).size(15.0).color(p.ink)).wrap());
}
/// Grand bandeau coloré avec, à droite, les touches du plugin quand la place le permet.
fn hero(ui: &mut egui::Ui, item: &Item, detail: bool) -> Option<Act> {
    let entry = item.entry;
    let width = ui.available_width();
    let wide = width >= 820.0;
    let height = if detail { 212.0 } else { 188.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    tinted(ui, rect, theme::RADIUS_LG as f32, accent(ui.ctx(), entry));
    let inner = rect.shrink2(vec2(24.0, 20.0));
    let mut right = inner.right();
    if wide {
        let count = key_count(entry).clamp(1, 8);
        let rows = if count > 3 { 2 } else { 1 };
        let cols = count.div_ceil(rows);
        let (key, gap) = (if rows == 2 { 72.0 } else { 88.0 }, 12.0);
        let size = vec2(
            cols as f32 * (key + gap) - gap,
            rows as f32 * (key + gap) - gap,
        );
        let origin = pos2(inner.right() - size.x, inner.center().y - size.y / 2.0);
        for i in 0..count {
            let tile = Rect::from_min_size(
                origin + vec2((i % cols) as f32, (i / cols) as f32) * (key + gap),
                egui::Vec2::splat(key),
            );
            key_tile(ui, entry, entry.actions.get(i), tile);
        }
        right = origin.x - 24.0;
    }
    let icon = Rect::from_min_size(
        inner.min,
        egui::Vec2::splat(if detail { 96.0 } else { 80.0 }),
    );
    plugin_icon(ui, entry, icon);
    let mut text = child(
        ui,
        Rect::from_min_max(
            pos2(icon.right() + 20.0, inner.top()),
            pos2(right, inner.bottom()),
        ),
        Layout::top_down(Align::Min),
    );
    text.spacing_mut().item_spacing.y = 3.0;
    let mut act = None;
    if !detail {
        theme::overline(&mut text, tr("À découvrir"));
    }
    header_text(&mut text, item, if detail { 27.0 } else { 23.0 });
    let buttons = Rect::from_min_max(
        pos2(icon.right() + 20.0, inner.bottom() - 42.0),
        pos2(right, inner.bottom()),
    );
    child(ui, buttons, Layout::left_to_right(Align::Center)).horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        act = item.action(ui, true);
        if !detail {
            if ui
                .add(theme::ghost_button(tr("Voir la fiche")).min_size(vec2(0.0, 40.0)))
                .clicked()
            {
                act = Some(Act::Open(entry.id.clone()));
            }
        } else if let Some(local) = item.local {
            if ui
                .add_enabled(
                    !item.busy,
                    theme::ghost_button(tr("Désinstaller")).min_size(vec2(0.0, 40.0)),
                )
                .clicked()
            {
                act = Some(Act::Manage(Box::new(Request::Remove {
                    id: local.uuid.clone(),
                    name: local.display_name().to_owned(),
                    version: local.version.clone(),
                })));
            }
        }
    });
    act
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(22.0);
    theme::section_title(ui, title);
    ui.add_space(8.0);
}
/// Les touches que le plugin ajoute, avec leur vraie image.
fn actions(ui: &mut egui::Ui, entry: &Entry) {
    let p = theme::palette(ui.ctx());
    let gap = 10.0;
    let available = ui.available_width();
    let cols = if available >= 620.0 { 2 } else { 1 };
    let width = ((available - (cols - 1) as f32 * gap) / cols as f32).floor();
    for row in entry.actions.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for action in row {
                let (rect, _) = ui.allocate_exact_size(vec2(width, 84.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, theme::RADIUS_MD, p.raised);
                let tile =
                    Rect::from_min_size(rect.min + vec2(12.0, 13.0), egui::Vec2::splat(58.0));
                key_tile(ui, entry, Some(action), tile);
                let left = tile.right() + 14.0;
                let job = |text: &str, font, color, rows| {
                    let mut job = egui::text::LayoutJob::simple(
                        text.to_owned(),
                        font,
                        color,
                        rect.right() - 12.0 - left,
                    );
                    job.wrap.max_rows = rows;
                    ui.fonts(|fonts| fonts.layout_job(job))
                };
                let name = localized(action.name_fr.as_deref(), &action.name);
                let name = job(name, theme::strong(14.0), p.ink, 1);
                let about = action.description.as_deref().map(|en| {
                    let text = localized(action.description_fr.as_deref(), en);
                    job(text, egui::FontId::proportional(12.5), p.text_secondary, 2)
                });
                // Nom et description centrés sur la touche.
                let height = name.size().y + about.as_ref().map_or(0.0, |g| 3.0 + g.size().y);
                let mut at = pos2(left, rect.center().y - height / 2.0);
                let line = name.size().y + 3.0;
                ui.painter().galley(at, name, p.ink);
                if let Some(about) = about {
                    at.y += line;
                    ui.painter().galley(at, about, p.text_secondary);
                }
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
}
/// Étapes numérotées ou points forts cochés.
fn points(ui: &mut egui::Ui, lines: &[String], numbered: bool) {
    let p = theme::palette(ui.ctx());
    for (i, line) in lines.iter().enumerate() {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (mark, _) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::hover());
            let c = mark.center();
            if numbered {
                ui.painter().circle_filled(c, 12.0, p.accent_soft);
                ui.painter().text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    i + 1,
                    theme::strong(13.0),
                    p.ink,
                );
            } else {
                check(ui, c, p.success);
            }
            ui.vertical(|ui| {
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(line).color(p.ink)).wrap());
            });
        });
        ui.add_space(3.0);
    }
}
fn check(ui: &egui::Ui, c: egui::Pos2, color: Color32) {
    ui.painter().add(egui::Shape::line(
        vec![
            c + vec2(-5.0, 0.0),
            c + vec2(-1.5, 4.0),
            c + vec2(5.5, -4.0),
        ],
        Stroke::new(2.0_f32, color),
    ));
}
fn gallery(ui: &mut egui::Ui, view: &mut Market, entry: &Entry) {
    let shots = &entry.screenshots;
    view.shot = view.shot.min(shots.len() - 1);
    let height = (ui.available_width() * 9.0 / 16.0).min(540.0);
    let size = vec2(height * 16.0 / 9.0, height);
    if screenshot(ui, &shots[view.shot], size, false).clicked() {
        view.enlarged = Some(shots[view.shot].clone());
    }
    if shots.len() > 1 {
        egui::ScrollArea::horizontal()
            .id_salt("market_shots")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, url) in shots.iter().enumerate() {
                        if screenshot(ui, url, vec2(128.0, 72.0), i == view.shot).clicked() {
                            view.shot = i;
                        }
                    }
                });
            });
    }
}
fn fact(ui: &mut egui::Ui, text: String) {
    let p = theme::palette(ui.ctx());
    ui.add(egui::Label::new(RichText::new(text).color(p.text_secondary)).wrap());
}
fn information(ui: &mut egui::Ui, item: &Item) {
    let (p, entry) = (theme::palette(ui.ctx()), item.entry);
    theme::panel_frame(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, tr("Informations"));
        ui.add_space(4.0);
        fact(
            ui,
            trf(
                "Version disponible : {version}",
                &[("version", &entry.version)],
            ),
        );
        if let Some(local) = item.local {
            fact(
                ui,
                trf(
                    "Version installée : {version}",
                    &[("version", &local.version)],
                ),
            );
            if item.choice == Choice::Invalid {
                ui.label(tr("Version invalide : mise à jour refusée."));
            }
        }
        fact(
            ui,
            trf("Licence : {license}", &[("license", &entry.license)]),
        );
        fact(
            ui,
            trf(
                "NovyDeck minimum : {version}",
                &[("version", &entry.min_novydeck)],
            ),
        );
        if let Some(requires) = &entry.requires {
            let requires = localized(entry.requires_fr.as_deref(), requires);
            fact(
                ui,
                trf("Prérequis : {requires}", &[("requires", &requires)]),
            );
        }
        if !entry.tested_decks.is_empty() {
            fact(
                ui,
                trf(
                    "Decks testés : {decks}",
                    &[("decks", &entry.tested_decks.join(", "))],
                ),
            );
        }
        ui.add_space(4.0);
        if ui.link(tr("Page du projet")).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&entry.homepage));
        }
    });
}
fn security(ui: &mut egui::Ui, item: &Item, scans: &[Scan]) {
    let (p, entry, badges) = (theme::palette(ui.ctx()), item.entry, item.badges);
    let line = |ui: &mut egui::Ui, text: &str| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (mark, _) = ui.allocate_exact_size(vec2(16.0, 18.0), egui::Sense::hover());
            check(ui, mark.center(), p.success);
            ui.add(egui::Label::new(RichText::new(text).color(p.text_secondary)).wrap());
        });
    };
    theme::panel_frame(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, tr("Sécurité"));
        ui.add_space(4.0);
        if badges.official {
            line(
                ui,
                tr("Publication attribuée à NovyDeck dans le dépôt officiel."),
            );
        }
        if badges.scanned {
            line(
                ui,
                tr("L'archive exacte a passé l'analyse automatique, dont Microsoft Defender."),
            );
        }
        if badges.tested {
            line(
                ui,
                tr("Cette version a été testée manuellement par NovyDeck."),
            );
        }
        if badges.warning {
            ui.colored_label(
                p.warning,
                if badges.failed {
                    tr("Analyse : problème détecté")
                } else {
                    tr("Analyse à examiner avant installation.")
                },
            );
        }
        if community_plugins::native_unsigned(entry, scans) {
            ui.add(
                egui::Label::new(
                    RichText::new(community_plugins::native_warning()).color(p.warning),
                )
                .wrap(),
            );
        }
        if let Some(date) = community_plugins::scan_date(entry, scans) {
            let date = date.get(..10).unwrap_or(date);
            fact(ui, trf("Analyse du {date}", &[("date", &date)]));
        }
        if let Some(tested) = entry
            .tested_by_novydeck
            .as_ref()
            .filter(|t| t.version == entry.version)
        {
            fact(ui, trf("Test du {date}", &[("date", &tested.date)]));
        }
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(p.warning.gamma_multiply(0.12))
            .corner_radius(theme::RADIUS_MD)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let (title, color, text) = if badges.official {
                    (
                        tr("Plugin officiel NovyDeck"),
                        p.ink,
                        tr("Ce plugin exécute du code avec vos droits utilisateur."),
                    )
                } else {
                    (
                        tr("Communauté — non vérifié"),
                        p.warning,
                        tr("Ce plugin exécute du code tiers avec vos droits utilisateur."),
                    )
                };
                ui.add(egui::Label::new(RichText::new(title).color(color).strong()).wrap());
                ui.add(egui::Label::new(text).wrap());
                ui.add(
                    egui::Label::new(tr("Une analyse réduit les risques sans les supprimer."))
                        .wrap(),
                );
            });
        ui.add_space(4.0);
        if ui.link(tr("Comment c'est vérifié ?")).clicked() {
            ui.ctx()
                .open_url(egui::OpenUrl::new_tab(community_plugins::SECURITY_URL));
        }
    });
}
fn detail(
    ui: &mut egui::Ui,
    view: &mut Market,
    item: &Item,
    others: &[Item],
    scans: &[Scan],
) -> Option<Act> {
    let entry = item.entry;
    let mut act = hero(ui, item, true);
    ui.add_space(6.0);
    let width = ui.available_width();
    let two = width >= 940.0;
    let (side, gap) = (320.0, 28.0);
    let main = if two { width - side - gap } else { width };
    let presentation = |ui: &mut egui::Ui, view: &mut Market| {
        ui.set_width(main);
        let about = |ui: &mut egui::Ui| {
            section(ui, tr("À propos"));
            ui.add(
                egui::Label::new(
                    RichText::new(localized(
                        entry.description_fr.as_deref(),
                        &entry.description,
                    ))
                    .size(15.0),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            points(
                ui,
                localized_list(&entry.highlights_fr, &entry.highlights),
                false,
            );
        };
        if entry.screenshots.is_empty() {
            about(ui);
        } else if main >= 960.0 {
            // Grand écran : la présentation se lit d'un seul regard.
            let picture = (main * 0.58).min(860.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 26.0;
                ui.vertical(|ui| {
                    ui.set_width(picture);
                    section(ui, tr("Captures"));
                    gallery(ui, view, entry);
                });
                ui.vertical(|ui| {
                    ui.set_width(main - picture - 26.0);
                    about(ui);
                });
            });
        } else {
            section(ui, tr("Captures"));
            gallery(ui, view, entry);
            about(ui);
        }
        if !entry.actions.is_empty() {
            section(ui, tr("Les touches ajoutées à votre deck"));
            actions(ui, entry);
        }
        let setup = localized_list(&entry.setup_fr, &entry.setup);
        if !setup.is_empty() {
            section(ui, tr("Mise en route"));
            points(ui, setup, true);
        }
    };
    if two {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.vertical(|ui| presentation(ui, view));
            ui.vertical(|ui| {
                ui.set_width(side);
                ui.add_space(22.0);
                information(ui, item);
                ui.add_space(8.0);
                security(ui, item, scans);
            });
        });
    } else {
        presentation(ui, view);
        ui.add_space(22.0);
        information(ui, item);
        ui.add_space(8.0);
        security(ui, item, scans);
    }
    if !others.is_empty() {
        section(ui, tr("Dans la même catégorie"));
        act = grid(ui, others).or(act);
    }
    ui.add_space(24.0);
    act
}
fn chip(ui: &mut egui::Ui, selected: bool, text: String) -> bool {
    let p = theme::palette(ui.ctx());
    ui.add(
        egui::Button::new(RichText::new(text).color(if selected { p.on_accent } else { p.ink }))
            .fill(if selected { p.accent } else { p.raised })
            .stroke(Stroke::NONE)
            .corner_radius(20),
    )
    .clicked()
}
/// Accueil avant toute connexion : ce que le magasin fait, puis un seul bouton.
fn welcome(ui: &mut egui::Ui) -> bool {
    let p = theme::palette(ui.ctx());
    let mut connect = false;
    ui.add_space((ui.available_height() * 0.16).max(16.0));
    ui.vertical_centered(|ui| {
        if let Some(image) = iconset::image(ui.ctx(), Ico::Store, 64.0) {
            ui.add(image);
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new(tr("Ajoutez des touches à votre deck"))
                .font(theme::strong(26.0))
                .color(p.ink),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(tr(
                "Météo, minuteur, moniteur système, maison connectée : choisissez un plugin, puis glissez ses actions sur vos touches.",
            ))
            .size(15.0)
            .color(p.text_secondary),
        );
        ui.add_space(18.0);
        connect = ui
            .add(
                theme::primary(RichText::new(tr("Se connecter au magasin")).size(15.0))
                    .min_size(vec2(230.0, 42.0)),
            )
            .clicked();
        ui.add_space(10.0);
        ui.label(
            RichText::new(tr(
                "Le magasin se connecte à GitHub. Rien n'est installé sans confirmation.",
            ))
            .color(p.text_tertiary),
        );
    });
    connect
}

impl App {
    fn market_poll(&mut self) {
        let mut state = community_state().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(Ok(result)) = state.fetching.as_ref().map(|rx| rx.try_recv()) {
            state.fetching = None;
            state.loading = false;
            match result {
                Ok((entries, scans)) => {
                    state.entries = entries;
                    state.scans = scans;
                    state.message.clear();
                }
                Err(error) => {
                    state.message = trf("Bibliothèque indisponible : {error}", &[("error", &error)])
                }
            }
        }
        if let Some(Ok(result)) = state.installing.as_ref().map(|rx| rx.try_recv()) {
            state.installing = None;
            match result {
                Ok(installed) => {
                    state.message = if installed {
                        tr("Plugin installé : ses actions sont dans la bibliothèque, onglet Plugins.")
                    } else {
                        tr("Plugin déjà présent.")
                    }
                    .into();
                    drop(state);
                    self.refresh_plugin_catalog();
                }
                Err(error) => {
                    state.message = trf("Installation impossible : {error}", &[("error", &error)])
                }
            }
        }
    }
    pub(super) fn plugin_market(&mut self, ctx: &egui::Context) {
        if !is_open() {
            return;
        }
        self.market_poll();
        let mut view = market().lock().unwrap_or_else(|e| e.into_inner());
        let mut open = true;
        // Échap : fiche → grille, grille → retour au deck (sauf saisie en cours).
        if view.enlarged.is_none()
            && !ctx.wants_keyboard_input()
            && ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            if view.selected.is_some() {
                view.selected = None;
            } else {
                open = false;
            }
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .inner_margin(egui::Margin::symmetric(24, 16)),
            )
            .show(ctx, |ui| {
                self.market_page(ui, &mut view, &mut open);
                // La confirmation d'installation s'affiche aussi quand le magasin occupe la page.
                self.community_confirmation(ui);
            });
        view.open = open;
        if let Some(url) = view.enlarged.clone() {
            let mut enlarged = true;
            let screen = ctx.screen_rect().size();
            let width = (screen.x - 96.0)
                .min((screen.y - 150.0) * 16.0 / 9.0)
                .clamp(320.0, 1280.0);
            theme::fixed_window(tr("Capture du plugin"))
                .open(&mut enlarged)
                .collapsible(false)
                .movable(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    screenshot(ui, &url, vec2(width, width * 9.0 / 16.0), false);
                });
            if !enlarged || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                view.enlarged = None;
            }
        }
    }
    fn market_page(&mut self, ui: &mut egui::Ui, view: &mut Market, open: &mut bool) {
        let ctx = ui.ctx().clone();
        let p = theme::palette(&ctx);
        let consent = community_state()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .consent;
        let mut refresh = false;
        ui.horizontal(|ui| {
            let back = if view.selected.is_some() {
                tr("← Retour")
            } else {
                tr("← Retour au deck")
            };
            if ui.button(back).clicked() {
                if view.selected.is_some() {
                    view.selected = None;
                } else {
                    *open = false;
                }
            }
            ui.add_space(8.0);
            if let Some(image) = iconset::image(&ctx, Ico::Store, 22.0) {
                ui.add(image);
            }
            ui.label(
                RichText::new(tr("Magasin de plugins"))
                    .font(theme::strong(20.0))
                    .color(p.ink),
            );
            if consent && view.selected.is_none() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    refresh = ui
                        .add(iconset::secondary_button(&ctx, Ico::Redo, tr("Actualiser")))
                        .clicked();
                    let size = vec2(ui.available_width().min(360.0), 34.0);
                    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                        theme::search_field(ui, &mut view.search, tr("Rechercher un plugin…"));
                    });
                });
            }
        });
        ui.add_space(8.0);
        let installed = self.plugin_inventory();
        let mut state = community_state().lock().unwrap_or_else(|e| e.into_inner());
        if !state.consent {
            if welcome(ui) {
                state.consent = true;
                start_community_fetch(&mut state, &ctx);
            }
            return;
        }
        if refresh && !state.loading {
            start_community_fetch(&mut state, &ctx);
        }
        if state.loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr("Chargement de la bibliothèque…"));
            });
        }
        for message in [&state.message, &self.plugin_management.message] {
            if !message.is_empty() {
                ui.add(egui::Label::new(RichText::new(message).color(p.text_secondary)).wrap());
            }
        }
        let busy = state.installing.is_some() || self.plugin_management.working.is_some();
        if state.installing.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr("Téléchargement et vérification du plugin…"));
            });
        }
        let mut items: Vec<_> = state
            .entries
            .iter()
            .map(|entry| Item::new(entry, &installed.installed, &state.scans, busy))
            .collect();
        items.sort_by_key(|item| item.entry.name.to_lowercase());
        if !state.entries.is_empty() {
            if let Some((uuid, name)) = view.wanted.take() {
                view.selected = items
                    .iter()
                    .find(|item| {
                        [Some(&item.entry.id), item.entry.uuid.as_ref()]
                            .into_iter()
                            .flatten()
                            .any(|id| id.eq_ignore_ascii_case(&uuid))
                    })
                    .map(|item| item.entry.id.clone());
                if view.selected.is_none() {
                    view.search = name;
                }
            }
        }
        let selected = view
            .selected
            .as_ref()
            .and_then(|id| items.iter().position(|item| &item.entry.id == id));
        let act = egui::ScrollArea::vertical()
            .id_salt(("market_content", &view.selected))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // La barre de défilement ne recouvre jamais une carte.
                ui.set_max_width(ui.available_width() - 10.0);
                match selected {
                    Some(index) => {
                        let item = items.remove(index);
                        items.retain(|other| {
                            other.entry.category.is_some()
                                && other.entry.category == item.entry.category
                        });
                        items.truncate(((ui.available_width() + 14.0) / 314.0) as usize);
                        detail(ui, view, &item, &items, &state.scans)
                    }
                    None => browse(ui, view, items, state.loading),
                }
            })
            .inner;
        match act {
            Some(Act::Open(id)) => {
                view.selected = Some(id);
                view.shot = 0;
            }
            Some(Act::Install(entry)) => state.confirmation = Some(*entry),
            Some(Act::Manage(request)) => self.plugin_management.confirmation = Some(*request),
            None => {}
        }
    }
}
fn browse(ui: &mut egui::Ui, view: &mut Market, items: Vec<Item>, loading: bool) -> Option<Act> {
    let p = theme::palette(ui.ctx());
    let own = items.iter().filter(|i| i.local.is_some()).count();
    let updates = items.iter().filter(|i| i.updatable()).count();
    ui.horizontal(|ui| {
        for (tab, icon, text) in [
            (Tab::Discover, Ico::Store, tr("Découvrir").to_owned()),
            (
                Tab::Installed,
                Ico::Plug,
                trf("Installés ({count})", &[("count", &own)]),
            ),
            (
                Tab::Updates,
                Ico::Install,
                trf("Nouvelles versions ({count})", &[("count", &updates)]),
            ),
        ] {
            if iconset::tab(ui, view.tab == tab, icon, text).clicked() {
                view.tab = tab;
                view.category.clear();
            }
        }
    });
    ui.add_space(6.0);
    let mut shown: Vec<_> = items
        .into_iter()
        .filter(|item| match view.tab {
            Tab::Discover => true,
            Tab::Installed => item.local.is_some(),
            Tab::Updates => item.updatable(),
        })
        .filter(|item| matching(item.entry, &view.search, ""))
        .collect();
    let mut act = None;
    let home = view.tab == Tab::Discover && view.search.trim().is_empty();
    // Fenêtre basse : la place va aux cartes.
    if home && view.category.is_empty() && ui.clip_rect().height() >= 480.0 {
        if let Some(item) = featured(&shown) {
            act = hero(ui, item, false);
            ui.add_space(8.0);
        }
    }
    if view.tab == Tab::Discover && !shown.is_empty() {
        ui.horizontal_wrapped(|ui| {
            let all = format!("{} ({})", tr("Toutes"), shown.len());
            if chip(ui, view.category.is_empty(), all) {
                view.category.clear();
            }
            for key in CATEGORIES {
                let count = shown
                    .iter()
                    .filter(|i| i.entry.category.as_deref() == Some(key))
                    .count();
                if (count > 0 || view.category == key)
                    && chip(
                        ui,
                        view.category == key,
                        format!("{} ({count})", category_name(key)),
                    )
                {
                    view.category = key.into();
                }
            }
        });
        ui.add_space(8.0);
    }
    shown.retain(|item| matching(item.entry, "", &view.category));
    if shown.is_empty() && !loading {
        ui.add_space(36.0);
        ui.vertical_centered(|ui| {
            let text = if !view.search.trim().is_empty() || view.tab == Tab::Discover {
                tr("Aucun plugin ne correspond à votre recherche.")
            } else if view.tab == Tab::Installed {
                tr("Aucun plugin du magasin n'est encore installé.")
            } else {
                tr("Tous vos plugins du magasin sont à jour.")
            };
            ui.label(RichText::new(text).size(16.0).color(p.text_secondary));
            ui.add_space(8.0);
            if view.tab == Tab::Discover {
                if ui.button(tr("Proposer un plugin")).clicked() {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab(community_plugins::CONTRIBUTE_URL));
                }
            } else if ui.button(tr("Découvrir les plugins")).clicked() {
                view.tab = Tab::Discover;
                view.search.clear();
            }
        });
    }
    grid(ui, &shown).or(act)
}
