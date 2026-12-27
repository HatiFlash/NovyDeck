use super::*;
#[path = "ui_workshop_library.rs"]
mod library;
pub(super) use library::fold;
use library::matches_palette;

// These two presets send hotkeys; Discord does not report its real mute state.
pub(super) fn discord_shortcut(key: &Key) -> Option<&str> {
    let expected = match key.label.as_str() {
        "Discord : Micro" => "CTRL+SHIFT+F13",
        "Discord : Casque" => "CTRL+SHIFT+F14",
        _ => return None,
    };
    match key.steps.as_slice() {
        [Step::Hotkey { keys }] if keys == expected => Some(keys.as_str()),
        _ => None,
    }
}

#[cfg(test)]
mod discord_assistant_tests {
    use super::*;
    #[test]
    fn only_original_discord_shortcuts_show_the_assistant() {
        let mut key = Key {
            label: "Discord : Micro".into(),
            steps: vec![Step::Hotkey {
                keys: "CTRL+SHIFT+F13".into(),
            }],
            ..Key::default()
        };
        assert_eq!(discord_shortcut(&key), Some("CTRL+SHIFT+F13"));
        key.steps = vec![Step::Hotkey {
            keys: "CTRL+SHIFT+F14".into(),
        }];
        assert_eq!(discord_shortcut(&key), None);
        key.label = "Discord : Casque".into();
        assert_eq!(discord_shortcut(&key), Some("CTRL+SHIFT+F14"));
        key.steps.push(Step::Delay { ms: 1 });
        assert_eq!(discord_shortcut(&key), None);
    }
}
pub(super) fn step_mut<'a>(steps: &'a mut [Step], path: &[usize]) -> Option<&'a mut Step> {
    let step = steps.get_mut(*path.first()?)?.active_mut();
    if path.len() == 1 {
        return Some(step);
    }
    let branch = *path.get(1)?;
    let children = match step {
        Step::Repeat { steps, .. } if branch == 0 => steps,
        Step::Toggle { a, b } => {
            if branch == 0 {
                a
            } else {
                b
            }
        }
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
        } => {
            if branch == 0 {
                then_steps
            } else {
                else_steps
            }
        }
        _ => return None,
    };
    step_mut(children, &path[2..])
}
fn plugin_step(plugin: &crate::plugins::Plugin, action: &crate::plugins::Action) -> Step {
    Step::PluginAction {
        plugin: plugin.uuid.clone(),
        action: action.uuid.clone(),
        settings: serde_json::json!({}),
        label: action.name.clone(),
    }
}
/// Bloc Action de plugin à insérer pour une entrée glissée depuis la bibliothèque (si le plugin est toujours installé).
fn palette_plugin_step(
    plugins: &[crate::plugins::Plugin],
    plugin: &str,
    action: &str,
) -> Option<Step> {
    let owner = plugins.iter().find(|p| p.uuid == plugin)?;
    let entry = owner.actions.iter().find(|a| a.uuid == action)?;
    Some(plugin_step(owner, entry))
}
fn plugin_choices_menu(
    ui: &mut egui::Ui,
    plugins: &[crate::plugins::Plugin],
    search: &str,
) -> Option<Step> {
    // Le défilement appartient au menu parent (`scrolling_menu`) : un second viewport imbriqué
    // serait lui aussi coupé par le bas de la fenêtre.
    ui.set_max_width(ui.available_width().min(320.0));
    plugin_choices(ui, plugins, search)
}
/// Hauteur maximale d'un menu déroulant : toute la fenêtre moins une marge. Le popup egui est
/// contraint à l'écran et remonte donc au lieu d'être coupé ; le surplus défile à la molette.
pub(super) fn menu_max_height(ctx: &egui::Context) -> f32 {
    (ctx.screen_rect().height() - 40.0).max(120.0)
}
/// `menu_button` dont le contenu défile dans la fenêtre au lieu de sortir de l'écran.
fn scrolling_menu(
    ui: &mut egui::Ui,
    title: impl Into<egui::WidgetText>,
    id: &'static str,
    add: impl FnOnce(&mut egui::Ui),
) {
    ui.menu_button(title, |ui| {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.close_menu();
        }
        let height = menu_max_height(ui.ctx());
        egui::ScrollArea::vertical()
            .id_salt(id)
            .max_height(height)
            .show(ui, add);
    });
}
fn plugin_choices(
    ui: &mut egui::Ui,
    plugins: &[crate::plugins::Plugin],
    search: &str,
) -> Option<Step> {
    let mut chosen = None;
    let needle = search.trim().to_lowercase();
    let eligible = plugins
        .iter()
        .filter(|p| {
            p.prerequisite.is_none()
                && matches!(
                    p.runtime,
                    crate::plugins::Runtime::Exe(_)
                        | crate::plugins::Runtime::Node(_)
                        | crate::plugins::Runtime::Html(_)
                )
        })
        .collect::<Vec<_>>();
    if eligible.is_empty() {
        return None;
    }
    egui::CollapsingHeader::new(crate::i18n::tr("Plugins"))
        .default_open(!search.is_empty())
        .show(ui, |ui| {
            // The workshop palette already owns its bounded scroll viewport.
            // A second nested viewport clips wrapped action labels near the bottom.
            for plugin in eligible {
                let plugin_name = plugin.display_name();
                let mut actions = plugin.actions.iter().collect::<Vec<_>>();
                actions.sort_by(|a, b| {
                    a.display_name()
                        .to_lowercase()
                        .cmp(&b.display_name().to_lowercase())
                        .then_with(|| a.uuid.cmp(&b.uuid))
                });
                let matching = actions
                    .into_iter()
                    .filter(|a| {
                        needle.is_empty()
                            || format!("{plugin_name} {} {} {}", a.display_name(), a.name, a.uuid)
                                .to_lowercase()
                                .contains(&needle)
                    })
                    .collect::<Vec<_>>();
                if matching.is_empty() {
                    continue;
                }
                ui.push_id(&plugin.uuid, |ui| {
                    egui::CollapsingHeader::new(plugin_name)
                        .id_salt(("workshop_plugin", &plugin.uuid))
                        .default_open(!search.is_empty())
                        .show(ui, |ui| {
                            for action in matching {
                                let title = action.display_name();
                                ui.push_id(&action.uuid, |ui| {
                                    ui.horizontal(|ui| {
                                        if let Some(texture) =
                                            action.icon.as_ref().or(plugin.icon.as_ref()).and_then(
                                                |p| {
                                                    super::icon_ui::texture(
                                                        ui.ctx(),
                                                        &p.to_string_lossy(),
                                                    )
                                                },
                                            )
                                        {
                                            ui.image((texture.id(), egui::vec2(16.0, 16.0)));
                                        }
                                        if ui
                                            .add(egui::Button::new(title).wrap())
                                            .on_hover_text(title)
                                            .clicked()
                                        {
                                            chosen = Some(plugin_step(plugin, action));
                                            ui.close_menu();
                                        }
                                    })
                                });
                            }
                        });
                });
            }
        });
    chosen
}
fn plugin_fields(
    ui: &mut egui::Ui,
    step: &mut Step,
    config: &crate::model::Config,
    plugins: &[crate::plugins::Plugin],
    advanced: bool,
    path: &[usize],
) -> bool {
    let Step::PluginAction {
        plugin,
        action,
        settings,
        label,
    } = step
    else {
        return false;
    };
    let mut changed = false;
    if *plugin == "com.novydeck.googlehome" && *action == "com.novydeck.googlehome.control" {
        let mode = settings.get("mode").and_then(serde_json::Value::as_str);
        let mut selected = match mode {
            Some("on") => 0,
            Some("off") => 1,
            Some("toggle") => 2,
            Some("brightness") => 3,
            _ => 4,
        };
        ui.horizontal(|ui| {
            ui.label(crate::i18n::tr("État à l’appui"));
            egui::ComboBox::from_id_salt(ui.id().with("googlehome-mode"))
                .selected_text(match selected {
                    0 => crate::i18n::tr("Allumer"),
                    1 => crate::i18n::tr("Éteindre"),
                    2 => crate::i18n::tr("Basculer"),
                    3 => crate::i18n::tr("Luminosité (réglages du plugin)"),
                    _ => crate::i18n::tr("À configurer"),
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut selected, 0, crate::i18n::tr("Allumer"));
                    ui.selectable_value(&mut selected, 1, crate::i18n::tr("Éteindre"));
                    ui.selectable_value(&mut selected, 2, crate::i18n::tr("Basculer"));
                });
        });
        // Do not silently turn an unconfigured or brightness action into a toggle.
        if selected < 3 {
            let value = ["on", "off", "toggle"][selected];
            if mode != Some(value) {
                settings["mode"] = serde_json::Value::String(value.into());
                changed = true;
            }
        }
    }
    if let Some(p) = plugins.iter().find(|p| p.uuid == *plugin) {
        if let Some(a) = p.actions.iter().find(|a| a.uuid == *action) {
            ui.label(format!("{} › {}", p.display_name(), a.display_name()));
        } else {
            ui.colored_label(
                theme::palette(ui.ctx()).warning,
                crate::i18n::tr("Action de plugin introuvable"),
            );
        }
    } else {
        ui.colored_label(
            theme::palette(ui.ctx()).warning,
            crate::i18n::tr("Plugin introuvable"),
        );
    }
    let available = plugins.iter().any(|p| {
        p.uuid == *plugin
            && p.prerequisite.is_none()
            && p.actions.iter().any(|a| {
                a.uuid == *action && a.inspector.as_ref().or(p.inspector.as_ref()).is_some()
            })
    });
    if ui
        .add_enabled(
            available,
            egui::Button::new(crate::i18n::tr("Réglages du plugin")),
        )
        .on_disabled_hover_text(crate::i18n::tr("Inspecteur du plugin indisponible"))
        .clicked()
    {
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new("plugin_block_open"), path.to_vec()));
    }
    if *plugin == "com.novydeck.googlehome" && *action == "com.novydeck.googlehome.control" {
        if settings["scope"] == "group" {
            let count = settings["targets"].as_array().map_or(0, Vec::len);
            ui.label(crate::i18n::trf(
                "Groupe : {count} appareils",
                &[("count", &count)],
            ));
        } else {
            ui.label(crate::i18n::tr(
                "Plusieurs appareils : Réglages du plugin → Commander → Groupe.",
            ));
        }
    }
    ui.menu_button(
        crate::i18n::tr("Copier les réglages d'une touche…"),
        |ui| {
            for (index, key) in config.keys().iter().enumerate() {
                if let Some(binding) = key
                    .plugin
                    .as_ref()
                    .filter(|b| b.plugin == *plugin && b.action == *action)
                {
                    let title = crate::i18n::trf(
                        "Touche {index} : {label}",
                        &[("index", &(index + 1)), ("label", &key.label)],
                    );
                    if ui.button(title).clicked() {
                        *settings = binding.settings.clone();
                        changed = true;
                        ui.close_menu();
                    }
                }
            }
        },
    );
    if advanced {
        ui.label(crate::i18n::tr("Réglages JSON (objet)"));
        let id = ui
            .id()
            .with(("plugin-json", plugin.as_str(), action.as_str()));
        let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| {
            serde_json::to_string_pretty(settings).unwrap_or_else(|_| "{}".into())
        });
        if ui
            .add(egui::TextEdit::multiline(&mut text).desired_rows(4))
            .changed()
        {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                if value.is_object() {
                    *settings = value;
                    changed = true;
                }
            }
            ui.data_mut(|d| d.insert_temp(id, text.clone()));
        }
        if !serde_json::from_str::<serde_json::Value>(&text).is_ok_and(|v| v.is_object()) {
            ui.colored_label(
                theme::palette(ui.ctx()).warning,
                crate::i18n::tr("Un objet JSON valide est requis."),
            );
        }
    }
    let _ = label;
    changed
}
/// Chaque bloc n'apparaît qu'une fois ; les numéros à partir de 100 sont des blocs déjà réglés.
pub(super) const BLOCK_CATEGORIES: &[(&str, &[usize])] = &[
    ("Clavier", &[0, 45, 100, 101, 102, 103, 104, 105, 106, 107]),
    ("Souris", &[27, 28, 29]),
    ("Texte", &[1, 43, 44]),
    ("Applications et sites", &[2, 3, 122, 123, 124]),
    ("Fenêtres", &[46, 26, 6, 115, 116]),
    ("Système", &[108, 109, 110, 111, 112, 113, 114, 32, 33]),
    (
        "Médias et audio",
        &[4, 117, 118, 119, 120, 121, 13, 37, 38, 30, 31],
    ),
    ("Attendre", &[5, 40]),
    ("Logique et répétitions", &[39, 14, 15, 36]),
    ("Variables", &[16, 17, 42]),
    ("Notifications", &[41]),
    ("Streaming", &[19, 20, 21, 22, 23, 24, 25]),
    ("Réseau", &[34, 35]),
    ("Widgets", &[47, 48, 49, 50, 51, 52]),
    ("Navigation NovyDeck", &[7, 8, 9, 10, 11]),
    ("Avancé / AutoHotkey", &[18]),
];
pub(super) fn block_name(kind: usize) -> &'static str {
    if let Some(ready) = crate::automation::ready(kind) {
        return catalog::display_name(ready.name);
    }
    match kind {
        0 => crate::i18n::tr("Raccourci clavier"),
        1 => crate::i18n::tr("Saisir du texte"),
        2 => crate::i18n::tr("Application"),
        3 => crate::i18n::tr("Site web"),
        4 => crate::i18n::tr("Média / volume"),
        5 => crate::i18n::tr("Attendre"),
        6 => crate::i18n::tr("Attendre une fenêtre"),
        7 => crate::i18n::tr("Changer de profil"),
        8 => crate::i18n::tr("Page suivante"),
        9 => crate::i18n::tr("Page précédente"),
        10 => crate::i18n::tr("Retour au dossier"),
        11 => crate::i18n::tr("Page 1"),
        12 => crate::i18n::tr("Créer un dossier"),
        13 => crate::i18n::tr("Basculer l’audio"),
        14 => crate::i18n::tr("Si une fenêtre est ouverte"),
        15 => crate::i18n::tr("Répéter des blocs"),
        16 => crate::i18n::tr("Définir une variable"),
        17 => crate::i18n::tr("Si une variable correspond"),
        18 => crate::i18n::tr("Script AutoHotkey"),
        19 => crate::i18n::tr("OBS : scène"),
        20 => crate::i18n::tr("OBS : enregistrement"),
        21 => crate::i18n::tr("OBS : diffusion"),
        22 => crate::i18n::tr("OBS : caméra"),
        23 => crate::i18n::tr("OBS : replay"),
        24 => crate::i18n::tr("OBS : micro"),
        25 => crate::i18n::tr("OBS : source"),
        26 => crate::i18n::tr("Fermer la fenêtre active"),
        27 => crate::i18n::tr("Clic souris"),
        28 => crate::i18n::tr("Déplacer la souris"),
        29 => crate::i18n::tr("Défilement souris"),
        30 => crate::i18n::tr("Jouer un son"),
        31 => crate::i18n::tr("Arrêter les sons"),
        32 => crate::i18n::tr("Luminosité du périphérique"),
        33 => crate::i18n::tr("Veille du périphérique"),
        47 => crate::i18n::tr("Widget : heure"),
        48 => crate::i18n::tr("Widget : date"),
        49 => crate::i18n::tr("Widget : processeur"),
        50 => crate::i18n::tr("Widget : mémoire"),
        51 => crate::i18n::tr("Widget : disque"),
        52 => crate::i18n::tr("Widget : batterie"),
        34 => crate::i18n::tr("Envoyer en UDP"),
        35 => crate::i18n::tr("Requête HTTP"),
        36 => crate::i18n::tr("Basculer entre deux actions"),
        37 => crate::i18n::tr("Volume d’une application"),
        38 => crate::i18n::tr("Volume d’un périphérique"),
        39 => crate::i18n::tr("Si… sinon"),
        40 => crate::i18n::tr("Attendre que…"),
        41 => crate::i18n::tr("Notification"),
        42 => crate::i18n::tr("Calculer"),
        43 => crate::i18n::tr("Texte"),
        44 => crate::i18n::tr("Presse-papiers"),
        45 => crate::i18n::tr("Maintenir une touche"),
        46 => crate::i18n::tr("Opération sur une fenêtre"),
        _ => crate::automation::NAMES[kind],
    }
}
pub(super) fn step_label(step: &Step) -> &'static str {
    let name = step.name();
    match name {
        "Action de plugin" => crate::i18n::tr("Action de plugin"),
        "Raccourci" => crate::i18n::tr("Raccourci"),
        "Lancer une application" => crate::i18n::tr("Lancer une application"),
        "Ouvrir un site" => crate::i18n::tr("Ouvrir un site"),
        "Aller à une page" => crate::i18n::tr("Aller à une page"),
        "Ouvrir un dossier" => crate::i18n::tr("Ouvrir un dossier"),
        "Basculer le périphérique audio" => crate::i18n::tr("Basculer le périphérique audio"),
        "Basculer entre deux actions" => crate::i18n::tr("Basculer entre deux actions"),
        "Mettre le périphérique en veille" => crate::i18n::tr("Mettre le périphérique en veille"),
        "OBS : caméra virtuelle" => crate::i18n::tr("OBS : caméra virtuelle"),
        "OBS : couper une entrée" => crate::i18n::tr("OBS : couper une entrée"),
        "OBS : visibilité de source" => crate::i18n::tr("OBS : visibilité de source"),
        "Retour au dossier précédent" => crate::i18n::tr("Retour au dossier précédent"),
        _ => crate::automation::NAMES
            .iter()
            .position(|n| *n == name)
            .map_or(name, block_name),
    }
}
fn category_name(category: &str) -> &'static str {
    match category {
        "Clavier" => crate::i18n::tr("Clavier"),
        "Souris" => crate::i18n::tr("Souris"),
        "Réseau" => crate::i18n::tr("Réseau"),
        "Streaming" => crate::i18n::tr("Streaming"),
        "Système" => crate::i18n::tr("Système"),
        "Widgets" => crate::i18n::tr("Widgets"),
        "Texte" => crate::i18n::tr("Texte"),
        "Applications et sites" => crate::i18n::tr("Applications et sites"),
        "Médias et audio" => crate::i18n::tr("Médias et audio"),
        "Fenêtres" => crate::i18n::tr("Fenêtres"),
        "Attendre" => crate::i18n::tr("Attendre"),
        "Notifications" => crate::i18n::tr("Notifications"),
        "Logique et répétitions" => crate::i18n::tr("Logique et répétitions"),
        "Variables" => crate::i18n::tr("Variables"),
        "Navigation NovyDeck" => crate::i18n::tr("Navigation NovyDeck"),
        "Avancé / AutoHotkey" => crate::i18n::tr("Avancé / AutoHotkey"),
        _ => "",
    }
}
fn template_name(index: usize) -> &'static str {
    match index {
        0 => crate::i18n::tr("Ouvrir une application puis un site"),
        1 => crate::i18n::tr("Copier puis coller ailleurs"),
        2 => crate::i18n::tr("Taper une signature"),
        3 => crate::i18n::tr("Basculer casque / enceintes"),
        4 => crate::i18n::tr("Mode travail"),
        5 => crate::i18n::tr("Répéter une touche N fois"),
        _ => "",
    }
}
pub(super) fn block_help(kind: usize) -> &'static str {
    if let Some(ready) = crate::automation::ready(kind) {
        return catalog::display_description(ready.help);
    }
    match kind {
        27 => crate::i18n::tr("Clique à la position actuelle, ou à des coordonnées écran, zone client ou curseur."),
        28 => crate::i18n::tr("Déplace la souris dans l’écran, depuis le curseur ou dans la zone client capturée au déclenchement."),
        29 => crate::i18n::tr("Défile verticalement ou horizontalement ; simulation sans effet."),
        46 => crate::i18n::tr("Active, déplace ou redimensionne une fenêtre ; jamais NovyDeck sauf ciblage explicite par titre."),
        45 => crate::i18n::tr("Maintient des touches ; 0 ms jusqu’au bloc Relâcher, fin ou annulation de la macro."),
        0 => crate::i18n::tr("Appuie sur une combinaison de touches."), 1 => crate::i18n::tr("Écrit du texte dans la fenêtre active ; accepte {nom} et les variables spéciales."),
        2 => crate::i18n::tr("Démarre un programme Windows (arguments interpolés)."), 3 => crate::i18n::tr("Ouvre une adresse web (gabarit interpolé)."),
        4 => crate::i18n::tr("Commande la lecture et le volume."), 5 => crate::i18n::tr("Attend avant le bloc suivant."),
        6 => crate::i18n::tr("Attend et peut activer une fenêtre."), 13 => crate::i18n::tr("Bascule entre deux appareils audio."), 37 => crate::i18n::tr("Règle uniquement les sessions audio de l’application ciblée."), 38 => crate::i18n::tr("Règle le volume du périphérique (sortie ou microphone), et non celui d’une application."),
        39 => crate::i18n::tr("Évalue une condition en lecture seule ; exécute ALORS ou SINON."),
        40 => crate::i18n::tr("Attend une condition Windows en lecture seule, avec délai et bouton Arrêter."),
        41 => crate::i18n::tr("Affiche un message Windows sans voler le focus ; accepte les variables de macro.") ,
        14 => crate::i18n::tr("Exécute des blocs si une fenêtre est ouverte."), 15 => crate::i18n::tr("Rejoue plusieurs fois les blocs imbriqués."),
        42 => crate::i18n::tr("Calcule une valeur numérique dans une variable de la macro."),
        43 => crate::i18n::tr("Transforme une variable texte pendant cette macro, sans saisir au clavier."),
        44 => crate::i18n::tr("Copie, lit, vide, sauvegarde ou restaure le texte Unicode du presse-papiers."),
        16 => crate::i18n::tr("Enregistre une valeur pour cette exécution."), 17 => crate::i18n::tr("Choisit des blocs selon une valeur."),
        19..=25 => crate::i18n::tr("Commande OBS Studio par WebSocket local (OBS 28 ou plus)."),
        32 => crate::i18n::tr("Règle ou ajuste la luminosité du périphérique (0 à 100 %)."),
        33 => crate::i18n::tr("Met le périphérique en veille ; le prochain appui le réveille."),
        47..=52 => crate::i18n::tr("Affiche une valeur en direct sur la touche ou l’écran."),
        30 => crate::i18n::tr("Lit un fichier WAV ou MP3 sans interrompre la macro (8 sons maximum)."), 31 => crate::i18n::tr("Arrête les sons lancés par NovyDeck."),
        34 => crate::i18n::tr("Envoie un message à un service local (vMix)."), 35 => crate::i18n::tr("Appelle une API HTTP locale (sans HTTPS)."),
        26 => crate::i18n::tr("Demande à Windows de fermer la fenêtre active, sauf NovyDeck."), 36 => crate::i18n::tr("Alterner deux actions à chaque appui sur cette touche."),
        18 => crate::i18n::tr("Exécute un script AutoHotkey v2."), _ => crate::i18n::tr("Change la page, le dossier ou le profil affiché."),
    }
}
fn simple_fields_visible(step: &Step, advanced: bool) -> bool {
    advanced || !matches!(step.active(), Step::AutoHotkey { .. })
}
/// Résumé avec les noms lisibles des plugins installés (« NovyDeck Clock › Stopwatch »).
pub(super) fn plugin_names(
    plugin: &str,
    action: &str,
    label: &str,
    plugins: &[crate::plugins::Plugin],
) -> (String, String) {
    let owner = plugins.iter().find(|p| p.uuid == plugin);
    let plugin_name = owner.map(|p| p.display_name()).unwrap_or(plugin).to_owned();
    let action_name = owner
        .and_then(|p| p.actions.iter().find(|a| a.uuid == action))
        .map(|a| a.display_name())
        .unwrap_or_else(|| if label.is_empty() { action } else { label })
        .to_owned();
    (plugin_name, action_name)
}
pub(super) fn named_summary(step: &Step, plugins: &[crate::plugins::Plugin]) -> String {
    if let Step::PluginAction {
        plugin,
        action,
        label,
        ..
    } = step.active()
    {
        let (plugin_name, action_name) = plugin_names(plugin, action, label, plugins);
        format!("{plugin_name} › {action_name}")
    } else if let Step::IfCondition { condition, .. } = step.active() {
        match super::plugin_conditions::readable_plugin_state(condition, plugins) {
            Some(text) => crate::i18n::trf("Si {condition}", &[("condition", &text)]),
            None => block_summary(step),
        }
    } else if let Step::WaitUntil {
        condition,
        timeout_ms,
        ..
    } = step.active()
    {
        match super::plugin_conditions::readable_plugin_state(condition, plugins) {
            Some(text) => crate::i18n::trf(
                "Attendre que {condition} ({timeout} ms max)",
                &[("condition", &text), ("timeout", timeout_ms)],
            ),
            None => block_summary(step),
        }
    } else {
        block_summary(step)
    }
}
pub(super) fn block_summary(step: &Step) -> String {
    match step.active() {
        Step::PluginAction {
            plugin,
            action,
            label,
            ..
        } => crate::i18n::trf(
            "Plugin {plugin} › {action}",
            &[
                ("plugin", plugin),
                (
                    "action",
                    &if label.is_empty() {
                        action.clone()
                    } else {
                        label.clone()
                    },
                ),
            ],
        ),
        Step::MouseClick { .. } | Step::MouseMove { .. } | Step::MouseScroll { .. } => {
            super::step_summary(step)
        }
        Step::Clipboard { .. } => step.clipboard_summary().unwrap_or_default(),
        Step::WindowOp { .. } => step.window_op_summary().unwrap_or_default(),
        Step::AppVolume { .. } => step.app_volume_summary().unwrap_or_default(),
        Step::DeviceVolume { .. } => step.device_volume_summary().unwrap_or_default(),
        Step::ObsScene { name } => crate::i18n::trf("OBS : scène {name}", &[("name", &(name))]),
        Step::ObsRecord { mode }
        | Step::ObsStream { mode }
        | Step::ObsVirtualCam { mode }
        | Step::ObsReplay { mode } => format!("{} : {mode}", step.name()),
        Step::ObsMute { input, mode } => crate::i18n::trf(
            "OBS : {input} ({mode})",
            &[("input", &(input)), ("mode", &(mode))],
        ),
        Step::ObsSourceVisibility {
            scene,
            source,
            mode,
        } => crate::i18n::trf(
            "OBS : {scene} / {source} ({mode})",
            &[
                ("scene", &(scene)),
                ("source", &(source)),
                ("mode", &(mode)),
            ],
        ),
        Step::Hotkey { keys } => crate::i18n::trf("Appuyer sur {keys}", &[("keys", &(keys))]),
        Step::KeyHold { .. } => step.key_hold_summary().unwrap_or_default(),
        Step::Delay { ms } => crate::i18n::trf("Attendre {ms} ms", &[("ms", &(ms))]),
        Step::Url { url } => crate::i18n::trf("Ouvrir {url}", &[("url", &(url))]),
        Step::Text { text } => crate::i18n::trf(
            "Écrire {text}",
            &[("text", &(text.chars().take(50).collect::<String>()))],
        ),
        Step::Launch { program, .. } => {
            crate::i18n::trf("Lancer {program}", &[("program", &(program))])
        }
        Step::Toggle { a, b } => crate::i18n::trf(
            "Basculer : {a} / {b} blocs",
            &[("a", &(a.len())), ("b", &(b.len()))],
        ),
        Step::Repeat { count, steps } => {
            let blocks = steps.len();
            let args: &[(&str, &dyn std::fmt::Display)] = &[("count", count), ("blocks", &blocks)];
            if steps.len() == 1 {
                crate::i18n::trf("Répéter {count} fois ({blocks} bloc)", args)
            } else {
                crate::i18n::trf("Répéter {count} fois ({blocks} blocs)", args)
            }
        }
        Step::UdpSend { host, port, .. } => crate::i18n::trf(
            "UDP : {host}:{port}",
            &[("host", &(host)), ("port", &(port))],
        ),
        Step::HttpRequest { method, url, .. } => crate::i18n::trf(
            "HTTP {method} : {url}",
            &[("method", &(method)), ("url", &(url))],
        ),
        Step::D6Brightness { mode, value } => crate::i18n::trf(
            "Luminosité : {mode} {value} %",
            &[("mode", &(mode)), ("value", &(value))],
        ),
        Step::IfCondition { condition, .. } => {
            crate::i18n::trf("Si {condition}", &[("condition", &(condition.summary()))])
        }
        Step::WaitUntil {
            condition,
            timeout_ms,
            ..
        } => crate::i18n::trf(
            "Attendre que {condition} ({timeout} ms max)",
            &[
                ("condition", &(condition.summary())),
                ("timeout", &(timeout_ms)),
            ],
        ),
        Step::Notify { title, message } => crate::i18n::trf(
            "Notification « {title} » : {message}",
            &[
                ("title", &(title)),
                ("message", &(message.chars().take(50).collect::<String>())),
            ],
        ),
        Step::IfWindow { title, .. } => {
            crate::i18n::trf("Si la fenêtre {title} est ouverte", &[("title", &(title))])
        }
        Step::IfVariable { name, value, .. } => crate::i18n::trf(
            "Si {name} vaut {value}",
            &[("name", &(name)), ("value", &(value))],
        ),
        Step::Math { .. } => step.math_summary().unwrap_or_default(),
        Step::TextOp { .. } => step.text_op_summary().unwrap_or_default(),
        Step::SetVariable {
            name,
            value,
            persistent,
        } => crate::i18n::trf(
            "Mémoriser {name} = {value}{persistent}",
            &[
                ("name", &(name)),
                ("value", &(value)),
                (
                    "persistent",
                    &(if *persistent {
                        crate::i18n::tr(" (enregistrée)")
                    } else {
                        ""
                    }),
                ),
            ],
        ),
        Step::WaitWindow { title, .. } => {
            crate::i18n::trf("Attendre la fenêtre {title}", &[("title", &(title))])
        }
        _ => step.name().to_owned(),
    }
}
#[cfg(test)]
mod workshop_summary_tests {
    use super::*;
    #[test]
    fn fifine_search_aliases_find_existing_actions() {
        for (kind, query) in [
            (0, "Super Hotkeys"),
            (2, "OpenApps"),
            (3, "Website"),
            (4, "SystemVolume"),
            (15, "Multi Action"),
        ] {
            assert!(matches_palette(kind, "Système", query));
        }
        assert!(!matches_palette(2, "Système", "OBS scene"));
    }
    #[test]
    fn summaries_do_not_repeat_the_block_name_and_wrappers_keep_the_summary() {
        let step = Step::Delay { ms: 250 };
        assert_eq!(block_summary(&step), "Attendre 250 ms");
        assert_eq!(
            block_summary(&Step::Disabled {
                step: Box::new(step)
            }),
            "Attendre 250 ms"
        );
        assert_eq!(
            block_summary(&Step::SetVariable {
                name: "mode".into(),
                value: "travail".into(),
                persistent: false,
            }),
            "Mémoriser mode = travail"
        );
    }
}
const TEMPLATE_NAMES: &[&str] = &[
    "Ouvrir une application puis un site",
    "Copier puis coller ailleurs",
    "Taper une signature",
    "Basculer casque / enceintes",
    "Mode travail",
    "Répéter une touche N fois",
];
fn template(index: usize) -> Vec<Step> {
    match index {
        0 => vec![
            Step::Launch {
                program: String::new(),
                args: vec![],
                focus_if_running: false,
                hide_console: false,
            },
            Step::Url { url: String::new() },
        ],
        1 => vec![
            Step::Hotkey {
                keys: "CTRL+C".into(),
            },
            Step::Hotkey {
                keys: "CTRL+V".into(),
            },
        ],
        2 => vec![Step::Text {
            text: String::new(),
        }],
        3 => vec![crate::automation::step(13)],
        4 => vec![
            Step::SetVariable {
                name: "mode".into(),
                value: "travail".into(),
                persistent: false,
            },
            Step::IfVariable {
                name: "mode".into(),
                value: "travail".into(),
                then_steps: vec![Step::Text {
                    text: String::new(),
                }],
                else_steps: vec![],
            },
        ],
        5 => vec![Step::Repeat {
            count: 3,
            steps: vec![Step::Hotkey { keys: "F13".into() }],
        }],
        _ => unreachable!(),
    }
}
fn template_menu(ui: &mut egui::Ui, choice: &mut Option<usize>) {
    iconset::menu(ui, Ico::Template, crate::i18n::tr("Modèles"), |ui| {
        for (i, name) in TEMPLATE_NAMES.iter().enumerate() {
            if ui.button(template_name(i)).clicked() {
                *choice = Some(i);
                ui.close_menu();
            }
        }
    });
}
#[derive(Clone)]
#[cfg(test)]
struct TraceLine {
    path: Vec<usize>,
    text: String,
}
// Reflects engine::run_steps dry mode: both conditional branches and one loop
// iteration are previewed; it does not evaluate the window or invoke actions.
#[cfg(test)]
fn simulation_trace(steps: &[Step]) -> Vec<TraceLine> {
    fn walk(steps: &[Step], parent: &[usize], out: &mut Vec<TraceLine>, limit: usize) {
        for (i, step) in steps.iter().enumerate() {
            if out.len() >= limit {
                return;
            }
            let mut path = parent.to_vec();
            path.push(i);
            let prefix = path
                .iter()
                .step_by(2)
                .map(|n| (n + 1).to_string())
                .collect::<Vec<_>>()
                .join(".");
            if step.is_disabled() {
                out.push(TraceLine {
                    path,
                    text: crate::i18n::trf(
                        "{prefix} · {block} — désactivé, sauté",
                        &[("prefix", &(prefix)), ("block", &(block_summary(step)))],
                    ),
                });
                continue;
            }
            let detail = match step {
                Step::Delay { ms } => crate::i18n::trf("{ms} ms simulées", &[("ms", &(ms))]),
                Step::WaitWindow { timeout_ms, .. } => crate::i18n::trf(
                    "jusqu'à {timeout_ms} ms (sans attendre)",
                    &[("timeout_ms", &(timeout_ms))],
                ),
                Step::WaitUntil { .. } => {
                    crate::i18n::tr("condition lue une fois ; sans attendre").into()
                }
                Step::IfCondition { .. } => {
                    crate::i18n::tr("ALORS et SINON explorés ; condition lue sans effet").into()
                }
                Step::IfWindow { .. } => {
                    crate::i18n::tr("ALORS et SINON explorés (fenêtre non évaluée)").into()
                }
                Step::IfVariable { .. } => {
                    crate::i18n::tr("ALORS et SINON explorés (valeur non évaluée)").into()
                }
                Step::Repeat { count, .. } => crate::i18n::trf(
                    "1 itération simulée sur {count} prévues",
                    &[("count", &(count))],
                ),
                Step::Toggle { .. } => crate::i18n::tr("États 1 et 2 explorés sans effet").into(),
                _ => crate::i18n::tr("0 ms (action non exécutée)").into(),
            };
            out.push(TraceLine {
                path: path.clone(),
                text: crate::i18n::trf(
                    "{prefix} · {block} — {detail}",
                    &[
                        ("prefix", &(prefix)),
                        ("block", &(block_summary(step))),
                        ("detail", &(detail)),
                    ],
                ),
            });
            match step {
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
                } => {
                    let mut p = path.clone();
                    p.push(0);
                    walk(then_steps, &p, out, limit);
                    p.pop();
                    p.push(1);
                    walk(else_steps, &p, out, limit);
                }
                Step::Repeat { steps, .. } => {
                    let mut p = path;
                    p.push(0);
                    walk(steps, &p, out, limit);
                }
                Step::Toggle { a, b } => {
                    let mut p = path.clone();
                    p.push(0);
                    walk(a, &p, out, limit);
                    p.pop();
                    p.push(1);
                    walk(b, &p, out, limit);
                }
                _ => {}
            }
        }
    }
    let mut result = vec![];
    walk(steps, &[], &mut result, 1000);
    result
}
fn new_block(kind: usize, profiles: &[String]) -> Step {
    if let Some(ready) = crate::automation::ready(kind) {
        return ready.step.clone();
    }
    if kind == 36 {
        return Step::Toggle {
            a: vec![],
            b: vec![],
        };
    }
    catalog::action(
        kind,
        profiles.first().map(String::as_str).unwrap_or("Bureau"),
    )
    .steps
    .remove(0)
}
#[allow(clippy::too_many_arguments)] // Recursive editor forwards selection and async dialog context.
pub(super) fn block_editor(
    ui: &mut egui::Ui,
    steps: &mut Vec<Step>,
    profiles: &[String],
    pages: &[crate::model::Page],
    audio: &crate::audio::Snapshot,
    parent: &[usize],
    record: &mut Option<Vec<usize>>,
    depth: usize,
    running: &[usize],
    pick_audio: &mut Option<(Vec<usize>, usize)>,
    tx: &Sender<Option<DialogEffect>>,
    target: &(usize, String, usize),
    config: &crate::model::Config,
    advanced: bool,
    plugins: &[crate::plugins::Plugin],
) -> bool {
    let p = theme::palette(ui.ctx());
    let mut changed = false;
    let mut remove = None;
    let mut movement = None;
    let mut insertion = None;
    let mut duplicate = None;
    let mut toggle = None;
    let step_count = steps.len();
    for (i, step) in steps.iter_mut().enumerate() {
        let mut path = parent.to_vec();
        path.push(i);
        ui.push_id(i, |ui| {
            if i > 0 {
                scrolling_menu(
                    ui,
                    crate::i18n::tr("+ Insérer ici"),
                    "workshop_insert_menu_scroll",
                    |ui| {
                        for &(category, kinds) in BLOCK_CATEGORIES {
                            scrolling_menu(
                                ui,
                                category_name(category),
                                "workshop_insert_category_scroll",
                                |ui| {
                                    for &kind in kinds {
                                        if depth > 0 && (7..=11).contains(&kind)
                                            || !advanced && kind == 18
                                        {
                                            continue;
                                        }
                                        if ui
                                            .button(block_name(kind))
                                            .on_hover_text(block_help(kind))
                                            .clicked()
                                        {
                                            insertion = Some((i, new_block(kind, profiles)));
                                            ui.close_menu();
                                        }
                                    }
                                },
                            );
                        }
                        if let Some(plugin_step) = plugin_choices_menu(ui, plugins, "") {
                            insertion = Some((i, plugin_step));
                            ui.close_menu();
                        }
                    },
                );
            }
            let disabled = step.is_disabled();
            let color = if matches!(
                step.active(),
                Step::IfWindow { .. } | Step::IfVariable { .. } | Step::IfCondition { .. }
            ) {
                Color32::from_rgb(164, 123, 239)
            } else if matches!(step.active(), Step::Repeat { .. }) {
                Color32::from_rgb(239, 169, 83)
            } else {
                accent()
            };
            let error = crate::model::validate_key(
                &Key {
                    steps: vec![step.active().clone()],
                    ..Key::default()
                },
                config,
            )
            .err();
            egui::Frame::new()
                .fill(if disabled { p.surface } else { p.bg })
                .stroke(egui::Stroke::new(
                    if running == path { 2.0_f32 } else { 1.0_f32 },
                    if running == path {
                        GREEN
                    } else if error.is_some() && !disabled {
                        Color32::from_rgb(255, 170, 70)
                    } else {
                        p.line
                    },
                ))
                .corner_radius(12)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (bar, _) =
                            ui.allocate_exact_size(egui::vec2(4.0, 20.0), egui::Sense::hover());
                        ui.painter().rect_filled(bar, 2.0, color);
                        theme::pill(
                            ui,
                            &path
                                .iter()
                                .enumerate()
                                .filter(|(i, _)| i % 2 == 0)
                                .map(|(_, n)| (n + 1).to_string())
                                .collect::<Vec<_>>()
                                .join("."),
                            color,
                        );
                        block_badge_for(ui, step, 24.0, plugins);
                        let folded_id = egui::Id::new("block_fold").with(&path);
                        let folded = ui.data(|d| d.get_temp::<bool>(folded_id)).unwrap_or(true);
                        let summary = named_summary(step, plugins);
                        if ui
                            .selectable_label(
                                !folded,
                                if summary.starts_with(step_label(step)) {
                                    summary.clone()
                                } else {
                                    format!("{} · {}", step_label(step), summary)
                                },
                            )
                            .on_hover_text(format!("{} — {}", step_label(step), summary))
                            .clicked()
                        {
                            if matches!(step.active(), Step::PluginAction { .. }) {
                                ui.ctx().data_mut(|d| {
                                    d.insert_temp(egui::Id::new("plugin_block_open"), path.clone())
                                });
                            }
                            ui.data_mut(|d| d.insert_temp(folded_id, !folded));
                            if parent.is_empty() {
                                ui.data_mut(|d| {
                                    d.insert_temp(egui::Id::new("workshop_selected"), i)
                                });
                            }
                        }
                        ui.menu_button("...", |ui| {
                            if ui.button(crate::i18n::tr("Dupliquer")).clicked() {
                                duplicate = Some(i);
                                ui.close_menu();
                            }
                            if ui.button(crate::i18n::tr("Retirer")).clicked() {
                                remove = Some(i);
                                ui.close_menu();
                            }
                            if ui
                                .button(if disabled {
                                    crate::i18n::tr("Activer")
                                } else {
                                    crate::i18n::tr("Désactiver")
                                })
                                .clicked()
                            {
                                toggle = Some(i);
                                ui.close_menu();
                            }
                            if ui
                                .add_enabled(i > 0, egui::Button::new(crate::i18n::tr("Monter")))
                                .clicked()
                            {
                                movement = Some((i, i - 1));
                                ui.close_menu();
                            }
                            if ui
                                .add_enabled(
                                    i + 1 < step_count,
                                    egui::Button::new(crate::i18n::tr("Descendre")),
                                )
                                .clicked()
                            {
                                movement = Some((i, i + 1));
                                ui.close_menu();
                            }
                        });
                    });
                    if let Some(e) = &error {
                        if !disabled {
                            ui.colored_label(
                                Color32::from_rgb(255, 170, 70),
                                crate::i18n::trf("À compléter : {e}", &[("e", &(e))]),
                            );
                        }
                    }
                    if !advanced {
                        ui.label(
                            RichText::new(block_help(match step.active() {
                                Step::Hotkey { .. } => 0,
                                Step::Text { .. } => 1,
                                Step::Launch { .. } => 2,
                                Step::Url { .. } => 3,
                                Step::Media { .. } => 4,
                                Step::Delay { .. } => 5,
                                Step::WaitWindow { .. } => 6,
                                Step::AudioSwitch { .. } => 13,
                                Step::DeviceVolume { .. } => 38,
                                Step::IfWindow { .. } => 14,
                                Step::IfCondition { .. } => 39,
                                Step::WaitUntil { .. } => 40,
                                Step::Notify { .. } => 41,
                                Step::Repeat { .. } => 15,
                                Step::Toggle { .. } => 36,
                                Step::SetVariable { .. } => 16,
                                Step::IfVariable { .. } => 17,
                                Step::Math { .. } => 42,
                                Step::TextOp { .. } => 43,
                                Step::AutoHotkey { .. } => 18,
                                _ => 7,
                            }))
                            .small(),
                        );
                    }
                    if ui
                        .data(|d| d.get_temp::<bool>(egui::Id::new("block_fold").with(&path)))
                        .unwrap_or(true)
                    {
                        return;
                    }
                    ui.add_space(6.0);
                    let mut capture = false;
                    let mut icon = None;
                    if matches!(step.active(), Step::PluginAction { .. }) {
                        changed |=
                            plugin_fields(ui, step.active_mut(), config, plugins, advanced, &path);
                    } else if simple_fields_visible(step.active(), advanced) {
                        match step.active_mut() {
                            Step::Launch { program, .. } if !advanced => {
                                ui.label(crate::i18n::tr("Programme"));
                                changed |= ui.text_edit_singleline(program).changed();
                            }
                            Step::WaitWindow { title, .. } if !advanced => {
                                ui.label(crate::i18n::tr("Titre de la fenêtre"));
                                changed |= ui.text_edit_singleline(title).changed();
                            }
                            _ => {
                                let hold_eligible = path.len() == 1
                                    && step_count == 1
                                    && config.keys().get(target.2).is_some_and(|k| {
                                        k.long_steps.is_empty()
                                            && k.repeat == 1
                                            && k.steps.len() == 1
                                    });
                                changed |= edit_step(
                                    ui,
                                    step.active_mut(),
                                    profiles,
                                    pages,
                                    &mut capture,
                                    audio,
                                    &mut icon,
                                    tx,
                                    &(target.0, target.1.clone(), target.2, path.clone()),
                                    hold_eligible,
                                );
                            }
                        }
                    } else {
                        ui.label(crate::i18n::tr(
                            "Paramètres AutoHotkey disponibles en mode Avancé.",
                        ));
                    }
                    if let Some(state) = icon {
                        *pick_audio = Some((path.clone(), state));
                    }
                    if capture {
                        *record = Some(path.clone());
                    }
                    match step.active_mut() {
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
                        } => {
                            for (branch, label, list) in
                                [(0, "ALORS", then_steps), (1, "SINON", else_steps)]
                            {
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(if branch == 0 {
                                        crate::i18n::tr("ALORS")
                                    } else {
                                        crate::i18n::tr("SINON")
                                    })
                                    .small()
                                    .strong()
                                    .color(color),
                                );
                                let mut child = path.clone();
                                child.push(branch);
                                ui.indent(branch, |ui| {
                                    changed |= block_editor(
                                        ui,
                                        list,
                                        profiles,
                                        pages,
                                        audio,
                                        &child,
                                        record,
                                        depth + 1,
                                        running,
                                        pick_audio,
                                        tx,
                                        target,
                                        config,
                                        advanced,
                                        plugins,
                                    );
                                });
                            }
                        }
                        Step::Toggle { a, b } => {
                            for (branch, label, list) in [(0, "ÉTAT 1", a), (1, "ÉTAT 2", b)] {
                                ui.label(if branch == 0 {
                                    crate::i18n::tr("ÉTAT 1")
                                } else {
                                    crate::i18n::tr("ÉTAT 2")
                                });
                                let mut child = path.clone();
                                child.push(branch);
                                ui.indent(branch, |ui| {
                                    changed |= block_editor(
                                        ui,
                                        list,
                                        profiles,
                                        pages,
                                        audio,
                                        &child,
                                        record,
                                        depth + 1,
                                        running,
                                        pick_audio,
                                        tx,
                                        target,
                                        config,
                                        advanced,
                                        plugins,
                                    );
                                });
                            }
                        }
                        Step::Repeat { steps, .. } => {
                            let mut child = path.clone();
                            child.push(0);
                            ui.indent("loop", |ui| {
                                changed |= block_editor(
                                    ui,
                                    steps,
                                    profiles,
                                    pages,
                                    audio,
                                    &child,
                                    record,
                                    depth + 1,
                                    running,
                                    pick_audio,
                                    tx,
                                    target,
                                    config,
                                    advanced,
                                    plugins,
                                );
                            });
                        }
                        _ => {}
                    }
                });
        });
    }
    if let Some(i) = toggle {
        let old = steps.remove(i);
        steps.insert(
            i,
            match old {
                Step::Disabled { step } => *step,
                step => Step::Disabled {
                    step: Box::new(step),
                },
            },
        );
        changed = true;
    }
    if let Some(i) = duplicate {
        if steps.len() < 256 {
            steps.insert(i + 1, steps[i].clone());
            changed = true;
        }
    }
    if let Some((i, new_step)) = insertion {
        if steps.len() < 256 {
            steps.insert(i, new_step);
            changed = true;
        }
    }
    if let Some(i) = remove {
        steps.remove(i);
        changed = true;
    }
    if let Some((a, b)) = movement {
        if b < steps.len() {
            steps.swap(a, b);
            changed = true;
        }
    }
    if depth <= 8 && steps.len() < 256 {
        scrolling_menu(
            ui,
            crate::i18n::tr("+ Ajouter un bloc"),
            "branch_add_menu_scroll",
            |ui| {
                for (i, label) in crate::automation::NAMES.iter().enumerate() {
                    if i == 12 || depth > 0 && (7..=11).contains(&i) || !advanced && i == 18 {
                        continue;
                    }
                    if ui.button(block_name(i)).clicked() {
                        steps.push(
                            catalog::action(
                                i,
                                profiles.first().map(String::as_str).unwrap_or("Bureau"),
                            )
                            .steps
                            .remove(0),
                        );
                        changed = true;
                        ui.close_menu();
                    }
                }
            },
        );
    }
    changed
}
/// Catégorie visuelle d'un bloc. Source unique de la couleur et de l'icône : cartes de la séquence,
/// bibliothèque et fantômes de glisser lisent tous `block_style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BlockCategory {
    Keyboard,
    Audio,
    System,
    Apps,
    Windows,
    Wait,
    Logic,
    Repeat,
    Toggle,
    Plugin,
    Navigation,
    Streaming,
}
impl BlockCategory {
    fn family(self) -> iconset::Family {
        use iconset::Family as F;
        match self {
            Self::Keyboard => F::Input,
            Self::Audio => F::Audio,
            Self::System => F::System,
            Self::Apps => F::App,
            Self::Windows => F::Web,
            Self::Wait => F::Warning,
            Self::Logic => F::Logic,
            Self::Repeat => F::Media,
            Self::Toggle => F::Image,
            Self::Plugin => F::Plugin,
            Self::Navigation => F::Accent,
            Self::Streaming => F::Streaming,
        }
    }
}
pub(super) fn block_category(step: &Step) -> BlockCategory {
    use BlockCategory as C;
    match step.active() {
        Step::PluginAction { .. } => C::Plugin,
        Step::Hotkey { .. }
        | Step::KeyHold { .. }
        | Step::AutoHotkey { .. }
        | Step::Text { .. }
        | Step::TextOp { .. }
        | Step::Clipboard { .. }
        | Step::MouseClick { .. }
        | Step::MouseMove { .. }
        | Step::MouseScroll { .. } => C::Keyboard,
        Step::Media { .. }
        | Step::AppVolume { .. }
        | Step::DeviceVolume { .. }
        | Step::AudioSwitch { .. }
        | Step::PlaySound { .. }
        | Step::StopSounds => C::Audio,
        Step::Launch { .. } | Step::Url { .. } => C::Apps,
        Step::WindowOp { .. } | Step::CloseWindow => C::Windows,
        Step::Delay { .. } | Step::WaitWindow { .. } | Step::WaitUntil { .. } => C::Wait,
        Step::IfCondition { .. }
        | Step::IfWindow { .. }
        | Step::IfVariable { .. }
        | Step::SetVariable { .. }
        | Step::Math { .. } => C::Logic,
        Step::Repeat { .. } => C::Repeat,
        Step::Toggle { .. } => C::Toggle,
        Step::Profile { .. }
        | Step::Folder { .. }
        | Step::Page { .. }
        | Step::PageNext
        | Step::PagePrevious
        | Step::Back => C::Navigation,
        Step::ObsRecord { .. }
        | Step::ObsStream { .. }
        | Step::ObsVirtualCam { .. }
        | Step::ObsReplay { .. }
        | Step::ObsScene { .. }
        | Step::ObsSourceVisibility { .. }
        | Step::ObsMute { .. } => C::Streaming,
        _ => C::System,
    }
}
pub(super) struct BlockStyle {
    pub category: BlockCategory,
    pub color: Color32,
    pub family: iconset::Family,
    pub ico: iconset::Ico,
}
pub(super) fn block_style(ctx: &egui::Context, step: &Step) -> BlockStyle {
    let category = block_category(step);
    let family = category.family();
    let p = theme::palette(ctx);
    // Navigation : teal dédié (Family::Accent = accent du thème = même bleu que « Applications »).
    let color = if category == BlockCategory::Navigation {
        Color32::from_rgb(0x14, 0xB8, 0xA6)
    } else {
        iconset::colors(family, ctx.style().visuals.dark_mode, p.accent, p.ink)[1]
    };
    BlockStyle {
        category,
        color,
        family,
        ico: iconset::for_step(step),
    }
}
/// Fond de la pastille d'icône, dérivé de la couleur de catégorie.
pub(super) fn badge_fill(color: Color32) -> Color32 {
    color.gamma_multiply(0.22)
}
/// Taille de l'icône dans la pastille (identique sur la carte et dans la bibliothèque).
pub(super) const BADGE_ICON: f32 = 16.0;
/// Icône du plugin ou de l'action (manifeste) d'un bloc Action de plugin, si elle est lisible.
fn plugin_icon(
    ctx: &egui::Context,
    step: &Step,
    plugins: &[crate::plugins::Plugin],
) -> Option<egui::TextureId> {
    let Step::PluginAction { plugin, action, .. } = step.active() else {
        return None;
    };
    let owner = plugins.iter().find(|p| p.uuid == *plugin)?;
    let path = owner
        .actions
        .iter()
        .find(|a| a.uuid == *action)
        .and_then(|a| a.icon.as_ref())
        .or(owner.icon.as_ref())?;
    super::icon_ui::texture(ctx, &path.to_string_lossy()).map(|texture| texture.id())
}
/// Pastille colorée de la catégorie contenant l'icône IconPark du bloc (icône du manifeste pour un plugin).
fn block_badge_for(ui: &mut egui::Ui, step: &Step, size: f32, plugins: &[crate::plugins::Plugin]) {
    let style = block_style(ui.ctx(), step);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    ui.painter().rect_filled(rect, 8.0, badge_fill(style.color));
    match plugin_icon(ui.ctx(), step, plugins) {
        Some(id) => {
            let icon =
                egui::Rect::from_center_size(rect.center(), egui::vec2(BADGE_ICON, BADGE_ICON));
            ui.painter().image(
                id,
                icon,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => iconset::paint(
            ui.painter(),
            rect.center(),
            BADGE_ICON,
            style.ico,
            style.family,
            1.0,
            0,
        ),
    }
}
/// Résumé court et sans secret des réglages d'une action de plugin : `mode`, `state` ou `action`
/// quand c'est une chaîne courte (≤ 32 caractères, une ligne). Aucune autre clé n'est affichée.
pub(super) fn settings_summary(settings: &serde_json::Value) -> Option<String> {
    let object = settings.as_object()?;
    let mut parts = Vec::new();
    for key in ["mode", "state", "action"] {
        if let Some(value) = object.get(key).and_then(|v| v.as_str()) {
            let value = value.trim();
            if !value.is_empty() && value.chars().count() <= 32 && !value.contains(['\n', '\r']) {
                let args: &[(&str, &dyn std::fmt::Display)] = &[("value", &value)];
                parts.push(match key {
                    "mode" => crate::i18n::trf("mode : {value}", args),
                    "state" => crate::i18n::trf("état : {value}", args),
                    _ => crate::i18n::trf("action : {value}", args),
                });
            }
        }
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}
/// Titre et résumé d'une carte. Un bloc Action de plugin : titre = nom de l'action, résumé = nom du plugin
/// (+ libellé personnalisé) ; les autres : nom du bloc et résumé habituel.
fn card_texts(step: &Step, plugins: &[crate::plugins::Plugin]) -> (String, String) {
    if let Step::PluginAction {
        plugin,
        action,
        label,
        settings,
    } = step.active()
    {
        let (plugin_name, action_name) = plugin_names(plugin, action, label, plugins);
        // Le nom du manifeste, enregistré dans une autre langue, n'est pas un nom choisi.
        let original = plugins
            .iter()
            .flat_map(|p| &p.actions)
            .any(|a| a.uuid == *action && a.name == *label);
        let custom =
            !label.is_empty() && !original && label.as_str() != action_name && label != action;
        let mut subtitle = if custom {
            format!("{plugin_name} · {label}")
        } else {
            plugin_name
        };
        if let Some(summary) = settings_summary(settings) {
            subtitle = format!("{subtitle} · {summary}");
        }
        return (action_name, subtitle);
    }
    (step_label(step).to_owned(), named_summary(step, plugins))
}
/// Texte sur une ligne tronqué par « … » à `max_width`, avec infobulle non sélectionnable du texte complet.
fn elided_label(
    ui: &mut egui::Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_width: f32,
) -> egui::Response {
    let painter = ui.painter().clone();
    let full = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    let (galley, elided) = if full.size().x <= max_width {
        (full, false)
    } else {
        let chars: Vec<char> = text.chars().collect();
        let (mut low, mut high) = (0, chars.len());
        while low < high {
            let mid = (low + high + 1) / 2;
            let candidate = format!("{}…", chars[..mid].iter().collect::<String>().trim_end());
            if painter
                .layout_no_wrap(candidate, font.clone(), color)
                .size()
                .x
                <= max_width
            {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        (
            painter.layout_no_wrap(
                format!("{}…", chars[..low].iter().collect::<String>().trim_end()),
                font,
                color,
            ),
            true,
        )
    };
    let (rect, response) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    ui.painter().galley(rect.min, galley, color);
    if elided {
        response.on_hover_ui(|ui| {
            ui.style_mut().interaction.selectable_labels = false;
            ui.label(text);
        })
    } else {
        response
    }
}
/// Chip d'en-tête de branche : libellé en semi-gras puis, éventuellement, une étiquette (« · ON », « ×3 »).
fn branch_chip(ui: &mut egui::Ui, label: &str, tag: &str, color: Color32) {
    let ink = if ui.visuals().dark_mode {
        color.lerp_to_gamma(Color32::WHITE, 0.45)
    } else {
        color.lerp_to_gamma(Color32::BLACK, 0.35)
    };
    egui::Frame::new()
        .fill(color.gamma_multiply(0.18))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.spacing_mut().interact_size.y = 16.0;
                ui.add(
                    egui::Label::new(RichText::new(label).font(theme::strong(12.0)).color(ink))
                        .selectable(false),
                );
                if !tag.is_empty() {
                    ui.add(
                        egui::Label::new(RichText::new(tag).size(12.0).color(ink))
                            .selectable(false),
                    );
                }
            });
        });
}
fn branch_label(label: &str) -> &'static str {
    match label {
        "RÉPÉTER" => crate::i18n::tr("RÉPÉTER"),
        "ÉTAT 1" => crate::i18n::tr("ÉTAT 1"),
        "ÉTAT 2" => crate::i18n::tr("ÉTAT 2"),
        "ALORS" => crate::i18n::tr("ALORS"),
        "SINON" => crate::i18n::tr("SINON"),
        _ => "",
    }
}
fn block_count(count: usize) -> String {
    if count == 1 {
        crate::i18n::trf("{count} bloc", &[("count", &count)])
    } else {
        crate::i18n::trf("{count} blocs", &[("count", &count)])
    }
}
/// Chevron dessiné (replié : vers la droite ; déplié : vers le bas).
fn fold_chevron(ui: &mut egui::Ui, collapsed: bool, color: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
    let c = rect.center();
    let color = if response.hovered() {
        ui.visuals().strong_text_color()
    } else {
        color
    };
    let points = if collapsed {
        vec![
            c + egui::vec2(-2.0, -4.0),
            c + egui::vec2(2.0, 0.0),
            c + egui::vec2(-2.0, 4.0),
        ]
    } else {
        vec![
            c + egui::vec2(-4.0, -2.0),
            c + egui::vec2(0.0, 2.0),
            c + egui::vec2(4.0, -2.0),
        ]
    };
    ui.painter()
        .add(egui::Shape::line(points, egui::Stroke::new(1.8_f32, color)));
    let hint = if collapsed {
        crate::i18n::tr("Étendre")
    } else {
        crate::i18n::tr("Replier")
    };
    response.on_hover_ui(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        ui.label(hint);
    })
}
// Hauteur de l'emplacement de dépôt : celle d'une carte compacte.
const DROP_SLOT_HEIGHT: f32 = 44.0;
fn workshop_dragging(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<Vec<usize>>(egui::Id::new("workshop_drag"))
            .is_some()
            || d.get_temp::<usize>(egui::Id::new("workshop_palette_drag"))
                .is_some()
            || d.get_temp::<(String, String)>(egui::Id::new("workshop_palette_plugin"))
                .is_some()
    })
}
/// Colonne de la séquence : centrée et bornée, pour que titre et boutons d'un bloc restent proches.
fn workshop_column(area: egui::Rect) -> egui::Rect {
    let width = area.width().min(780.0);
    egui::Rect::from_min_size(
        egui::pos2(area.center().x - width / 2.0, area.top()),
        egui::vec2(width, area.height()),
    )
}
/// Abscisse du fil qui relie les blocs, depuis leur bord gauche : le milieu de leur pastille.
const WIRE: f32 = 47.0;
/// Fil entre deux blocs, dans l'ordre d'exécution. `insert` : bouton « + » pour insérer ici
/// (`Some(true)` = c'est l'emplacement choisi). Rend `true` si on a cliqué dessus.
fn connector(ui: &mut egui::Ui, insert: Option<bool>) -> bool {
    let p = theme::palette(ui.ctx());
    let (rect, area) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.0), egui::Sense::hover());
    let gap = ui.spacing().item_spacing.y;
    let x = rect.left() + WIRE;
    ui.painter().line_segment(
        [
            egui::pos2(x, rect.top() - gap),
            egui::pos2(x, rect.bottom() + gap),
        ],
        egui::Stroke::new(2.0_f32, p.border_strong),
    );
    let Some(chosen) = insert else {
        return false;
    };
    let button = egui::Rect::from_center_size(egui::pos2(x, rect.center().y), Vec2::splat(18.0));
    let response = ui
        .interact(button, area.id.with("insert"), egui::Sense::click())
        .on_hover_text(crate::i18n::tr("Insérer un bloc ici"));
    #[cfg(test)]
    ui.ctx().data_mut(|d| {
        let id = egui::Id::new("workshop_plus_rects");
        d.get_temp_mut_or_default::<Vec<egui::Rect>>(id)
            .push(button);
    });
    let near = response.hovered() || chosen;
    if near || area.hovered() {
        let (fill, ink) = if near {
            (p.accent, p.on_accent)
        } else {
            (p.raised, p.text_secondary)
        };
        ui.painter().circle(
            button.center(),
            9.0,
            fill,
            egui::Stroke::new(1.0_f32, p.border_strong),
        );
        for arm in [egui::vec2(4.0, 0.0), egui::vec2(0.0, 4.0)] {
            ui.painter().line_segment(
                [button.center() - arm, button.center() + arm],
                egui::Stroke::new(1.6_f32, ink),
            );
        }
    }
    response.clicked()
}
/// Choix exclusif : fond d'accent (`strong`) ou teinté pour l'option active, rien pour les autres.
fn choice(ui: &mut egui::Ui, on: bool, strong: bool, text: &str) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (fill, ink) = match (on, strong) {
        (true, true) => (p.accent, p.on_accent),
        (true, false) => (p.accent_soft, p.text_primary),
        (false, _) => (Color32::TRANSPARENT, p.text_secondary),
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(ink))
            .fill(fill)
            .stroke(egui::Stroke::NONE),
    )
}
/// Départ de la séquence : ce qui la déclenche.
fn start_node(ui: &mut egui::Ui, automatic: &mut bool) {
    let p = theme::palette(ui.ctx());
    egui::Frame::new()
        .fill(p.accent_soft)
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            // Même largeur que les blocs.
            ui.set_width(ui.available_width() - 20.0);
            ui.horizontal(|ui| {
                let (slot, _) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::hover());
                let center = egui::pos2(ui.min_rect().left() + WIRE - 10.0, slot.center().y);
                ui.painter().circle_filled(center, 13.0, p.accent);
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![
                        center + egui::vec2(-3.5, -5.5),
                        center + egui::vec2(6.0, 0.0),
                        center + egui::vec2(-3.5, 5.5),
                    ],
                    p.on_accent,
                    egui::Stroke::NONE,
                ));
                ui.add_space(26.0);
                ui.label(RichText::new(crate::i18n::tr("Chemin :")).strong());
                ui.spacing_mut().item_spacing.x = 2.0;
                let manual = choice(ui, !*automatic, true, crate::i18n::tr("À l'appui"));
                let auto = choice(ui, *automatic, true, crate::i18n::tr("Automatiquement"))
                    .on_hover_text(crate::i18n::tr(
                        "La règle automatique s'applique même si le profil ou la page n'est pas affiché.",
                    ));
                if manual.clicked() {
                    *automatic = false;
                } else if auto.clicked() {
                    *automatic = true;
                }
            });
        });
}
// A compact card tree; structural edits are applied only after the immutable render pass.
// Toute la carte est saisissable (Sense::click_and_drag enregistré avant son contenu, donc sous
// les boutons) ; les libellés ne sont pas sélectionnables pour qu'un appui-glissé ne surligne rien.
// Chaque carte : liseré et pastille de la catégorie, titre semi-gras, résumé sur une ligne ; un conteneur
// (Toggle, Si/Sinon, Répéter) a un chevron, des chips de branche et une ligne de liaison colorée.
const FOLD_HOVER_SECS: f64 = 0.6;
/// Panneaux de côté de l'Atelier : le contenu ne touche ni les bords ni l'en-tête.
fn workshop_side_frame(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(12, 10))
}
fn sequence_cards(
    ui: &mut egui::Ui,
    steps: &[Step],
    parent: &[usize],
    numbering: &str,
    selection: &mut Option<Vec<usize>>,
    action: &mut Option<WorkshopAction>,
    insert_at: &mut Option<Vec<usize>>,
    config: &crate::model::Config,
    plugins: &[crate::plugins::Plugin],
) {
    let p = theme::palette(ui.ctx());
    let ctx = ui.ctx().clone();
    let enabled = ctx
        .data(|d| d.get_temp::<bool>(egui::Id::new("workshop_motion_enabled")))
        .unwrap_or(false);
    let dragging = workshop_dragging(&ctx);
    let dragged = ctx.data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("workshop_drag")));
    // Cible calculée à l'image précédente : l'emplacement est dessiné là où le dépôt aurait lieu.
    let shown = if dragging {
        ctx.data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("workshop_drop_shown")))
    } else {
        None
    };
    // Stable content identities let cards follow their previous painted positions after a move.
    // Duplicate blocks get distinct occurrence numbers within the same branch.
    let seen_id = egui::Id::new(("workshop_card_seen", parent));
    let previously = ctx.data(|d| d.get_temp::<Vec<egui::Id>>(seen_id));
    let mut identities = Vec::with_capacity(steps.len());
    let mut occurrences = std::collections::HashMap::new();
    for step in steps {
        let signature = serde_json::to_string(step).unwrap_or_default();
        let occurrence = occurrences.entry(signature.clone()).or_insert(0_usize);
        identities.push(egui::Id::new((
            "workshop_card_motion",
            parent,
            signature,
            *occurrence,
        )));
        *occurrence += 1;
    }
    for (i, step) in steps.iter().enumerate() {
        let mut path = parent.to_vec();
        path.push(i);
        let slot_here = shown.as_deref() == Some(path.as_slice());
        if slot_here {
            workshop_slot_zone(ui, &path, true, insert_at);
        }
        ui.push_id(&path, |ui| {
            let chosen = selection.as_ref() == Some(&path);
            if i > 0 && !slot_here {
                let here = insert_at.as_ref() == Some(&path);
                if connector(ui, (!dragging).then_some(here)) {
                    *insert_at = if here { None } else { Some(path.clone()) };
                }
            }
            // Bloc Action de plugin : (installé, réglages disponibles). « Manquant » seulement quand l'inventaire est connu.
            let plugin_info: Option<(bool, bool)> = if let Step::PluginAction { plugin, action, .. } = step.active() {
                let known = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("workshop_plugins_known"))).unwrap_or(false);
                let owner = plugins.iter().find(|p| p.uuid == *plugin);
                let available = owner.is_some_and(|p| p.prerequisite.is_none()
                    && p.actions.iter().any(|a| a.uuid == *action && a.inspector.as_ref().or(p.inspector.as_ref()).is_some()));
                Some((owner.is_some() || !known, available))
            } else { None };
            let missing = plugin_info.is_some_and(|(installed, _)| !installed);
            let (title_text, summary_text) = card_texts(step, plugins);
            let error = if step.is_disabled() || missing { None } else {
                crate::model::validate_key(&Key { steps: vec![step.clone()], ..Key::default() }, config).err()
            };
            let is_dragged = dragged.as_ref() == Some(&path);
            let disabled = step.is_disabled();
            let style = block_style(&ctx, step);
            let color = style.color;
            let branches: Vec<(&'static str, String, Color32, &[Step])> = match step.active() {
                Step::IfCondition { then_steps, else_steps, .. }
                | Step::IfWindow { then_steps, else_steps, .. }
                | Step::IfVariable { then_steps, else_steps, .. } => vec![("ALORS", String::new(), p.success, then_steps.as_slice()), ("SINON", String::new(), p.warning, else_steps.as_slice())],
                Step::Repeat { count, steps } => vec![("RÉPÉTER", format!("×{count}"), color, steps.as_slice())],
                Step::Toggle { a, b } => vec![("ÉTAT 1", "· ON".to_owned(), p.success, a.as_slice()), ("ÉTAT 2", "· OFF".to_owned(), p.muted, b.as_slice())],
                _ => vec![],
            };
            let has_branches = !branches.is_empty();
            let fold_id = egui::Id::new(("workshop_fold", path.clone()));
            let collapsed = has_branches && ctx.data(|d| d.get_temp::<bool>(fold_id)).unwrap_or(false);
            let total: usize = branches.iter().map(|b| b.3.len()).sum();
            let mut menu_rect = egui::Rect::NOTHING;
            let mut settings_rect = egui::Rect::NOTHING;
            let mut settings_clicked = false;
            let mut chevron_rect = egui::Rect::NOTHING;
            let mut header_bottom = f32::NEG_INFINITY;
            let mut grip: Option<(egui::Painter, egui::layers::ShapeIdx, egui::Rect)> = None;
            let paint_layer = ui.layer_id();
            let paint_start = ctx.graphics_mut(|g| g.entry(paint_layer).next_idx().0);
            let scope = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::click_and_drag()), |ui| {
                if is_dragged { ui.set_opacity(0.35); } else if disabled { ui.set_opacity(0.5); }
                ui.spacing_mut().indent = 22.0;
                ui.visuals_mut().indent_has_left_vline = false;
                let outline = if chosen { accent() } else if error.is_some() { p.danger.gamma_multiply(0.8) } else if missing { p.warning.gamma_multiply(0.8) } else { p.line };
                let framed = egui::Frame::new().fill(p.surface)
                    .stroke(egui::Stroke::new(if chosen { 1.5_f32 } else { 1.0_f32 }, outline))
                    .corner_radius(10).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                        ui.set_width((ui.available_width() - 20.0).max(120.0));
                        let header = ui.horizontal(|ui| {
                            ui.set_min_height(34.0);
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.spacing_mut().interact_size.y = 20.0;
                            let (grip_rect, grip_response) = ui.allocate_exact_size(egui::vec2(14.0, 20.0), egui::Sense::hover());
                            if grip_response.hovered() && !dragging { ui.ctx().set_cursor_icon(egui::CursorIcon::Grab); }
                            let painter = ui.painter().clone();
                            grip = Some((painter.clone(), painter.add(egui::Shape::Noop), grip_rect));
                            if has_branches {
                                let chevron = fold_chevron(ui, collapsed, p.muted);
                                chevron_rect = chevron.rect;
                                if chevron.clicked() {
                                    ctx.data_mut(|d| d.insert_temp(fold_id, !collapsed));
                                    ctx.request_repaint();
                                }
                            }
                            block_badge_for(ui, step, 30.0, plugins);
                            let reserved = 38.0 + if error.is_some() { 64.0 } else { 0.0 } + match plugin_info { Some((true, _)) => 88.0, Some((false, _)) => 124.0, None => 0.0 };
                            let text_width = (ui.available_width() - reserved).max(60.0);
                            let text_rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(text_width, 34.0));
                            ui.scope_builder(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.spacing_mut().interact_size.y = 16.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.add(egui::Label::new(RichText::new(format!("{numbering}{}", i + 1)).small().color(p.muted)).selectable(false));
                                    let room = ui.available_width();
                                    elided_label(ui, &title_text, theme::strong(13.0), p.ink, room);
                                });
                                elided_label(ui, &summary_text, egui::TextStyle::Small.resolve(ui.style()), p.muted, text_width);
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let menu = ui.menu_button("...", |ui| {
                                    if ui.button(crate::i18n::tr("Dupliquer")).clicked() { *action = Some(WorkshopAction::Edit(crate::workshop_ops::Edit::Duplicate(path.clone()))); ui.close_menu(); }
                                    if ui.button(crate::i18n::tr("Supprimer")).clicked() { *action = Some(WorkshopAction::Remove(path.clone())); ui.close_menu(); }
                                    if ui.add_enabled(i > 0, egui::Button::new(crate::i18n::tr("Monter"))).clicked() {
                                        *action = Some(WorkshopAction::Edit(crate::workshop_ops::Edit::Move(path.clone(), i - 1))); ui.close_menu();
                                    }
                                    if ui.add_enabled(i + 1 < steps.len(), egui::Button::new(crate::i18n::tr("Descendre"))).clicked() {
                                        *action = Some(WorkshopAction::Edit(crate::workshop_ops::Edit::Move(path.clone(), i + 1))); ui.close_menu();
                                    }
                                    if ui.button(if step.is_disabled() { crate::i18n::tr("Réactiver") } else { crate::i18n::tr("Désactiver") }).clicked() {
                                        *action = Some(WorkshopAction::Edit(crate::workshop_ops::Edit::Toggle(path.clone()))); ui.close_menu();
                                    }
                                    if ui.button(crate::i18n::tr("Insérer un bloc après")).clicked() {
                                        let mut dest = path.clone(); *dest.last_mut().unwrap() += 1;
                                        *insert_at = Some(dest); ui.close_menu();
                                    }
                                });
                                menu_rect = menu.response.rect;
                                match plugin_info {
                                    Some((true, available)) => {
                                        let button = ui.add_enabled(available, egui::Button::new(RichText::new(crate::i18n::tr("Réglages")).size(12.0)));
                                        settings_rect = button.rect;
                                        if button.clicked() { settings_clicked = true; }
                                    }
                                    Some((false, _)) => {
                                        let badge = egui::Frame::new().fill(p.warning.gamma_multiply(0.2)).corner_radius(8).inner_margin(egui::Margin::symmetric(7, 2)).show(ui, |ui| {
                                            ui.add(egui::Label::new(RichText::new(crate::i18n::tr("Plugin manquant")).font(theme::strong(12.0)).color(p.warning)).selectable(false))
                                        });
                                        badge.inner.on_hover_ui(|ui| { ui.style_mut().interaction.selectable_labels = false; ui.label(crate::i18n::tr("Ce plugin n'est plus installé : le bloc est conservé, réinstalle-le pour le réutiliser.")); });
                                    }
                                    None => {}
                                }
                                if let Some(e) = &error {
                                    let badge = egui::Frame::new().fill(p.danger_soft).corner_radius(8).inner_margin(egui::Margin::symmetric(7, 2)).show(ui, |ui| {
                                        ui.add(egui::Label::new(RichText::new(crate::i18n::tr("Erreur")).font(theme::strong(12.0)).color(p.danger)).selectable(false))
                                    });
                                    badge.inner.on_hover_ui(|ui| { ui.style_mut().interaction.selectable_labels = false; ui.label(e.to_string()); });
                                }
                            });
                        });
                        header_bottom = header.response.rect.bottom();
                        if collapsed {
                            // Conteneur replié : une ligne de résumé, qui reste une cible de dépôt (fin de la première branche).
                            let mut end = path.clone(); end.push(0); end.push(branches[0].3.len());
                            let targeted = shown.as_ref().is_some_and(|s| s.len() == path.len() + 2 && s.starts_with(&path));
                            let backdrop = ui.painter().add(egui::Shape::Noop);
                            let row = ui.horizontal(|ui| {
                                ui.add_space(26.0);
                                let (text, ink) = if targeted { (crate::i18n::tr("Déposer ici").to_owned(), accent()) } else { (block_count(total), p.muted) };
                                ui.add(egui::Label::new(RichText::new(text).small().color(ink)).selectable(false));
                            });
                            let area = egui::Rect::from_min_max(egui::pos2(ui.max_rect().left(), row.response.rect.top()), egui::pos2(ui.max_rect().right(), row.response.rect.bottom())).expand2(egui::vec2(6.0, 2.0));
                            if targeted {
                                ui.painter().set(backdrop, egui::Shape::rect_filled(area, 8.0, accent().gamma_multiply(0.14)));
                            }
                            workshop_drop_hit(ui, area, &end, true);
                        } else {
                            for (branch, (label, tag, bcolor, children)) in branches.iter().enumerate() {
                                let mut nested = path.clone(); nested.push(branch);
                                // Branche ciblée : sa zone entière est surlignée derrière son contenu.
                                let targeted = shown.as_ref().is_some_and(|s| s.len() == nested.len() + 1 && s.starts_with(&nested));
                                let backdrop = ui.painter().add(egui::Shape::Noop);
                                let chip_row = ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    ui.spacing_mut().interact_size.y = 18.0;
                                    branch_chip(ui, branch_label(label), tag, *bcolor);
                                    if !children.is_empty() {
                                        ui.add(egui::Label::new(RichText::new(block_count(children.len())).small().color(p.muted)).selectable(false));
                                    }
                                });
                                let inner = ui.indent(branch, |ui| {
                                    let child_number = if matches!(step.active(), Step::Repeat { .. }) {
                                        format!("{numbering}{}.", i + 1)
                                    } else {
                                        format!("{numbering}{}.{}", i + 1, if branch == 0 { "A" } else { "B" })
                                    };
                                    sequence_cards(ui, children, &nested, &child_number, selection, action, insert_at, config, plugins);
                                });
                                // Ligne de liaison verticale colorée entre la chip et ses enfants.
                                let link_x = chip_row.response.rect.left() + 10.0;
                                let (link_top, link_bottom) = (chip_row.response.rect.bottom() - 1.0, (inner.response.rect.bottom() - 6.0).max(chip_row.response.rect.bottom()));
                                let link = egui::Stroke::new(2.0_f32, bcolor.gamma_multiply(0.7));
                                ui.painter().line_segment([egui::pos2(link_x, link_top), egui::pos2(link_x, link_bottom)], link);
                                ui.painter().line_segment([egui::pos2(link_x, link_bottom), egui::pos2(link_x + 8.0, link_bottom)], link);
                                let area = chip_row.response.rect.union(inner.response.rect).expand2(egui::vec2(8.0, 3.0));
                                if targeted {
                                    ui.painter().set(backdrop, egui::Shape::Vec(vec![
                                        egui::Shape::rect_filled(area, 8.0, accent().gamma_multiply(0.10)),
                                        egui::Shape::rect_stroke(area, 8.0, egui::Stroke::new(1.5_f32, accent().gamma_multiply(0.7)), egui::StrokeKind::Inside),
                                    ]));
                                }
                                // Zone entière de la branche : « à la fin » quand aucune carte plus précise n'est visée.
                                let mut end = nested; end.push(children.len());
                                workshop_drop_hit(ui, area.with_min_x(area.min.x - 6.0), &end, true);
                            }
                        }
                    });
                // Liseré gauche de la catégorie (gris quand le bloc est désactivé).
                let rect = framed.response.rect;
                ui.painter().rect_filled(egui::Rect::from_min_max(rect.min, egui::pos2(rect.min.x + 3.0, rect.max.y)),
                    egui::CornerRadius { nw: 10, sw: 10, ne: 0, se: 0 }, if disabled { p.muted } else { color });
            });
            let card = scope.response;
            let r = card.rect;
            #[cfg(test)]
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(("workshop_card_rect", path.clone())), r));
            if let Some((painter, index, rect)) = grip {
                painter.set(index, grip_shape(rect, if card.hovered() || is_dragged { accent() } else { p.muted }));
            }
            let new_card = previously.as_ref().is_some_and(|ids| !ids.contains(&identities[i]));
            let (offset, scale) = motion::workshop_card(&ctx, identities[i], r.center(), new_card, enabled);
            if offset.length_sq() > 0.01 || (scale - 1.0).abs() > 0.001 {
                let transform = egui::emath::TSTransform {
                    scaling: scale,
                    translation: r.center().to_vec2() * (1.0 - scale) + offset,
                };
                ctx.graphics_mut(|g| {
                    let list = g.entry(paint_layer);
                    let end = list.next_idx().0;
                    for n in paint_start..end { list.mutate_shape(egui::layers::ShapeIdx(n), |shape| {
                        shape.shape.transform(transform);
                    });}
                });
            }
            let pressed_on_control = ui.input(|i| i.pointer.press_origin()).is_some_and(|origin| menu_rect.contains(origin) || chevron_rect.contains(origin) || settings_rect.contains(origin));
            if card.drag_started() && !pressed_on_control {
                let grab = ui.input(|i| i.pointer.press_origin()).map_or(egui::vec2(24.0, 16.0), |origin| origin - r.min);
                ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::new("workshop_drag"), path.clone());
                    d.insert_temp(egui::Id::new("workshop_grab"), grab);
                    d.remove::<(egui::Pos2, f64)>(egui::Id::new("workshop_float_pos"));
                });
            }
            let pointer_on_control = ui.input(|i| i.pointer.hover_pos()).is_some_and(|pos| menu_rect.contains(pos) || chevron_rect.contains(pos) || settings_rect.contains(pos));
            if settings_clicked {
                // « Réglages » sur la carte : sélectionne le bloc et ouvre la fenêtre de réglages de son action.
                *selection = Some(path.clone());
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("plugin_block_open"), path.clone()));
            }
            if card.hovered() && !dragging && !pointer_on_control { ctx.set_cursor_icon(egui::CursorIcon::Grab); }
            if card.clicked() && !pressed_on_control {
                *selection = if chosen { None } else { Some(path.clone()) };
                if matches!(step.active(), Step::PluginAction { .. }) {
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("plugin_block_open"), path.clone()));
                }
            }
            // Survol prolongé d'un conteneur replié pendant un glisser : il se déplie (~600 ms).
            let hover_id = egui::Id::new(("workshop_fold_hover", path.clone()));
            if collapsed && dragging && !is_dragged && ctx.input(|i| i.pointer.hover_pos()).is_some_and(|pos| r.contains(pos)) {
                let now = ctx.input(|i| i.time);
                let since = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(hover_id, || now));
                if now - since >= FOLD_HOVER_SECS {
                    ctx.data_mut(|d| { d.insert_temp(fold_id, false); d.remove::<f64>(hover_id); });
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
            } else if collapsed {
                ctx.data_mut(|d| d.remove::<f64>(hover_id));
            }
            if is_dragged { workshop_ghost(&ctx, step, &format!("{numbering}{}", i + 1), r.width(), plugins, enabled); }
            // Zones de dépôt : moitié haute = avant, moitié basse = après (en-tête / pied pour un conteneur).
            // Elles débordent de 11 px dans l'interstice entre cartes pour qu'aucun pixel ne soit « sans cible ».
            let split = if has_branches { header_bottom + 2.0 } else { r.center().y };
            let top = egui::Rect::from_min_max(egui::pos2(r.min.x, r.min.y - 11.0), egui::pos2(r.max.x, split));
            workshop_drop_hit(ui, top, &path, false);
            let mut after = path.clone(); *after.last_mut().unwrap() += 1;
            let bottom_from = if !has_branches { split } else if collapsed { r.max.y - 8.0 } else { r.max.y - 18.0 };
            let bottom = egui::Rect::from_min_max(egui::pos2(r.min.x, bottom_from), egui::pos2(r.max.x, r.max.y + 11.0));
            workshop_drop_hit(ui, bottom, &after, false);
        });
    }
    ctx.data_mut(|d| d.insert_temp(seen_id, identities));
    let mut end = parent.to_vec();
    end.push(steps.len());
    if shown.as_deref() == Some(end.as_slice()) {
        workshop_slot_zone(ui, &end, true, insert_at);
    } else if !parent.is_empty() {
        if steps.is_empty() {
            workshop_slot_zone(ui, &end, false, insert_at);
        } else {
            let strip =
                ui.allocate_response(egui::vec2(ui.available_width(), 12.0), egui::Sense::hover());
            workshop_drop_hit(ui, strip.rect, &end, false);
        }
    }
}
/// Emplacement de dépôt : cadre en pointillés de la hauteur d'une carte. `target` = c'est ici que le
/// bloc tombera (« Déposer ici », fond d'accent) ; sinon c'est la zone discrète d'une branche vide.
fn workshop_slot_zone(
    ui: &mut egui::Ui,
    at: &[usize],
    target: bool,
    insert_at: &mut Option<Vec<usize>>,
) {
    let p = theme::palette(ui.ctx());
    let dragging = workshop_dragging(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2((ui.available_width() - 2.0).max(80.0), DROP_SLOT_HEIGHT),
        egui::Sense::click(),
    );
    // Un clic désigne l'emplacement comme cible d'insertion (bibliothèque, « + Ajouter un bloc »).
    if response.clicked() && !dragging {
        *insert_at = if insert_at.as_deref() == Some(at) {
            None
        } else {
            Some(at.to_vec())
        };
    }
    let chosen = !target && insert_at.as_deref() == Some(at);
    #[cfg(test)]
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new(("workshop_slot_rect", at.to_vec())), rect));
    let inner = rect.shrink(1.0);
    let painter = ui.painter();
    let (stroke_color, label, font, ink) = if target {
        painter.rect_filled(inner, 10.0, accent().gamma_multiply(0.16));
        (
            accent(),
            crate::i18n::tr("Déposer ici"),
            egui::TextStyle::Button.resolve(ui.style()),
            accent(),
        )
    } else if chosen {
        painter.rect_filled(inner, 10.0, accent().gamma_multiply(0.12));
        (
            accent(),
            crate::i18n::tr("Insertion ici — choisis un bloc"),
            egui::TextStyle::Button.resolve(ui.style()),
            accent(),
        )
    } else {
        (
            if dragging || response.hovered() {
                accent().gamma_multiply(0.55)
            } else {
                p.muted.gamma_multiply(0.55)
            },
            crate::i18n::tr("Vide — clique ici ou glisse un bloc"),
            egui::TextStyle::Small.resolve(ui.style()),
            p.muted,
        )
    };
    let corners = [
        inner.left_top(),
        inner.right_top(),
        inner.right_bottom(),
        inner.left_bottom(),
        inner.left_top(),
    ];
    painter.extend(egui::Shape::dashed_line(
        &corners,
        egui::Stroke::new(1.5_f32, stroke_color),
        6.0,
        4.0,
    ));
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, font, ink);
    workshop_drop_hit(ui, rect.expand2(egui::vec2(0.0, 8.0)), at, false);
}
/// Poignée dessinée : grille de 2 colonnes × 3 rangées de disques pleins (aucune police requise).
fn grip_shape(rect: egui::Rect, color: Color32) -> egui::Shape {
    let mut dots = Vec::with_capacity(6);
    for column in 0..2 {
        for row in 0..3 {
            let offset = egui::vec2((column as f32 - 0.5) * 5.0, (row as f32 - 1.0) * 5.0);
            dots.push(egui::Shape::circle_filled(
                rect.center() + offset,
                1.7,
                color,
            ));
        }
    }
    egui::Shape::Vec(dots)
}
/// Le dessin suit un ressort amorti ; l'état n'existe que pendant le geste et ne change aucun hit-test.
fn workshop_float_pos(ctx: &egui::Context, target: egui::Pos2, enabled: bool) -> egui::Pos2 {
    let id = egui::Id::new("workshop_float_pos");
    let now = ctx.input(|i| i.time);
    let previous = ctx.data(|d| d.get_temp::<(egui::Pos2, f64)>(id));
    let result = if enabled {
        previous.map_or(target, |(old, then)| {
            let dt = (now - then).clamp(0.0, 0.05) as f32;
            let factor = 1.0 - (-dt * 24.0).exp();
            old.lerp(target, factor)
        })
    } else {
        target
    };
    ctx.data_mut(|d| d.insert_temp(id, (result, now)));
    if enabled && result.distance(target) > 0.4 {
        ctx.request_repaint();
    }
    result
}
/// Slightly tilted carried card; only Tooltip paint is rotated, never the source hit-tests.
fn workshop_ghost_tilt(ctx: &egui::Context, layer: egui::LayerId, center: egui::Pos2) {
    let angle = -4.0_f32.to_radians();
    fn rotate(pos: egui::Pos2, center: egui::Pos2, angle: f32) -> egui::Pos2 {
        let v = pos - center;
        center
            + egui::vec2(
                v.x * angle.cos() - v.y * angle.sin(),
                v.x * angle.sin() + v.y * angle.cos(),
            )
    }
    fn rotate_shape(shape: &mut egui::Shape, center: egui::Pos2, angle: f32) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for child in shapes {
                    rotate_shape(child, center, angle);
                }
            }
            egui::Shape::Rect(rect) => {
                let points = [
                    rect.rect.left_top(),
                    rect.rect.right_top(),
                    rect.rect.right_bottom(),
                    rect.rect.left_bottom(),
                ]
                .map(|p| rotate(p, center, angle))
                .to_vec();
                *shape = egui::Shape::convex_polygon(points, rect.fill, rect.stroke);
            }
            egui::Shape::Path(path) => {
                for point in &mut path.points {
                    *point = rotate(*point, center, angle);
                }
            }
            egui::Shape::Text(text) => {
                text.pos = rotate(text.pos, center, angle);
                text.angle += angle;
            }
            egui::Shape::Circle(circle) => circle.center = rotate(circle.center, center, angle),
            egui::Shape::LineSegment { points, .. } => {
                for point in points {
                    *point = rotate(*point, center, angle);
                }
            }
            egui::Shape::Mesh(mesh) => {
                for vertex in &mut std::sync::Arc::make_mut(mesh).vertices {
                    vertex.pos = rotate(vertex.pos, center, angle);
                }
            }
            _ => {}
        }
    }
    ctx.graphics_mut(|g| {
        let list = g.entry(layer);
        for n in 0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(n), |clipped| {
                rotate_shape(&mut clipped.shape, center, angle)
            });
        }
    });
}
/// Calque Tooltip non interactif : la carte ne perturbe jamais le survol des blocs dessous.
fn workshop_ghost(
    ctx: &egui::Context,
    step: &Step,
    number: &str,
    width: f32,
    plugins: &[crate::plugins::Plugin],
    enabled: bool,
) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let grab = ctx
        .data(|d| d.get_temp::<egui::Vec2>(egui::Id::new("workshop_grab")))
        .unwrap_or(egui::vec2(24.0, 16.0));
    let p = theme::palette(ctx);
    let texts = card_texts(step, plugins);
    let target = pos - grab;
    let position = workshop_float_pos(ctx, target, enabled);
    let area = egui::Area::new(egui::Id::new("workshop_ghost"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(position)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.raised)
                .stroke(egui::Stroke::new(1.5_f32, accent()))
                .corner_radius(10)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(110),
                })
                .show(ui, |ui| {
                    ui.set_width(width.clamp(200.0, 380.0) - 20.0);
                    ui.horizontal(|ui| {
                        ui.set_min_height(34.0);
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (grip_rect, _) =
                            ui.allocate_exact_size(egui::vec2(14.0, 20.0), egui::Sense::hover());
                        ui.painter().add(grip_shape(grip_rect, accent()));
                        block_badge_for(ui, step, 30.0, plugins);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.add(
                                    egui::Label::new(RichText::new(number).small().color(p.muted))
                                        .selectable(false),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(texts.0).font(theme::strong(13.0)),
                                    )
                                    .truncate()
                                    .selectable(false),
                                );
                            });
                            ui.add(
                                egui::Label::new(RichText::new(texts.1).small().color(p.muted))
                                    .truncate()
                                    .selectable(false),
                            );
                        });
                    });
                });
        });
    if enabled {
        let scale = 1.05;
        ctx.transform_layer_shapes(
            area.response.layer_id,
            egui::emath::TSTransform {
                scaling: scale,
                translation: area.response.rect.center().to_vec2() * (1.0 - scale),
            },
        );
        workshop_ghost_tilt(ctx, area.response.layer_id, area.response.rect.center());
    }
}
/// Fantôme d'un bloc de la bibliothèque glissé vers la séquence.
fn workshop_palette_ghost(
    ctx: &egui::Context,
    step: &Step,
    title: &str,
    plugins: &[crate::plugins::Plugin],
    enabled: bool,
) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let p = theme::palette(ctx);
    let position = workshop_float_pos(ctx, pos + egui::vec2(14.0, -14.0), enabled);
    let area = egui::Area::new(egui::Id::new("workshop_ghost"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(position)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.raised)
                .stroke(egui::Stroke::new(1.5_f32, accent()))
                .corner_radius(10)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(110),
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        block_badge_for(ui, step, 26.0, plugins);
                        ui.add(
                            egui::Label::new(RichText::new(title).font(theme::strong(13.0)))
                                .selectable(false),
                        );
                    });
                });
        });
    if enabled {
        let scale = 1.05;
        ctx.transform_layer_shapes(
            area.response.layer_id,
            egui::emath::TSTransform {
                scaling: scale,
                translation: area.response.rect.center().to_vec2() * (1.0 - scale),
            },
        );
        workshop_ghost_tilt(ctx, area.response.layer_id, area.response.rect.center());
    }
}
/// Enregistre la cible de dépôt sous le pointeur. Le chemin le plus profond gagne ; `weak` ne vaut que
/// si aucune cible plus précise n'a été trouvée. Déposer un bloc dans sa propre descendance est refusé.
fn workshop_drop_hit(ui: &egui::Ui, rect: egui::Rect, at: &[usize], weak: bool) {
    let ctx = ui.ctx();
    if !workshop_dragging(ctx) {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    if !rect.intersects(ui.clip_rect()) || !rect.contains(pos) || !ui.clip_rect().contains(pos) {
        return;
    }
    let id = egui::Id::new("workshop_drop_at");
    let invalid = egui::Id::new("workshop_drop_invalid");
    if ctx.data(|d| d.get_temp::<bool>(invalid)).unwrap_or(false) {
        return;
    }
    if let Some(from) = ctx.data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("workshop_drag"))) {
        let copy = ctx.input(|i| i.modifiers.ctrl);
        if !copy && at.len() > 1 && at[..at.len() - 1].starts_with(&from) {
            ctx.data_mut(|d| d.insert_temp(invalid, true));
            return;
        }
    }
    let previous = ctx.data(|d| d.get_temp::<Vec<usize>>(id));
    if previous
        .as_ref()
        .is_some_and(|p| p.len() > at.len() || weak)
    {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, at.to_vec()));
}

