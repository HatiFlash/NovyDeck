//! Explicit plugin lifecycle confirmation and off-UI disk work.
use super::App;
use crate::{
    community_plugins::{self, Entry},
    model::{Config, Step},
    plugin_runtime::PluginControl,
    plugins::Plugin,
};
use eframe::egui::{self, RichText};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Install,
    Installed,
    Update,
    Invalid,
}
pub(super) fn choice(next: &str, old: Option<&str>, compatible: bool) -> Choice {
    match old {
        None => {
            if compatible {
                Choice::Install
            } else {
                Choice::Invalid
            }
        }
        Some(old) if !compatible => {
            let _ = old;
            Choice::Installed
        }
        Some(old) => match crate::plugin_management::newer(next, old) {
            Ok(true) => Choice::Update,
            Ok(false) => Choice::Installed,
            Err(_) => Choice::Invalid,
        },
    }
}
#[derive(Clone)]
pub(super) enum Request {
    Update {
        entry: Entry,
        old: String,
        folder: PathBuf,
    },
    Remove {
        id: String,
        name: String,
        version: String,
    },
}
impl Request {
    fn id(&self) -> &str {
        match self {
            Self::Update { entry, .. } => entry.uuid.as_deref().unwrap_or(""),
            Self::Remove { id, .. } => id,
        }
    }
    fn name(&self) -> &str {
        match self {
            Self::Update { entry, .. } => &entry.name,
            Self::Remove { name, .. } => name,
        }
    }
}
pub(super) enum Operation {
    Update {
        source: PathBuf,
        protected: Vec<PathBuf>,
    },
    Remove,
}
pub(super) fn disk_operation(
    root: &Path,
    id: &str,
    operation: Operation,
) -> anyhow::Result<PathBuf> {
    match operation {
        Operation::Update { source, protected } => {
            crate::plugin_management::replace_staged_preserving(root, id, &source, &protected)
        }
        Operation::Remove => crate::plugin_management::uninstall(root, id),
    }
}
fn walk(steps: &[Step], id: &str) -> usize {
    steps
        .iter()
        .map(|step| match step {
            Step::PluginAction { plugin, .. } => usize::from(plugin == id),
            Step::Disabled { step } => walk(std::slice::from_ref(step.as_ref()), id),
            Step::Repeat { steps, .. } => walk(steps, id),
            Step::Toggle { a, b } => walk(a, id) + walk(b, id),
            Step::IfCondition {
                then_steps,
                else_steps,
                ..
            }
            | Step::IfWindow {
                then_steps,
                else_steps,
                ..
            }
            | Step::IfVariable {
                then_steps,
                else_steps,
                ..
            } => walk(then_steps, id) + walk(else_steps, id),
            _ => 0,
        })
        .sum()
}
pub(super) fn usages(config: &Config, id: &str) -> Vec<String> {
    let mut result = Vec::new();
    for profile in &config.profiles {
        for (page, keys) in std::iter::once(("", &profile.keys))
            .chain(profile.pages.iter().map(|p| (p.name.as_str(), &p.keys)))
        {
            for (index, key) in keys.iter().enumerate() {
                let location = format!(
                    "{} / {} / {}",
                    profile.name,
                    if page.is_empty() {
                        crate::i18n::tr("Accueil")
                    } else {
                        page
                    },
                    index + 1
                );
                if key
                    .plugin
                    .as_ref()
                    .is_some_and(|binding| binding.plugin == id)
                {
                    result.push(format!("{location} · {}", crate::i18n::tr("touche")));
                }
                for (label, steps) in [
                    (crate::i18n::tr("séquence"), &key.steps),
                    (crate::i18n::tr("appui long"), &key.long_steps),
                ] {
                    let count = walk(steps, id);
                    if count > 0 {
                        result.push(format!("{location} · {label} ({count})"));
                    }
                }
            }
        }
    }
    result
}
fn image_paths(config: &Config) -> Vec<String> {
    let mut images = Vec::new();
    for profile in &config.profiles {
        for keys in std::iter::once(&profile.keys).chain(profile.pages.iter().map(|p| &p.keys)) {
            for key in keys {
                images.push(key.image.clone());
                if let Some(state) = &key.state_display {
                    for face in [&state.on, &state.off] {
                        if let Some(image) = &face.image {
                            images.push(image.clone());
                        }
                    }
                }
            }
        }
    }
    images
}
fn protected_images(folder: &Path, images: &[String]) -> Vec<PathBuf> {
    let Ok(base) = folder.canonicalize() else {
        return vec![];
    };
    images
        .iter()
        .filter_map(|image| {
            if image.starts_with("builtin:") || image.is_empty() {
                return None;
            }
            let native = image.replace('\\', std::path::MAIN_SEPARATOR_STR);
            let path = PathBuf::from(native);
            let absolute = path.canonicalize().ok()?;
            let relative = absolute.strip_prefix(&base).ok()?;
            (absolute.is_file() && !relative.as_os_str().is_empty()).then(|| relative.to_path_buf())
        })
        .collect()
}
pub(super) enum JobResult {
    Disk {
        id: String,
        remove: bool,
        paused: bool,
        result: Result<(PathBuf, Option<Plugin>), String>,
        control: PluginControl,
    },
    Resume {
        result: Result<(), String>,
        disk: Result<PathBuf, String>,
        remove: bool,
    },
}
#[derive(Default)]
pub(super) struct State {
    pub confirmation: Option<Request>,
    pub working: Option<Receiver<JobResult>>,
    pub message: String,
    /// Copie gardée par la dernière opération réussie.
    pub backup: Option<PathBuf>,
}
/// Un compte rendu réussi disparaît seul ; une erreur attend d'être fermée.
const REPORT_TIME: std::time::Duration = std::time::Duration::from_secs(20);
/// Affiche un compte rendu et l'efface une fois lu ou fermé.
pub(super) fn report(
    ui: &mut egui::Ui,
    id: &str,
    message: &mut String,
    backup: Option<&std::path::Path>,
    passing: bool,
) {
    if message.is_empty() {
        return;
    }
    let p = crate::theme::palette(ui.ctx());
    let id = egui::Id::new(("plugin_report", id));
    let now = ui.input(|i| i.time);
    // Le délai repart quand le texte change.
    let since = ui.data_mut(|d| {
        let seen = d.get_temp_mut_or_insert_with(id, || (message.clone(), now));
        if seen.0 != *message {
            *seen = (message.clone(), now);
        }
        seen.1
    });
    let mut close = false;
    let shown = crate::theme::card(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            close = ui
                .add(crate::theme::ghost_button("×").small())
                .on_hover_text(crate::i18n::tr("Fermer"))
                .clicked();
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.add(egui::Label::new(RichText::new(&*message).color(p.text_secondary)).wrap());
                if let Some(folder) = backup {
                    if ui
                        .link(crate::i18n::tr("Ouvrir la sauvegarde"))
                        .on_hover_text(folder.display().to_string())
                        .clicked()
                    {
                        let _ = std::process::Command::new("explorer.exe")
                            .arg(folder)
                            .spawn();
                    }
                }
            });
        });
    });
    if passing && !shown.response.contains_pointer() {
        let left = since + REPORT_TIME.as_secs_f64() - now;
        close |= left <= 0.0;
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(left.max(0.0)));
    }
    if close {
        message.clear();
        ui.data_mut(|d| d.remove::<(String, f64)>(id));
    }
}
impl App {
    pub(super) fn management_report(&mut self, ui: &mut egui::Ui) {
        let state = &mut self.plugin_management;
        // Seule une réussite garde une copie.
        let passing = state.backup.is_some();
        report(
            ui,
            "management",
            &mut state.message,
            state.backup.as_deref(),
            passing,
        );
    }
    pub(super) fn management_start(&mut self, ctx: &egui::Context) {
        let Some(request) = self.plugin_management.confirmation.take() else {
            return;
        };
        if self.plugin_management.working.is_some() {
            return;
        }
        let Some(control) = self.plugins.as_ref().map(|m| m.control()) else {
            self.plugin_management.message =
                crate::i18n::tr("Runtime indisponible : opération annulée.").into();
            return;
        };
        self.plugin_management.message.clear();
        self.plugin_management.backup = None;
        super::plugin_store_ui::community_state()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .message
            .clear();
        let images = image_paths(&self.config);
        let (tx, rx) = mpsc::channel();
        self.plugin_management.working = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let id = request.id().to_owned();
            let remove = matches!(request, Request::Remove { .. });
            let result = control.pause_plugin(&id).and_then(|_| {
                let outcome = (|| -> anyhow::Result<(PathBuf, Option<Plugin>)> {
                    let root = crate::plugin_import::installed_root()?;
                    match request {
                        Request::Update { entry, folder, .. } => {
                            let (_staging, source) =
                                community_plugins::stage_verified_update(&entry, &root)?;
                            let protected = protected_images(&folder, &images);
                            let backup = disk_operation(
                                &root,
                                &id,
                                Operation::Update { source, protected },
                            )?;
                            // Trust the on-disk manifest after commit, not an old inventory
                            // snapshot or an optimistic change of the button's label.
                            let installed = crate::plugin_import::validated_folder(&folder)
                                .map_err(|e| {
                                    anyhow::anyhow!(
                                        "Installation à vérifier (sauvegarde {}) : {e}",
                                        backup.display()
                                    )
                                })?;
                            anyhow::ensure!(
                                installed.uuid == id && installed.version == entry.version,
                                "Version après mise à jour différente ; sauvegarde {}",
                                backup.display()
                            );
                            Ok((backup, Some(installed)))
                        }
                        Request::Remove { .. } => disk_operation(&root, &id, Operation::Remove)
                            .map(|backup| (backup, None)),
                    }
                })();
                Ok(outcome.map_err(|e| e.to_string()))
            });
            // Pause failure must not trigger a catalog refresh or disk mutation.
            match result {
                Ok(result) => {
                    let _ = tx.send(JobResult::Disk {
                        id,
                        remove,
                        paused: true,
                        result,
                        control,
                    });
                }
                Err(error) => {
                    let _ = tx.send(JobResult::Disk {
                        id,
                        remove,
                        paused: false,
                        result: Err(format!("Pause refusée : {error}")),
                        control,
                    });
                }
            }
            ctx.request_repaint();
        });
    }
    pub(super) fn management_poll(&mut self, ctx: &egui::Context) {
        let received = self
            .plugin_management
            .working
            .as_ref()
            .map(|rx| rx.try_recv());
        let result = match received {
            None | Some(Err(std::sync::mpsc::TryRecvError::Empty)) => return,
            Some(Ok(result)) => result,
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                self.plugin_management.working = None;
                self.plugin_management.message =
                    crate::i18n::tr("Le traitement du plugin a été interrompu.").into();
                return;
            }
        };
        self.plugin_management.working = None;
        match result {
            JobResult::Disk {
                id,
                remove,
                paused,
                result,
                control,
            } => {
                if !paused {
                    self.plugin_management.message = format!("{}", result.unwrap_err());
                    return;
                }
                self.plugin_states.clear_plugin(&id);
                // Failed transactions may have rolled back. On success use the exact
                // installed version revalidated after commit, not a cached scan.
                let (disk, updated) = match result {
                    Ok((backup, updated)) => (Ok(backup), updated),
                    Err(error) => (Err(error), None),
                };
                if let Some(plugin) = updated {
                    self.refresh_plugin_catalog_observed(plugin);
                } else {
                    self.refresh_plugin_catalog();
                }
                let (tx, rx) = mpsc::channel();
                self.plugin_management.working = Some(rx);
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let resume = control.resume_plugin(&id);
                    let _ = tx.send(JobResult::Resume {
                        result: resume,
                        disk,
                        remove,
                    });
                    ctx.request_repaint();
                });
            }
            JobResult::Resume {
                result,
                disk,
                remove,
            } => {
                let outcome = match &disk {
                    Ok(_) if remove => crate::i18n::tr("Plugin désinstallé").to_owned(),
                    Ok(_) => crate::i18n::tr("Plugin mis à jour").to_owned(),
                    Err(error) => format!("{}: {error}", crate::i18n::tr("Opération impossible")),
                };
                let resume=match result {
                    Ok(()) if remove && disk.is_ok()=>format!(" · {}",crate::i18n::tr("Références conservées ; plugin indisponible. Réinstallez-le ou réaffectez les touches.")),
                    Ok(())=>String::new(),
                    Err(error) if remove && disk.is_ok() && error=="Plugin installé introuvable"=>format!(" · {}",crate::i18n::tr("Références conservées ; plugin indisponible. Réinstallez-le ou réaffectez les touches.")),
                    Err(error)=>format!(" · {}: {error}",crate::i18n::tr("Remise en route non confirmée")),
                };
                self.plugin_management.message = format!("{outcome}{resume}");
                self.plugin_management.backup = disk.ok();
            }
        }
    }
    pub(super) fn management_modal(&mut self, ctx: &egui::Context) {
        let active = self.plugin_management.confirmation.is_some()
            || self.plugin_management.working.is_some();
        if !active {
            return;
        }
        egui::Area::new(egui::Id::new("plugin_management_block"))
            .order(egui::Order::Middle)
            .fixed_pos(ctx.screen_rect().min)
            .show(ctx, |ui| {
                let rect = ctx.screen_rect();
                ui.allocate_rect(rect, egui::Sense::click());
                ui.painter()
                    .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(110));
            });
        if let Some(request) = self.plugin_management.confirmation.clone() {
            let mut open = true;
            let mut confirm = false;
            let mut cancel = false;
            use crate::{dialog, iconset::Ico};
            let (title, icon) = match &request {
                Request::Update { .. } => {
                    (crate::i18n::tr("Mettre à jour ce plugin ?"), Ico::Install)
                }
                Request::Remove { .. } => {
                    (crate::i18n::tr("Désinstaller ce plugin ?"), Ico::Delete)
                }
            };
            let shown=crate::theme::fixed_window(title).icon(icon).backdrop(false).id(egui::Id::new("plugin_management_confirmation")).order(egui::Order::Foreground).open(&mut open).default_width(440.0).show(ctx,|ui|{
                match &request {
                    Request::Update{entry,old,..}=>{
                        dialog::subject(ui,Ico::Plugin,request.name(),&format!("{old} → {}",entry.version));
                        dialog::intro(ui,crate::i18n::tr("Ce plugin exécute du code avec vos droits utilisateur."));
                        if community_plugins::badges(entry,&super::plugin_store_ui::community_state().lock().unwrap_or_else(|e|e.into_inner()).scans).warning {dialog::notice(ui,Ico::Warning,crate::i18n::tr("Analyse de sécurité à examiner avant mise à jour."));}
                    },
                    Request::Remove{id,version,..}=>{
                        dialog::subject(ui,Ico::Plugin,request.name(),&format!("v{version}"));
                        dialog::intro(ui,crate::i18n::tr("Tes profils et tes images ne changent pas. Les touches de ce plugin ne feront plus rien tant qu’il n’est pas réinstallé."));
                        let uses=usages(&self.config,id);
                        if !uses.is_empty(){
                            dialog::notice(ui,Ico::Warning,&crate::i18n::trf("Usages détectés : {count}",&[("count",&uses.len())]));
                            egui::ScrollArea::vertical().max_height(160.0).show(ui,|ui|{for item in uses {dialog::hint(ui,&item);}});
                        }
                    }
                }
                crate::dialog::footer(ui,|ui|{
                    confirm = if matches!(request,Request::Remove{..}) {
                        crate::dialog::destructive(ui,crate::i18n::tr("Confirmer la désinstallation"))
                    } else {
                        ui.add(crate::theme::primary(crate::i18n::tr("Confirmer la mise à jour")))
                    }.clicked();
                    if ui.button(crate::i18n::tr("Annuler")).clicked(){cancel=true;}
                });
            });
            if let Some(shown) = shown {
                let layer = shown.response.layer_id;
                ctx.move_to_top(layer);
                ctx.memory_mut(|memory| memory.set_modal_layer(layer));
            }
            if !open || cancel {
                self.plugin_management.confirmation = None;
            } else if confirm {
                self.management_start(ctx);
            }
        }
        if self.plugin_management.working.is_some() {
            let shown = crate::theme::fixed_window(crate::i18n::tr("Gestion du plugin en cours"))
                .icon(crate::iconset::Ico::Plugin)
                .backdrop(false)
                .id(egui::Id::new("plugin_management_progress"))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(crate::i18n::tr(
                            "Veuillez patienter : préparation, sauvegarde et reprise du plugin.",
                        ));
                    });
                });
            if let Some(shown) = shown {
                let layer = shown.response.layer_id;
                ctx.move_to_top(layer);
                ctx.memory_mut(|memory| memory.set_modal_layer(layer));
            }
        }
    }
}
