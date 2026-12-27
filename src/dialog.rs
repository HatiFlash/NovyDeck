//! Cadre commun des fenêtres, menus et lignes de réglages : même titre, mêmes marges, mêmes boutons.
//! Échap ferme la fenêtre du dessus et Tab reste dans la fenêtre ouverte.
use crate::{
    i18n::tr,
    iconset::{self, Family, Ico},
    theme,
};
use eframe::egui::{
    self, Align, Color32, Key, Layout, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2, WidgetInfo, WidgetText, WidgetType,
};

/// Hauteur d'une ligne de réglage ou d'une entrée de menu : assez grande pour être visée facilement.
const ROW: f32 = 36.0;
const HEADER: f32 = 40.0;
const CLOSE: f32 = 32.0;
/// Marges du contenu : à gauche et à droite, en haut, en bas.
const MARGIN: [f32; 3] = [22.0, 18.0, 16.0];
const RADIUS: u8 = 18;

/// Fenêtre intégrée : centrée, ni déplaçable ni repliable, avec le reste de l'application assombri.
#[must_use]
pub struct Dialog<'a> {
    window: egui::Window<'a>,
    title: WidgetText,
    icon: Option<Ico>,
    open: Option<&'a mut bool>,
    vscroll: bool,
    backdrop: bool,
}

impl<'a> Dialog<'a> {
    pub fn new(title: impl Into<WidgetText>) -> Self {
        let title = title.into();
        Self {
            window: egui::Window::new(title.clone())
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .title_bar(false)
                .collapsible(false)
                .movable(false)
                .resizable(false)
                .max_width(920.0)
                .max_height(620.0),
            title,
            icon: None,
            open: None,
            vscroll: false,
            backdrop: true,
        }
    }
    /// Icône du sujet, à gauche du titre ; sa couleur teinte le haut de la fenêtre.
    pub fn icon(mut self, icon: Ico) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn id(mut self, id: egui::Id) -> Self {
        self.window = self.window.id(id);
        self
    }
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }
    pub fn order(mut self, order: egui::Order) -> Self {
        self.window = self.window.order(order);
        self
    }
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.window = self.window.resizable(resizable);
        self
    }
    pub fn default_width(mut self, width: f32) -> Self {
        self.window = self.window.default_width(width);
        self
    }
    pub fn default_height(mut self, height: f32) -> Self {
        self.window = self.window.default_height(height);
        self
    }
    pub fn fixed_size(mut self, size: Vec2) -> Self {
        self.window = self.window.max_size(size).fixed_size(size);
        self
    }
    pub fn vscroll(mut self, vscroll: bool) -> Self {
        self.vscroll = vscroll;
        self
    }
    /// Faux : l'interface derrière reste visible et utilisable (galerie d'icônes).
    pub fn backdrop(mut self, backdrop: bool) -> Self {
        self.backdrop = backdrop;
        self
    }

    pub fn show<R>(
        self,
        ctx: &egui::Context,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<egui::InnerResponse<Option<R>>> {
        let Self {
            window,
            title,
            icon,
            open,
            vscroll,
            backdrop,
        } = self;
        if open.as_ref().is_some_and(|open| !**open) {
            return None;
        }
        // Une liste déroulée se ferme avant la fenêtre.
        let popup = ctx.memory(|memory| memory.any_popup_open());
        if backdrop {
            dim(ctx);
        }
        let p = theme::palette(ctx);
        let tint = icon.map_or(p.accent, |icon| iconset::family_color(ctx, icon));
        let dark = ctx.style().visuals.dark_mode;
        let [side, top, bottom] = MARGIN.map(|margin| margin as i8);
        let frame = egui::Frame::window(&ctx.style())
            .corner_radius(RADIUS)
            .stroke(Stroke::new(
                1.0_f32,
                theme::mix(p.border_strong, tint, 0.30),
            ))
            .shadow(egui::epaint::Shadow {
                offset: [0, 18],
                blur: 56,
                spread: 0,
                color: Color32::from_black_alpha(if dark { 170 } else { 60 }),
            })
            .inner_margin(egui::Margin {
                left: side,
                right: side,
                top,
                bottom,
            });
        let closable = open.is_some();
        let mut close = false;
        let mut decor = None;
        let shown = window.frame(frame).show(ctx, |ui| {
            // Teinte du haut et bande des boutons : dessinées à la fin, quand la taille est connue.
            let mut painter = ui.painter().clone();
            painter.set_clip_rect(ctx.screen_rect());
            decor = Some((painter.add(egui::Shape::Noop), painter));
            ctx.data_mut(|data| data.insert_temp(footer_id(), Footer::new(ui.min_rect().left())));
            // Cases à cocher et curseurs visibles sur le fond des fenêtres.
            ui.visuals_mut().widgets.inactive.bg_fill = p.border_strong;
            ui.visuals_mut().slider_trailing_fill = true;
            let galley = title.color(p.ink).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                theme::strong(18.0),
            );
            let indent = if icon.is_some() { HEADER + 12.0 } else { 0.0 };
            let width = indent + galley.size().x + if closable { 44.0 } else { 0.0 };
            let (header, _) = ui.allocate_exact_size(Vec2::new(width, HEADER), Sense::hover());
            if let Some(icon) = icon {
                let badge = Rect::from_min_size(header.min, Vec2::splat(HEADER));
                let fill = theme::mix(p.overlay, tint, if dark { 0.24 } else { 0.16 });
                ui.painter().rect_filled(badge, 12.0, fill);
                let family = icon.family();
                iconset::paint(ui.painter(), badge.center(), 23.0, icon, family, 1.0, 0);
            }
            ui.painter().galley(
                egui::pos2(
                    header.left() + indent,
                    header.center().y - galley.size().y * 0.5,
                ),
                galley,
                p.ink,
            );
            ui.add_space(10.0);
            let result = if vscroll {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, add_contents)
                    .inner
            } else {
                add_contents(ui)
            };
            if closable {
                let right = ui.min_rect().right().max(header.right());
                close = close_button(
                    ui,
                    Rect::from_min_size(
                        egui::pos2(right - CLOSE + 4.0, header.center().y - CLOSE * 0.5),
                        Vec2::splat(CLOSE),
                    ),
                );
            }
            result
        });
        if let Some(shown) = &shown {
            let layer = shown.response.layer_id;
            if let Some((slot, painter)) = decor {
                let window = shown.response.rect.shrink(1.0);
                let footer = ctx.data(|data| data.get_temp::<Footer>(footer_id()));
                painter.set(slot, decoration(window, footer, &p, tint));
            }
            if backdrop {
                ctx.move_to_top(layer);
                ctx.memory_mut(|memory| memory.set_modal_layer(layer));
            }
            let top = ctx.memory(|memory| memory.areas().top_layer_id(layer.order));
            close |= closable
                && !popup
                && top == Some(layer)
                && ctx.input(|input| input.key_pressed(Key::Escape));
        }
        if let (true, Some(open)) = (close, open) {
            *open = false;
        }
        shown
    }
}

