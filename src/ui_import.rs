//! Import des profils d'un autre logiciel : choix de la source, bilan avant l'import, puis ce
//! qu'il reste à installer.
use super::*;
use crate::elgato::{self, Env, Found, Installed, Lost, Need, Report, Target};
use egui::{vec2, Align, Layout, Sense};

#[derive(Default)]
pub(super) struct Import {
    /// Logiciels trouvés sur ce PC : le choix de la source est affiché.
    pub sources: Vec<Installed>,
    pub loading: bool,
    pub reports: Vec<Report>,
    /// Profils décochés dans l'aperçu.
    skipped: HashSet<usize>,
    keep_plugins: bool,
    /// Installer les plugins manquants que le magasin propose.
    use_store: bool,
    /// Conversion des vidéos, entre le clic sur « Importer » et l'enregistrement.
    videos: Option<Conversion>,
    done: Option<Done>,
}
/// Profil, page, touche, puis l'image animée ou la raison de l'échec.
type Converted = (usize, String, usize, std::result::Result<Vec<u8>, String>);
/// Abandonner cette valeur arrête la conversion : plus personne n'écoute le résultat.
struct Conversion {
    rx: mpsc::Receiver<Converted>,
    done: usize,
    total: usize,
}
/// Bilan affiché après l'import.
struct Done {
    profiles: usize,
    converted: usize,
    needs: Vec<Need>,
    lost: Vec<Lost>,
    /// Les plugins absents ont été cherchés dans le magasin.
    searched: bool,
    /// Touches Discord : un raccourci reste à choisir dans Discord.
    discord: bool,
}
impl Done {
    /// Résultat d'une copie ou d'une installation, reporté sur la ligne du plugin.
    fn settle(&mut self, from: &Found, plugin: Option<&str>, ready: bool) {
        for need in &mut self.needs {
            if need.found == *from && plugin.is_none_or(|plugin| need.plugin == plugin) {
                need.found = if ready {
                    Found::Installed
                } else {
                    Found::Missing
                };
            }
        }
    }
}
fn uses_discord_shortcut(profile: &crate::model::Profile) -> bool {
    use crate::import_actions::{DISCORD_DEAFEN, DISCORD_MUTE};
    profile
        .pages
        .iter()
        .flat_map(|page| &page.keys)
        .chain(&profile.keys)
        .flat_map(|key| &key.steps)
        .any(|step| matches!(step, Step::Hotkey { keys } if keys == DISCORD_MUTE || keys == DISCORD_DEAFEN))
}
/// Installe depuis le magasin les plugins demandés, un résultat par plugin.
fn install_from_store(wanted: Vec<String>) -> Vec<(String, std::result::Result<(), String>)> {
    // Un test ne contacte jamais le réseau et n'installe rien sur ce PC.
    if wanted.is_empty() || cfg!(test) {
        return Vec::new();
    }
    let store = crate::community_plugins::fetch_with_scans()
        .and_then(|store| Ok((store, crate::plugin_import::installed_root()?)))
        .map_err(|e| e.to_string());
    wanted
        .into_iter()
        .map(|uuid| {
            let result = store.clone().and_then(|((entries, scans), root)| {
                crate::community_plugins::trusted(&entries, &scans, &uuid)
                    .and_then(|entry| crate::community_plugins::install(entry, &root))
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            });
            (uuid, result)
        })
        .collect()
}
impl Import {
    pub fn is_open(&self) -> bool {
        !self.sources.is_empty() || !self.reports.is_empty() || self.done.is_some()
    }
    pub fn preview(&mut self, reports: Vec<Report>) {
        *self = Self {
            reports,
            keep_plugins: true,
            use_store: true,
            ..Self::default()
        };
    }
}

