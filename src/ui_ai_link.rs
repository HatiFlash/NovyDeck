//! Brancher une IA en un clic : NovyDeck trouve les applications installées, écrit leur réglage,
//! autorise l'accès et vérifie que le connecteur répond.
use super::*;
use crate::mcp_connect::{connect, connector, disconnect, link, Client, Link, Locations};
use std::sync::mpsc::Receiver;

/// Relecture des réglages des applications : ils peuvent changer pendant que l'écran est ouvert.
const REFRESH: Duration = Duration::from_secs(2);

/// Application, débranchement (sinon branchement), résultat à venir.
type Job = (Client, bool, Receiver<Result<(), String>>);

#[derive(Default)]
pub(super) struct AiLinks {
    checked: Option<Instant>,
    /// Application, trouvée sur ce PC, état.
    rows: Vec<(Client, bool, Link)>,
    connector: Option<String>,
    pub(super) job: Option<Job>,
    pub(super) outcome: Option<(Client, Result<(), String>)>,
    /// Dernier appel reçu d'une IA : la preuve que tout fonctionne.
    pub(super) last_call: Option<Instant>,
    /// Faux dossiers utilisateur des tests.
    #[cfg(test)]
    pub(super) fake: Option<PathBuf>,
}

pub(super) fn locations(_links: &AiLinks) -> Result<Locations, String> {
    #[cfg(test)]
    {
        let root = _links.fake.clone().unwrap_or_else(std::env::temp_dir);
        Ok(Locations {
            appdata: root.join("AppData/Roaming"),
            home: root,
        })
    }
    #[cfg(not(test))]
    Locations::system()
}
fn detail(client: Client) -> &'static str {
    match client {
        Client::Desktop => tr("L’application Claude pour Windows"),
        Client::Code => tr("Claude dans le terminal ou l’éditeur"),
        Client::Codex => tr("Application ChatGPT, Codex CLI et extension d’éditeur"),
        Client::Cursor => tr("L’éditeur de code Cursor"),
    }
}
/// Ce qu'il reste à faire dans l'application pour qu'elle voie NovyDeck.
pub(super) fn next_step(client: Client) -> &'static str {
    match client {
        Client::Desktop => tr("Quitte Claude (clic droit sur son icône près de l’horloge, puis Quitter) et rouvre-le : NovyDeck est dans ses outils."),
        Client::Code => tr("Ouvre une nouvelle session Claude Code : NovyDeck est dans ses outils."),
        Client::Codex => tr("Ferme et rouvre ChatGPT ou Codex : NovyDeck est dans ses serveurs MCP."),
        Client::Cursor => tr("Ferme et rouvre Cursor : NovyDeck est dans ses outils."),
    }
}