/// Dernière rangée de boutons dessinée, et le bord gauche du contenu de la fenêtre en cours.
#[derive(Clone, Copy)]
struct Footer {
    left: f32,
    top: f32,
    bottom: f32,
}
impl Footer {
    fn new(left: f32) -> Self {
        Self {
            left,
            top: 0.0,
            bottom: 0.0,
        }
    }
}
fn footer_id() -> egui::Id {
    egui::Id::new("dialog_footer")
}
/// Dégradé discret en haut, et bande plus sombre sous les boutons quand ils terminent la fenêtre.
fn decoration(
    window: Rect,
    footer: Option<Footer>,
    p: &theme::Palette,
    tint: Color32,
) -> egui::Shape {
    let radius = f32::from(RADIUS) - 1.0;
    let height = 104.0_f32.min(window.height() - radius);
    let mut mesh = egui::Mesh::default();
    let mut y = 0.0_f32;
    while y <= height {
        let t = 1.0 - y / height;
        let color = theme::mix(p.overlay, tint, 0.17 * t * t);
        let up = (radius - y).max(0.0);
        let inset = radius - (radius * radius - up * up).sqrt();
        let row = mesh.vertices.len() as u32;
        let at = window.top() + y;
        mesh.colored_vertex(egui::pos2(window.left() + inset, at), color);
        mesh.colored_vertex(egui::pos2(window.right() - inset, at), color);
        if row > 0 {
            mesh.add_triangle(row - 2, row - 1, row);
            mesh.add_triangle(row - 1, row, row + 1);
        }
        y += if y < radius { 1.0 } else { 6.0 };
    }
    let mut shapes = vec![egui::Shape::mesh(mesh)];
    let last =
        footer.filter(|f| f.top > 0.0 && (window.bottom() - f.bottom - MARGIN[2]).abs() < 8.0);
    if let Some(footer) = last {
        let band = Rect::from_min_max(egui::pos2(window.left(), footer.top), window.max);
        let corner = RADIUS - 1;
        shapes.push(egui::Shape::rect_filled(
            band,
            egui::CornerRadius {
                sw: corner,
                se: corner,
                ..egui::CornerRadius::ZERO
            },
            theme::mix(p.overlay, p.canvas, 0.45),
        ));
        shapes.push(egui::Shape::hline(
            band.x_range(),
            band.top(),
            Stroke::new(1.0_f32, p.hairline),
        ));
    }
    egui::Shape::Vec(shapes)
}

