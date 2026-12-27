//! Demandes de plugins : formulaire du magasin, proposition après un import, annonce des sorties.
use super::*;
use crate::elgato::{Found, Need};
use crate::plugin_requests::{self, Ask, Followed, News, Wish};
use egui::{Align, Layout};

/// Rythme de vérification des sorties, seulement si quelqu'un en attend une.
const CHECK: Duration = Duration::from_secs(6 * 3600);

pub(super) enum Update {
    Listed(Result<Vec<Wish>, String>),
    /// Prévenir de la sortie, puis la réponse.
    Form(bool, Result<Vec<Option<Wish>>, String>),
    /// Identifiants d'origine demandés, avec leurs réponses.
    Import(Vec<Ask>, Result<Vec<Option<Wish>>, String>),
    News(News),
}
#[derive(Default)]
enum Status {
    #[default]
    Idle,
    Sending,
    Failed(String),
}
#[derive(Default)]
pub(super) struct Form {
    pub(super) name: String,
    pub(super) about: String,
    link: String,
    notify: bool,
    send: Status,
    done: Option<Wish>,
}
/// Réponse à une demande suivie.
enum Answer {
    Released { id: String, name: String },
    Refused { number: u64, name: String },
}
pub(super) struct Requests {
    pub(super) tx: Sender<Update>,
    rx: Receiver<Update>,
    pub(super) form: Option<Form>,
    /// Demandes existantes ; `None` tant qu'elles ne sont pas chargées.
    pub(super) known: Option<Vec<Wish>>,
    import: Status,
    answers: Vec<Answer>,
    checking: bool,
}
impl Default for Requests {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            form: None,
            known: None,
            import: Status::Idle,
            answers: Vec::new(),
            checking: false,
        }
    }
}
/// Plugins d'un import que rien ne remplace dans NovyDeck.
/// Sans recherche dans le magasin, un plugin absent de ce PC y est peut-être : rien à demander.
fn orphans(needs: &[Need], searched: bool) -> Vec<&Need> {
    needs
        .iter()
        .filter(|need| {
            !need.equivalent
                && (need.found == Found::Protected || searched && need.found == Found::Missing)
        })
        .collect()
}
fn votes(count: u64) -> String {
    if count > 1 {
        trf("{count} demandes", &[("count", &count)])
    } else {
        tr("1 demande").into()
    }
}
fn paragraph(ui: &mut egui::Ui, text: impl Into<egui::RichText>) {
    ui.add(egui::Label::new(text.into()).wrap());
}