impl App {
    fn refresh_ai_links(&mut self) {
        if let Some((client, removing, job)) = &self.ai_links.job {
            if let Ok(result) = job.try_recv() {
                let (client, removing) = (*client, *removing);
                self.ai_links.job = None;
                self.ai_links.checked = None;
                self.ai_links.outcome = (!removing || result.is_err()).then_some((client, result));
            }
        }
        if self
            .ai_links
            .checked
            .is_some_and(|at| at.elapsed() < REFRESH)
        {
            return;
        }
        self.ai_links.checked = Some(Instant::now());
        let exe = connector(&self.path);
        let path = std::env::var_os("PATH").filter(|_| !cfg!(test));
        self.ai_links.rows = match locations(&self.ai_links) {
            Ok(places) => Client::ALL
                .into_iter()
                .map(|client| {
                    let state = link(client, &places, exe.as_deref().ok());
                    let found = places.installed(client, path.as_deref());
                    (client, found || state != Link::None, state)
                })
                .collect(),
            Err(_) => Vec::new(),
        };
        // Les applications présentes d'abord ; l'ordre reste le même entre elles.
        self.ai_links.rows.sort_by_key(|(_, found, _)| !found);
        self.ai_links.connector = exe.err();
    }
    /// Une IA installée mais pas encore branchée : l'assistant de premier lancement le propose.
    pub(super) fn ai_ready_to_link(&mut self) -> Option<Client> {
        self.refresh_ai_links();
        if self.ai_links.connector.is_some()
            || self.ai_links.rows.iter().any(|row| row.2 == Link::Ready)
        {
            return None;
        }
        self.ai_links.rows.iter().find(|row| row.1).map(|row| row.0)
    }
    fn start_ai_link(&mut self, ctx: &egui::Context, client: Client, remove: bool) {
        let places = match locations(&self.ai_links) {
            Ok(places) => places,
            Err(error) => {
                self.ai_links.outcome = Some((client, Err(error)));
                return;
            }
        };
        if !remove && !self.assistant.as_ref().is_some_and(|s| s.enabled()) {
            self.set_connected_ai(true);
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let (path, ctx) = (self.path.clone(), ctx.clone());
        // La commande de Claude Code et la vérification prennent quelques secondes.
        std::thread::spawn(move || {
            let _ = tx.send(if remove {
                disconnect(client, &places, &path)
            } else {
                connect(client, &places, &path)
            });
            ctx.request_repaint();
        });
        self.ai_links.outcome = None;
        self.ai_links.job = Some((client, remove, rx));
    }

    /// Les applications IA de ce PC, chacune avec son bouton.
    pub(super) fn ai_clients(&mut self, ui: &mut egui::Ui) {
        self.refresh_ai_links();
        ui.ctx().request_repaint_after(REFRESH);
        let p = theme::palette(ui.ctx());
        let enabled = self.assistant.as_ref().is_some_and(|s| s.enabled());
        let blocked = self.ai_links.connector.is_some() || self.assistant.is_none();
        let busy = self.ai_links.job.as_ref().map(|(client, ..)| *client);
        let mut action = None;
        if let Some(error) = &self.ai_links.connector {
            ui.colored_label(p.danger, error);
        }
        dialog::group(ui, Ico::Connection, tr("Applications IA"), |ui| {
            for (client, found, state) in self.ai_links.rows.clone() {
                let ready = state == Link::Ready;
                let help = match state {
                    Link::Stale => {
                        tr("Le réglage vise un ancien emplacement de NovyDeck.").to_owned()
                    }
                    _ if ready && !enabled => tr("Prêt, mais l’accès est en pause.").to_owned(),
                    _ if found => detail(client).to_owned(),
                    _ => trf("{app} · introuvable sur ce PC", &[("app", &detail(client))]),
                };
                dialog::row(ui, client.name(), &help, |ui| {
                    if busy == Some(client) {
                        ui.label(RichText::new(tr("Branchement…")).color(p.text_secondary));
                        crate::motion::loader(ui, 16.0);
                        return;
                    }
                    let free = busy.is_none() && !blocked;
                    if ready {
                        if ui
                            .add_enabled(free, egui::Button::new(tr("Débrancher")))
                            .clicked()
                        {
                            action = Some((client, true));
                        }
                        if enabled {
                            ui.label(RichText::new(tr("Prêt")).strong().color(p.success));
                            return;
                        }
                    }
                    let text = match state {
                        Link::Stale => tr("Réparer"),
                        Link::Ready => tr("Réactiver"),
                        Link::None => tr("Brancher"),
                    };
                    let button = if found {
                        theme::primary(text)
                    } else {
                        egui::Button::new(text)
                    };
                    if ui.add_enabled(free, button).clicked() {
                        action = Some((client, false));
                    }
                });
            }
        });
        if let Some((client, remove)) = action {
            self.start_ai_link(ui.ctx(), client, remove);
        }
        self.ai_link_outcome(ui, p);
    }
    fn ai_link_outcome(&mut self, ui: &mut egui::Ui, p: theme::Palette) {
        let mut close = false;
        if let Some((client, result)) = &self.ai_links.outcome {
            let name = [("name", &client.name() as &dyn std::fmt::Display)];
            theme::card_frame(p)
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match result {
                        Ok(()) => {
                            ui.label(
                                RichText::new(trf("{name} est relié à NovyDeck", &name))
                                    .font(theme::strong(15.0))
                                    .color(p.success),
                            );
                            ui.add(egui::Label::new(next_step(*client)).wrap());
                            dialog::footer(ui, |ui| {
                                let first = tr("Utilise NovyDeck : lis mes profils, puis propose-moi une touche utile pour l’application que j’utilise le plus.");
                                let copy = theme::primary(tr("Copier une première demande"));
                                if ui.add(copy).on_hover_text(first).clicked() {
                                    ui.ctx().copy_text(first.into());
                                }
                                close = ui.button(tr("Terminé")).clicked();
                            });
                        }
                        Err(error) => {
                            ui.label(
                                RichText::new(trf("Liaison impossible avec {name}", &name))
                                    .font(theme::strong(15.0))
                                    .color(p.danger),
                            );
                            ui.add(egui::Label::new(error).wrap());
                            dialog::hint(
                                ui,
                                tr("Tes autres réglages n’ont pas bougé. Tu peux réessayer."),
                            );
                        }
                    }
                });
        }
        if close {
            self.ai_links.outcome = None;
        }
        if let Some(at) = self.ai_links.last_call {
            let minutes = at.elapsed().as_secs() / 60;
            let text = if minutes == 0 {
                tr("Dernière demande de ton IA : à l’instant").to_owned()
            } else {
                trf(
                    "Dernière demande de ton IA : il y a {minutes} min",
                    &[("minutes", &minutes)],
                )
            };
            ui.label(RichText::new(text).size(12.0).color(p.success));
        }
    }
    pub(super) fn connect_ai_window(&mut self, ctx: &egui::Context) {
        if !self.connect_window {
            return;
        }
        let (mut open, mut more) = (true, false);
        theme::fixed_window(tr("Connecter une IA")).icon(crate::iconset::Ico::Connection)
            .open(&mut open)
            .default_width(560.0)
            .default_height(560.0)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.set_max_width(ui.available_width() - 10.0);
                dialog::intro(ui, tr("Un clic suffit : NovyDeck écrit le réglage de l’application, autorise l’accès et vérifie la liaison. Ton IA propose, et rien ne change sans ton accord."));
                self.ai_clients(ui);
                dialog::footer(ui, |ui| {
                    more = ui.button(tr("Autre application ou ChatGPT web…")).clicked();
                });
            });
        self.connect_window = open && !more;
        if more {
            self.assistant_settings = true;
            self.assistant_tab = 1;
        }
    }
}
