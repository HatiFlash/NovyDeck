use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Destination {
    Key,
    State(bool),
    Audio { path: Vec<usize>, state: usize },
}
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Target {
    pub profile: usize,
    pub page: String,
    pub key: usize,
    pub destination: Destination,
}
impl Target {
    fn binding<'a>(&self, c: &'a Config) -> Result<&'a Key, String> {
        c.profiles
            .get(self.profile)
            .and_then(|p| p.keys_at(&self.page))
            .and_then(|keys| keys.get(self.key))
            .ok_or_else(|| crate::i18n::tr("La touche n’existe plus. Rouvre la galerie.").into())
    }
    pub(super) fn image<'a>(&self, c: &'a Config) -> Result<&'a str, String> {
        let key = self.binding(c)?;
        match &self.destination {
            Destination::Key => Ok(&key.image),
            Destination::State(active) => Ok(key
                .state_display
                .as_ref()
                .and_then(|s| (if *active { &s.on.image } else { &s.off.image }).as_deref())
                .unwrap_or("")),
            Destination::Audio { path, state } => match step_at(&key.steps, path) {
                Some(Step::AudioSwitch {
                    first_icon,
                    second_icon,
                    third_icon,
                    ..
                }) => Ok(match *state {
                    0 => first_icon,
                    1 => second_icon,
                    _ => third_icon,
                }),
                _ => Err(crate::i18n::tr(
                    "Le bloc audio a changé. Rouvre la galerie depuis ce bloc.",
                )
                .into()),
            },
        }
    }
    pub(super) fn label(&self, c: &Config) -> String {
        let base = crate::i18n::trf("Touche {key}", &[("key", &format!("{:02}", self.key + 1))]);
        match &self.destination {
            Destination::Key => base,
            Destination::State(active)
                if self
                    .binding(c)
                    .ok()
                    .and_then(|k| k.state_display.as_ref())
                    .is_some_and(|s| s.toggle) =>
            {
                let state = if *active {
                    crate::i18n::tr("Activé")
                } else {
                    crate::i18n::tr("Désactivé")
                };
                crate::i18n::trf("{base} · {label}", &[("base", &base), ("label", &state)])
            }
            Destination::State(true) => {
                crate::i18n::trf("{base} · Quand c'est vrai", &[("base", &base)])
            }
            Destination::State(false) => crate::i18n::trf("{base} · Sinon", &[("base", &base)]),
            Destination::Audio { path, state } => {
                let label = self
                    .binding(c)
                    .ok()
                    .and_then(|k| step_at(&k.steps, path))
                    .and_then(|s| {
                        if let Step::AudioSwitch {
                            first_label,
                            second_label,
                            third_label,
                            ..
                        } = s
                        {
                            Some(match *state {
                                0 => first_label.as_str(),
                                1 => second_label.as_str(),
                                _ => third_label.as_str(),
                            })
                        } else {
                            None
                        }
                    })
                    .unwrap_or("");
                let state_label = if label.is_empty() {
                    if *state == 0 {
                        crate::i18n::tr("État 1")
                    } else if *state == 1 {
                        crate::i18n::tr("État 2")
                    } else {
                        crate::i18n::tr("État 3")
                    }
                } else {
                    label
                };
                crate::i18n::trf(
                    "{base} · {label}",
                    &[("base", &base), ("label", &state_label)],
                )
            }
        }
    }
    pub(super) fn assign(&self, c: &mut Config, image: String) -> Result<(), String> {
        let key = c
            .profiles
            .get_mut(self.profile)
            .and_then(|p| p.keys_at_mut(&self.page))
            .and_then(|keys| keys.get_mut(self.key))
            .ok_or(crate::i18n::tr(
                "La touche n’existe plus. Rouvre la galerie.",
            ))?;
        match &self.destination {
            Destination::Key => key.image = image,
            Destination::State(active) => {
                let display = key
                    .state_display
                    .as_mut()
                    .ok_or(crate::i18n::tr("Affichage selon l'état désactivé"))?;
                (if *active {
                    &mut display.on
                } else {
                    &mut display.off
                })
                .image = Some(image);
            }
            Destination::Audio { path, state } => match extras::step_mut(&mut key.steps, path) {
                Some(Step::AudioSwitch {
                    first_icon,
                    second_icon,
                    third_icon,
                    ..
                }) => {
                    *match *state {
                        0 => first_icon,
                        1 => second_icon,
                        _ => third_icon,
                    } = image;
                }
                _ => {
                    return Err(crate::i18n::tr(
                        "Le bloc audio a changé. Rouvre la galerie depuis ce bloc.",
                    )
                    .into())
                }
            },
        }
        Ok(())
    }
}
fn step_at<'a>(steps: &'a [Step], path: &[usize]) -> Option<&'a Step> {
    let step = steps.get(*path.first()?)?;
    if path.len() == 1 {
        return Some(step);
    }
    let branch = *path.get(1)?;
    let children = match step {
        Step::Repeat { steps, .. } if branch == 0 => steps,
        Step::IfWindow {
            then_steps,
            else_steps,
            ..
        }
        | Step::IfVariable {
            then_steps,
            else_steps,
            ..
        } => {
            if branch == 0 {
                then_steps
            } else {
                else_steps
            }
        }
        _ => return None,
    };
    step_at(children, &path[2..])
}
pub(super) fn texture(ctx: &egui::Context, path: &str) -> Option<egui::TextureHandle> {
    if path.is_empty() {
        return None;
    }
    let resolved = match crate::audio::builtin_kind(path) {
        Some(kind) => Some(crate::key_icons::audio_symbol(kind)?),
        None => crate::base_icons::image_path(path, crate::base_icons::style()),
    };
    let source = resolved
        .as_ref()
        .and_then(|path| path.to_str())
        .unwrap_or(path);
    let id = egui::Id::new(("icon-preview", source));
    if let Some(cached) = ctx.data_mut(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) {
        return cached;
    }
    let loaded = (|| {
        if std::fs::metadata(source).ok()?.len() > 8_000_000 {
            return None;
        }
        let bytes = std::fs::read(source).ok()?;
        let image = crate::assets::decode_image(&bytes, 64).ok()?.into_rgba8();
        Some(ctx.load_texture(
            source,
            egui::ColorImage::from_rgba_unmultiplied(
                [image.width() as usize, image.height() as usize],
                &image,
            ),
            egui::TextureOptions::LINEAR,
        ))
    })();
    ctx.data_mut(|d| d.insert_temp(id, loaded.clone()));
    loaded
}
/// L'icône que recevra la touche, sur le même fond sombre qu'à l'écran du deck.
/// `false` si rien n'a pu être dessiné : l'appelant garde alors son icône d'interface.
/// Exemple fixe d'un widget dans une liste ; la valeur en direct reste sur la touche.
fn paint_widget(ui: &egui::Ui, rect: egui::Rect, widget: &str) {
    let id = egui::Id::new(("widget-artwork", widget, crate::i18n::current()));
    let cached = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(id));
    let texture = cached.unwrap_or_else(|| {
        let face = crate::key_render::widget_sample(widget, 96);
        let image = egui::ColorImage::from_rgb([96, 96], face.as_raw());
        let loaded = ui
            .ctx()
            .load_texture(widget, image, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, loaded.clone()));
        loaded
    });
    theme::rounded_image(ui.painter(), texture.id(), rect, 7.0);
}
pub(super) fn paint_key_artwork(ui: &egui::Ui, rect: egui::Rect, key: &Key) -> bool {
    // Une ligne hors de la partie visible d'une liste ne charge ni ne dessine rien.
    if !ui.is_rect_visible(rect) {
        return true;
    }
    if let Some(widget) = crate::widgets::of(key) {
        paint_widget(ui, rect, widget);
        return true;
    }
    let style = crate::base_icons::style();
    let animated = crate::key_icons::animated_default(key)
        .and_then(|icon| icon.path(icon.rest(key.runtime_animated_on)));
    let Some(source) = animated.or_else(|| {
        crate::key_icons::logical_for_key(key)
            .and_then(|logical| crate::base_icons::path(logical, style))
    }) else {
        return false;
    };
    let id = egui::Id::new(("key-artwork", &source));
    let cached = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Option<egui::TextureHandle>>(id));
    let texture = cached.unwrap_or_else(|| {
        let loaded = std::fs::read(&source)
            .ok()
            .and_then(|bytes| crate::assets::decode_image(&bytes, 96).ok())
            .map(|image| {
                let image = crate::base_icons::cut_out(image.into_rgba8(), style);
                let size = [image.width() as usize, image.height() as usize];
                ui.ctx().load_texture(
                    source.to_string_lossy(),
                    egui::ColorImage::from_rgba_unmultiplied(size, &image),
                    egui::TextureOptions::LINEAR,
                )
            });
        ui.ctx().data_mut(|d| d.insert_temp(id, loaded.clone()));
        loaded
    });
    let Some(texture) = texture else {
        return false;
    };
    if style != crate::model::IconStyle::Ios {
        ui.painter()
            .rect_filled(rect, 7.0, Color32::from_rgb(35, 43, 60));
    }
    ui.painter().image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    true
}
pub(super) fn selection_border(ui: &egui::Ui, rect: egui::Rect, selected: bool, hovered: bool) {
    if selected {
        ui.painter()
            .rect_filled(rect.expand(2.0), 9.0, accent().gamma_multiply(0.13));
        ui.painter().rect_stroke(
            rect.expand(2.0),
            9.0,
            egui::Stroke::new(2.0_f32, accent()),
            egui::StrokeKind::Inside,
        );
        let c = rect.right_top() + Vec2::new(-9.0, 9.0);
        ui.painter().circle_filled(c, 8.0, accent());
        let stroke = egui::Stroke::new(1.8_f32, Color32::WHITE);
        ui.painter()
            .line_segment([c + Vec2::new(-4.0, 0.0), c + Vec2::new(-1.0, 3.0)], stroke);
        ui.painter()
            .line_segment([c + Vec2::new(-1.0, 3.0), c + Vec2::new(4.0, -3.0)], stroke);
    } else if hovered {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            9.0,
            egui::Stroke::new(1.0_f32, theme::palette(ui.ctx()).muted),
            egui::StrokeKind::Inside,
        );
    }
}
impl App {
    pub(super) fn open_icon_gallery(&mut self, audio: Option<(Vec<usize>, usize)>) {
        let audio = audio.or_else(|| {
            single_audio_path(&self.config.keys()[self.selected].steps).map(|path| {
                let state = match step_at(&self.config.keys()[self.selected].steps, &path) {
                    Some(Step::AudioSwitch { second, input, .. })
                        if second
                            == if *input {
                                &self.audio.input
                            } else {
                                &self.audio.output
                            } =>
                    {
                        1
                    }
                    _ => 0,
                };
                (path, state)
            })
        });
        let target = Target {
            profile: self.config.active,
            page: self.config.page.clone(),
            key: self.selected,
            destination: audio
                .map(|(path, state)| Destination::Audio { path, state })
                .unwrap_or(Destination::Key),
        };
        self.icon_selected = target
            .image(&self.config)
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        self.icon_notice = String::new();
        self.icon_target = Some(target);
        self.asset_tab = 0;
        self.reload_icons();
        self.show_assets = true;
    }
    pub(super) fn open_state_icon_gallery(&mut self, active: bool) {
        self.open_icon_gallery(None);
        let target = Target {
            profile: self.config.active,
            page: self.config.page.clone(),
            key: self.selected,
            destination: Destination::State(active),
        };
        self.icon_selected = target
            .image(&self.config)
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        self.icon_target = Some(target);
    }
    pub(super) fn retarget_gallery(&mut self) {
        if !self.show_assets {
            return;
        }
        if let Some(target) = &self.icon_target {
            if target.profile == self.config.active
                && target.page == self.config.page
                && target.key == self.selected
            {
                return;
            }
        }
        // Retargeting must not introduce a new category row while a tile is being clicked.
        let icons = self.available_icons.clone();
        let animated_icons = self.animated_icons.clone();
        self.open_icon_gallery(None);
        self.available_icons = icons;
        self.animated_icons = animated_icons;
    }
    pub(super) fn asset_browser(&mut self, ctx: &egui::Context) {
        if !self.show_assets {
            return;
        }
        if self.icon_target.is_none() {
            self.open_icon_gallery(None);
        }
        self.retarget_gallery();
        let target = self.icon_target.clone().unwrap();
        let title = target.label(&self.config);
        let selected = self.icon_selected.clone();
        let mut choose = None;
        let mut done = false;
        let mut open = true;
        let mut import = false;
        let mut import_icon = false;
        let mut folder = false;
        let mut rescan = false;
        let mut marketplace = false;
        let mut switch_target = None;
        crate::theme::fixed_window(crate::i18n::tr("Icônes et extensions")).icon(crate::iconset::Ico::Album).resizable(true).backdrop(false).open(&mut open).default_width(780.0).default_height(610.0).show(ctx,|ui|{
            ui.horizontal(|ui|{if iconset::tab(ui,self.asset_tab==0,Ico::Picture,crate::i18n::tr("Icônes")).clicked(){self.asset_tab=0;}if iconset::tab(ui,self.asset_tab==1,Ico::Plugin,crate::i18n::tr("Plugins installés")).clicked(){self.asset_tab=1;}ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{if ui.button(crate::i18n::tr("Terminé")).clicked(){done=true;}if ui.button(crate::i18n::tr("Marketplace Elgato ↗")).clicked(){marketplace=true;}});});
            if self.asset_tab==0{
                ui.label(RichText::new(crate::i18n::trf("Choisir une icône · {title}", &[("title", &title)])).strong());
                if let Destination::Audio{path,state}=&target.destination{
                    if let Ok(key)=target.binding(&self.config){if let Some(Step::AudioSwitch{first_label,second_label,..})=step_at(&key.steps,path){
                        ui.horizontal(|ui|{for(i,label)in [first_label,second_label].into_iter().enumerate(){if ui.selectable_label(*state==i,crate::i18n::trf("État {state} · {label}", &[("state", &(i+1)), ("label", &label)])).clicked(){let mut next=target.clone();next.destination=Destination::Audio{path:path.clone(),state:i};switch_target=Some(next);}}});
                    }}
                    ui.horizontal(|ui|{for(id,label,kind)in crate::audio::BUILTIN_ICONS{
                        let(r,response)=ui.allocate_exact_size(Vec2::new(96.0,65.0),egui::Sense::click());let art=egui::Rect::from_center_size(r.center_top()+Vec2::new(0.0,24.0),Vec2::splat(44.0));
                        match texture(ctx,id){Some(t)=>theme::rounded_image(ui.painter(),t.id(),art,9.0),None=>theme::symbol(ui.painter(),art.center(),27.0,*kind,accent())}ui.painter().text(r.center_bottom()-Vec2::new(0.0,3.0),egui::Align2::CENTER_BOTTOM,*label,egui::FontId::proportional(12.0),theme::palette(ctx).ink);
                        selection_border(ui,r,selected.as_deref()==Some(std::path::Path::new(id)),response.hovered());if response.clicked(){choose=Some((id.to_string(),label.to_string()));}
                    }});
                }
                ui.horizontal_wrapped(|ui|{if ui.add(theme::primary(RichText::new(crate::i18n::tr("Importer une icône…")).color(Color32::WHITE))).on_hover_text(crate::i18n::tr("Image, GIF ou vidéo depuis ton PC, appliquée à cette touche")).clicked(){import_icon=true;}if ui.button(crate::i18n::tr("Importer un pack…")).clicked(){import=true;}if ui.button(crate::i18n::tr("Parcourir un dossier…")).clicked(){folder=true;}if ui.button(crate::i18n::tr("Actualiser")).clicked(){rescan=true;}ui.label(crate::i18n::trf("{count} icônes", &[("count", &if self.animated_category {self.animated_icons.len()} else {self.available_icons.len()})]));});
                theme::search_field(ui, &mut self.icon_search, crate::i18n::tr("Rechercher un nom ou un pack…"));
                if !self.animated_icons.is_empty() {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(!self.animated_category, crate::i18n::tr("Packs locaux")).clicked() {
                            self.animated_category = false;
                            self.icon_pack.clear();
                        }
                        if ui.selectable_label(self.animated_category, crate::i18n::tr("Icônes animées")).clicked() {
                            self.animated_category = true;
                            self.icon_pack.clear();
                        }
                    });
                }
                let mut packs = if self.animated_category {
                    self.animated_icons.iter().map(|i| i.lot.clone()).collect::<Vec<_>>()
                } else {
                    self.available_icons.iter().map(|i| i.pack.clone()).collect::<Vec<_>>()
                };
                packs.sort();packs.dedup();
                egui::ComboBox::from_id_salt("icon_pack").selected_text(if self.icon_pack.is_empty(){crate::i18n::tr("Tous les packs")}else{self.icon_pack.as_str()}).show_ui(ui,|ui|{ui.selectable_value(&mut self.icon_pack,String::new(),crate::i18n::tr("Tous les packs"));for name in packs{ui.selectable_value(&mut self.icon_pack,name.clone(),name);}});
                let query = self.icon_search.to_lowercase();
                let items: Vec<(crate::assets::Icon, PathBuf)> = if self.animated_category {
                    self.animated_icons.iter().filter(|i| (self.icon_pack.is_empty() || self.icon_pack == i.lot)
                        && format!("{} {} {}", i.lot, i.name, i.keywords).to_lowercase().contains(&query))
                        .map(|i| (crate::assets::Icon { pack: i.lot.clone(), name: i.name.clone(), path: i.path.clone() }, i.preview.clone())).collect()
                } else {
                    self.available_icons.iter().filter(|i| (self.icon_pack.is_empty() || self.icon_pack == i.pack)
                        && crate::assets::builtin_pack::matches_icon(i, &query))
                        .map(|i| (i.clone(), i.path.clone())).collect()
                };
                let columns=(((ui.available_width()-12.0)/104.0)as usize).max(1);let tile=Vec2::new((ui.available_width()-12.0-8.0*(columns-1) as f32)/columns as f32,112.0);let rows=items.len().div_ceil(columns);
                egui::ScrollArea::vertical().id_salt("icons04").max_height(330.0).show_rows(ui,tile.y,rows,|ui,range|{let p=theme::palette(ctx);for row in range{ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=8.0;for (icon,preview) in items.iter().skip(row*columns).take(columns){
                    let(r,response)=ui.allocate_exact_size(tile,egui::Sense::click());ui.painter().rect_filled(r,8.0,if response.hovered(){p.hover}else{p.sunken});let path=icon.path.to_string_lossy().into_owned();
                    if let Some(texture)=texture(ctx,&preview.to_string_lossy()){egui::Image::new((texture.id(),Vec2::splat(64.0))).corner_radius(10).paint_at(ui,egui::Rect::from_center_size(r.center_top()+Vec2::new(0.0,40.0),Vec2::splat(64.0)));}
                    // Nom, puis état (« ouvert », « éteint »…) sur une seconde ligne.
                    let (name,state)=icon.name.split_once(" · ").unwrap_or((icon.name.as_str(),""));
                    for (text,color,y) in [(name,p.ink,84.0),(state,p.muted,98.0)] {
                        if text.is_empty() {continue;}
                        let mut job=egui::text::LayoutJob::simple_singleline(text.to_owned(),egui::FontId::proportional(12.0),color);
                        job.wrap=egui::text::TextWrapping::truncate_at_width(tile.x-8.0);
                        let galley=ui.painter().layout_job(job);
                        ui.painter().galley(egui::pos2(r.center().x-galley.size().x/2.0,r.top()+y-7.0),galley,color);
                    }
                    if icon.path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("gif")) {
                        let badge=egui::Rect::from_min_size(r.left_top()+Vec2::new(4.0,4.0),Vec2::new(27.0,15.0));
                        ui.painter().rect_filled(badge,3.0,accent());
                        ui.painter().text(badge.center(),egui::Align2::CENTER_CENTER,"GIF",egui::FontId::proportional(10.0),Color32::WHITE);
                    }
                    selection_border(ui,r,selected.as_deref()==Some(icon.path.as_path()),response.hovered());
                    if response.clicked(){choose=Some((path,icon.name.clone()));}response.on_hover_text(format!("{}\n{}",icon.name,icon.pack));
                }});}});
                if self.icon_notice.is_empty(){ui.label(RichText::new(crate::i18n::tr("Un clic applique l’icône immédiatement. Le contour bleu et la coche indiquent la sélection.")).small());}else{ui.colored_label(GREEN,&self.icon_notice);}
                ui.label(RichText::new(crate::i18n::tr("Packs locaux FIFINE et Elgato · PNG, JPEG et SVG. Pour de nouveaux packs, utilise le Marketplace puis actualise ou importe le fichier.")).small());
            }else{
                ui.label(crate::i18n::tr("Inventaire local des plugins FIFINE et Elgato. Aucun plugin n’est lancé pendant l’analyse."));ui.colored_label(Color32::from_rgb(228,165,82),crate::i18n::tr("Les plugins tiers ne sont pas encore exécutables. L’import de profils convertit les actions prises en charge."));
                egui::ScrollArea::vertical().max_height(440.0).show(ui,|ui|{for p in &self.available_plugins{ui.group(|ui|{ui.label(RichText::new(&p.name).strong());ui.label(crate::i18n::trf("{count} actions · {id}", &[("count", &p.actions), ("id", &p.id)]));ui.label(RichText::new(p.path.to_string_lossy()).small());});}});
            }
        });
        self.show_assets = open && !done;
        if let Some(target) = switch_target {
            self.icon_selected = target
                .image(&self.config)
                .ok()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            self.icon_target = Some(target);
            self.icon_notice.clear();
        }
        if let Some((path, name)) = choose {
            if let Err(e) = self.choose_icon(&path, &name) {
                self.fail(e);
            }
            ctx.request_repaint();
        }
        if marketplace {
            let _ = std::process::Command::new("explorer.exe")
                .arg("https://marketplace.elgato.com/stream-deck")
                .spawn();
        }
        if rescan {
            self.reload_icons();
        }
        if folder {
            let tx = self.dialog_tx.clone();
            let assets = self.path.parent().unwrap().join("assets");
            std::thread::spawn(move || {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    let icons = crate::assets::scan(&[path, assets]);
                    let _ = tx.send(Some(
                        Box::new(move |app: &mut App| app.available_icons = icons) as DialogEffect,
                    ));
                }
            });
        }
        if import_icon {
            let tx = self.dialog_tx.clone();
            let assets = self.path.parent().unwrap().join("assets/mes-icones");
            let size = self.config.image_size;
            let target = target.clone();
            std::thread::spawn(move || {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        crate::i18n::tr("Images et vidéos"),
                        &[
                            "png", "jpg", "jpeg", "webp", "bmp", "ico", "svg", "gif", "mp4",
                            "webm", "mov", "mkv", "avi",
                        ],
                    )
                    .pick_file()
                else {
                    return;
                };
                let svg = path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
                if matches!(target.destination, Destination::Key) && !svg {
                    // Touche entière : passer par l'éditeur de recadrage (aperçu avant validation).
                    let _ = tx.send(Some(Box::new(move |app: &mut App| {
                        app.show_assets = false;
                        app.open_crop_editor(
                            target.profile,
                            target.page.clone(),
                            target.key,
                            path,
                            size,
                        );
                    }) as DialogEffect));
                    return;
                }
                let imported: Result<PathBuf, String> = if crate::assets::is_video(&path) {
                    crate::assets::import_video(&path, &assets, size).map_err(|e| e.to_string())
                } else {
                    Ok(path)
                };
                let _ = tx.send(Some(Box::new(move |app: &mut App| {
                    let result = imported.and_then(|p| app.import_icon_from(&target, &p));
                    if let Err(e) = result {
                        app.fail(crate::i18n::trf(
                            "Import impossible : {error}",
                            &[("error", &e)],
                        ));
                    }
                }) as DialogEffect));
            });
        }
        if import {
            let tx = self.dialog_tx.clone();
            let assets = self.path.parent().unwrap().join("assets/mes-icones");
            let size = self.config.image_size;
            std::thread::spawn(move || {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        crate::i18n::tr("Images, vidéos et packs"),
                        &[
                            "png",
                            "jpg",
                            "jpeg",
                            "svg",
                            "gif",
                            "mp4",
                            "webm",
                            "mov",
                            "mkv",
                            "avi",
                            "zip",
                            "streamDeckIconPack",
                            "sdIconPack",
                        ],
                    )
                    .pick_file()
                else {
                    return;
                };
                let video = crate::assets::is_video(&path);
                if video {
                    let _ = tx.send(Some(Box::new(|app: &mut App| {
                        app.log(crate::i18n::tr("Conversion de la vidéo…").into())
                    }) as DialogEffect));
                }
                let result: Result<String, String> = if video {
                    crate::assets::import_video(&path, &assets, size)
                        .map(|_| crate::i18n::tr("Vidéo convertie en GIF animé.").into())
                        .map_err(|e| e.to_string())
                } else if path.extension().is_some_and(|e| {
                    ["zip", "streamDeckIconPack", "sdIconPack"]
                        .iter()
                        .any(|x| e.eq_ignore_ascii_case(x))
                }) {
                    crate::assets::import_pack(&path, &assets)
                        .map(|(count, skipped)| {
                            crate::i18n::trf(
                                "{count} icônes importées - {skipped} images non prises en charge.",
                                &[("count", &count), ("skipped", &skipped)],
                            )
                        })
                        .map_err(|e| e.to_string())
                } else {
                    std::fs::read(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| {
                            crate::assets::import_image(
                                &bytes,
                                &assets,
                                path.file_stem().and_then(|s| s.to_str()).unwrap_or("icone"),
                            )
                            .map(|_| crate::i18n::tr("Icône importée.").into())
                            .map_err(|e| e.to_string())
                        })
                };
                let icons = if result.is_ok() {
                    Some(crate::assets::scan(&[assets]))
                } else {
                    None
                };
                let _ = tx.send(Some(Box::new(move |app: &mut App| match result {
                    Ok(message) => {
                        if let Some(icons) = icons {
                            app.available_icons = icons;
                        }
                        app.log(message);
                    }
                    Err(e) => app.fail(crate::i18n::trf(
                        "Import impossible : {error}",
                        &[("error", &e)],
                    )),
                }) as DialogEffect));
            });
        }
    }
    /// Copie une image de l'utilisateur dans assets/mes-icones (sans écraser) et l'applique
    /// à la cible de la galerie. Les GIF déjà convertis depuis une vidéo sont repris tels quels.
    pub(super) fn import_icon_from(
        &mut self,
        target: &Target,
        source: &std::path::Path,
    ) -> Result<PathBuf, String> {
        target.image(&self.config)?;
        let assets = self.path.parent().unwrap().join("assets/mes-icones");
        let name = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("icone")
            .to_owned();
        let stored = if source.starts_with(&assets) {
            source.to_path_buf()
        } else {
            let bytes = std::fs::read(source).map_err(|e| e.to_string())?;
            crate::assets::import_image(&bytes, &assets, &name).map_err(|e| e.to_string())?
        };
        target.assign(&mut self.config, stored.to_string_lossy().into_owned())?;
        self.icon_selected = Some(stored.clone());
        self.edited();
        self.reload_icons();
        self.icon_notice = crate::i18n::trf(
            "Icône « {name} » importée et appliquée · {target}",
            &[("name", &name), ("target", &target.label(&self.config))],
        );
        self.log(self.icon_notice.clone());
        Ok(stored)
    }
    pub(super) fn choose_icon(&mut self, path: &str, name: &str) -> Result<(), String> {
        let target = self
            .icon_target
            .clone()
            .ok_or(crate::i18n::tr("Sélectionne d’abord une touche."))?;
        // Check the destination before copying. No assignment can silently target another key.
        target.image(&self.config)?;
        let assigned = if path.starts_with(&crate::base_icons::root().to_string_lossy().to_string())
            && crate::base_icons::canonical(name).is_some()
        {
            format!("base:{}", crate::base_icons::canonical(name).unwrap())
        } else if crate::audio::builtin_kind(path).is_some() {
            if matches!(target.destination, Destination::Key) {
                return Err(crate::i18n::tr(
                    "Les icônes d’état se choisissent depuis le bloc audio.",
                )
                .into());
            }
            path.into()
        } else {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            crate::assets::import_image(
                &bytes,
                &self.path.parent().unwrap().join("assets/mes-icones"),
                name,
            )
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .into_owned()
        };
        target.assign(&mut self.config, assigned)?;
        self.icon_selected = Some(PathBuf::from(path));
        self.edited();
        self.icon_notice = crate::i18n::trf(
            "Icône « {name} » appliquée · {target}",
            &[("name", &name), ("target", &target.label(&self.config))],
        );
        self.log(self.icon_notice.clone());
        Ok(())
    }
}
fn single_audio_path(steps: &[Step]) -> Option<Vec<usize>> {
    fn collect(steps: &[Step], parent: &[usize], paths: &mut Vec<Vec<usize>>) {
        for (i, s) in steps.iter().enumerate() {
            let mut path = parent.to_vec();
            path.push(i);
            match s {
                Step::AudioSwitch { .. } => paths.push(path),
                Step::Repeat { steps, .. } => {
                    path.push(0);
                    collect(steps, &path, paths);
                }
                Step::IfWindow {
                    then_steps,
                    else_steps,
                    ..
                }
                | Step::IfVariable {
                    then_steps,
                    else_steps,
                    ..
                } => {
                    let mut branch = path.clone();
                    branch.push(0);
                    collect(then_steps, &branch, paths);
                    path.push(1);
                    collect(else_steps, &path, paths);
                }
                _ => {}
            }
        }
    }
    let mut found = vec![];
    collect(steps, &[], &mut found);
    if found.len() == 1 {
        found.pop()
    } else {
        None
    }
}