/// Voile derrière les fenêtres : on voit tout de suite où agir, et un clic à côté ne change rien.
fn dim(ctx: &egui::Context) {
    // Deux fenêtres ouvertes ne doublent pas l'assombrissement.
    let (id, pass) = (
        egui::Id::new("dialog_backdrop_pass"),
        ctx.cumulative_pass_nr(),
    );
    if ctx.data(|data| data.get_temp::<u64>(id)) == Some(pass) {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(id, pass));
    let rect = ctx.screen_rect();
    egui::Area::new(egui::Id::new("dialog_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(140));
            ui.allocate_rect(rect, Sense::click_and_drag());
        });
}

fn focus_ring(ui: &Ui, response: &Response, rect: Rect, radius: f32) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(2.0_f32, theme::palette(ui.ctx()).accent_ring),
            StrokeKind::Inside,
        );
    }
}

fn close_button(ui: &mut Ui, rect: Rect) -> bool {
    let p = theme::palette(ui.ctx());
    let response = ui.interact(rect, ui.id().with("dialog_close"), Sense::click());
    let fill = theme::mix(
        p.overlay,
        p.ink,
        if response.hovered() { 0.18 } else { 0.07 },
    );
    ui.painter().circle_filled(rect.center(), 15.0, fill);
    focus_ring(ui, &response, rect, 16.0);
    let (c, r) = (rect.center(), 4.5);
    let stroke = Stroke::new(
        1.7_f32,
        if response.hovered() {
            p.ink
        } else {
            p.text_secondary
        },
    );
    ui.painter()
        .line_segment([c + Vec2::new(-r, -r), c + Vec2::new(r, r)], stroke);
    ui.painter()
        .line_segment([c + Vec2::new(r, -r), c + Vec2::new(-r, r)], stroke);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tr("Fermer")));
    response
        .on_hover_text(format!("{} (Esc)", tr("Fermer")))
        .clicked()
}

/// Phrase d'explication en haut d'une fenêtre ou d'une page.
pub fn intro(ui: &mut Ui, text: &str) {
    let color = theme::palette(ui.ctx()).text_secondary;
    let text = RichText::new(text).size(13.5).line_height(Some(20.0));
    ui.add(egui::Label::new(text.color(color)).wrap());
    ui.add_space(8.0);
}

/// Nom d'un champ, au-dessus de lui.
pub fn label(ui: &mut Ui, text: &str) {
    let ink = theme::palette(ui.ctx()).ink;
    ui.label(RichText::new(text).font(theme::strong(13.0)).color(ink));
}