fn bullet(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (dot, _) = ui.allocate_exact_size(vec2(8.0, 18.0), Sense::hover());
        ui.painter().circle_filled(dot.center(), 3.5, color);
        ui.add(egui::Label::new(text).wrap());
    });
}
/// Besoins de plusieurs profils réunis, un plugin par ligne.
fn needs<'a>(reports: impl Iterator<Item = &'a Report>) -> Vec<Need> {
    let mut list: Vec<Need> = Vec::new();
    for need in reports.flat_map(|report| &report.plugins) {
        match list.iter_mut().find(|known| known.plugin == need.plugin) {
            Some(known) => {
                known.keys.extend(need.keys.iter().cloned());
                for action in &need.actions {
                    if !known.actions.contains(action) {
                        known.actions.push(action.clone());
                    }
                }
            }
            None => list.push(need.clone()),
        }
    }
    let rank = |need: &Need| match need.found {
        Found::Installed => 0,
        Found::Local(_) => 1,
        Found::Missing if need.equivalent => 2,
        Found::Missing => 3,
        Found::Protected => 4,
    };
    list.sort_by_key(rank);
    list
}
fn listed(keys: &[String]) -> String {
    let mut text = keys
        .iter()
        .take(4)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if keys.len() > 4 {
        text.push_str(&trf(" et {count} autres", &[("count", &(keys.len() - 4))]));
    }
    text
}
/// Une ligne par plugin ; renvoie celui à ouvrir dans le magasin.
fn plugin_rows(
    ui: &mut egui::Ui,
    needs: &[Need],
    copy: bool,
    store: bool,
    buttons: bool,
) -> Option<Need> {
    let p = theme::palette(ui.ctx());
    let mut wanted = None;
    for need in needs {
        let (status, color, help) = match &need.found {
            Found::Installed if need.equivalent => (
                tr("Équivalent NovyDeck"),
                p.success,
                tr("Déjà installé : vérifie les réglages de la touche."),
            ),
            Found::Installed => (
                tr("Déjà installé"),
                p.success,
                tr("Les touches gardent leurs réglages."),
            ),
            Found::Local(_) if copy => (
                tr("Sera importé"),
                p.success,
                tr("Copié depuis le logiciel de la marque, avec les réglages des touches."),
            ),
            Found::Local(_) => (
                tr("Non importé"),
                p.warning,
                tr("Tu pourras l’importer plus tard depuis l’onglet Plugins."),
            ),
            Found::Missing if need.equivalent && store => (
                tr("Sera installé automatiquement"),
                p.success,
                tr("Équivalent NovyDeck, téléchargé depuis le magasin et posé sur les mêmes touches."),
            ),
            Found::Missing if store => (
                tr("Recherché dans le magasin"),
                p.accent,
                tr("Installé automatiquement si le magasin le propose. Sinon, la touche garde son image, sans action."),
            ),
            Found::Missing if need.equivalent => (
                tr("Équivalent NovyDeck"),
                p.accent,
                tr("À installer depuis le magasin, puis vérifie les réglages de la touche."),
            ),
            Found::Missing => (
                tr("À installer"),
                p.warning,
                tr("Absent de ce PC. Les touches marcheront si tu l’installes dans NovyDeck."),
            ),
            Found::Protected => (
                tr("Non importable"),
                p.danger,
                tr("Plugin protégé ou réservé au logiciel de la marque : ces touches seront sans action."),
            ),
        };
        theme::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(&need.name).strong().color(p.ink));
                theme::status_badge(ui, status, color);
                if buttons && need.found == Found::Missing {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(theme::primary(tr("Voir dans le magasin"))).clicked() {
                            wanted = Some(need.clone());
                        }
                    });
                }
            });
            ui.add(egui::Label::new(RichText::new(help).color(p.text_secondary)).wrap());
            ui.add(
                egui::Label::new(
                    RichText::new(trf("Touches : {keys}", &[("keys", &listed(&need.keys))]))
                        .small()
                        .color(p.text_tertiary),
                )
                .wrap(),
            );
        });
        ui.add_space(4.0);
    }
    wanted
}
fn lost_rows(ui: &mut egui::Ui, lost: &[&Lost]) {
    let p = theme::palette(ui.ctx());
    for item in lost.iter().take(60) {
        bullet(ui, &format!("{} — {}", item.key, item.reason), p.warning);
    }
    if lost.len() > 60 {
        ui.label(trf(
            "… et {count} autres touches",
            &[("count", &(lost.len() - 60))],
        ));
    }
}