/// Texture de ce que montre la touche dans cet état : image choisie, ou dessin animé au repos.
fn state_texture(ctx: &egui::Context, shown: &Key) -> Option<egui::TextureHandle> {
    if !shown.image.is_empty() {
        return texture(ctx, &shown.image);
    }
    let path = crate::key_icons::audio_symbol(shown.display_kind?)?;
    texture(ctx, path.to_str()?)
}

/// Dessin d'un état sur un fond de touche ; un clic ouvre la galerie.
fn state_face(ui: &mut egui::Ui, side: f32, shown: &Key, on: bool) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (r, response) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::click());
    ui.painter()
        .rect_filled(r, side * 0.2, Color32::from_gray(8));
    if let Some(texture) = state_texture(ui.ctx(), shown) {
        theme::rounded_image(ui.painter(), texture.id(), r.shrink(1.0), side * 0.18);
    }
    let stroke = if on || response.hovered() {
        egui::Stroke::new(2.0_f32, accent())
    } else {
        egui::Stroke::new(1.0_f32, p.border)
    };
    ui.painter()
        .rect_stroke(r, side * 0.2, stroke, egui::StrokeKind::Inside);
    response.on_hover_text(crate::i18n::tr("Choisir l’icône de cet état"))
}

fn device_name<'a>(audio: &'a crate::audio::Snapshot, id: &'a str, input: bool) -> &'a str {
    if id.is_empty() {
        return crate::i18n::tr("Choisir le périphérique…");
    }
    audio
        .devices
        .iter()
        .chain(&audio.known_devices)
        .find(|d| d.input == input && d.id == id)
        .map_or(id, |d| d.name.as_str())
}