/// Fin d'une action : grande coche (ou autre icône), un titre et ce qui se passe ensuite, au centre.
pub fn outcome(ui: &mut Ui, icon: Option<Ico>, title: &str, text: &str) {
    let p = theme::palette(ui.ctx());
    let color = icon.map_or(p.success, |icon| iconset::family_color(ui.ctx(), icon));
    ui.vertical_centered(|ui| {
        ui.add_space(6.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::hover());
        let c = rect.center();
        ui.painter()
            .circle_filled(c, 38.0, theme::mix(p.overlay, color, 0.10));
        ui.painter()
            .circle_filled(c, 28.0, theme::mix(p.overlay, color, 0.24));
        match icon {
            Some(icon) => iconset::paint(ui.painter(), c, 28.0, icon, icon.family(), 1.0, 0),
            None => {
                let check = [(-10.0, 0.5), (-3.0, 7.5), (10.5, -7.0)];
                let points = check.map(|(x, y)| c + Vec2::new(x, y)).to_vec();
                let stroke = Stroke::new(3.6_f32, color);
                for end in [points[0], points[2]] {
                    ui.painter().circle_filled(end, 1.8, color);
                }
                ui.painter().add(egui::Shape::line(points, stroke));
            }
        }
        ui.add_space(8.0);
        let title = RichText::new(title).font(theme::strong(20.0)).color(p.ink);
        ui.add(egui::Label::new(title).wrap());
        ui.add_space(2.0);
        let text = RichText::new(text).size(13.5).line_height(Some(20.0));
        ui.add(egui::Label::new(text.color(p.text_secondary)).wrap());
    });
}

/// Ce dont parle la fenêtre : icône, nom et précision, dans une carte.
pub fn subject(ui: &mut Ui, ico: Ico, name: &str, detail: &str) {
    let p = theme::palette(ui.ctx());
    egui::Frame::new()
        .fill(theme::mix(p.overlay, p.ink, 0.05))
        .corner_radius(12)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (badge, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                let color = iconset::family_color(ui.ctx(), ico);
                let fill = theme::mix(p.overlay, color, 0.20);
                ui.painter().rect_filled(badge, 10.0, fill);
                iconset::paint(
                    ui.painter(),
                    badge.center(),
                    21.0,
                    ico,
                    ico.family(),
                    1.0,
                    0,
                );
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let name = RichText::new(name).font(theme::strong(15.0)).color(p.ink);
                    ui.add(egui::Label::new(name).truncate());
                    hint(ui, detail);
                });
            });
        });
    ui.add_space(6.0);
}

/// Point à regarder avant de confirmer : fond teinté et icône.
pub fn notice(ui: &mut Ui, ico: Ico, text: &str) {
    let p = theme::palette(ui.ctx());
    let color = iconset::family_color(ui.ctx(), ico);
    egui::Frame::new()
        .fill(theme::mix(p.overlay, color, 0.13))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(image) = iconset::image(ui.ctx(), ico, 18.0) {
                    ui.add(image);
                }
                ui.add_space(2.0);
                ui.add(egui::Label::new(text).wrap());
            });
        });
    ui.add_space(4.0);
}

/// Petite pastille centrée sous un résultat : une icône et quelques mots.
pub fn chip(ui: &mut Ui, icon: Ico, text: &str) {
    let p = theme::palette(ui.ctx());
    let font = egui::FontId::proportional(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, p.text_primary);
    let size = Vec2::new(galley.size().x + 44.0, 30.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter()
            .rect_filled(rect, 15.0, theme::mix(p.overlay, p.ink, 0.07));
        let at = rect.left_center() + Vec2::new(18.0, 0.0);
        iconset::paint(ui.painter(), at, 16.0, icon, icon.family(), 1.0, 0);
        let y = rect.center().y - galley.size().y * 0.5;
        ui.painter()
            .galley(egui::pos2(rect.left() + 31.0, y), galley, p.text_primary);
    });
}

/// Petite aide sous un réglage.
pub fn hint(ui: &mut Ui, text: &str) {
    let color = theme::palette(ui.ctx()).text_secondary;
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap());
}