enum WorkshopAction {
    Edit(crate::workshop_ops::Edit),
    Remove(Vec<usize>),
}

pub(super) fn workshop_steps(key: &Key, automatic: bool) -> &[Step] {
    if automatic {
        key.automatic_steps.as_deref().unwrap_or(&[])
    } else {
        &key.steps
    }
}

pub(super) fn workshop_steps_mut(key: &mut Key, automatic: bool) -> &mut Vec<Step> {
    if automatic {
        key.automatic_steps.get_or_insert_with(Vec::new)
    } else {
        &mut key.steps
    }
}

impl App {
    pub(super) fn automation_prompt(&self) -> String {
        let profile = &self.config.profiles[self.config.active].name;
        let destination =
            serde_json::json!({"profile":profile,"page":self.config.page,"key":self.selected+1});
        format!("Utilise le connecteur MCP NovyDeck pour proposer cette automatisation :\n{}\n\nDestination exacte : {destination}\nLis d’abord novydeck_get_state et novydeck_get_profile. Si la demande concerne l’audio, utilise novydeck_get_audio_devices pour récupérer les identifiants réels. Tu peux utiliser novydeck_get_icons ; pour audio_switch, first_icon/second_icon acceptent builtin:headphones, builtin:speakers et builtin:microphone. Crée les étapes avec novydeck_configure_key (conditions, répétitions et variables possibles). Si une information manque, demande-la-moi au lieu d’inventer un périphérique, un programme ou un script. N’exécute aucune macro. Attends la validation de la proposition dans NovyDeck ; les blocs resteront ensuite modifiables dans l’Atelier.",self.assistant_request.trim())
    }
    pub(super) fn presented_key(&self, index: usize) -> Key {
        let Some(key) = self.config.keys().get(index) else {
            return Key::default();
        };
        self.automatic_plugin_key(
            self.state_key(
                index,
                crate::obs_monitor::present_key(
                    &crate::audio::present_key(key, &self.audio),
                    &self.obs_state,
                ),
            ),
            &self.config,
            index,
        )
    }
    pub(super) fn refresh_hotkeys(&self) {
        if let Some(desktop) = &self.desktop {
            if self.recording.is_some() || self.trigger_recording {
                let _ = desktop.tx.send(crate::desktop::Command::Hotkeys(vec![]));
                return;
            }
            let name = &self.config.profiles[self.config.active].name;
            let bindings = self
                .preferences
                .triggers
                .iter()
                .filter(|t| {
                    t.kind == "hotkey"
                        && &t.profile == name
                        && t.page == self.config.page
                        && t.key < 15
                })
                .map(|t| (t.key, t.keys.clone()))
                .collect();
            let _ = desktop.tx.send(crate::desktop::Command::Hotkeys(bindings));
        }
    }
    pub(super) fn extras(&mut self, ctx: &egui::Context) {
        if self.open_requested {
            self.open_requested = false;
            let viewport = ctx.input(|i| i.viewport().clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            if viewport.minimized == Some(true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            }
            if viewport.focused != Some(true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        if self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.asset_browser(ctx);
        self.saved_variables_window(ctx);
    }
    fn saved_variables_window(&mut self, ctx: &egui::Context) {
        if !self.show_saved_variables {
            return;
        }
        let mut open = self.show_saved_variables;
        crate::theme::fixed_window(crate::i18n::tr("Variables enregistrées")).icon(crate::iconset::Ico::Variable)
            .default_width(480.0)
            .open(&mut open)
            .resizable(true)
            .show(ctx, |ui| {
                dialog::intro(ui, crate::i18n::tr(
                    "Conservées dans variables.json ; {nom} les utilise dans les macros suivantes.",
                ));
                let mut remove = None;
                let variables = crate::persistent_variables::snapshot();
                if variables.is_empty() {
                    dialog::hint(ui, crate::i18n::tr("Aucune variable pour l’instant. Le bloc « Définir une variable » de l’Atelier en crée avec « Conserver entre les macros »."));
                }
                for (name, original) in variables {
                    let mut value = original.clone();
                    dialog::row(ui, &name, "", |ui| {
                        let delete = crate::i18n::tr("Supprimer");
                        if theme::icon_button(ui, Ico::Delete, delete).clicked() {
                            remove = Some(name.clone());
                        }
                        let edit = egui::TextEdit::singleline(&mut value).desired_width(230.0);
                        if dialog::field(ui, edit).changed() && value != original {
                            if let Err(e) = crate::persistent_variables::set(&name, &value) {
                                self.fail(crate::i18n::trf(
                                    "Variable non enregistrée : {e}",
                                    &[("e", &(e))],
                                ));
                            }
                        }
                    });
                }
                if let Some(name) = remove {
                    if let Err(e) = crate::persistent_variables::remove(&name) {
                        self.fail(crate::i18n::trf(
                            "Variable non supprimée : {e}",
                            &[("e", &(e))],
                        ));
                    }
                }
            });
        self.show_saved_variables = open;
    }
    pub(super) fn start_workshop_run(&mut self, dry: bool) {
        self.start_workshop_run_path(dry, false);
    }
    pub(super) fn start_workshop_run_path(&mut self, dry: bool, automatic: bool) {
        if self.engine.running.load(Ordering::SeqCst) {
            return;
        }
        let mut key = self.config.keys()[self.selected].clone();
        if automatic {
            key.steps = key.automatic_steps.take().unwrap_or_default();
            key.plugin = None;
        }
        if key.steps.is_empty() && key.plugin.is_none() {
            self.fail(crate::i18n::tr("Ajoute un bloc avant de tester.").into());
            return;
        }
        if key.steps.is_empty() {
            let binding = key.plugin.as_ref().expect("checked plugin binding");
            key.steps.push(Step::PluginAction {
                plugin: binding.plugin.clone(),
                action: binding.action.clone(),
                settings: binding.settings.clone(),
                label: String::new(),
            });
        }
        if let Err(e) = validate_key(&key, &self.config) {
            self.fail(crate::i18n::trf("Action à corriger : {e}", &[("e", &(e))]));
            return;
        }
        key.runtime_id = Some(crate::engine::identity(
            &self.config.profiles[self.config.active].name,
            &self.config.page,
            self.selected,
        ));
        // A workshop run never queues behind another macro; no real side effect on dry mode.
        key.run_mode = Some(crate::model::RunMode::Ignore);
        key.debounce_ms = 0;
        self.workshop_journal.begin(dry);
        self.engine
            .start_workshop(key, dry, self.config.obs.clone());
    }
    /// Aperçu et nom de la touche en cours de construction.
    fn workshop_title(&mut self, ui: &mut egui::Ui) {
        if self.plugin_face(self.selected).is_none() {
            let shown = self.presented_key(self.selected);
            let size = self.config.image_size;
            let preview = self
                .key_previews
                .texture(ui.ctx(), self.selected, &shown, size, None);
            if let Ok(texture) = preview {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::hover());
                theme::rounded_image(ui.painter(), texture.id(), rect, 6.0);
            }
        }
        let key = &self.config.keys()[self.selected];
        let number = format!("{:02}", self.selected + 1);
        let title = if key.label.is_empty() {
            crate::i18n::trf("Atelier · Touche {key}", &[("key", &number)])
        } else {
            crate::i18n::trf(
                "Atelier · Touche {key} · {label}",
                &[("key", &number), ("label", &key.label)],
            )
        };
        ui.add(egui::Label::new(RichText::new(title).strong()).truncate());
    }
    pub(super) fn workflow(&mut self, ctx: &egui::Context) {
        if !self.show_workflow {
            return;
        }
        let mut record = None;
        let mut pick_audio = None;
        let mut changed = false;
        let mut export = false;
        let pending_id = egui::Id::new("workshop_template_pending");
        let mut template_choice = ctx.data(|d| d.get_temp::<usize>(pending_id));
        let mut template_action = None;
        let selected_id = egui::Id::new("workshop_trace_selected");
        let trace_id = egui::Id::new("workshop_trace");
        let context_id = egui::Id::new("workshop_context");
        let current = (self.config.active, self.config.page.clone(), self.selected);
        let automatic_id = egui::Id::new("workshop_automatic_path");
        let mut automatic = ctx
            .data(|d| d.get_temp::<bool>(automatic_id))
            .unwrap_or(false);
        if ctx
            .data(|d| d.get_temp::<(usize, String, usize)>(context_id))
            .as_ref()
            != Some(&current)
        {
            automatic = false;
            ctx.data_mut(|d| {
                d.insert_temp(automatic_id, false);
                d.insert_temp(context_id, current.clone());
                d.remove::<Vec<usize>>(egui::Id::new("workshop_path"));
                d.remove::<usize>(egui::Id::new("workshop_selected"));
                d.remove::<Vec<usize>>(egui::Id::new("workshop_insert_at"));
            });
        }
        let path_id = egui::Id::new("workshop_path");
        let mut selection = ctx.data(|d| d.get_temp::<Vec<usize>>(path_id));
        if selection.as_ref().is_some_and(|path| {
            step_mut(
                workshop_steps_mut(&mut self.config.keys_mut()[self.selected], automatic),
                path,
            )
            .is_none()
        }) {
            selection = None;
        }
        let selection_before = selection.clone();
        let mut action: Option<WorkshopAction> = None;
        let drop_id = egui::Id::new("workshop_drop_at");
        // La cible de l'image précédente sert à dessiner l'emplacement ; une nouvelle est recalculée.
        ctx.data_mut(|d| {
            match d.get_temp::<Vec<usize>>(drop_id) {
                Some(previous) => d.insert_temp(egui::Id::new("workshop_drop_shown"), previous),
                None => {
                    d.remove::<Vec<usize>>(egui::Id::new("workshop_drop_shown"));
                }
            }
            d.remove::<Vec<usize>>(drop_id);
            d.remove::<bool>(egui::Id::new("workshop_drop_invalid"));
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.data_mut(|d| {
                d.remove::<Vec<usize>>(egui::Id::new("workshop_drag"));
                d.remove::<usize>(egui::Id::new("workshop_palette_drag"));
                d.remove::<(String, String)>(egui::Id::new("workshop_palette_plugin"));
                d.remove::<(egui::Pos2, f64)>(egui::Id::new("workshop_float_pos"));
            });
        }
        // La cible d'insertion n'est valable que tant que la structure des blocs n'a pas changé
        // (suppression, déplacement, glisser-déposer, annulation…) : sinon le chemin désignerait
        // un autre emplacement.
        let structure_signature = |app: &Self, automatic: bool| {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            format!(
                "{:?}",
                workshop_steps(&app.config.keys()[app.selected], automatic)
            )
            .hash(&mut hasher);
            hasher.finish()
        };
        let signature_id = egui::Id::new("workshop_insert_sig");
        let mut insert_at = ctx
            .data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("workshop_insert_at")))
            .filter(|_| {
                ctx.data(|d| d.get_temp::<u64>(signature_id))
                    == Some(structure_signature(self, automatic))
            });
        let insert_at_loaded = insert_at.clone();
        if !ctx.wants_keyboard_input() {
            if let Some(path) = selection.clone() {
                let index = *path.last().unwrap();
                let len = {
                    let mut tree =
                        workshop_steps(&self.config.keys()[self.selected], automatic).to_vec();
                    let mut p = path.clone();
                    p.pop();
                    if !p.is_empty() {
                        p.pop();
                    }
                    if p.is_empty() {
                        tree.len()
                    } else {
                        if let Some(parent) = crate::workshop_ops::get(&mut tree, &p) {
                            match (parent.active(), path[path.len() - 2]) {
                                (Step::Repeat { steps, .. }, 0) => steps.len(),
                                (Step::Toggle { a, .. }, 0) => a.len(),
                                (Step::Toggle { b, .. }, 1) => b.len(),
                                (
                                    Step::IfCondition { then_steps, .. }
                                    | Step::IfWindow { then_steps, .. }
                                    | Step::IfVariable { then_steps, .. },
                                    0,
                                ) => then_steps.len(),
                                (
                                    Step::IfCondition { else_steps, .. }
                                    | Step::IfWindow { else_steps, .. }
                                    | Step::IfVariable { else_steps, .. },
                                    1,
                                ) => else_steps.len(),
                                _ => 0,
                            }
                        } else {
                            0
                        }
                    }
                };
                let op = ctx.input(|input| {
                    if input.modifiers.ctrl && input.key_pressed(egui::Key::D) {
                        Some(0)
                    } else if !input.modifiers.ctrl && input.key_pressed(egui::Key::Delete) {
                        Some(1)
                    } else if input.modifiers.ctrl && input.key_pressed(egui::Key::ArrowUp) {
                        Some(2)
                    } else if input.modifiers.ctrl && input.key_pressed(egui::Key::ArrowDown) {
                        Some(3)
                    } else if !input.modifiers.ctrl && input.key_pressed(egui::Key::ArrowUp) {
                        Some(4)
                    } else if !input.modifiers.ctrl && input.key_pressed(egui::Key::ArrowDown) {
                        Some(5)
                    } else if input.key_pressed(egui::Key::Escape) {
                        Some(6)
                    } else {
                        None
                    }
                });
                match op {
                    Some(0) => {
                        action = Some(WorkshopAction::Edit(crate::workshop_ops::Edit::Duplicate(
                            path,
                        )))
                    }
                    Some(1) => action = Some(WorkshopAction::Remove(path)),
                    Some(2) if index > 0 => {
                        action = Some(WorkshopAction::Edit(crate::workshop_ops::Edit::Move(
                            path,
                            index - 1,
                        )))
                    }
                    Some(3) if index + 1 < len => {
                        action = Some(WorkshopAction::Edit(crate::workshop_ops::Edit::Move(
                            path,
                            index + 1,
                        )))
                    }
                    Some(4) if index > 0 => {
                        *selection.as_mut().unwrap().last_mut().unwrap() -= 1;
                    }
                    Some(5) if index + 1 < len => {
                        *selection.as_mut().unwrap().last_mut().unwrap() += 1;
                    }
                    Some(6) => selection = None,
                    _ => {}
                }
            }
        }
        let compact = ctx.screen_rect().width() < 1500.0;
        let palette_id = egui::Id::new("workshop_palette_open");
        let mut palette_open = ctx.data(|d| d.get_temp::<bool>(palette_id)).unwrap_or(true);
        if compact && self.workshop_chat.open {
            palette_open = false;
        }
        // Trop étroit pour les deux colonnes : les propriétés d'un bloc prennent la place de la
        // bibliothèque, qui revient quand on les ferme.
        let narrow = ctx.screen_rect().width() < 1060.0;
        let aside_id = egui::Id::new("workshop_palette_aside");
        let mut aside = narrow
            && selection.is_some()
            && !self.preferences.workshop_advanced
            && ctx.data(|d| d.get_temp::<bool>(aside_id)).unwrap_or(false);
        let library_shown = palette_open && !aside;
        egui::TopBottomPanel::top("workshop_header").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("← Retour au deck")).clicked() {
                    self.show_workflow = false;
                    selection = None;
                }
                let text = if library_shown { crate::i18n::tr("Masquer les blocs") } else { crate::i18n::tr("Afficher les blocs") };
                if ui.button(text).clicked() {
                    palette_open = !library_shown;
                    aside = false;
                    if palette_open && compact { self.workshop_chat.open = false; }
                }
                // Tout ce qui agit sur la macro est à droite, l'action principale au bord.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(theme::primary(crate::i18n::tr("Enregistrer"))).clicked() { self.save(); }
                    if self.preferences.workshop_advanced && ui.button(crate::i18n::tr("Exporter AHK")).clicked() { export = true; }
                    template_menu(ui, &mut template_choice);
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (value, text) in [(true, crate::i18n::tr("Avancé")), (false, crate::i18n::tr("Simple"))] {
                            let on = self.preferences.workshop_advanced == value;
                            if choice(ui, on, false, text).clicked() && !on {
                                self.preferences.workshop_advanced = value;
                                self.save_preferences();
                            }
                        }
                    });
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        self.workshop_title(ui);
                    });
                });
            });
            ui.add_space(4.0);
            if let Some(index) = template_choice {
                let existing = workshop_steps(&self.config.keys()[self.selected], automatic).len();
                if existing == 0 { template_action = Some((index, false)); }
                else {
                    ui.label(crate::i18n::tr("Cette touche contient déjà des blocs. Choisis comment utiliser le modèle :"));
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::tr("Ajouter à la fin")).clicked() { template_action = Some((index, false)); }
                        if ui.button(crate::i18n::tr("Remplacer les blocs")).clicked() { template_action = Some((index, true)); }
                    });
                }
            }
        });
        let search_id = egui::Id::new("workshop_search");
        let mut search = ctx
            .data(|d| d.get_temp::<String>(search_id))
            .unwrap_or_default();
        let mut add = None;
        let mut add_plugin = None;
        // Inventaire partagé et mis en cache par le gestionnaire (même Arc d'une image à l'autre) ; il ne change
        // qu'à l'installation, la mise à jour ou la désinstallation d'un plugin.
        let installed_plugins = self
            .plugins
            .as_ref()
            .map(|m| m.inventory())
            .unwrap_or_default();
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("workshop_plugins_known"),
                self.plugins.is_some(),
            )
        });
        let mut to_end = false;
        let mut favorite_toggle: Option<String> = None;
        if !(compact && self.workshop_chat.open) {
            ctx.data_mut(|d| d.insert_temp(palette_id, palette_open));
        }
        ctx.data_mut(|d| d.insert_temp(aside_id, aside));
        let library_shown = palette_open && !aside && !(compact && self.workshop_chat.open);
        if library_shown {
            egui::SidePanel::left("workshop_library")
                .resizable(!compact)
                .default_width(if compact { 270.0 } else { 300.0 })
                .min_width(240.0)
                .max_width(if compact { 270.0 } else { 360.0 })
                .frame(workshop_side_frame(ctx))
                .show(ctx, |ui| {
                    ui.label(RichText::new(crate::i18n::tr("BIBLIOTHÈQUE DE BLOCS")).strong());
                    let response = library::search_field(ui, &mut search);
                    let kinds: Vec<_> = BLOCK_CATEGORIES
                        .iter()
                        .flat_map(|(category, kinds)| {
                            kinds.iter().copied().filter(|&kind| {
                                (self.preferences.workshop_advanced || kind != 18)
                                    && matches_palette(kind, category, &search)
                            })
                        })
                        .collect();
                    let cursor_id = egui::Id::new("workshop_palette_cursor");
                    let mut cursor = ctx.data(|d| d.get_temp::<usize>(cursor_id)).unwrap_or(0);
                    if !kinds.is_empty() {
                        cursor = cursor.min(kinds.len() - 1);
                    }
                    if response.changed() {
                        cursor = 0;
                    }
                    if response.has_focus() && !kinds.is_empty() {
                        if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                            cursor = (cursor + 1) % kinds.len();
                        }
                        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                            cursor = (cursor + kinds.len() - 1) % kinds.len();
                        }
                        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            add = Some(kinds[cursor]);
                        }
                    }
                    ctx.data_mut(|d| d.insert_temp(cursor_id, cursor));
                    ui.separator();
                    let result = library::show(
                        ui,
                        &search,
                        self.preferences.workshop_advanced,
                        response.has_focus().then_some(cursor),
                        &installed_plugins,
                        &self.preferences.workshop_favorites,
                    );
                    if result.add.is_some() {
                        add = result.add;
                    }
                    if result.add_plugin.is_some() {
                        add_plugin = result.add_plugin;
                    }
                    to_end |= result.to_end;
                    if result.favorite.is_some() {
                        favorite_toggle = result.favorite;
                    }
                });
        }
        ctx.data_mut(|d| d.insert_temp(search_id, search));
        if let Some(key) = favorite_toggle {
            let favorites = &mut self.preferences.workshop_favorites;
            if let Some(index) = favorites.iter().position(|k| *k == key) {
                favorites.remove(index);
            } else {
                favorites.push(key);
                if favorites.len() > 64 {
                    favorites.remove(0);
                }
            }
            self.save_preferences();
        }
        if !self.engine.running.load(Ordering::SeqCst) {
            self.running_block.clear();
        }
        let validation_config = self.config.clone();
        let profiles = self
            .config
            .profiles
            .iter()
            .map(|p| p.name.clone())
            .collect::<Vec<_>>();
        let pages = self.config.profiles[self.config.active].pages.clone();
        let selected = self.selected;
        let target = (self.config.active, self.config.page.clone(), selected);
        let dialog_tx = self.dialog_tx.clone();
        let can_run =
            !self.engine.running.load(Ordering::SeqCst) && !self.workshop_journal.confirm_real;
        egui::TopBottomPanel::bottom("workshop_journal_bar").show(ctx, |ui| {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                let label = if self.workshop_journal.open {
                    crate::i18n::tr("Masquer")
                } else {
                    crate::i18n::tr("Journal")
                };
                if ui.add(iconset::button(ui.ctx(), Ico::Log, label)).clicked() {
                    self.workshop_journal.open = !self.workshop_journal.open;
                }
                // À droite, dans l'ordre d'usage : simuler d'abord, exécuter ensuite.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let run = iconset::button(
                        ui.ctx(),
                        Ico::Actions,
                        crate::i18n::tr("Tester pour de vrai"),
                    );
                    if ui
                        .add_enabled(can_run, run)
                        .on_hover_text(crate::i18n::tr(
                            "Exécute réellement les actions, après confirmation",
                        ))
                        .clicked()
                    {
                        self.workshop_journal.confirm_real = true;
                    }
                    let simulate = iconset::button(ui.ctx(), Ico::Play, crate::i18n::tr("Simuler"))
                        .fill(theme::palette(ui.ctx()).accent_soft);
                    if ui
                        .add_enabled(can_run, simulate)
                        .on_hover_text(crate::i18n::tr(
                            "Déroule les actions dans le journal, sans aucun effet sur le PC",
                        ))
                        .clicked()
                    {
                        self.start_workshop_run_path(true, automatic);
                    }
                    let assistant = if self.workshop_chat.open {
                        crate::i18n::tr("Fermer l’assistant")
                    } else {
                        crate::i18n::tr("Assistant")
                    };
                    if ui
                        .add(iconset::button(ui.ctx(), Ico::Robot, assistant))
                        .clicked()
                    {
                        self.workshop_chat.open = !self.workshop_chat.open;
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let muted = theme::palette(ui.ctx()).text_secondary;
                        let summary = RichText::new(self.workshop_journal.summary()).color(muted);
                        ui.add(egui::Label::new(summary).truncate());
                    });
                });
            });
            if self.workshop_journal.open {
                ui.separator();
                ui.label(if self.workshop_journal.mode == Some(false) {
                    crate::i18n::tr("EXÉCUTION RÉELLE")
                } else {
                    crate::i18n::tr("SIMULATION")
                });
                egui::ScrollArea::vertical()
                    .id_salt("workshop_journal_lines")
                    .max_height(145.0)
                    .show(ui, |ui| {
                        for line in &self.workshop_journal.lines {
                            let title = if let Some(path) = &line.path {
                                format!(
                                    "{} · {}",
                                    path.iter()
                                        .step_by(2)
                                        .map(|i| (i + 1).to_string())
                                        .collect::<Vec<_>>()
                                        .join("."),
                                    line.message
                                )
                            } else {
                                line.message.clone()
                            };
                            let title = if let Some(elapsed) = line.elapsed {
                                format!("{title} · {:.1} ms", elapsed.as_secs_f64() * 1000.0)
                            } else {
                                title
                            };
                            if let Some(path) = &line.path {
                                if ui.button(title).clicked() {
                                    selection = Some(path.clone());
                                }
                            } else {
                                ui.label(title);
                            }
                        }
                        if let Some(message) = &self.workshop_journal.error {
                            ui.colored_label(Color32::LIGHT_RED, message);
                        }
                    });
            }
        });
        let selected_trace = ctx
            .data(|d| d.get_temp::<Vec<usize>>(selected_id))
            .unwrap_or_default();
        if !self.preferences.workshop_advanced
            && !self.workshop_chat.open
            && (!narrow || !library_shown)
        {
            if let Some(path) = selection.clone() {
                let mut close = false;
                egui::SidePanel::right("workshop_properties_panel")
                    .resizable(!compact)
                    .default_width(if compact { 300.0 } else { 340.0 })
                    .min_width(260.0)
                    .max_width(360.0)
                    .frame(workshop_side_frame(ctx))
                    .show(ctx, |ui| {
                        if ui
                            .button(crate::i18n::tr("× Fermer les propriétés"))
                            .clicked()
                        {
                            close = true;
                        }
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let hold_eligible = path.len() == 1
                                    && !automatic
                                    && self.config.keys().get(selected).is_some_and(|k| {
                                        k.long_steps.is_empty()
                                            && k.repeat == 1
                                            && k.steps.len() == 1
                                    });
                                if let Some(step) = step_mut(
                                    workshop_steps_mut(
                                        &mut self.config.keys_mut()[selected],
                                        automatic,
                                    ),
                                    &path,
                                ) {
                                    let muted = theme::palette(ui.ctx()).text_secondary;
                                    ui.label(
                                        RichText::new(crate::i18n::tr("Propriétés du bloc"))
                                            .small()
                                            .color(muted),
                                    );
                                    ui.label(RichText::new(step_label(step)).size(18.0).strong());
                                    ui.label(
                                        RichText::new(named_summary(step, &installed_plugins))
                                            .color(muted),
                                    );
                                    ui.add_space(8.0);
                                    if !step.is_disabled() {
                                        if let Err(e) = validate_key(
                                            &Key {
                                                steps: vec![step.clone()],
                                                ..Key::default()
                                            },
                                            &validation_config,
                                        ) {
                                            ui.colored_label(
                                                Color32::LIGHT_RED,
                                                crate::i18n::trf(
                                                    "À corriger : {e}",
                                                    &[("e", &(e))],
                                                ),
                                            );
                                        }
                                    }
                                    let mut capture = false;
                                    let mut icon = None;
                                    changed |= edit_step(
                                        ui,
                                        step,
                                        &profiles,
                                        &pages,
                                        &mut capture,
                                        &self.audio,
                                        &mut icon,
                                        &dialog_tx,
                                        &(target.0, target.1.clone(), target.2, path.clone()),
                                        hold_eligible,
                                    );
                                    if matches!(step.active(), Step::PluginAction { .. }) {
                                        changed |= plugin_fields(
                                            ui,
                                            step.active_mut(),
                                            &validation_config,
                                            &installed_plugins,
                                            false,
                                            &path,
                                        );
                                    }
                                    if capture {
                                        record = Some(path.clone());
                                    }
                                    if let Some(state) = icon {
                                        pick_audio = Some((path.clone(), state));
                                    }
                                }
                            });
                    });
                if close {
                    selection = None;
                }
            }
        }
        if self.workshop_journal.confirm_real {
            crate::theme::fixed_window(crate::i18n::tr("Tester pour de vrai"))
                .icon(crate::iconset::Ico::Warning)
                .show(ctx, |ui| {
                    ui.set_max_width(420.0);
                    dialog::intro(
                        ui,
                        &crate::i18n::trf(
                            "Ceci va réellement exécuter {count} blocs sur ce PC.",
                            &[(
                                "count",
                                &(workshop_steps(&self.config.keys()[selected], automatic).len()),
                            )],
                        ),
                    );
                    dialog::notice(ui, crate::iconset::Ico::Warning, crate::i18n::tr(
                    "Les actions peuvent modifier les applications, le son et les périphériques.",
                ));
                    dialog::footer(ui, |ui| {
                        if dialog::destructive(ui, crate::i18n::tr("Confirmer l'exécution réelle"))
                            .clicked()
                        {
                            self.workshop_journal.confirm_real = false;
                            self.start_workshop_run_path(false, automatic);
                        }
                        if ui.button(crate::i18n::tr("Annuler")).clicked() {
                            self.workshop_journal.confirm_real = false;
                        }
                    });
                });
        }
        self.workshop_chat(ctx, selection.as_deref());
        let highlight = if selected_trace.is_empty() {
            &self.running_block
        } else {
            &selected_trace
        };
        let motion_enabled = self.animations();
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("workshop_motion_enabled"), motion_enabled));
        let mut switched = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            // Un appui-glissé sur une carte déplace le bloc : jamais de sélection de texte dans l'Atelier.
            ui.style_mut().interaction.selectable_labels = false;
            let column = workshop_column(ui.available_rect_before_wrap());
            let mut chosen = automatic;
            ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
                ui.label(
                    RichText::new(crate::i18n::tr("Construis ton automatisation"))
                        .size(21.0)
                        .strong(),
                );
                ui.add_space(4.0);
                start_node(ui, &mut chosen);
            });
            if chosen != automatic {
                automatic = chosen;
                selection = None;
                insert_at = None;
                template_choice = None;
                switched = true;
                ctx.data_mut(|d| {
                    d.insert_temp(automatic_id, automatic);
                    d.remove::<Vec<usize>>(egui::Id::new("workshop_path"));
                    d.remove::<Vec<usize>>(egui::Id::new("workshop_drag"));
                    d.remove::<Vec<usize>>(egui::Id::new("workshop_drop_at"));
                    d.remove::<usize>(pending_id);
                });
            }
            if self.preferences.workshop_advanced {
                egui::ScrollArea::vertical()
                    .id_salt("workflow_advanced_scroll")
                    .show(ui, |ui| {
                        changed |= block_editor(
                            ui,
                            workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                            &profiles,
                            &pages,
                            &self.audio,
                            &[],
                            &mut record,
                            0,
                            highlight,
                            &mut pick_audio,
                            &dialog_tx,
                            &target,
                            &validation_config,
                            true,
                            &installed_plugins,
                        );
                    });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("workflow_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let clip = ui.clip_rect();
                        let column = workshop_column(ui.available_rect_before_wrap());
                        ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
                            #[cfg(test)]
                            ctx.data_mut(|d| {
                                d.insert_temp(egui::Id::new("workshop_scroll_clip"), clip)
                            });
                            let steps = &workshop_steps(&self.config.keys()[selected], automatic);
                            if steps.is_empty() {
                                ui.add_space(24.0);
                                ui.label(
                                    RichText::new(crate::i18n::tr("Ajoute ton premier bloc"))
                                        .size(20.0)
                                        .strong(),
                                );
                                ui.label(crate::i18n::tr(
                                    "Commence par une action, puis compose ta séquence.",
                                ));
                                ui.horizontal_wrapped(|ui| {
                                    for kind in [0, 2, 5, 39] {
                                        if ui.button(block_name(kind)).clicked() {
                                            add = Some(kind);
                                        }
                                    }
                                });
                                if ui
                                    .button(crate::i18n::tr("Demander à l'assistant"))
                                    .clicked()
                                {
                                    self.workshop_chat.open = true;
                                }
                            } else {
                                connector(ui, None);
                                sequence_cards(
                                    ui,
                                    steps,
                                    &[],
                                    "",
                                    &mut selection,
                                    &mut action,
                                    &mut insert_at,
                                    &validation_config,
                                    &installed_plugins,
                                );
                                connector(ui, None);
                            }
                            scrolling_menu(
                                ui,
                                crate::i18n::tr("+ Ajouter un bloc"),
                                "workshop_add_menu_scroll",
                                |ui| {
                                    for &(category, kinds) in BLOCK_CATEGORIES {
                                        scrolling_menu(
                                            ui,
                                            category_name(category),
                                            "workshop_add_category_scroll",
                                            |ui| {
                                                for &kind in kinds {
                                                    if !self.preferences.workshop_advanced
                                                        && kind == 18
                                                    {
                                                        continue;
                                                    }
                                                    if ui.button(block_name(kind)).clicked() {
                                                        add = Some(kind);
                                                        ui.close_menu();
                                                    }
                                                }
                                            },
                                        );
                                    }
                                    if let Some(step) =
                                        plugin_choices_menu(ui, &installed_plugins, "")
                                    {
                                        add_plugin = Some(step);
                                    }
                                    if add.is_some() || add_plugin.is_some() {
                                        ui.close_menu();
                                    }
                                },
                            );
                        });
                        // Evaluate after the cards: the handle registers drag_started during
                        // this frame's card rendering, not before the scroll area is shown.
                        let dragging = ctx.data(|d| {
                            d.get_temp::<Vec<usize>>(egui::Id::new("workshop_drag"))
                                .is_some()
                                || d.get_temp::<usize>(egui::Id::new("workshop_palette_drag"))
                                    .is_some()
                        });
                        if dragging && ctx.input(|i| i.pointer.primary_down()) {
                            if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                                if clip.contains(pos) {
                                    let edge = 48.0;
                                    let delta = if pos.y < clip.top() + edge {
                                        -18.0
                                    } else if pos.y > clip.bottom() - edge {
                                        18.0
                                    } else {
                                        0.0
                                    };
                                    if delta != 0.0 {
                                        ui.scroll_with_delta(egui::vec2(0.0, -delta));
                                        ctx.request_repaint();
                                    }
                                }
                            }
                        }
                    });
            }
            if let Err(e) = validate_key(&self.config.keys()[selected], &self.config) {
                ui.colored_label(
                    Color32::LIGHT_RED,
                    crate::i18n::trf("Brouillon : {e}", &[("e", &(e))]),
                );
            }
        });
        if switched {
            self.block_inspector_close();
        }
        // Un clic sur un bloc affiche ses propriétés, à la place de l'assistant (et de la
        // bibliothèque si la fenêtre est étroite).
        if selection.is_some()
            && selection != selection_before
            && !self.preferences.workshop_advanced
        {
            ctx.data_mut(|d| d.insert_temp(aside_id, narrow));
            self.workshop_chat.open = false;
        }
        if let Some(kind) = add {
            let mut at = insert_at.take().unwrap_or_else(|| {
                let steps = &workshop_steps(&self.config.keys()[selected], automatic);
                vec![selection
                    .as_ref()
                    .and_then(|path| path.first())
                    .map_or(steps.len(), |i| (i + 1).min(steps.len()))]
            });
            if let Some(new_path) = crate::workshop_ops::apply(
                workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                crate::workshop_ops::Edit::Insert(
                    std::mem::take(&mut at),
                    new_block(kind, &profiles),
                ),
            ) {
                selection = Some(new_path);
                changed = true;
            }
        }
        if let Some(new_step) = add_plugin {
            let mut at = insert_at.take().unwrap_or_else(|| {
                let steps = &workshop_steps(&self.config.keys()[selected], automatic);
                vec![selection
                    .as_ref()
                    .and_then(|path| path.first())
                    .map_or(steps.len(), |i| (i + 1).min(steps.len()))]
            });
            if let Some(new_path) = crate::workshop_ops::apply(
                workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                crate::workshop_ops::Edit::Insert(std::mem::take(&mut at), new_step),
            ) {
                selection = Some(new_path);
                changed = true;
            }
        }
        if to_end {
            // Double-clic dans la bibliothèque : le premier clic a ajouté et sélectionné le bloc ; il part en fin de séquence.
            if let Some(path) = selection.clone().filter(|path| path.len() == 1) {
                let len = workshop_steps(&self.config.keys()[selected], automatic).len();
                if path[0] + 1 < len {
                    if let Some(moved) = crate::workshop_ops::apply(
                        workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                        crate::workshop_ops::Edit::Move(path, len - 1),
                    ) {
                        selection = Some(moved);
                        changed = true;
                    }
                }
            }
        }
        if let Some(operation) = action {
            match operation {
                WorkshopAction::Edit(edit) => {
                    if let Some(path) = crate::workshop_ops::apply(
                        workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                        edit,
                    ) {
                        selection = Some(path);
                        changed = true;
                    }
                }
                WorkshopAction::Remove(path) => {
                    if crate::workshop_ops::remove(
                        workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                        &path,
                    ) {
                        selection = None;
                        changed = true;
                    }
                }
            }
        }
        if workshop_dragging(ctx) {
            if let Some(kind) =
                ctx.data(|d| d.get_temp::<usize>(egui::Id::new("workshop_palette_drag")))
            {
                workshop_palette_ghost(
                    ctx,
                    &new_block(kind, &[]),
                    block_name(kind),
                    &installed_plugins,
                    motion_enabled,
                );
            }
            if let Some((uuid, action)) = ctx
                .data(|d| d.get_temp::<(String, String)>(egui::Id::new("workshop_palette_plugin")))
            {
                if let Some(step) = palette_plugin_step(&installed_plugins, &uuid, &action) {
                    workshop_palette_ghost(
                        ctx,
                        &step,
                        &card_texts(&step, &installed_plugins).0,
                        &installed_plugins,
                        motion_enabled,
                    );
                }
            }
            let refused = ctx
                .data(|d| d.get_temp::<bool>(egui::Id::new("workshop_drop_invalid")))
                .unwrap_or(false);
            ctx.set_cursor_icon(if refused {
                egui::CursorIcon::NotAllowed
            } else {
                egui::CursorIcon::Grabbing
            });
        }
        if ctx.input(|i| i.pointer.any_released()) {
            let destination = ctx.data(|d| d.get_temp::<Vec<usize>>(drop_id));
            if let Some(at) = destination {
                if let Some(from) =
                    ctx.data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("workshop_drag")))
                {
                    let copy = ctx.input(|i| i.modifiers.ctrl || i.events.iter().any(|event| matches!(event, egui::Event::PointerButton { pressed: false, modifiers, .. } if modifiers.ctrl)));
                    if let Some(path) = crate::workshop_ops::apply(
                        workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                        crate::workshop_ops::Edit::Drop { from, at, copy },
                    ) {
                        selection = Some(path);
                        changed = true;
                    }
                } else if let Some(kind) =
                    ctx.data(|d| d.get_temp::<usize>(egui::Id::new("workshop_palette_drag")))
                {
                    if let Some(path) = crate::workshop_ops::apply(
                        workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                        crate::workshop_ops::Edit::Insert(at, new_block(kind, &profiles)),
                    ) {
                        selection = Some(path);
                        changed = true;
                    }
                } else if let Some((uuid, action)) = ctx.data(|d| {
                    d.get_temp::<(String, String)>(egui::Id::new("workshop_palette_plugin"))
                }) {
                    if let Some(step) = palette_plugin_step(&installed_plugins, &uuid, &action) {
                        if let Some(path) = crate::workshop_ops::apply(
                            workshop_steps_mut(&mut self.config.keys_mut()[selected], automatic),
                            crate::workshop_ops::Edit::Insert(at, step),
                        ) {
                            selection = Some(path);
                            changed = true;
                        }
                    }
                }
            }
            ctx.data_mut(|d| {
                d.remove::<Vec<usize>>(egui::Id::new("workshop_drag"));
                d.remove::<usize>(egui::Id::new("workshop_palette_drag"));
                d.remove::<(String, String)>(egui::Id::new("workshop_palette_plugin"));
                d.remove::<(egui::Pos2, f64)>(egui::Id::new("workshop_float_pos"));
            });
        }
        // Calculée seulement quand un emplacement est choisi : elle relit toute la séquence.
        let signature_after = if insert_at.is_some() {
            structure_signature(self, automatic)
        } else {
            0
        };
        if insert_at == insert_at_loaded
            && insert_at.is_some()
            && ctx.data(|d| d.get_temp::<u64>(signature_id)) != Some(signature_after)
        {
            // Structure modifiée pendant cette image sans nouveau clic : cible périmée.
            insert_at = None;
        }
        ctx.data_mut(|d| {
            if let Some(path) = insert_at {
                d.insert_temp(egui::Id::new("workshop_insert_at"), path);
                d.insert_temp(signature_id, signature_after);
            } else {
                d.remove::<Vec<usize>>(egui::Id::new("workshop_insert_at"));
            }
        });
        ctx.data_mut(|d| {
            if let Some(path) = selection {
                if path.len() == 1 {
                    d.insert_temp(egui::Id::new("workshop_selected"), path[0]);
                } else {
                    d.remove::<usize>(egui::Id::new("workshop_selected"));
                }
                d.insert_temp(path_id, path);
            } else {
                d.remove::<Vec<usize>>(path_id);
                d.remove::<usize>(egui::Id::new("workshop_selected"));
            }
        });
        if let Some((index, replace)) = template_action {
            let steps = workshop_steps_mut(&mut self.config.keys_mut()[self.selected], automatic);
            let model = template(index);
            if replace {
                steps.clear();
                ctx.data_mut(|d| d.remove::<Vec<usize>>(egui::Id::new("workshop_path")));
            }
            if steps.len() + model.len() <= 256 {
                steps.extend(model);
                changed = true;
            }
            template_choice = None;
        }
        ctx.data_mut(|d| {
            if let Some(index) = template_choice {
                d.insert_temp(pending_id, index);
            } else {
                d.remove::<usize>(pending_id);
            }
        });
        if let Some(target) = pick_audio {
            self.open_icon_gallery(Some(target));
        }
        if changed {
            self.block_inspector_close();
            ctx.data_mut(|d| d.remove::<Vec<(Vec<usize>, String)>>(trace_id));
            self.edited();
        }
        let open_id = egui::Id::new("plugin_block_open");
        let open = ctx.data(|d| d.get_temp::<Vec<usize>>(open_id));
        ctx.data_mut(|d| d.remove::<Vec<usize>>(open_id));
        if let Some(path) = open {
            if !ctx
                .data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("workshop_drag")))
                .is_some()
                && (self.preferences.workshop_advanced
                    || ctx.data(|d| d.get_temp::<Vec<usize>>(path_id)).as_ref() == Some(&path))
            {
                self.block_inspector_open(path, automatic);
            }
        } else if self.block_inspector.is_some() {
            let selected_path = ctx.data(|d| d.get_temp::<Vec<usize>>(path_id));
            if !self.block_inspector_valid()
                || (!self.preferences.workshop_advanced
                    && self
                        .block_inspector
                        .as_ref()
                        .is_some_and(|s| selected_path.as_ref() != Some(&s.path)))
            {
                self.block_inspector_close();
            }
        }
        if let Some(path) = record {
            self.recording = Some((
                self.config.active,
                self.config.page.clone(),
                self.selected,
                path,
                self.gate.enabled,
            ));
            self.gate.enabled = false;
            self.recording_error.clear();
            self.engine.stop();
            self.refresh_hotkeys();
        }
        if export {
            match crate::automation::export(&self.config.keys()[self.selected]) {
                Ok(text) => {
                    let tx = self.dialog_tx.clone();
                    std::thread::spawn(move || {
                        let Some(path) = rfd::FileDialog::new()
                            .set_file_name("automatisation.ahk")
                            .add_filter(crate::i18n::tr("Script AutoHotkey v2"), &["ahk"])
                            .save_file()
                        else {
                            return;
                        };
                        let result = std::fs::write(path, text);
                        let _ = tx.send(Some(Box::new(move |app: &mut App| match result {
                            Ok(()) => app.log(crate::i18n::tr("Script AutoHotkey exporté.").into()),
                            Err(e) => app.fail(e.to_string()),
                        }) as DialogEffect));
                    });
                }
                Err(e) => self.fail(e.to_string()),
            }
        }
    }
    pub(super) fn reload_icons(&mut self) {
        self.available_icons = crate::assets::scan(&[self.path.parent().unwrap().join("assets")]);
        self.animated_icons = match crate::assets::animated::installed_root()
            .and_then(|root| crate::assets::animated::load(&root, crate::i18n::current() == "en"))
        {
            Ok(icons) => icons,
            Err(error) => {
                self.log(format!(
                    "Catalogue d'icônes animées indisponible : {error:#}"
                ));
                self.animated_category = false;
                Vec::new()
            }
        };
        self.available_plugins = crate::assets::plugins();
    }
    pub(super) fn record_trigger(&mut self, ctx: &egui::Context) {
        if !self.trigger_recording || !ctx.input(|i| i.focused) {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        if let Some(result) = crate::recorder::combination(&events) {
            ctx.input_mut(|i| i.events.clear());
            match result {
                Ok(keys) => {
                    if let Err(e) = crate::desktop::chord(&keys) {
                        self.fail(e.to_string());
                        return;
                    }
                    let name = self.config.profiles[self.config.active].name.clone();
                    let page = self.config.page.clone();
                    let key = self.selected;
                    if let Some(t) = self.preferences.triggers.iter_mut().find(|t| {
                        t.kind == "hotkey" && t.profile == name && t.page == page && t.key == key
                    }) {
                        t.keys = keys;
                    } else if self.preferences.triggers.len() < 256 {
                        self.preferences
                            .triggers
                            .push(crate::desktop::Trigger::hotkey(name, page, key, keys));
                    }
                    self.trigger_recording = false;
                    if self.save_preferences() {
                        self.refresh_hotkeys();
                    }
                }
                Err(e) => self.fail(e),
            }
        }
    }
}