impl App {
    fn request_worker(
        &self,
        ctx: &egui::Context,
        work: impl FnOnce(&str) -> Option<Update> + Send + 'static,
    ) {
        let (tx, relay, ctx) = (
            self.requests.tx.clone(),
            self.report_relay.clone(),
            ctx.clone(),
        );
        std::thread::spawn(move || {
            if let Some(update) = work(&relay) {
                let _ = tx.send(update);
                ctx.request_repaint();
            }
        });
    }
    fn follow(&mut self, wish: &Wish, plugin: &str, notify: bool) {
        let list = &mut self.preferences.plugin_requests;
        let known = list
            .iter_mut()
            .find(|f| f.number == wish.number && (plugin.is_empty() || f.plugin == plugin));
        // Déjà refusée : la réponse est donnée tout de suite, pas annoncée plus tard.
        let refused = wish.state == "refused";
        match known {
            Some(followed) => followed.notify |= notify,
            None => {
                if list.len() >= 500 {
                    list.remove(0);
                }
                list.push(Followed {
                    number: wish.number,
                    name: wish.name.clone(),
                    plugin: plugin.into(),
                    notify,
                    answered: refused,
                    refused,
                });
            }
        }
    }
    /// Traite les réponses et surveille les sorties attendues.
    pub(super) fn requests_tick(&mut self, ctx: &egui::Context) {
        while let Ok(update) = self.requests.rx.try_recv() {
            match update {
                Update::Listed(result) => {
                    self.requests.known = Some(result.unwrap_or_default());
                }
                Update::Form(notify, result) => {
                    let answer = result.and_then(|list| {
                        let first = list.into_iter().next().flatten();
                        first.ok_or_else(|| {
                            tr("trop de demandes reçues, réessaie plus tard").to_owned()
                        })
                    });
                    match answer {
                        Ok(wish) => {
                            self.follow(&wish, "", notify);
                            self.save_preferences();
                            if let Some(form) = &mut self.requests.form {
                                form.send = Status::Idle;
                                form.done = Some(wish);
                            }
                        }
                        Err(error) => {
                            if let Some(form) = &mut self.requests.form {
                                form.send = Status::Failed(error);
                            }
                        }
                    }
                }
                Update::Import(asks, result) => {
                    self.requests.import = match result {
                        Ok(list) => {
                            let mut missed = false;
                            for (ask, wish) in asks.iter().zip(list) {
                                match wish {
                                    Some(wish) => self.follow(&wish, &ask.plugin, false),
                                    None => missed = true,
                                }
                            }
                            self.save_preferences();
                            if missed {
                                Status::Failed(
                                    tr("trop de demandes reçues, réessaie plus tard").into(),
                                )
                            } else {
                                Status::Idle
                            }
                        }
                        Err(error) => Status::Failed(error),
                    };
                }
                Update::News(news) => self.announce(news),
            }
        }
        let waiting = |f: &Followed| f.notify && !f.answered;
        if !self.requests.checking
            // Les tests n'accèdent jamais au réseau.
            && !cfg!(test)
            && !self.report_relay.is_empty()
            && self.preferences.plugin_requests.iter().any(waiting)
        {
            self.requests.checking = true;
            let (tx, relay, ctx) = (
                self.requests.tx.clone(),
                self.report_relay.clone(),
                ctx.clone(),
            );
            std::thread::spawn(move || loop {
                // Hors ligne : nouvel essai au prochain passage, sans déranger.
                if let Ok(news) = plugin_requests::news(&relay) {
                    if tx.send(Update::News(news)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
                std::thread::sleep(CHECK);
            });
        }
    }
    fn announce(&mut self, news: News) {
        let released = news.released();
        let mut answers = Vec::new();
        for followed in &mut self.preferences.plugin_requests {
            if !followed.notify || followed.answered {
                continue;
            }
            if let Some((id, name)) = released.get(&followed.number) {
                followed.answered = true;
                let same = |answer: &Answer| matches!(answer, Answer::Released { id: known, .. } if known == id);
                if !answers.iter().any(same) {
                    answers.push(Answer::Released {
                        id: id.clone(),
                        name: name.clone(),
                    });
                }
            } else if news.refused.contains(&followed.number) {
                (followed.answered, followed.refused) = (true, true);
                answers.push(Answer::Refused {
                    number: followed.number,
                    name: followed.name.clone(),
                });
            }
        }
        if answers.is_empty() {
            return;
        }
        self.save_preferences();
        // Le magasin déjà chargé ne connaît pas encore le nouveau plugin.
        plugin_store_ui::community_state()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entries = news.entries;
        for answer in &answers {
            let Answer::Released { id, name } = answer else {
                continue;
            };
            let text = trf(
                "{name} est maintenant dans le magasin de plugins.",
                &[("name", name)],
            );
            self.log(text.clone());
            if let Some(desktop) = self.desktop.as_ref().filter(|_| self.tray_ready) {
                let _ = desktop.tx.send(crate::desktop::Command::Released(
                    tr("Le plugin demandé est sorti").into(),
                    text,
                    (id.clone(), name.clone()),
                ));
            }
        }
        self.requests.answers.extend(answers);
    }
    /// Notification ou bouton : ouvre la fiche du plugin dans le magasin.
    pub(super) fn open_released(&mut self, id: &str, name: &str) {
        self.requests
            .answers
            .retain(|answer| !matches!(answer, Answer::Released { id: known, .. } if known == id));
        self.requests.form = None;
        plugin_market_ui::look_for(id, name);
    }

    /// Ouvre le formulaire, avec ce qui était cherché dans le magasin.
    pub(super) fn open_request(&mut self, ctx: &egui::Context, name: &str) {
        self.requests.form = Some(Form {
            name: name.trim().chars().take(80).collect(),
            notify: true,
            ..Form::default()
        });
        self.request_worker(ctx, |relay| {
            let list = plugin_requests::list(relay).map_err(|e| e.to_string());
            Some(Update::Listed(list))
        });
    }
    fn send_form(&mut self, ctx: &egui::Context, number: Option<u64>) {
        let Some(form) = &mut self.requests.form else {
            return;
        };
        let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let ask = Ask {
            number,
            name: if number.is_some() {
                String::new()
            } else {
                line(&form.name)
            },
            about: form.about.trim().chars().take(2000).collect(),
            link: line(&form.link).chars().take(200).collect(),
            ..Ask::default()
        };
        form.send = Status::Sending;
        let notify = form.notify;
        self.request_worker(ctx, move |relay| {
            let sent = plugin_requests::send(relay, &[ask]).map_err(|e| e.to_string());
            Some(Update::Form(notify, sent))
        });
    }
    pub(super) fn requests_windows(&mut self, ctx: &egui::Context) {
        self.request_form(ctx);
        if self.requests.form.is_none() && !self.import.is_open() && !self.welcome.is_open() {
            self.request_answer(ctx);
        }
    }
    fn request_answer(&mut self, ctx: &egui::Context) {
        let Some(answer) = self.requests.answers.first() else {
            return;
        };
        let (mut open, mut later, mut go) = (true, false, false);
        let (title, text, button) = match answer {
            Answer::Released { name, .. } => (
                tr("Le plugin demandé est sorti"),
                trf(
                    "{name} est maintenant dans le magasin de plugins.",
                    &[("name", name)],
                ),
                tr("Voir dans le magasin"),
            ),
            Answer::Refused { name, .. } => (
                tr("Un plugin demandé ne sera pas fait"),
                trf(
                    "« {name} » ne pourra pas être proposé dans NovyDeck. La raison est donnée sur la page de la demande.",
                    &[("name", name)],
                ),
                tr("Voir la réponse"),
            ),
        };
        let icon = match answer {
            Answer::Released { .. } => Ico::Store,
            Answer::Refused { .. } => Ico::Info,
        };
        theme::fixed_window(title)
            .icon(icon)
            .id(egui::Id::new("plugin_request_answer"))
            .open(&mut open)
            .default_width(400.0)
            .show(ctx, |ui| {
                paragraph(ui, text);
                dialog::footer(ui, |ui| {
                    go = ui.add(theme::primary(button)).clicked();
                    later = ui.button(tr("Plus tard")).clicked();
                });
            });
        if !(go || later || !open) {
            return;
        }
        match self.requests.answers.remove(0) {
            Answer::Released { id, name } if go => self.open_released(&id, &name),
            Answer::Refused { number, .. } if go => ctx.open_url(egui::OpenUrl::new_tab(format!(
                "https://github.com/HatiFlash/NovyDeck/issues/{number}"
            ))),
            _ => {}
        }
    }
    fn request_form(&mut self, ctx: &egui::Context) {
        let Some(mut form) = self.requests.form.take() else {
            return;
        };
        let p = theme::palette(ctx);
        let (mut open, mut close, mut send) = (true, false, None);
        let mut show = None;
        theme::fixed_window(tr("Demander un plugin")).icon(crate::iconset::Ico::Plugin)
            .id(egui::Id::new("plugin_request_form"))
            .open(&mut open)
            .default_width(if form.done.is_some() { 440.0 } else { 560.0 })
            .show(ctx, |ui| {
                if let Some(wish) = &form.done {
                    let (icon, title, text) = if wish.state == "refused" {
                        (Some(Ico::Info), tr("Demande déjà étudiée"), tr("Ce plugin ne pourra pas être proposé."))
                    } else if wish.already {
                        (Some(Ico::Info), tr("Déjà demandé"), tr("Tu as déjà demandé ce plugin : ta voix est déjà comptée."))
                    } else {
                        (None, tr("Demande envoyée"), tr("Le créateur de NovyDeck essaiera de le proposer dans le magasin dès que possible."))
                    };
                    dialog::outcome(ui, icon, title, text);
                    ui.add_space(8.0);
                    dialog::chip(
                        ui,
                        Ico::Plugin,
                        &format!("{} · {}", wish.name, votes(wish.votes)),
                    );
                    if form.notify && wish.state != "refused" {
                        dialog::chip(ui, Ico::Notify, tr("NovyDeck te préviendra à sa sortie."));
                    }
                    dialog::footer(ui, |ui| {
                        close = ui.add(theme::primary(tr("Terminé"))).clicked();
                    });
                    return;
                }
                ui.set_min_width(540.0);
                let sending = matches!(form.send, Status::Sending);
                egui::ScrollArea::vertical().max_height(440.0).show(ui, |ui| {
                    ui.set_max_width(ui.available_width() - 12.0);
                    if sending {
                        ui.disable();
                    }
                    dialog::intro(ui, tr("Décris le plugin qui te manque. La demande est publique, sans ton nom : n’y écris rien de personnel. Un PC compte pour une voix."));
                    ui.add_space(4.0);
                    dialog::label(ui, tr("Nom du plugin ou du logiciel"));
                    dialog::field(
                        ui,
                        egui::TextEdit::singleline(&mut form.name)
                            .char_limit(80)
                            .desired_width(f32::INFINITY),
                    );
                    self.request_matches(ui, &form, &mut send, &mut show);
                    ui.add_space(6.0);
                    dialog::label(ui, tr("Ce qu’il doit faire sur tes touches"));
                    dialog::field(
                        ui,
                        egui::TextEdit::multiline(&mut form.about)
                            .char_limit(2000)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);
                    dialog::label(ui, tr("Lien vers le logiciel (facultatif)"));
                    dialog::field(
                        ui,
                        egui::TextEdit::singleline(&mut form.link)
                            .char_limit(200)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(4.0);
                    let publish = tr("Tu sais programmer ? Publie ton propre plugin.");
                    if ui.link(publish).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(
                            crate::community_plugins::CONTRIBUTE_URL,
                        ));
                    }
                });
                ui.add_enabled_ui(!sending, |ui| {
                    ui.add_space(4.0);
                    dialog::switch(
                        ui,
                        &mut form.notify,
                        tr("Me prévenir quand il sort"),
                        tr("NovyDeck regarde alors le magasin de temps en temps, quand il est ouvert."),
                    );
                });
                if let Status::Failed(error) = &form.send {
                    let text = trf("Demande non envoyée : {error}", &[("error", error)]);
                    paragraph(ui, RichText::new(text).color(p.danger));
                }
                if sending {
                    motion::loading(ui, tr("Envoi de la demande…"));
                }
                dialog::footer(ui, |ui| {
                    let letters = form.name.chars().filter(|c| c.is_alphanumeric()).count();
                    // Une seule voix par personne ; le relais le vérifie aussi.
                    let mine = self.preferences.plugin_requests.iter().any(|followed| {
                        let fold = super::extras::fold;
                        plugin_requests::same_name(&form.name, &followed.name, fold)
                    });
                    let ready =
                        !mine && letters >= 2 && form.about.trim().chars().count() >= 10;
                    let reason = if mine {
                        tr("Tu as déjà demandé ce plugin : ta voix est déjà comptée.")
                    } else {
                        tr("Donne un nom et quelques mots sur ce qu’il doit faire.")
                    };
                    let button = theme::primary(tr("Envoyer la demande"));
                    if ui
                        .add_enabled(ready && !sending, button)
                        .on_disabled_hover_text(reason)
                        .clicked()
                    {
                        send = Some(None);
                    }
                    close = ui.button(tr("Annuler")).clicked();
                });
            });
        if open && !close {
            self.requests.form = Some(form);
        }
        if let Some((id, name)) = show {
            self.open_released(&id, &name);
        } else if let Some(number) = send {
            self.send_form(ctx, number);
        }
    }
    /// Plugins du magasin et demandes qui ressemblent à ce qui est écrit : une voix suffit alors.
    fn request_matches(
        &self,
        ui: &mut egui::Ui,
        form: &Form,
        send: &mut Option<Option<u64>>,
        show: &mut Option<(String, String)>,
    ) {
        let p = theme::palette(ui.ctx());
        let score = |known: &str| {
            plugin_requests::likeness(&form.name, &form.about, known, super::extras::fold)
        };
        let empty = form.name.trim().is_empty() && form.about.trim().is_empty();
        let mut ready: Vec<_> = plugin_store_ui::community_state()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entries
            .iter()
            .map(|entry| (score(&entry.name), entry.id.clone(), entry.name.clone()))
            .filter(|(score, ..)| !empty && *score >= 0.5)
            .collect();
        ready.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, id, name) in ready.into_iter().take(2) {
            theme::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&name).strong().color(p.ink));
                    theme::status_badge(ui, tr("Déjà dans le magasin"), p.success);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(theme::primary(tr("Voir"))).clicked() {
                            *show = Some((id, name));
                        }
                    });
                });
            });
        }
        let Some(known) = &self.requests.known else {
            return;
        };
        let mut close: Vec<_> = known
            .iter()
            // Satisfaite : le plugin est déjà proposé plus haut. Refusée : à dire seulement à qui le cherche.
            .filter(|wish| wish.state == "open" || wish.state == "refused" && !empty)
            .map(|wish| (if empty { 1.0 } else { score(&wish.name) }, wish))
            .filter(|(score, _)| *score >= 0.5)
            .collect();
        // Le relais classe déjà par nombre de demandes ; le tri garde cet ordre à égalité.
        close.sort_by(|a, b| b.0.total_cmp(&a.0));
        if close.is_empty() {
            return;
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(if empty {
                tr("Les plus demandés")
            } else {
                tr("C’est la même idée ? Ajoute ta voix.")
            })
            .strong()
            .color(p.ink),
        );
        for (_, wish) in close.into_iter().take(3) {
            theme::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&wish.name).strong().color(p.ink));
                    ui.label(RichText::new(votes(wish.votes)).color(p.text_secondary));
                    let mine = |f: &Followed| f.number == wish.number;
                    if wish.state == "refused" {
                        theme::status_badge(ui, tr("Impossible à faire"), p.danger);
                    } else if self.preferences.plugin_requests.iter().any(mine) {
                        theme::status_badge(ui, tr("Déjà demandé par toi"), p.success);
                    } else {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(theme::primary(tr("Moi aussi"))).clicked() {
                                *send = Some(Some(wish.number));
                            }
                        });
                    }
                });
                if !wish.about.is_empty() {
                    let about = RichText::new(&wish.about).small().color(p.text_tertiary);
                    ui.add(egui::Label::new(about).truncate());
                }
            });
        }
    }

    /// Après un import : propose de demander les plugins que rien ne remplace.
    pub(super) fn request_after_import(
        &mut self,
        ui: &mut egui::Ui,
        needs: &[Need],
        searched: bool,
    ) -> Option<(String, String)> {
        let p = theme::palette(ui.ctx());
        let mut list = orphans(needs, searched);
        // Un relais absent (test, version modifiée) : rien à promettre.
        if list.is_empty() || self.report_relay.is_empty() {
            return None;
        }
        // Le magasin a peut-être déjà ce plugin sous un autre nom ; l'import vient de le consulter.
        let mut show = None;
        if searched {
            self.market_poll();
            let mut store = plugin_store_ui::community_state()
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if !store.asked && !cfg!(test) {
                store.asked = true;
                plugin_store_ui::start_community_fetch(&mut store, ui.ctx());
            }
            if store.loading && store.entries.is_empty() {
                motion::loading(ui, tr("Chargement de la bibliothèque…"));
                return None;
            }
            list.retain(|need| {
                let same = |entry: &&crate::community_plugins::Entry| {
                    plugin_requests::same_name(&need.name, &entry.name, super::extras::fold)
                };
                let Some(entry) = store.entries.iter().find(same) else {
                    return true;
                };
                theme::card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&entry.name).strong().color(p.ink));
                        theme::status_badge(ui, tr("Déjà dans le magasin"), p.success);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let button = theme::primary(tr("Voir dans le magasin"));
                            if ui.add(button).clicked() {
                                show = Some((entry.id.clone(), entry.name.clone()));
                            }
                        });
                    });
                    let text = trf(
                        "Il fait le même travail que « {name} » : ses touches sont à poser de nouveau.",
                        &[("name", &need.name)],
                    );
                    paragraph(ui, RichText::new(text).color(p.text_secondary));
                });
                ui.add_space(4.0);
                false
            });
            if list.is_empty() {
                return show;
            }
        }
        let asked = |need: &Need| {
            let mut mine = self.preferences.plugin_requests.iter();
            mine.find(|f| f.plugin == need.plugin)
        };
        let missing: Vec<&Need> = list
            .iter()
            .copied()
            .filter(|n| asked(n).is_none())
            .collect();
        let done: Vec<&Followed> = list.iter().filter_map(|need| asked(need)).collect();
        let expected = done.iter().filter(|f| !f.answered).count();
        let watched = done.iter().all(|f| f.notify || f.answered);
        let (mut ask, mut watch) = (false, false);
        theme::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(tr("Pas encore d’équivalent dans NovyDeck"))
                    .strong()
                    .color(p.ink),
            );
            if !missing.is_empty() {
                for need in &missing {
                    let actions = need.actions.join(", ");
                    paragraph(
                        ui,
                        RichText::new(format!("{} — {actions}", need.name)).color(p.text_secondary),
                    );
                }
                paragraph(ui, tr("Tu peux demander leur création. Ces noms iront sur une page publique, sans ton nom ni tes réglages. Un code anonyme évite de compter deux fois le même PC."));
                match &self.requests.import {
                    Status::Sending => motion::loading(ui, tr("Envoi de la demande…")),
                    state => {
                        if let Status::Failed(error) = state {
                            let text =
                                trf("Demande non envoyée : {error}", &[("error", error)]);
                            paragraph(ui, RichText::new(text).color(p.danger));
                        }
                        ask = ui.add(theme::primary(tr("Demander ces plugins"))).clicked();
                    }
                }
            }
            if !done.is_empty() {
                let names: Vec<&str> = done.iter().map(|f| f.name.as_str()).collect();
                paragraph(
                    ui,
                    RichText::new(names.join(", ")).color(p.text_secondary),
                );
            }
            if expected > 0 {
                paragraph(ui, tr("Demande envoyée. Le créateur de NovyDeck essaiera de le proposer dans le magasin dès que possible."));
                if watched {
                    ui.label(
                        RichText::new(tr("NovyDeck te préviendra à sa sortie.")).color(p.success),
                    );
                } else {
                    watch = ui.button(tr("Me prévenir quand il sort")).clicked();
                }
            }
            if done.iter().any(|f| f.answered && !f.refused) {
                paragraph(ui, tr("Un plugin demandé est déjà sorti : cherche-le dans le magasin."));
            }
            if done.iter().any(|f| f.refused) {
                paragraph(ui, tr("Cette demande a déjà été étudiée : ce plugin ne pourra pas être proposé."));
            }
        });
        if ask {
            let asks: Vec<Ask> = missing
                .iter()
                .map(|need| Ask {
                    name: need.name.clone(),
                    plugin: need.plugin.clone(),
                    used: need.actions.clone(),
                    offered: need.offered.clone(),
                    ..Ask::default()
                })
                .collect();
            self.requests.import = Status::Sending;
            self.request_worker(ui.ctx(), move |relay| {
                let sent = plugin_requests::send(relay, &asks).map_err(|e| e.to_string());
                Some(Update::Import(asks, sent))
            });
        }
        if watch {
            let plugins: Vec<String> = list.iter().map(|need| need.plugin.clone()).collect();
            for followed in &mut self.preferences.plugin_requests {
                followed.notify |= plugins.contains(&followed.plugin);
            }
            self.save_preferences();
        }
        show
    }
}