/// Boutons en bas à droite ; ajouter l'action principale en premier.
pub fn footer(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    bar(ui, Layout::right_to_left(Align::Center), add);
}
/// Même bande de boutons, remplie depuis la gauche : étapes d'un assistant.
pub fn footer_row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    bar(ui, Layout::left_to_right(Align::Center), add);
}
fn bar(ui: &mut Ui, layout: Layout, add: impl FnOnce(&mut Ui)) {
    let state = ui.ctx().data(|data| data.get_temp::<Footer>(footer_id()));
    // Dans une carte, les boutons restent près de ce qu'ils valident.
    let state = state.filter(|state| (state.left - ui.min_rect().left()).abs() < 1.0);
    ui.add_space(if state.is_some() { 12.0 } else { 6.0 });
    let top = ui.cursor().top();
    ui.add_space(if state.is_some() { 14.0 } else { 4.0 });
    let row = ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 36.0), layout, |ui| {
        let p = theme::palette(ui.ctx());
        ui.spacing_mut().button_padding = Vec2::new(16.0, 8.0);
        ui.spacing_mut().interact_size.y = 36.0;
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.inactive.weak_bg_fill = theme::mix(p.overlay, p.ink, 0.09);
        widgets.hovered.weak_bg_fill = theme::mix(p.overlay, p.ink, 0.16);
        for widget in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            widget.corner_radius = egui::CornerRadius::same(10);
        }
        add(ui);
    });
    if let Some(state) = state {
        let bottom = row.response.rect.bottom();
        let footer = Footer {
            top,
            bottom,
            ..state
        };
        ui.ctx()
            .data_mut(|data| data.insert_temp(footer_id(), footer));
    }
}

/// Bouton d'une action qui supprime quelque chose.
pub fn destructive(ui: &mut Ui, text: &str) -> Response {
    let ink = if theme::palette(ui.ctx()).danger.r() > 230 {
        Color32::from_rgb(40, 8, 14)
    } else {
        Color32::WHITE
    };
    ui.add(theme::danger_button(
        RichText::new(text).color(ink).strong(),
    ))
}

/// Texte d'exemple grisé dans un champ vide : ne se confond pas avec une valeur saisie.
pub fn example(ui: &Ui, text: &str) -> RichText {
    RichText::new(text).color(theme::palette(ui.ctx()).text_tertiary)
}

/// Champ de texte bien délimité, à la même hauteur que les boutons.
pub fn field(ui: &mut Ui, edit: egui::TextEdit<'_>) -> Response {
    let p = theme::palette(ui.ctx());
    let margin = Vec2::new(10.0, 8.0);
    let response = ui.add(edit.margin(egui::Margin::symmetric(10, 8)));
    if !response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand2(margin),
            6.0,
            Stroke::new(1.0_f32, p.border_strong),
            StrokeKind::Inside,
        );
    }
    response
}

/// Carte de réglages avec un titre.
pub fn group(ui: &mut Ui, ico: Ico, title: &str, add: impl FnOnce(&mut Ui)) {
    let p = theme::palette(ui.ctx());
    theme::card_frame(p)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Boutons et listes restent visibles sur le fond de la carte.
            ui.visuals_mut().widgets.inactive.weak_bg_fill = p.hover;
            ui.spacing_mut().item_spacing.y = 4.0;
            iconset::heading(ui, ico, RichText::new(title).size(14.0).strong());
            add(ui);
        });
    ui.add_space(4.0);
}

/// Libellé (et aide facultative) à gauche, réglage à droite.
pub fn row(ui: &mut Ui, title: &str, help: &str, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), ROW),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.set_min_height(ROW);
            add(ui);
            let layout = if help.is_empty() {
                Layout::left_to_right(Align::Center)
            } else {
                Layout::top_down(Align::LEFT)
            };
            ui.with_layout(layout, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.spacing_mut().interact_size.y = 16.0;
                ui.add(egui::Label::new(title).truncate());
                if !help.is_empty() {
                    hint(ui, help);
                }
            });
        },
    );
}