fn device_choice(
    ui: &mut egui::Ui,
    id: &mut String,
    input: bool,
    audio: &crate::audio::Snapshot,
    width: f32,
) -> bool {
    let mut changed = false;
    let connected = audio.devices.iter().filter(|d| d.input == input);
    egui::ComboBox::from_id_salt("endpoint")
        .width(width)
        .truncate()
        .selected_text(device_name(audio, id, input))
        .show_ui(ui, |ui| {
            if !id.is_empty() && !connected.clone().any(|d| d.id == *id) {
                ui.label(crate::i18n::tr("Non connecté"));
            }
            for d in connected {
                changed |= ui.selectable_value(id, d.id.clone(), &d.name).changed();
            }
            for d in audio.known_devices.iter().filter(|d| d.input == input) {
                let name = format!("{} · {}", d.name, crate::i18n::tr("Non connecté"));
                changed |= ui.selectable_value(id, d.id.clone(), name).changed();
            }
        });
    changed
}

/// Appareils d'une bascule audio, un par ligne : dessin, nom et périphérique.
pub(super) fn audio_devices(
    ui: &mut egui::Ui,
    step: &mut Step,
    audio: &crate::audio::Snapshot,
    pick: &mut Option<usize>,
) -> bool {
    let original = step.clone();
    let Step::AudioSwitch {
        first,
        second,
        input,
        first_label,
        second_label,
        third,
        third_label,
        third_icon,
        ..
    } = step
    else {
        return false;
    };
    let mut changed = false;
    let has_third = !third.is_empty() || !third_label.is_empty();
    // Lignes resserrées : trois appareils tiennent sans défiler dans le panneau de la touche.
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.horizontal_wrapped(|ui| {
        for (value, label) in [
            (false, crate::i18n::tr("Sortie")),
            (true, crate::i18n::tr("Micro / entrée")),
        ] {
            if theme::segmented(ui, *input == value, label).clicked() && *input != value {
                *input = value;
                changed = true;
            }
        }
        if !has_third
            && ui
                .add(theme::ghost_button(crate::i18n::tr(
                    "Ajouter des écouteurs",
                )))
                .on_hover_text(crate::i18n::tr(
                    "Un troisième appareil : chaque appui passe au suivant.",
                ))
                .clicked()
        {
            *third_label = "Écouteurs".into();
            changed = true;
        }
    });
    ui.add_space(2.0);
    let active = if *input { &audio.input } else { &audio.output };
    let narrow = ui.available_width() < 380.0;
    let mut removed = false;
    for (state, id, label) in [
        (0, &mut *first, &mut *first_label),
        (1, &mut *second, &mut *second_label),
        (2, &mut *third, &mut *third_label),
    ]
    .into_iter()
    .take(if has_third { 3 } else { 2 })
    {
        ui.push_id(("audio_device", state), |ui| {
            ui.horizontal(|ui| {
                let on = !id.is_empty() && active == id;
                let shown = crate::audio::state_preview(&original, None, audio, state);
                if state_face(ui, 34.0, &shown, on).clicked() {
                    *pick = Some(state);
                }
                let close = if state == 2 { 34.0 } else { 0.0 };
                let mut fields = |ui: &mut egui::Ui, name: f32, device: f32| {
                    let edit = egui::TextEdit::singleline(label)
                        .desired_width(name)
                        .hint_text(crate::i18n::tr("Nom"));
                    changed |= ui.add(edit).changed();
                    changed |= device_choice(ui, id, *input, audio, device);
                };
                let room = ui.available_width() - close;
                if narrow {
                    ui.vertical(|ui| fields(ui, room - 12.0, room - 12.0));
                } else {
                    fields(ui, 120.0, (room - 160.0).min(420.0));
                }
                if state == 2 {
                    removed = ui
                        .add(theme::ghost_button("×"))
                        .on_hover_text(crate::i18n::tr("Retirer les écouteurs"))
                        .clicked();
                }
            });
        });
    }
    if removed {
        third.clear();
        third_label.clear();
        third_icon.clear();
        changed = true;
    }
    if !audio.error.is_empty() {
        ui.colored_label(Color32::LIGHT_RED, &audio.error);
    }
    changed
}