impl App {
    pub(super) fn import_target(&self) -> Target {
        self.shown_grid()
            .map_or_else(Target::default, |grid| Target {
                cols: usize::from(grid.cols),
                keys: usize::from(grid.cols) * usize::from(grid.rows),
                inputs: grid.inputs,
                model: grid.model,
            })
    }
    pub(super) fn import_elgato(&mut self) {
        self.stop_macros_and_pause();
        if self.dialog_pending {
            return;
        }
        self.import.sources = elgato::installed();
        if self.import.sources.is_empty() {
            self.import_profile_file();
        }
    }
    pub(super) fn import_profile_file(&mut self) {
        let target = self.import_target();
        self.start_dialog(move || {
            let path = rfd::FileDialog::new()
                .add_filter(
                    tr("Profil ou sauvegarde Stream Deck"),
                    &[
                        "StreamDeckProfilesBackup",
                        "streamdeckprofilesbackup",
                        "streamDeckProfile",
                        "streamdeckprofile",
                        "streamDockProfile",
                        "streamdockprofile",
                        "sdProfile",
                        "streamDeckAction",
                        "streamdeckaction",
                        "zip",
                        "json",
                    ],
                )
                .pick_file()?;
            let result = elgato::load_with(&path, &Env::scan(target));
            Some(Box::new(move |app: &mut App| app.show_import(result)))
        });
    }
    pub(super) fn import_installed(&mut self, source: &Installed) {
        let (root, target) = (source.root.clone(), self.import_target());
        self.import.loading = true;
        self.start_dialog(move || {
            let result = elgato::load_folder(&root, &Env::scan(target));
            Some(Box::new(move |app: &mut App| app.show_import(result)))
        });
    }
    pub(super) fn show_import(&mut self, result: anyhow::Result<Vec<Report>>) {
        self.import.loading = false;
        match result {
            Ok(reports) => self.import.preview(reports),
            Err(e) => {
                self.import = Import::default();
                self.fail(trf(
                    "Import des profils impossible : {error}",
                    &[("error", &e)],
                ));
            }
        }
    }
    pub(super) fn apply_import(&mut self) {
        if self.convert_videos() {
            return;
        }
        let mut import = std::mem::take(&mut self.import);
        let mut index = 0;
        let mut reports = import.reports.clone();
        reports.retain(|_| {
            index += 1;
            !import.skipped.contains(&(index - 1))
        });
        if reports.is_empty() {
            return;
        }
        if self.config.profiles.len() + reports.len() > 64 {
            self.fail(trf(
                "64 profils maximum (actuels: {current}, importés: {imported}).",
                &[
                    ("current", &self.config.profiles.len()),
                    ("imported", &reports.len()),
                ],
            ));
            import.done = None;
            self.import = import;
            return;
        }
        let result = self.save_import(&mut reports);
        if let Err(e) = result {
            self.fail(trf("Import non enregistré : {error}", &[("error", &e)]));
            self.import = import;
            return;
        }
        let converted = reports.iter().map(|report| report.converted).sum::<usize>();
        self.log(trf(
            "Import terminé : {profiles} profil(s), {converted} actions reprises. Touches en pause.",
            &[("profiles", &reports.len()), ("converted", &converted)],
        ));
        let needs = needs(reports.iter());
        let wanted: Vec<String> = needs
            .iter()
            .filter(|need| import.use_store && need.found == Found::Missing)
            .map(|need| need.plugin.clone())
            .collect();
        let folders: Vec<PathBuf> = needs
            .iter()
            .filter_map(|need| match &need.found {
                Found::Local(folder) if import.keep_plugins => Some(folder.clone()),
                _ => None,
            })
            .collect();
        self.import.done = Some(Done {
            profiles: reports.len(),
            converted,
            needs,
            searched: import.use_store,
            discord: reports.iter().any(|r| uses_discord_shortcut(&r.profile)),
            lost: reports.into_iter().flat_map(|report| report.lost).collect(),
        });
        if folders.is_empty() && wanted.is_empty() {
            return;
        }
        self.import.loading = true;
        self.start_dialog(move || {
            let root = crate::plugin_import::installed_root();
            let copied: Vec<_> = folders
                .into_iter()
                .map(|folder| {
                    let result = root.as_ref().map_err(ToString::to_string).and_then(|root| {
                        crate::plugin_import::import_folder(&folder, root)
                            .map_err(|e| e.to_string())
                    });
                    (folder, result)
                })
                .collect();
            let installed = install_from_store(wanted);
            Some(Box::new(move |app: &mut App| {
                app.import.loading = false;
                app.refresh_plugin_catalog();
                for (folder, result) in copied {
                    let error = result.err();
                    if let Some(done) = &mut app.import.done {
                        done.settle(&Found::Local(folder), None, error.is_none());
                    }
                    if let Some(error) = error {
                        app.log(trf(
                            "Import plugin impossible : {error}",
                            &[("error", &error)],
                        ));
                    }
                }
                for (plugin, result) in installed {
                    if let Some(done) = &mut app.import.done {
                        done.settle(&Found::Missing, Some(&plugin), result.is_ok());
                    }
                    match result {
                        Ok(()) => app.log(trf(
                            "Plugin {plugin} installé depuis le magasin.",
                            &[("plugin", &plugin)],
                        )),
                        Err(error) => app.log(trf(
                            "Plugin {plugin} non installé : {error}",
                            &[("plugin", &plugin), ("error", &error)],
                        )),
                    }
                }
            }))
        });
    }
    /// Lance la conversion des vidéos des profils cochés ; `false` s'il n'y en a aucune.
    fn convert_videos(&mut self) -> bool {
        let import = &mut self.import;
        // Trop de profils : l'import sera refusé, inutile de convertir avant de le dire.
        let kept = import.reports.len() - import.skipped.len();
        if self.config.profiles.len() + kept > 64 {
            return false;
        }
        let mut jobs = Vec::new();
        for (index, report) in import.reports.iter_mut().enumerate() {
            if !import.skipped.contains(&index) {
                let videos = report.videos.drain(..);
                jobs.extend(videos.map(|(page, key, video)| (index, page, key, video)));
            }
        }
        if jobs.is_empty() {
            return false;
        }
        let (tx, rx) = mpsc::channel();
        import.videos = Some(Conversion {
            rx,
            done: 0,
            total: jobs.len(),
        });
        let size = self.config.image_size;
        std::thread::spawn(move || {
            for (report, page, key, video) in jobs {
                let result = elgato::video_gif(&video, size);
                if tx.send((report, page, key, result)).is_err() {
                    break;
                }
            }
        });
        true
    }
    /// Range les images converties ; la dernière déclenche l'enregistrement des profils.
    fn poll_videos(&mut self) {
        let import = &mut self.import;
        let Some(videos) = &mut import.videos else {
            return;
        };
        while let Ok((index, page, key, result)) = videos.rx.try_recv() {
            videos.done += 1;
            let Some(report) = import.reports.get_mut(index) else {
                continue;
            };
            match result {
                Ok(gif) => report.icons.push((page, key, gif)),
                Err(reason) => {
                    let label = report
                        .profile
                        .keys_at_mut(&page)
                        .and_then(|keys| keys.get(key))
                        .map(|key| key.label.clone())
                        .unwrap_or_default();
                    report.lost.push(Lost {
                        key: label,
                        reason: trf("Image non reprise : {reason}", &[("reason", &reason)]),
                    });
                }
            }
        }
        if videos.done >= videos.total {
            import.videos = None;
            self.apply_import();
        }
    }
    /// Ajoute les profils à la configuration et l'enregistre ; rien ne change en cas d'erreur.
    fn save_import(&mut self, reports: &mut [Report]) -> anyhow::Result<()> {
        let mut next = self.config.clone();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        // Les noms changent en cas de doublon : les touches « changer de profil » suivent.
        let mut names: HashMap<String, String> = HashMap::new();
        for report in reports.iter_mut() {
            let original = report.profile.name.clone();
            let mut suffix = 2;
            while next
                .profiles
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&report.profile.name))
            {
                report.profile.name = format!("{original} ({suffix})");
                suffix += 1;
            }
            names
                .entry(original)
                .or_insert_with(|| report.profile.name.clone());
            next.profiles.push(report.profile.clone());
        }
        let first = next.profiles.len() - reports.len();
        for (index, report) in reports.iter_mut().enumerate() {
            let profile = &mut next.profiles[first + index];
            for key in elgato::all_keys(profile) {
                let mut absent = false;
                elgato::profile_targets(&mut key.steps, &mut |name| match names.get(name) {
                    Some(new) => new.clone_into(name),
                    None => absent = true,
                });
                if absent {
                    key.steps.clear();
                    report.converted = report.converted.saturating_sub(1);
                    report.lost.push(Lost {
                        key: key.label.clone(),
                        reason: tr("Le profil visé n’a pas été importé").into(),
                    });
                }
            }
            if report.icons.is_empty() {
                continue;
            }
            let dir = self
                .path
                .parent()
                .unwrap()
                .join("assets")
                .join(format!("import-{stamp}-{index}"));
            std::fs::create_dir_all(&dir)?;
            for (i, (page, key, bytes)) in report.icons.iter().enumerate() {
                let extension = if bytes.starts_with(b"GIF8") {
                    "gif"
                } else {
                    "png"
                };
                let path = dir.join(format!("icon-{i}.{extension}"));
                std::fs::write(&path, bytes)?;
                if let Some(key) = profile
                    .keys_at_mut(page)
                    .and_then(|keys| keys.get_mut(*key))
                {
                    key.image = path.to_string_lossy().into_owned();
                }
            }
        }
        let count = self.device_keys();
        crate::model::extend_for_device(&mut next, count);
        next.active = first;
        next.reset_navigation();
        next.validate()?;
        store::save(&self.path, &next)?;
        self.config = next;
        self.base_profile = self.config.active;
        self.auto_active = false;
        self.selected = 0;
        self.last_field = None;
        self.gate.dirty = false;
        if self.wanted {
            self.upload(false);
        }
        Ok(())
    }
    pub(super) fn import_windows(&mut self, ctx: &egui::Context) {
        self.poll_videos();
        if self.import.videos.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if !self.import.reports.is_empty() {
            self.import_preview(ctx);
        } else if self.import.done.is_some() {
            self.import_done(ctx);
        } else if !self.import.sources.is_empty() {
            self.import_sources(ctx);
        }
    }
    fn import_sources(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        let (mut open, mut chosen, mut file) = (true, None, false);
        theme::fixed_window(tr("Importer mes profils")).icon(crate::iconset::Ico::Install)
            .open(&mut open)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(tr("NovyDeck reprend tes touches, pages, dossiers et icônes. Ton logiciel actuel n’est pas modifié."))
                        .color(p.text_secondary),
                );
                ui.add_space(8.0);
                ui.add_enabled_ui(!self.import.loading, |ui| {
                    chosen = source_cards(ui, &self.import.sources);
                    file = ui.button(tr("Choisir un fichier exporté…")).clicked();
                });
                if self.import.loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Lecture des profils…"));
                    });
                }
            });
        if let Some(source) = chosen {
            self.import_installed(&source);
        } else if file {
            self.import.sources.clear();
            self.import_profile_file();
        } else if !open {
            self.import.sources.clear();
        }
    }
    fn import_preview(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        let deck = self.shown_grid().map(|grid| grid.name.clone());
        let import = &mut self.import;
        let (mut open, mut install, mut cancel) = (true, false, false);
        let title = if import.reports.len() > 1 {
            tr("Importer mes profils — aperçu")
        } else {
            tr("Importer un profil — aperçu")
        };
        theme::fixed_window(title)
            .icon(crate::iconset::Ico::Install)
            .open(&mut open)
            .default_width(620.0)
            .show(ctx, |ui| {
                ui.set_min_width(600.0);
                egui::ScrollArea::vertical().max_height(430.0).show(ui, |ui| {
                    ui.set_max_width(ui.available_width() - 12.0);
                    // Le choix des profils est fait une fois la conversion lancée.
                    if import.videos.is_some() {
                        ui.disable();
                    }
                    let several = import.reports.len() > 1;
                    for (index, report) in import.reports.iter().enumerate() {
                        let mut kept = !import.skipped.contains(&index);
                        ui.horizontal(|ui| {
                            let name = RichText::new(&report.profile.name).color(p.ink);
                            if !several {
                                ui.label(name.font(theme::strong(20.0)));
                            } else if ui.checkbox(&mut kept, name.strong()).changed() {
                                if kept {
                                    import.skipped.remove(&index);
                                } else {
                                    import.skipped.insert(index);
                                }
                            }
                            let detail = trf(
                                "{actions} actions · {pages} page(s) ou dossier(s) · {icons} icônes",
                                &[
                                    ("actions", &report.converted),
                                    ("pages", &(report.profile.pages.len() + 1)),
                                    ("icons", &(report.icons.len() + report.videos.len())),
                                ],
                            );
                            ui.label(RichText::new(detail).color(p.text_secondary));
                        });
                    }
                    let kept: Vec<&Report> = import
                        .reports
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| !import.skipped.contains(index))
                        .map(|(_, report)| report)
                        .collect();
                    let moved: usize = kept.iter().map(|report| report.moved).sum();
                    if moved > 0 {
                        ui.add_space(4.0);
                        let deck = deck.as_deref().unwrap_or(tr("ton deck"));
                        bullet(
                            ui,
                            &trf(
                                "Disposition adaptée à {deck} : {count} touches déplacées sur une place libre ou dans un dossier « suite ».",
                                &[("deck", &deck), ("count", &moved)],
                            ),
                            p.accent,
                        );
                    }
                    let videos: usize = kept.iter().map(|report| report.videos.len()).sum();
                    if videos > 0 {
                        ui.add_space(4.0);
                        bullet(
                            ui,
                            &trf(
                                "Vidéos à convertir en images animées : {count} (10 premières secondes de chacune).",
                                &[("count", &videos)],
                            ),
                            p.accent,
                        );
                    }
                    let needs = needs(kept.iter().copied());
                    if !needs.is_empty() {
                        ui.add_space(10.0);
                        theme::section_title(ui, tr("Plugins utilisés"));
                        if needs.iter().any(|need| matches!(need.found, Found::Local(_))) {
                            ui.checkbox(
                                &mut import.keep_plugins,
                                tr("Importer aussi les plugins compatibles trouvés sur ce PC"),
                            );
                        }
                        if needs.iter().any(|need| need.found == Found::Missing) {
                            ui.checkbox(
                                &mut import.use_store,
                                tr("Installer les plugins équivalents du magasin NovyDeck"),
                            );
                        }
                        ui.add_space(4.0);
                        plugin_rows(ui, &needs, import.keep_plugins, import.use_store, false);
                    }
                    let lost: Vec<&Lost> = kept.iter().flat_map(|report| &report.lost).collect();
                    if !lost.is_empty() {
                        ui.add_space(10.0);
                        theme::section_title(ui, tr("Ce qui manquera"));
                        lost_rows(ui, &lost);
                    }
                    let notes: Vec<&String> =
                        kept.iter().flat_map(|report| &report.warnings).collect();
                    if !notes.is_empty() {
                        ui.add_space(10.0);
                        theme::section_title(ui, tr("À vérifier"));
                        for note in notes.iter().take(40) {
                            bullet(ui, note, p.text_tertiary);
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr("Tes profils actuels ne changent pas. Les touches restent en pause après l’import."))
                        .small()
                        .color(p.muted),
                );
                let count = import.reports.len() - import.skipped.len();
                let text = if count > 1 {
                    trf("Importer {count} profils", &[("count", &count)])
                } else {
                    tr("Importer ce profil").into()
                };
                if let Some(videos) = &import.videos {
                    motion::loading(
                        ui,
                        trf(
                            "Conversion des vidéos… {done} sur {total}",
                            &[("done", &videos.done), ("total", &videos.total)],
                        ),
                    );
                }
                crate::dialog::footer(ui, |ui| {
                    let ready = count > 0 && import.videos.is_none();
                    install = ui.add_enabled(ready, theme::primary(text)).clicked();
                    cancel = ui.button(tr("Annuler")).clicked();
                });
            });
        if install {
            self.apply_import();
        } else if cancel || !open {
            self.import = Import::default();
        }
    }
    fn import_done(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        let Some(done) = self.import.done.take() else {
            return;
        };
        let (mut open, mut close, mut store) = (true, false, None);
        let mut released = None;
        theme::fixed_window(tr("Import terminé")).icon(crate::iconset::Ico::Install)
            .open(&mut open)
            .default_width(620.0)
            .show(ctx, |ui| {
                ui.set_min_width(600.0);
                ui.label(trf(
                    "{profiles} profil(s) ajouté(s), {actions} actions reprises.",
                    &[("profiles", &done.profiles), ("actions", &done.converted)],
                ));
                if self.import.loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Installation des plugins…"));
                    });
                }
                egui::ScrollArea::vertical()
                    .max_height(430.0)
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width() - 12.0);
                        let rest: Vec<Need> = done
                            .needs
                            .iter()
                            .filter(|need| need.equivalent || need.found != Found::Installed)
                            .cloned()
                            .collect();
                        if rest.is_empty() && done.lost.is_empty() && !done.discord {
                            bullet(ui, tr("Tout a été repris : rien à terminer."), p.success);
                        }
                        if !rest.is_empty() || done.discord {
                            ui.add_space(8.0);
                            theme::section_title(ui, tr("À terminer"));
                        }
                        if done.discord {
                            bullet(ui, tr("Discord : dans Paramètres → Raccourcis clavier, ajoute « Couper le micro » ou « Couper le son », clique sur Enregistrer, puis appuie sur la touche du deck."), p.accent);
                            ui.add_space(4.0);
                        }
                        if !rest.is_empty() {
                            let busy = self.import.loading;
                            // Le magasin peut encore apporter un plugin : attendre son résultat.
                            if !busy {
                                released = self.request_after_import(ui, &rest, done.searched);
                                ui.add_space(4.0);
                            }
                            store = plugin_rows(ui, &rest, busy, busy, !busy);
                        }
                        if !done.lost.is_empty() {
                            ui.add_space(8.0);
                            theme::section_title(ui, tr("Touches à refaire"));
                            lost_rows(ui, &done.lost.iter().collect::<Vec<_>>());
                        }
                    });
                ui.add_space(8.0);
                crate::dialog::footer(ui, |ui| {
                    close = ui.add(theme::primary(tr("Voir mes touches"))).clicked();
                });
            });
        if let Some((id, name)) = released {
            plugin_market_ui::look_for(&id, &name);
            self.import = Import::default();
        } else if let Some(need) = store {
            plugin_market_ui::look_for(&need.plugin, &need.name);
            self.import = Import::default();
        } else if close || !open {
            self.import = Import::default();
        } else {
            self.import.done = Some(done);
        }
    }
}
/// Une carte par logiciel trouvé ; renvoie celui choisi.
pub(super) fn source_cards(ui: &mut egui::Ui, sources: &[Installed]) -> Option<Installed> {
    let p = theme::palette(ui.ctx());
    let mut chosen = None;
    for source in sources {
        theme::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(source.app).strong().color(p.ink));
                    ui.label(
                        RichText::new(trf(
                            "{count} profil(s) trouvé(s) sur ce PC",
                            &[("count", &source.profiles)],
                        ))
                        .color(p.text_secondary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(theme::primary(tr("Importer"))).clicked() {
                        chosen = Some(source.clone());
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
    chosen
}