/// Réglage oui/non : toute la ligne est cliquable, Espace l'inverse au clavier.
pub fn switch(ui: &mut Ui, value: &mut bool, title: &str, help: &str) -> Response {
    let p = theme::palette(ui.ctx());
    let width = ui.available_width();
    let text_width = (width - 62.0).max(60.0);
    let layout = |ui: &Ui, text: &str, size: f32, color: Color32| {
        ui.fonts(|fonts| {
            fonts.layout(
                text.to_owned(),
                egui::FontId::proportional(size),
                color,
                text_width,
            )
        })
    };
    let title_galley = layout(ui, title, 13.0, p.text_primary);
    let help_galley = (!help.is_empty()).then(|| layout(ui, help, 12.0, p.text_secondary));
    let text_height = title_galley.size().y
        + help_galley
            .as_ref()
            .map_or(0.0, |galley| galley.size().y + 2.0);
    let (rect, mut response) = ui.allocate_exact_size(
        Vec2::new(width, ROW.max(text_height + 12.0)),
        Sense::click(),
    );
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *value, title));
    if ui.is_rect_visible(rect) {
        let area = rect.expand2(Vec2::new(6.0, 0.0));
        if response.hovered() {
            ui.painter().rect_filled(area, 8.0, p.hover);
        }
        focus_ring(ui, &response, area, 8.0);
        let mut at = egui::pos2(rect.left(), rect.center().y - text_height * 0.5);
        let next = title_galley.size().y + 2.0;
        ui.painter().galley(at, title_galley, p.text_primary);
        if let Some(galley) = help_galley {
            at.y += next;
            ui.painter().galley(at, galley, p.text_secondary);
        }
        let knob = Rect::from_center_size(
            egui::pos2(rect.right() - 21.0, rect.center().y),
            Vec2::new(40.0, 22.0),
        );
        theme::paint_toggle(ui, knob, &response, *value);
    }
    response
}

/// Entrée de la navigation à gauche des réglages.
pub fn nav(ui: &mut Ui, selected: bool, ico: Ico, text: &str) -> bool {
    let p = theme::palette(ui.ctx());
    let (rect, response) = theme::list_row(ui, 34.0, selected, Sense::click());
    focus_ring(ui, &response, rect, 8.0);
    iconset::paint(
        ui.painter(),
        rect.left_center() + Vec2::new(19.0, 0.0),
        17.0,
        ico,
        ico.family(),
        if selected || response.hovered() {
            1.0
        } else {
            0.75
        },
        15,
    );
    let color = if selected { p.ink } else { p.text_secondary };
    ui.painter().text(
        rect.left_center() + Vec2::new(37.0, 0.0),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(13.0),
        color,
    );
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, text));
    response.clicked()
}

/// Titre d'un groupe dans un menu.
pub fn menu_title(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 18.0;
        ui.add_space(8.0);
        theme::overline(ui, text);
    });
}

fn menu_row(ui: &mut Ui, ico: Ico, text: &str, color: Color32) -> Response {
    let p = theme::palette(ui.ctx());
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), egui::FontId::proportional(13.0), color);
    let width = ui.available_width().max(galley.size().x + 50.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 6.0, p.hover);
    }
    focus_ring(ui, &response, rect, 6.0);
    let family = if color == p.danger {
        Family::Danger
    } else {
        ico.family()
    };
    iconset::paint(
        ui.painter(),
        rect.left_center() + Vec2::new(18.0, 0.0),
        16.0,
        ico,
        family,
        1.0,
        15,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 36.0, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), text));
    response
}

/// Entrée de menu : icône et texte alignés sur toute la largeur. Un clic ferme le menu.
pub fn menu_item(ui: &mut Ui, ico: Ico, text: &str) -> bool {
    menu_item_enabled(ui, true, ico, text)
}
/// Entrée de menu avec une précision au survol.
pub fn menu_item_hint(ui: &mut Ui, ico: Ico, text: &str, help: &str) -> bool {
    let color = theme::palette(ui.ctx()).text_primary;
    let clicked = menu_row(ui, ico, text, color).on_hover_text(help).clicked();
    if clicked {
        ui.close_menu();
    }
    clicked
}
pub fn menu_item_enabled(ui: &mut Ui, enabled: bool, ico: Ico, text: &str) -> bool {
    let color = theme::palette(ui.ctx()).text_primary;
    let clicked = ui
        .add_enabled_ui(enabled, |ui| menu_row(ui, ico, text, color))
        .inner
        .clicked();
    if clicked {
        ui.close_menu();
    }
    clicked
}
/// Entrée de menu qui efface quelque chose, en rouge et toujours en dernier.
pub fn menu_danger(ui: &mut Ui, enabled: bool, ico: Ico, text: &str) -> bool {
    let color = theme::palette(ui.ctx()).danger;
    let clicked = ui
        .add_enabled_ui(enabled, |ui| menu_row(ui, ico, text, color))
        .inner
        .clicked();
    if clicked {
        ui.close_menu();
    }
    clicked
}