#[cfg(test)]
mod workshop_tests {
    use super::*;
    #[test]
    fn workshop_library_has_two_empty_toggle_branches() {
        assert!(BLOCK_CATEGORIES
            .iter()
            .any(|(_, kinds)| kinds.contains(&36)));
        assert!(
            matches!(new_block(36, &[]), Step::Toggle { a, b } if a.is_empty() && b.is_empty())
        );
    }
    #[test]
    fn trace_respects_disabled_branches_and_one_iteration_without_actions() {
        let steps = vec![
            Step::SetVariable {
                name: "mode".into(),
                value: "travail".into(),
                persistent: false,
            },
            Step::IfVariable {
                name: "mode".into(),
                value: "travail".into(),
                then_steps: vec![Step::Repeat {
                    count: 4,
                    steps: vec![Step::Delay { ms: 250 }],
                }],
                else_steps: vec![Step::Disabled {
                    step: Box::new(Step::Text {
                        text: "secret".into(),
                    }),
                }],
            },
        ];
        let trace = simulation_trace(&steps);
        assert_eq!(trace.len(), 5);
        assert!(trace[1].text.contains("ALORS et SINON"));
        assert!(trace[2].text.contains("1 itération simulée sur 4"));
        assert!(trace[3].text.contains("250 ms simulées"));
        assert!(trace[4].text.contains("désactivé, sauté"));
        assert_eq!(trace[3].path, vec![1, 0, 0, 0, 0]);
    }
    #[test]
    fn templates_use_existing_steps_and_become_valid_after_personalisation() {
        let c = crate::model::Config::default();
        for (i, name) in TEMPLATE_NAMES.iter().enumerate() {
            let mut steps = template(i);
            assert!(!steps.is_empty());
            fn fill(steps: &mut [Step]) {
                for s in steps {
                    assert!(
                        simple_fields_visible(s, false),
                        "champ du modèle inaccessible en mode Simple: {}",
                        s.name()
                    );
                    match s {
                        Step::Launch { program, .. } => *program = "notepad.exe".into(),
                        Step::Url { url } => *url = "https://example.org".into(),
                        Step::Text { text } => *text = "Bonjour".into(),
                        Step::AudioSwitch { first, second, .. } => {
                            *first = "device-one".into();
                            *second = "device-two".into();
                        }
                        Step::IfVariable {
                            then_steps,
                            else_steps,
                            ..
                        } => {
                            fill(then_steps);
                            fill(else_steps);
                        }
                        Step::Repeat { steps, .. } => fill(steps),
                        _ => {}
                    }
                }
            }
            fill(&mut steps);
            assert!(
                crate::model::validate_key(
                    &Key {
                        steps,
                        ..Key::default()
                    },
                    &c
                )
                .is_ok(),
                "{}",
                name
            );
        }
    }
    #[test]
    fn simple_mode_excludes_only_autohotkey_script_fields() {
        for kind in 0..crate::automation::NAMES.len() {
            if kind == 12 {
                continue;
            }
            let step = catalog::action(kind, "Bureau").steps.remove(0);
            assert_eq!(
                simple_fields_visible(&step, false),
                kind != 18,
                "{}",
                step.name()
            );
            assert!(simple_fields_visible(&step, true));
        }
    }
    #[test]
    fn summaries_are_readable() {
        assert_eq!(block_summary(&Step::Delay { ms: 500 }), "Attendre 500 ms");
        assert_eq!(
            block_summary(&crate::automation::step(43)),
            "Mettre texte en majuscules"
        );
        assert_eq!(
            block_summary(&Step::Repeat {
                count: 3,
                steps: vec![Step::Back, Step::Back]
            }),
            "Répéter 3 fois (2 blocs)"
        );
    }
}
