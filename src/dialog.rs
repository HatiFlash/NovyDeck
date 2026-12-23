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
const HEADER: f32 = 32.0;

/// Fenêtre intégrée : centrée, ni déplaçable ni repliable, avec le reste de l'application assombri.
#[must_use]
pub struct Dialog<'a> {
    window: egui::Window<'a>,
    title: WidgetText,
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
            open: None,
            vscroll: false,
            backdrop: true,
        }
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
        let frame = egui::Frame::window(&ctx.style()).inner_margin(egui::Margin {
            left: 20,
            right: 20,
            top: 14,
            bottom: 18,
        });
        let closable = open.is_some();
        let mut close = false;
        let shown = window.frame(frame).show(ctx, |ui| {
            let p = theme::palette(ui.ctx());
            // Cases à cocher et curseurs visibles sur le fond des fenêtres.
            ui.visuals_mut().widgets.inactive.bg_fill = p.border_strong;
            ui.visuals_mut().slider_trailing_fill = true;
            let galley = title.color(p.ink).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                theme::strong(18.0),
            );
            let width = galley.size().x + if closable { 44.0 } else { 0.0 };
            let (header, _) = ui.allocate_exact_size(Vec2::new(width, HEADER), Sense::hover());
            ui.painter().galley(
                egui::pos2(header.left(), header.center().y - galley.size().y * 0.5),
                galley,
                p.ink,
            );
            ui.add_space(4.0);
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
                        egui::pos2(right - HEADER + 4.0, header.top()),
                        Vec2::splat(HEADER),
                    ),
                );
            }
            result
        });
        if let Some(shown) = &shown {
            let layer = shown.response.layer_id;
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
                .rect_filled(rect, 0.0, Color32::from_black_alpha(105));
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
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 8.0, p.hover);
    }
    focus_ring(ui, &response, rect, 8.0);
    let (c, r) = (rect.center(), 5.0);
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
    ui.add(egui::Label::new(RichText::new(text).color(color)).wrap());
    ui.add_space(6.0);
}

/// Petite aide sous un réglage.
pub fn hint(ui: &mut Ui, text: &str) {
    let color = theme::palette(ui.ctx()).text_secondary;
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap());
}

/// Boutons en bas à droite ; ajouter l'action principale en premier.
pub fn footer(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.add_space(10.0);
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 34.0),
        Layout::right_to_left(Align::Center),
        add,
    );
}

/// Bouton d'une action qui supprime quelque chose.
pub fn destructive(ui: &mut Ui, text: &str) -> Response {
    let ink = if theme::palette(ui.ctx()).danger.r() > 230 {
        Color32::from_rgb(40, 8, 14)
    } else {
        Color32::WHITE
    };
    ui.add(theme::danger_button(RichText::new(text).color(ink).strong()).corner_radius(6))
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
