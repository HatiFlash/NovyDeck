//! Vue de la bibliothèque consacrée aux plugins (aucun plugin externe n'est lancé ici).
use super::{App, DragItem};
use crate::community_plugins::{self, Entry};
use crate::iconset::{self, Ico};
use crate::plugin_validation;
use crate::{
    model::{Key, PluginBinding, Step},
    plugin_import::{self, Category},
    plugins::{Plugin, Runtime},
};
use eframe::egui::{self, RichText};
use std::sync::{
    mpsc::{self, Receiver},
    Mutex, OnceLock,
};

#[derive(Default)]
pub(super) struct CommunityState {
    /// Le catalogue a été demandé : ouvrir le magasin suffit.
    pub(super) asked: bool,
    pub(super) entries: Vec<Entry>,
    pub(super) scans: Vec<community_plugins::Scan>,
    pub(super) loading: bool,
    pub(super) fetching:
        Option<Receiver<Result<(Vec<Entry>, Vec<community_plugins::Scan>), String>>>,
    pub(super) installing: Option<Receiver<Result<bool, String>>>,
    pub(super) confirmation: Option<Entry>,
    pub(super) message: String,
    /// Le message annonce une réussite : il disparaît seul.
    pub(super) done: bool,
}
pub(super) fn community_state() -> &'static Mutex<CommunityState> {
    static STATE: OnceLock<Mutex<CommunityState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(CommunityState::default()))
}
/// Le plugin sert-il quelque part, y compris sur une page ou un profil qui n'est pas affiché ?
fn placed(config: &crate::model::Config, plugin: &str) -> bool {
    !super::plugin_management_ui::usages(config, plugin).is_empty()
}
impl App {
    pub(super) fn plugin_store(&mut self, ui: &mut egui::Ui, search: &str) {
        // Keep the entire tab inside one bounded viewport, including import controls and results.
        let height = ui.available_height().max(80.0);
        let content_width = ui.available_width();
        egui::ScrollArea::vertical().id_salt("plugin_store").auto_shrink([false,false]).max_height(height).show(ui,|ui|{
   // A ScrollArea may expose an unbounded child width; constrain paragraphs and cards to its viewport.
   ui.set_max_width(content_width);
   let palette=crate::theme::palette(ui.ctx());
   let store=ui.add_sized([ui.available_width(),42.0],egui::Button::new(RichText::new(crate::i18n::tr("Magasin de plugins")).strong().color(palette.on_accent)).fill(palette.accent))
    .on_hover_text(crate::i18n::tr("Explorez les plugins communautaires avant de les installer."));
   if store.clicked(){super::plugin_market_ui::open();}
   ui.add(egui::Label::new(RichText::new(crate::i18n::tr("Installer et mettre à jour des plugins")).small()).wrap());
   let inventory=self.plugin_inventory();
   ui.separator();iconset::heading(ui,Ico::Plug,RichText::new(crate::i18n::tr("Installés dans NovyDeck")).strong());
   ui.add(egui::Label::new(RichText::new(crate::i18n::tr("Glissez une action sur une touche, ou cliquez pour la poser sur la touche choisie.")).small().color(palette.muted)).wrap());
   {for plugin in inventory.installed.iter(){
    if !format!("{} {}",plugin.display_name(),plugin.uuid).to_lowercase().contains(search) && !plugin.actions.iter().any(|a|a.name.to_lowercase().contains(search)){continue;}
    let ty=match plugin.runtime{Runtime::Exe(_)|Runtime::Node(_)=>crate::i18n::tr("programme"),Runtime::Html(_)=>crate::i18n::tr("web"),Runtime::Protected=>crate::i18n::tr("protégé"),Runtime::Unsupported=>crate::i18n::tr("indisponible")};
    let expanded_id=egui::Id::new("installed_plugin_expanded").with(&plugin.uuid);
    let expanded=ui.ctx().data(|d|d.get_temp::<bool>(expanded_id)).unwrap_or(false);
    let error=self.plugin_errors.get(&plugin.uuid);
    let used=self.plugins.as_ref().is_some_and(|m|m.visible().values().any(|v|v.plugin==plugin.uuid));
    let state=error.map(String::as_str).unwrap_or(if used {crate::i18n::tr("Actif")}else if placed(&self.config,&plugin.uuid){crate::i18n::tr("sur une touche")}else{crate::i18n::tr("pas utilisé")});
    let status=format!("{} · {state}",action_count(plugin.actions.len()));
    let hover=format!("{} · v{}\n{status}",plugin.display_name(),plugin.version);
    let row=fold_row(ui,plugin.icon.as_deref(),Ico::Plugin,plugin.display_name(),&status,error.is_some(),expanded).on_hover_text(hover);
    if row.clicked(){ui.ctx().data_mut(|d|d.insert_persisted(expanded_id,!expanded));}
    let opening=row.clicked()&&!expanded;
    if !expanded&&!opening{continue;}
    unfolded(ui,&plugin.uuid,|ui|{
     let mut settings=false;
     if let Some(reason)=&plugin.prerequisite {ui.colored_label(egui::Color32::YELLOW,crate::i18n::trf("Prérequis manquant : {reason}", &[("reason", &(reason))] ));}
     if crate::plugin_runtime::plugin_has_inspector(plugin){settings=true;}
     for action in &plugin.actions{
      let name=action.display_name().to_owned();
      let mut key=Key{label:name.clone(),show_label:Some(false),..Key::default()};
      key.image=action.states.first().and_then(|p|p.as_ref()).or(action.icon.as_ref()).map(|p|p.to_string_lossy().into_owned()).unwrap_or_default();
      key.plugin=Some(PluginBinding{plugin:plugin.uuid.clone(),action:action.uuid.clone(),settings:serde_json::json!({}),state:0});
      let response=action_row(ui,&key.image,&name);
      self.drag_sources.push((response.rect.intersect(ui.clip_rect()),DragItem::Bind(key.clone())));
      if response.clicked(){self.assign(DragItem::Bind(key),self.selected);}
      response.on_hover_text(crate::i18n::tr("Placer sur la touche sélectionnée, ou glisser sur une touche"));
     }
     ui.add_space(4.0);
     ui.horizontal(|ui|{
      if settings && ui.button(crate::i18n::tr("Réglages du plugin")).clicked(){self.open_plugin_inspector(&plugin.uuid);}
      if ui.add_enabled(self.plugin_management.working.is_none(),egui::Button::new(crate::i18n::tr("Désinstaller"))).clicked(){self.plugin_management.confirmation=Some(super::plugin_management_ui::Request::Remove{id:plugin.uuid.clone(),name:plugin.display_name().to_owned(),version:plugin.version.clone()});}
     });
     egui::CollapsingHeader::new(RichText::new(crate::i18n::tr("Détails techniques")).small()).id_salt(("plugin_details",&plugin.uuid)).show(ui,|ui|{
     ui.label(crate::i18n::trf("Auteur : {author} · Origine : import local", &[("author", &(if plugin.author.trim().is_empty(){crate::i18n::tr("inconnu")}else{&plugin.author}))] ));
     ui.label(crate::i18n::trf("Runtime : {ty} · Windows · Compatibilité : non vérifiée · Installé / inactif si aucune touche liée", &[("ty", &(ty))] ));
     if let Some(version)=&plugin.node_version {ui.label(crate::i18n::trf("Node.js demandé : {version}", &[("version", &(version))] ));}
     ui.label(crate::i18n::tr("Droits de redistribution : non évalués ; processus tiers = droits utilisateur, aucune sandbox."));
     let unsupported=crate::plugin_host::unsupported_events(&plugin.uuid);
     ui.label(crate::i18n::trf("Événements non pris en charge : {events}", &[("events", &(if unsupported.is_empty(){crate::i18n::tr("aucun observé (ou trace désactivée)").into()}else{unsupported.join(", " )}))] ));
     let cache_key=format!("{}-{}",plugin.uuid,plugin.version);
     let report=self.plugin_report_cache.entry(cache_key).or_insert_with(||plugin_validation::report_path(&plugin).and_then(|p|std::fs::read(p).ok()).and_then(|bytes|serde_json::from_slice::<plugin_validation::Report>(&bytes).ok()).filter(|r|r.plugin==plugin.uuid && r.version==plugin.version));
     if let Some(report)=report {
      for result in &report.actions {
       let verdict=match result.verdict {crate::plugin_validation::Verdict::Passed=>crate::i18n::tr("Réussi"),crate::plugin_validation::Verdict::Failed=>crate::i18n::tr("Échoué"),crate::plugin_validation::Verdict::Unverified=>crate::i18n::tr("Non vérifié")};
       ui.label(format!("{} : {verdict} · {} · {} · {} UTC",result.action,result.reason,result.mode,report_date(result.tested_at_unix)));
      }
     } else { ui.label(crate::i18n::tr("Validation : non vérifiée (aucun rapport pour cette version).")); }
     if ui.add(iconset::button(ui.ctx(),Ico::Play,crate::i18n::tr("Tester le plugin (simulation uniquement)"))).clicked(){self.plugin_test_request(plugin.clone(),false);}
     let oracle=self.plugin_oracle_cache.entry(format!("{}-{}",plugin.uuid,plugin.version)).or_insert_with(||plugin_validation::load_oracle(&plugin).ok().flatten());
     if oracle.as_ref().is_some_and(|o|o.actions.iter().any(|a|a.real_effects)) && ui.button(crate::i18n::tr("Essai réel…")).clicked(){self.plugin_real_confirmation=Some(plugin.clone());}
     });
    });
    if opening{crate::theme::reveal(ui,row.rect);}
   }}
   ui.separator();
   ui.menu_button(crate::i18n::tr("Importer…"), |ui| {
    if ui.button(crate::i18n::tr("Depuis FIFINE / StreamDock / Elgato")).clicked(){self.plugin_import_request(None);ui.close_menu();}
    if ui.button(crate::i18n::tr("Fichier .streamDeckPlugin")).clicked(){self.plugin_import_dialog(true);ui.close_menu();}
    if ui.button(crate::i18n::tr("Dossier .sdPlugin")).clicked(){self.plugin_import_dialog(false);ui.close_menu();}
    if ui.button(crate::i18n::tr("Actualiser")).on_hover_text(crate::i18n::tr("Relire les dossiers de plugins")).clicked(){self.plugin_inventory=None;ui.close_menu();}
   }).response.on_hover_text(crate::i18n::tr("Catalogue local, hors ligne. Importer ne lance rien."));
   self.management_report(ui);
   ui.separator();
   iconset::heading(ui,Ico::Store,RichText::new(crate::i18n::tr("Plugins disponibles sur ce PC")).strong());
  if search.is_empty() || "volumecontroller audio volume muet peripherique".contains(&search.to_lowercase()) {
   let id=egui::Id::new("native_audio_expanded");
   let expanded=ui.ctx().data(|d|d.get_temp::<bool>(id)).unwrap_or(false);
   if fold_row(ui,None,Ico::Headset,crate::i18n::tr("Audio natif NovyDeck"),crate::i18n::tr("Volume, muet et sorties · sans plugin"),false,expanded).clicked(){ui.ctx().data_mut(|d|d.insert_temp(id,!expanded));}
   if expanded {unfolded(ui,"native_audio",|ui| {
    ui.add(egui::Label::new(crate::i18n::tr("Volume + / - et muet contrôlent le volume Windows par touches multimédias. Le basculement utilise les périphériques Core Audio détectés ci-dessous.")).wrap());
    ui.horizontal_wrapped(|ui| {
     for (label,command) in [("+ Volume +","volume_up"),("+ Volume -","volume_down"),("+ Muet / rétablir","mute")] {
      let key=Key{label:label.trim_start_matches("+ ").into(),steps:vec![Step::Media{command:command.into()}],..Key::default()};
      let response=ui.button(match command {"volume_up"=>crate::i18n::tr("+ Volume +"),"volume_down"=>crate::i18n::tr("+ Volume -"),_=>crate::i18n::tr("+ Muet / rétablir")});
      self.drag_sources.push((response.rect.intersect(ui.clip_rect()),DragItem::Bind(key.clone())));
      if response.clicked(){self.assign(DragItem::Bind(key),self.selected);}
     }
    });
    if !self.audio.error.is_empty(){ui.label(crate::i18n::trf("Audio : {error}", &[("error", &(self.audio.error))] ));}
    for (input,label) in [(false,crate::i18n::tr("Sorties")),(true,crate::i18n::tr("Entrées / micros"))] {
     let endpoints:Vec<_>=self.audio.devices.iter().filter(|d|d.input==input).collect();
     ui.label(format!("{} : {}",label,if endpoints.is_empty(){crate::i18n::tr("aucun périphérique actif").into()}else{endpoints.iter().map(|d|d.name.as_str()).collect::<Vec<_>>().join(" ; ")}));
     let key=native_audio_switch(&self.audio,input);
     let button = if input { crate::i18n::tr("+ Basculer deux entrées / micros") } else { crate::i18n::tr("+ Basculer deux sorties") };
     let response=ui.add_enabled(key.is_some(),egui::Button::new(button));
     if let Some(key)=key {
      self.drag_sources.push((response.rect.intersect(ui.clip_rect()),DragItem::Bind(key.clone())));
      if response.clicked(){self.assign(DragItem::Bind(key),self.selected);}
     }
    }
    ui.add(egui::Label::new(RichText::new(crate::i18n::tr("La liste est actualisée automatiquement par Core Audio. Choisis ensuite les deux périphériques dans l’inspecteur ; aucune configuration de plugin existante n’est convertie.")).small()).wrap());
   });}
  }
   let matches=|p:&&Plugin|format!("{} {}",p.display_name(),p.uuid).to_lowercase().contains(search);
   let available:Vec<&Plugin>=inventory.available.iter().filter(matches).collect();
   let built_in:Vec<&Plugin>=inventory.built_in.iter().filter(matches).collect();
   let protected:Vec<&Plugin>=inventory.protected.iter().filter(matches).collect();
   let unavailable:Vec<&Plugin>=inventory.unavailable.iter().filter(matches).collect();
   // Deux éléments côte à côte ne tiennent pas dans un panneau étroit : le bouton passe dessous.
   if !available.is_empty(){ui.horizontal_wrapped(|ui|{
    iconset::heading(ui,Ico::Install,RichText::new(crate::i18n::trf("Disponibles ({count})", &[("count", &(available.len()))] )).strong());
    if ui.button(crate::i18n::trf("Importer tout ({count})", &[("count", &(available.len()))] )).clicked(){self.plugin_import_request(None);}
   });}
   for plugin in &available {
    let id=egui::Id::new("available_plugin_expanded").with(&plugin.uuid);
    let expanded=ui.ctx().data(|d|d.get_temp::<bool>(id)).unwrap_or(false);
    let author=if plugin.author.trim().is_empty(){crate::i18n::tr("Auteur inconnu")}else{&plugin.author};
    let status=format!("{} · {author}",action_count(plugin.actions.len()));
    let hover=format!("{} · v{}",plugin.display_name(),plugin.version);
    let row=fold_row(ui,plugin.icon.as_deref(),Ico::Plugin,plugin.display_name(),&status,false,expanded).on_hover_text(hover);
    if row.clicked(){ui.ctx().data_mut(|d|d.insert_temp(id,!expanded));}
    let opening=row.clicked()&&!expanded;
    if !expanded&&!opening{continue;}
    unfolded(ui,&plugin.uuid,|ui|{
    ui.add(egui::Label::new(RichText::new(format!("v{} · {}",plugin.version,plugin_type(&plugin.runtime))).small().color(palette.muted)).wrap());
    for action in &plugin.actions {ui.add(egui::Label::new(action.display_name()).truncate());}
    if matches!(&plugin.runtime,crate::plugins::Runtime::Exe(_)){ui.add(egui::Label::new(RichText::new(community_plugins::native_warning()).small().color(palette.warning)).wrap());}
    ui.add(egui::Label::new(RichText::new(crate::i18n::trf("Origine locale · Analyse : {analysis} · Compatibilité non vérifiée · Redistribution non évaluée", &[("analysis", &format!("{:?}", plugin_import::compatibility(plugin)))] )).small().color(palette.muted)).wrap());
    if ui.add(iconset::button(ui.ctx(),Ico::Install,crate::i18n::tr("Importer ce plugin"))).clicked(){self.plugin_import_request(Some(plugin.folder.clone()));}
    });
    if opening{crate::theme::reveal(ui,row.rect);}
   }
   if !built_in.is_empty() {
   ui.collapsing(crate::i18n::trf("Intégrés à FIFINE ({count})", &[("count", &(built_in.len()))] ),|ui|{
    for plugin in &built_in{ui.label(plugin.display_name());}
   });
   }
   if !unavailable.is_empty() {
   ui.collapsing(crate::i18n::trf("Non exécutables ({count})", &[("count", &(unavailable.len()))] ),|ui|{
    for plugin in &unavailable{ui.label(plugin.display_name());}
   });
   }
   if !protected.is_empty() {
   ui.collapsing(crate::i18n::trf("Protégés ({count})", &[("count", &(protected.len()))] ),|ui|{
    for plugin in &protected{ui.label(plugin.display_name());}
   });
   }
   // Le catalogue communautaire s'ouvre dans une fenêtre dédiée.
  });
        self.community_confirmation(ui);
        self.plugin_confirm_real(ui);
    }
    pub(super) fn community_confirmation(&mut self, ui: &egui::Ui) {
        let mut state = community_state().lock().unwrap_or_else(|e| e.into_inner());
        let Some(entry) = state.confirmation.clone() else {
            return;
        };
        let badges = community_plugins::badges(&entry, &state.scans);
        let (title, trust) = if badges.official {
            (
                crate::i18n::tr("Confirmer l'installation"),
                crate::i18n::tr("Ce plugin exécute du code avec vos droits utilisateur."),
            )
        } else {
            (
                crate::i18n::tr("Confirmer l'installation communautaire"),
                crate::i18n::tr("Ce plugin exécute du code tiers avec vos droits utilisateur."),
            )
        };
        let mut open = true;
        crate::theme::fixed_window(title)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.label(crate::i18n::trf(
                    "Plugin : {name} · Auteur : {author}",
                    &[("name", &(entry.name)), ("author", &(entry.author))],
                ));
                ui.add(
                    egui::Label::new(crate::i18n::trf(
                        "Téléchargement : {url}",
                        &[("url", &(entry.download))],
                    ))
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(crate::i18n::trf(
                        "SHA-256 attendu : {hash}",
                        &[("hash", &(entry.sha256))],
                    ))
                    .wrap(),
                );
                ui.label(trust);
                if community_plugins::native_unsigned(&entry, &state.scans) {
                    ui.colored_label(
                        crate::theme::palette(ui.ctx()).warning,
                        community_plugins::native_warning(),
                    );
                }
                if badges.warning {
                    let p = crate::theme::palette(ui.ctx());
                    ui.colored_label(
                        p.warning,
                        if badges.failed {
                            crate::i18n::tr("Analyse : problème détecté")
                        } else {
                            crate::i18n::tr("Analyse à examiner avant installation.")
                        },
                    );
                }
                crate::dialog::footer(ui, |ui| {
                    if ui
                        .add_enabled(
                            state.installing.is_none(),
                            crate::theme::primary(crate::i18n::tr("Confirmer et installer")),
                        )
                        .clicked()
                    {
                        let (tx, rx) = mpsc::channel();
                        state.installing = Some(rx);
                        state.confirmation = None;
                        let ctx = ui.ctx().clone();
                        std::thread::spawn(move || {
                            let result = plugin_import::installed_root()
                                .and_then(|root| community_plugins::install(&entry, &root))
                                .map_err(|e| e.to_string());
                            let _ = tx.send(result);
                            ctx.request_repaint();
                        });
                    }
                    if ui.button(crate::i18n::tr("Annuler")).clicked() {
                        state.confirmation = None;
                    }
                });
            });
        if !open {
            state.confirmation = None;
        }
    }
    // Conversion UTC sans E/S disque et sans dépendance supplémentaire.
    fn plugin_confirm_real(&mut self, ui: &egui::Ui) {
        if let Some(plugin) = self.plugin_real_confirmation.clone() {
            let mut open = true;
            crate::theme::fixed_window(crate::i18n::tr("Confirmer l’essai réel du plugin")).open(&mut open).show(ui.ctx(),|ui|{
    ui.label(crate::i18n::tr("Un plugin tiers agit avec vos droits. Vérifiez les effets avant de confirmer :"));
    if let Some(oracle)=self.plugin_oracle_cache.get(&format!("{}-{}",plugin.uuid,plugin.version)).and_then(Option::as_ref){for action in oracle.actions.iter().filter(|a|a.real_effects){
     ui.label(crate::i18n::trf("Action : {action}", &[("action", &(action.action))] ));ui.label(crate::i18n::trf("Effet attendu : {effect}", &[("effect", &(action.expected_effect))] ));ui.label(crate::i18n::trf("Observation : {observation} · délai {timeout} ms", &[("observation", &(format!("{:?}",action.observation))), ("timeout", &(action.timeout_ms))] ));
    }}
    crate::dialog::footer(ui,|ui|{if crate::dialog::destructive(ui,crate::i18n::tr("Confirmer et lancer l’essai réel")).clicked(){self.plugin_test_request(plugin.clone(),true);self.plugin_real_confirmation=None;}
     if ui.button(crate::i18n::tr("Annuler")).clicked(){self.plugin_real_confirmation=None;}});
   });
            if !open {
                self.plugin_real_confirmation = None;
            }
        }
    }
    fn plugin_test_request(&mut self, plugin: Plugin, confirmed_real: bool) {
        self.start_dialog(move || {
            let oracle = plugin_validation::load_oracle(&plugin);
            let report = plugin_validation::run(
                &plugin,
                oracle.as_ref().ok().and_then(Option::as_ref),
                confirmed_real,
            );
            let result = oracle.map_err(anyhow::Error::msg).and_then(|_| {
                plugin_validation::save_report(&plugin, &report).map_err(anyhow::Error::msg)
            });
            Some(Box::new(move |app: &mut App| match result {
                Ok(()) => {
                    app.plugin_report_cache
                        .insert(format!("{}-{}", plugin.uuid, plugin.version), Some(report));
                    app.notice =
                        crate::i18n::tr("Rapport de validation enregistré hors du plugin.").into();
                }
                Err(e) => app.fail(crate::i18n::trf(
                    "Rapport de plugin non enregistré : {error}",
                    &[("error", &(e))],
                )),
            }))
        });
    }
    /// Inventaire de l'onglet Plugins : lu une fois, puis réutilisé à chaque image egui.
    /// Invalidé à l'ouverture de l'onglet, après un import et par « Actualiser la liste ».
    pub(super) fn plugin_inventory(&mut self) -> std::sync::Arc<Inventory> {
        self.plugin_inventory
            .get_or_insert_with(|| std::sync::Arc::new(Inventory::scan()))
            .clone()
    }
    /// Après un import, le gestionnaire connaît le nouveau plugin sans redémarrage de l'application.
    pub(super) fn refresh_plugin_catalog(&mut self) {
        self.plugin_inventory = None;
        if let (Some(manager), Ok(root)) = (self.plugins.as_mut(), plugin_import::installed_root())
        {
            manager.set_catalog(plugin_import::inventory(&root));
        }
    }
    /// A committed update has already been read back from its exact installed folder.
    /// Preserve this observation for both the store and runtime even if an unrelated
    /// directory makes a broad inventory scan miss the plugin.
    pub(super) fn refresh_plugin_catalog_observed(&mut self, plugin: Plugin) {
        let mut inventory = Inventory::scan();
        inventory.installed.retain(|item| item.uuid != plugin.uuid);
        inventory.installed.push(plugin);
        if let Some(manager) = self.plugins.as_mut() {
            manager.set_catalog(inventory.installed.clone());
        }
        self.plugin_inventory = Some(std::sync::Arc::new(inventory));
    }
    fn plugin_import_request(&mut self, source: Option<std::path::PathBuf>) {
        self.start_dialog(move||{let result=plugin_import::installed_root().and_then(|root|match source{Some(folder)=>plugin_import::import_folder(&folder,&root).map(|copied|if copied{crate::i18n::tr("Plugin : copié").into()}else{crate::i18n::tr("Plugin : déjà présent").into()}),None=>{let report=plugin_import::import_sources(&root);Ok(crate::i18n::trf("Import : {copied} copiés, {existing} déjà présents, {protected} protégés, {built_in} intégrés FIFINE, {skipped} ignorés", &[("copied", &report.copied), ("existing", &report.existing), ("protected", &report.protected), ("built_in", &report.built_in), ("skipped", &report.skipped)]))}});
   Some(Box::new(move |app:&mut App|match result{Ok(text)=>{app.notice=text.clone();app.log(text);app.refresh_plugin_catalog();},Err(e)=>app.fail(crate::i18n::trf("Import plugin impossible : {error}", &[("error", &(e))] ))}))
  });
    }
    fn plugin_import_dialog(&mut self, archive: bool) {
        self.start_dialog(move || {
            let path = if archive {
                egui_file_dialog_archive()
            } else {
                rfd::FileDialog::new().pick_folder()
            }?;
            let result = plugin_import::installed_root().and_then(|root| {
                if archive {
                    plugin_import::import_archive(&path, &root)
                } else {
                    plugin_import::import_folder(&path, &root)
                }
            });
            Some(Box::new(move |app: &mut App| match result {
                Ok(copied) => {
                    app.refresh_plugin_catalog();
                    app.notice = if copied {
                        crate::i18n::tr("Plugin importé")
                    } else {
                        crate::i18n::tr("Plugin déjà présent")
                    }
                    .into();
                }
                Err(e) => app.fail(crate::i18n::trf(
                    "Import plugin impossible : {error}",
                    &[("error", &(e))],
                )),
            }))
        });
    }
}
pub(super) fn start_community_fetch(state: &mut CommunityState, ctx: &egui::Context) {
    let (tx, rx) = mpsc::channel();
    state.fetching = Some(rx);
    state.loading = true;
    state.message.clear();
    // Un test ne contacte jamais le réseau : il montre l'attente, puis remplit la liste lui-même.
    if cfg!(test) {
        return;
    }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = community_plugins::fetch_with_scans().map_err(|e| e.to_string());
        let _ = tx.send(result);
        ctx.request_repaint();
    });
}
fn community_matches(entry: &Entry, search: &str) -> bool {
    let search = search.trim().to_lowercase();
    search.is_empty()
        || [
            entry.name.as_str(),
            entry.author.as_str(),
            entry.version.as_str(),
            entry.description.as_str(),
            entry.description_fr.as_deref().unwrap_or(""),
            entry.license.as_str(),
        ]
        .into_iter()
        .chain(entry.tested_decks.iter().map(String::as_str))
        .any(|field| field.to_lowercase().contains(&search))
}
fn native_audio_switch(audio: &crate::audio::Snapshot, input: bool) -> Option<Key> {
    let mut endpoints = audio.devices.iter().filter(|d| d.input == input);
    let first = endpoints.next()?;
    let second = endpoints.next()?;
    Some(Key {
        label: if input {
            "Basculer les micros"
        } else {
            "Basculer les sorties"
        }
        .into(),
        steps: vec![Step::AudioSwitch {
            first: first.id.clone(),
            second: second.id.clone(),
            input,
            first_label: first.name.clone(),
            second_label: second.name.clone(),
            first_icon: String::new(),
            second_icon: String::new(),
            third: String::new(),
            third_label: String::new(),
            third_icon: String::new(),
        }],
        ..Key::default()
    })
}
/// Plugins installés et plugins détectés dans les dossiers FIFINE / StreamDock / Elgato.
#[derive(Default)]
pub(super) struct Inventory {
    pub installed: Vec<Plugin>,
    pub available: Vec<Plugin>,
    pub built_in: Vec<Plugin>,
    pub protected: Vec<Plugin>,
    pub unavailable: Vec<Plugin>,
}
impl Inventory {
    fn scan() -> Self {
        let mut inventory = Self::default();
        if let Ok(root) = plugin_import::installed_root() {
            inventory.installed = plugin_import::inventory(&root);
        }
        for source in plugin_import::sources() {
            for plugin in plugin_import::inventory(&source) {
                match plugin_import::category(&plugin) {
                    Category::Available => inventory.available.push(plugin),
                    Category::BuiltIn => inventory.built_in.push(plugin),
                    Category::Protected => inventory.protected.push(plugin),
                    Category::NonExecutable => inventory.unavailable.push(plugin),
                }
            }
        }
        inventory
    }
}
fn plugin_type(runtime: &Runtime) -> &'static str {
    match runtime {
        Runtime::Exe(_) | Runtime::Node(_) => crate::i18n::tr("Programme"),
        Runtime::Html(_) => crate::i18n::tr("Web"),
        _ => crate::i18n::tr("Non exécutable"),
    }
}
fn action_count(count: usize) -> String {
    match count {
        1 => crate::i18n::tr("1 action").to_owned(),
        n => crate::i18n::trf("{count} actions", &[("count", &n)]),
    }
}
const FULL: egui::Rect = egui::Rect {
    min: egui::pos2(0.0, 0.0),
    max: egui::pos2(1.0, 1.0),
};
fn row_text(ui: &egui::Ui, at: egui::Pos2, text: &str, font: egui::FontId, color: egui::Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap.max_width = (ui.max_rect().right() - at.x - 24.0).max(20.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(at, galley, color);
}
/// Un plugin : la même ligne que les onglets Actions et Modèles, qui s'étend au clic.
fn fold_row(
    ui: &mut egui::Ui,
    icon: Option<&std::path::Path>,
    fallback: Ico,
    title: &str,
    status: &str,
    warning: bool,
    open: bool,
) -> egui::Response {
    let p = crate::theme::palette(ui.ctx());
    let (r, response) = crate::theme::list_row(ui, 42.0, open, egui::Sense::click());
    let badge = egui::Rect::from_center_size(
        r.left_center() + egui::vec2(24.0, 0.0),
        egui::Vec2::splat(28.0),
    );
    match icon.and_then(|path| super::icon_ui::texture(ui.ctx(), &path.to_string_lossy())) {
        Some(texture) => {
            egui::Image::new((texture.id(), badge.size()))
                .uv(FULL)
                .corner_radius(7)
                .paint_at(ui, badge);
        }
        None => {
            let fill = iconset::family_color(ui.ctx(), fallback).gamma_multiply(0.16);
            ui.painter().rect_filled(badge, 9.0, fill);
            iconset::paint(
                ui.painter(),
                badge.center(),
                20.0,
                fallback,
                fallback.family(),
                1.0,
                0,
            );
        }
    }
    let left = r.min.x + 49.0;
    row_text(
        ui,
        egui::pos2(left, r.min.y + 4.0),
        title,
        crate::theme::strong(13.0),
        p.text_primary,
    );
    row_text(
        ui,
        egui::pos2(left, r.min.y + 23.0),
        status,
        egui::FontId::proportional(12.0),
        if warning { p.warning } else { p.muted },
    );
    let turn = ui.ctx().animate_bool_with_time(
        response.id.with("open"),
        open,
        ui.style().animation_time.min(0.12),
    );
    let center = r.right_center() - egui::vec2(13.0, 0.0);
    let rotation = egui::emath::Rot2::from_angle(turn * std::f32::consts::FRAC_PI_2);
    let points = [(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)]
        .map(|(x, y)| center + rotation * egui::vec2(x, y))
        .to_vec();
    ui.painter().add(egui::Shape::line(
        points,
        egui::Stroke::new(1.6_f32, p.text_tertiary),
    ));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
/// Contenu d'une ligne étendue, aligné sous son titre.
fn unfolded(ui: &mut egui::Ui, id: impl std::hash::Hash, content: impl FnOnce(&mut egui::Ui)) {
    ui.push_id(id, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: 12,
                right: 0,
                top: 2,
                bottom: 8,
            })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                content(ui);
            });
    });
}
fn action_row(ui: &mut egui::Ui, image: &str, name: &str) -> egui::Response {
    let p = crate::theme::palette(ui.ctx());
    let (r, response) = crate::theme::list_row(ui, 36.0, false, egui::Sense::click_and_drag());
    let badge = egui::Rect::from_center_size(
        r.left_center() + egui::vec2(20.0, 0.0),
        egui::Vec2::splat(26.0),
    );
    match super::icon_ui::texture(ui.ctx(), image) {
        Some(texture) => egui::Image::new((texture.id(), badge.size()))
            .corner_radius(6)
            .paint_at(ui, badge),
        None => iconset::paint(
            ui.painter(),
            badge.center(),
            18.0,
            Ico::Plugin,
            Ico::Plugin.family(),
            1.0,
            0,
        ),
    }
    let height = ui.fonts(|f| f.row_height(&egui::FontId::proportional(13.0)));
    row_text(
        ui,
        egui::pos2(r.min.x + 41.0, r.center().y - height / 2.0),
        name,
        egui::FontId::proportional(13.0),
        p.text_primary,
    );
    response
}
fn egui_file_dialog_archive() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            crate::i18n::tr("Plugin Stream Deck"),
            &["streamDeckPlugin", "zip"],
        )
        .pick_file()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_audio_requires_two_real_endpoints_per_direction() {
        let mut audio = crate::audio::Snapshot::default();
        assert!(native_audio_switch(&audio, false).is_none());
        audio.devices.push(crate::audio::Endpoint {
            id: "real-output-a".into(),
            name: "Sortie A".into(),
            input: false,
        });
        audio.devices.push(crate::audio::Endpoint {
            id: "real-input".into(),
            name: "Micro".into(),
            input: true,
        });
        assert!(native_audio_switch(&audio, false).is_none());
        assert!(native_audio_switch(&audio, true).is_none());
        audio.devices.push(crate::audio::Endpoint {
            id: "real-output-b".into(),
            name: "Sortie B".into(),
            input: false,
        });
        let key = native_audio_switch(&audio, false).unwrap();
        assert!(key.plugin.is_none());
        assert!(
            matches!(&key.steps[0],Step::AudioSwitch{first,second,input:false,..} if first=="real-output-a" && second=="real-output-b")
        );
        assert!(native_audio_switch(&audio, true).is_none());
    }
    #[test]
    fn a_plugin_on_a_hidden_page_counts_as_placed() {
        let mut config = crate::model::Config::default();
        assert!(!placed(&config, "fixture.plugin"));
        let mut page = crate::model::Page::new("p2".into(), "Page 2".into(), false);
        page.keys[3].plugin = Some(PluginBinding {
            plugin: "fixture.plugin".into(),
            action: "fixture.action".into(),
            settings: serde_json::json!({}),
            state: 0,
        });
        config.profiles[0].pages.push(page);
        assert!(placed(&config, "fixture.plugin"));
        assert!(!placed(&config, "autre.plugin"));
    }
    #[test]
    fn binding_for_imported_action_roundtrips() {
        let k = Key {
            plugin: Some(PluginBinding {
                plugin: "fixture.plugin".into(),
                action: "fixture.action".into(),
                settings: serde_json::json!({}),
                state: 0,
            }),
            ..Key::default()
        };
        let value = serde_json::to_value(&k).unwrap();
        assert_eq!(
            serde_json::from_value::<Key>(value)
                .unwrap()
                .plugin
                .unwrap()
                .action,
            "fixture.action"
        );
    }
    #[test]
    fn community_search_covers_author_version_license_and_decks() {
        let entry = Entry {
            banner: None,
            captions: vec![],
            captions_fr: vec![],
            id: "x".into(),
            name: "Nom".into(),
            author: "Alice".into(),
            version: "1.2.0".into(),
            description: "Audio".into(),
            description_fr: Some("Son".into()),
            homepage: "https://example.org".into(),
            download: "https://example.org/x.zip".into(),
            sha256: "a".repeat(64),
            license: "MIT".into(),
            tested_decks: vec!["FIFINE D6".into()],
            min_novydeck: "0.8.12".into(),
            uuid: None,
            category: None,
            summary: None,
            summary_fr: None,
            icon: None,
            screenshots: vec![],
            screenshots_fr: vec![],
            actions: vec![],
            tags: vec![],
            requires: None,
            requires_fr: None,
            highlights: Vec::new(),
            highlights_fr: Vec::new(),
            setup: Vec::new(),
            setup_fr: Vec::new(),
            tested_by_novydeck: None,
            requests: vec![],
            compatible: true,
        };
        for query in ["nom", "alice", "1.2", "audio", "son", "mit", "fifine"] {
            assert!(community_matches(&entry, query), "{query}");
        }
        assert!(!community_matches(&entry, "inconnu"));
    }
}

fn report_date(timestamp: u64) -> String {
    let days = (timestamp / 86400) as i64;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    if m <= 2 {
        y += 1;
    }
    format!(
        "{d:02}/{m:02}/{y:04} {:02}:{:02}:{:02}",
        (timestamp % 86400) / 3600,
        (timestamp % 3600) / 60,
        timestamp % 60
    )
}