/// Icônes d'une bascule audio, une carte par appareil. L'icône animée est automatique ; elle peut
/// être changée d'après le type d'appareil, la galerie ou un fichier.
pub(super) fn audio_faces(
    ui: &mut egui::Ui,
    step: &mut Step,
    icon: &mut Option<crate::model::AudioIcon>,
    audio: &crate::audio::Snapshot,
    pick: &mut Option<usize>,
    tx: &Sender<Option<DialogEffect>>,
    target: &StepTarget,
) -> bool {
    let original = step.clone();
    let automatic = icon.clone();
    let Step::AudioSwitch {
        first,
        second,
        input,
        first_icon,
        second_icon,
        third,
        third_label,
        third_icon,
        ..
    } = step
    else {
        return false;
    };
    let mut changed = false;
    let p = theme::palette(ui.ctx());
    let active = if *input { &audio.input } else { &audio.output };
    let has_third = !third.is_empty() || !third_label.is_empty();
    let (mut first_type, mut second_type) = icon
        .as_ref()
        .map(|icon| (icon.first_type.clone(), icon.second_type.clone()))
        .unwrap_or_default();
    let choices = if *input {
        &["", "casque", "usb-studio"][..]
    } else {
        &[
            "",
            "headphones",
            "speakers",
            "hdmi",
            "bluetooth",
            "soundbar",
        ][..]
    };
    ui.columns(if has_third { 3 } else { 2 }, |columns| {
        for ((state, id, image, kind), column) in [
            (0, &*first, &mut *first_icon, Some(&mut first_type)),
            (1, &*second, &mut *second_icon, Some(&mut second_type)),
            (2, &*third, &mut *third_icon, None),
        ]
        .into_iter()
        .zip(columns)
        {
            column.push_id(("audio_face", state), |ui| {
                let on = !id.is_empty() && active == id;
                egui::Frame::new()
                    .fill(p.raised)
                    .corner_radius(10)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        ui.horizontal(|ui| {
                            let shown = crate::audio::state_preview(
                                &original,
                                automatic.as_ref(),
                                audio,
                                state,
                            );
                            if state_face(ui, 46.0, &shown, on).clicked() {
                                *pick = Some(state);
                            }
                            ui.vertical(|ui| {
                                let title = crate::i18n::trf(
                                    "État {state}{active}",
                                    &[
                                        ("state", &(state + 1)),
                                        (
                                            "active",
                                            &(if on { crate::i18n::tr(" · Actif") } else { "" }),
                                        ),
                                    ],
                                );
                                ui.label(RichText::new(title).small().strong());
                                if let Some(kind) = kind {
                                    egui::ComboBox::from_id_salt("kind")
                                        .width((ui.available_width() - 10.0).max(60.0))
                                        .truncate()
                                        .selected_text(audio_icon_label(kind))
                                        .show_ui(ui, |ui| {
                                            for choice in choices {
                                                changed |= ui
                                                    .selectable_value(
                                                        kind,
                                                        (*choice).to_owned(),
                                                        audio_icon_label(choice),
                                                    )
                                                    .changed();
                                            }
                                        });
                                }
                            });
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().button_padding.x = 5.0;
                            ui.spacing_mut().item_spacing.x = 3.0;
                            if ui.small_button(crate::i18n::tr("Galerie")).clicked() {
                                *pick = Some(state);
                            }
                            if ui.small_button(crate::i18n::tr("Fichier…")).clicked() {
                                pick_state_file(tx.clone(), target.clone(), state);
                            }
                            if ui.small_button(crate::i18n::tr("Par défaut")).clicked() {
                                image.clear();
                                changed = true;
                            }
                        });
                    });
            });
        }
    });
    if changed {
        if let Some(icon) = icon {
            icon.first_type = first_type;
            icon.second_type = second_type;
        }
    }
    changed
}

fn pick_state_file(tx: Sender<Option<DialogEffect>>, target: StepTarget, state: usize) {
    std::thread::spawn(move || {
        let path = rfd::FileDialog::new()
            .add_filter(crate::i18n::tr("Image"), &["png", "jpg", "jpeg"])
            .pick_file();
        let _ = tx.send(path.map(|path| {
            Box::new(move |app: &mut App| {
                let (profile, page, key, step_path) = target;
                if let Some(Step::AudioSwitch {
                    first_icon,
                    second_icon,
                    third_icon,
                    ..
                }) = app
                    .config
                    .profiles
                    .get_mut(profile)
                    .and_then(|p| p.keys_at_mut(&page))
                    .and_then(|keys| keys.get_mut(key))
                    .and_then(|key| extras::step_mut(&mut key.steps, &step_path))
                {
                    *(match state {
                        0 => first_icon,
                        1 => second_icon,
                        _ => third_icon,
                    }) = path.to_string_lossy().into_owned();
                    app.edited();
                }
            }) as DialogEffect
        }));
    });
}
