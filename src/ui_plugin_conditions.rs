//! Éditeur Atelier pour les conditions `Condition::PluginState` (contrat NovyDeck 0.21).
//!
//! Aucun jeton ni secret n'est affiché ou sérialisé : seules les déclarations du manifeste
//! (`novydeckStates`), les options dynamiques (`novydeckStateOptions`) et les valeurs en direct
//! du registre volatile sont exposées.
use crate::conditions::Condition;
use crate::i18n::{tr, trf};
use crate::plugin_states::{
    PluginStateDecl, PluginStateRegistry, PluginStateStatus, PluginStateType, PluginStateValue,
    StateOption, TriState,
};
use crate::plugins::Plugin;
use eframe::egui::{self, Color32};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const UI_CONTEXT_KEY: &str = "novydeck_plugin_state_ui_ctx";

/// Snapshot léger injecté dans `egui::Context::data` au début de chaque trame d'`App::frame`.
#[derive(Clone, Default)]
pub(super) struct PluginStateUiContext {
    pub plugins: Arc<Vec<Plugin>>,
    pub registry: Option<Arc<Mutex<PluginStateRegistry>>>,
    pub options: HashMap<(String, String), Vec<StateOption>>,
    pub loading: HashSet<(String, String)>,
    pub errors: HashSet<(String, String)>,
    pub requests: Arc<Mutex<Vec<(String, String, bool)>>>,
    pub inspector_requests: Arc<Mutex<Vec<String>>>,
}

impl PluginStateUiContext {
    pub(super) fn request_options(&self, plugin: &str, key: &str, force: bool) {
        if let Ok(mut queue) = self.requests.lock() {
            if !queue
                .iter()
                .any(|(p, k, f)| p == plugin && k == key && (*f || !force))
            {
                queue.push((plugin.to_owned(), key.to_owned(), force));
            }
        }
    }

    pub(super) fn request_plugin_inspector(&self, plugin: &str) {
        if let Ok(mut queue) = self.inspector_requests.lock() {
            if !queue.iter().any(|p| p == plugin) {
                queue.push(plugin.to_owned());
            }
        }
    }
}

pub(super) fn install_context(ctx: &egui::Context, snapshot: PluginStateUiContext) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(UI_CONTEXT_KEY), snapshot));
}

pub(super) fn read_context(ctx: &egui::Context) -> PluginStateUiContext {
    ctx.data(|d| d.get_temp::<PluginStateUiContext>(egui::Id::new(UI_CONTEXT_KEY)))
        .unwrap_or_default()
}

pub(super) fn default_condition(ctx: &egui::Context) -> Condition {
    let state_ctx = read_context(ctx);
    if let Some(plugin) = state_ctx.plugins.iter().find(|p| !p.states.is_empty()) {
        if let Some(decl) = plugin.states.first() {
            return Condition::PluginState {
                plugin: plugin.uuid.clone(),
                key: decl.key.clone(),
                instance: String::new(),
                op: decl.value_type.allowed_ops()[0].to_owned(),
                value: default_value_for(decl.value_type),
                for_seconds: 0,
            };
        }
    }
    Condition::PluginState {
        plugin: String::new(),
        key: String::new(),
        instance: String::new(),
        op: "equals".into(),
        value: Value::Bool(true),
        for_seconds: 0,
    }
}

fn default_value_for(ty: PluginStateType) -> Value {
    match ty {
        PluginStateType::Bool => Value::Bool(true),
        PluginStateType::Number => json!(0),
        PluginStateType::Text => Value::String(String::new()),
    }
}

fn op_label(op: &str) -> &'static str {
    match op {
        "equals" => tr("Égale"),
        "not_equals" => tr("Différente"),
        "less" => tr("Inférieure (<)"),
        "greater" => tr("Supérieure (>)"),
        "greater_equal" => tr("Supérieure ou égale (≥)"),
        _ => tr("Égale"),
    }
}

fn op_sentence(op: &str) -> &'static str {
    match op {
        "not_equals" => tr("est différent de"),
        "less" => tr("est inférieur à"),
        "greater" => tr("est supérieur à"),
        "greater_equal" => tr("est supérieur ou égal à"),
        _ => tr("est égal à"),
    }
}

/// Résumé lisible d'une condition d'état de plugin : nom du plugin et libellé de l'état quand ils
/// sont connus, sinon repli sur les identifiants. `None` pour les autres conditions.
pub(super) fn readable_plugin_state(condition: &Condition, plugins: &[Plugin]) -> Option<String> {
    let Condition::PluginState {
        plugin,
        key,
        instance,
        op,
        value,
        for_seconds,
    } = condition
    else {
        return None;
    };
    let owner = plugins.iter().find(|p| p.uuid == *plugin);
    let plugin_name = owner.map_or(plugin.as_str(), |p| p.name.as_str());
    let decl = owner.and_then(|p| p.states.iter().find(|d| d.key == *key));
    let state_name = decl.map_or_else(
        || key.clone(),
        |d| d.label.for_lang(crate::i18n::current()).to_owned(),
    );
    let unit = decl.and_then(|d| d.unit.as_deref());
    let shown = match value {
        Value::Bool(true) => tr("Vrai").to_owned(),
        Value::Bool(false) => tr("Faux").to_owned(),
        Value::Number(n) => match unit {
            Some(u) if !u.is_empty() => format!("{n} {u}"),
            _ => n.to_string(),
        },
        Value::String(s) => format!("« {s} »"),
        other => other.to_string(),
    };
    let target = if instance.is_empty() {
        state_name
    } else {
        format!("{state_name} [{instance}]")
    };
    let mut text = format!("{plugin_name} › {target} {} {shown}", op_sentence(op));
    if *for_seconds > 0 {
        text.push_str(&trf(" depuis ≥ {seconds} s", &[("seconds", for_seconds)]));
    }
    Some(text)
}

fn format_state_label(decl: &PluginStateDecl) -> String {
    let base = decl.label.for_lang(crate::i18n::current());
    match decl.unit.as_deref() {
        Some(unit) if !unit.is_empty() => format!("{base} ({unit})"),
        _ => base.to_owned(),
    }
}

fn format_state_value(val: &PluginStateValue, unit: Option<&str>) -> String {
    match val {
        PluginStateValue::Bool(true) => tr("Vrai").to_owned(),
        PluginStateValue::Bool(false) => tr("Faux").to_owned(),
        PluginStateValue::Number(n) => {
            let num = if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                format!("{}", *n as i64)
            } else {
                format!("{n:.2}")
            };
            match unit {
                Some(u) if !u.is_empty() => format!("{num} {u}"),
                _ => num,
            }
        }
        PluginStateValue::Text(s) => s.clone(),
    }
}

fn number_to_json(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
        json!(n as i64)
    } else if n.is_finite() {
        json!(n)
    } else {
        json!(0)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn edit_plugin_state_condition(
    ui: &mut egui::Ui,
    plugin: &mut String,
    key: &mut String,
    instance: &mut String,
    op: &mut String,
    value: &mut Value,
    for_seconds: &mut u64,
    depth: usize,
) -> bool {
    let state_ctx = read_context(ui.ctx());
    let mut changed = false;
    let warn_color = Color32::from_rgb(220, 150, 40);

    let stateful_plugins: Vec<&Plugin> = state_ctx
        .plugins
        .iter()
        .filter(|p| !p.states.is_empty())
        .collect();

    let installed_plugin = state_ctx.plugins.iter().find(|p| p.uuid == *plugin);
    let selected_plugin = installed_plugin.filter(|p| !p.states.is_empty());

    ui.label(tr("Plugin"));
    let plugin_label = installed_plugin
        .map(|p| p.name.as_str())
        .unwrap_or_else(|| {
            if plugin.is_empty() {
                tr("Choisir un plugin…")
            } else {
                plugin.as_str()
            }
        });
    let mut next_plugin = plugin.clone();
    egui::ComboBox::from_id_salt(("plugin_state_plugin", depth))
        .selected_text(plugin_label)
        .show_ui(ui, |ui| {
            for p in &stateful_plugins {
                ui.selectable_value(&mut next_plugin, p.uuid.clone(), &p.name);
            }
        });
    if next_plugin != *plugin {
        *plugin = next_plugin;
        changed = true;
        if let Some(p) = state_ctx.plugins.iter().find(|p| p.uuid == *plugin) {
            if let Some(first) = p.states.first() {
                *key = first.key.clone();
                instance.clear();
                *op = first.value_type.allowed_ops()[0].to_owned();
                *value = default_value_for(first.value_type);
            } else {
                key.clear();
                instance.clear();
            }
        }
    }

    if stateful_plugins.is_empty() && plugin.is_empty() {
        ui.colored_label(
            warn_color,
            tr("Aucun plugin installé ne déclare d’états compatibles (NovyDeck 0.21+)."),
        );
        return changed;
    }

    if !plugin.is_empty() {
        match installed_plugin {
            None => {
                ui.colored_label(warn_color, tr("Plugin absent ou désinstallé."));
                return changed;
            }
            Some(p) if p.states.is_empty() => {
                ui.colored_label(
                    warn_color,
                    tr("Ce plugin est trop ancien ou ne déclare aucun état compatible."),
                );
                return changed;
            }
            _ => {}
        }
    }

    let Some(active_plugin) = selected_plugin else {
        return changed;
    };

    let has_inspector = crate::plugin_runtime::plugin_has_inspector(active_plugin);
    let connected = state_ctx
        .registry
        .as_ref()
        .and_then(|r| r.lock().ok().map(|g| g.is_connected(plugin)))
        .unwrap_or(false);
    let mut shown_configure = false;
    if !connected {
        ui.colored_label(
            warn_color,
            tr("Plugin déconnecté : valeur actuellement inconnue."),
        );
        if has_inspector {
            ui.horizontal(|ui| {
                ui.colored_label(warn_color, tr("Non connecté"));
                if ui.small_button(tr("Configurer la connexion…")).clicked() {
                    state_ctx.request_plugin_inspector(plugin);
                }
            });
            shown_configure = true;
        }
    }

    ui.label(tr("État"));
    let selected_decl = active_plugin.states.iter().find(|s| s.key == *key);
    let state_label = selected_decl.map(format_state_label).unwrap_or_else(|| {
        if key.is_empty() {
            tr("Choisir un état…").to_owned()
        } else {
            key.clone()
        }
    });
    let mut next_key = key.clone();
    egui::ComboBox::from_id_salt(("plugin_state_key", depth))
        .selected_text(state_label)
        .show_ui(ui, |ui| {
            for decl in &active_plugin.states {
                ui.selectable_value(&mut next_key, decl.key.clone(), format_state_label(decl));
            }
        });
    if next_key != *key {
        *key = next_key;
        changed = true;
        if let Some(decl) = active_plugin.states.iter().find(|s| s.key == *key) {
            instance.clear();
            if !decl.value_type.allowed_ops().contains(&op.as_str()) {
                *op = decl.value_type.allowed_ops()[0].to_owned();
            }
            *value = default_value_for(decl.value_type);
        }
    }

    let Some(decl) = active_plugin.states.iter().find(|s| s.key == *key) else {
        if !key.is_empty() {
            ui.colored_label(warn_color, tr("État non déclaré par ce plugin."));
        }
        return changed;
    };

    if decl.is_dynamic() {
        let opt_key = (plugin.clone(), key.clone());
        let cached = state_ctx.options.get(&opt_key);
        let is_loading = state_ctx.loading.contains(&opt_key);
        if cached.is_none() && !is_loading && !state_ctx.errors.contains(&opt_key) {
            state_ctx.request_options(plugin, key, false);
        }

        let filter_id = ui
            .id()
            .with(("plugin_state_filter", depth, plugin.as_str(), key.as_str()));
        let mut filter = ui
            .ctx()
            .data(|d| d.get_temp::<String>(filter_id))
            .unwrap_or_default();

        ui.horizontal(|ui| {
            ui.label(tr("Entité / instance"));
            if ui.small_button(tr("Actualiser")).clicked() {
                state_ctx.request_options(plugin, key, true);
            }
        });
        ui.add(egui::TextEdit::singleline(&mut filter).hint_text(tr("Rechercher une entité…")));
        ui.ctx()
            .data_mut(|d| d.insert_temp(filter_id, filter.clone()));

        let needle = filter.trim().to_ascii_lowercase();
        let options = cached.map(Vec::as_slice).unwrap_or(&[]);
        let current_label = options
            .iter()
            .find(|o| o.id == *instance)
            .map(|o| format!("{} ({})", o.label, o.id))
            .unwrap_or_else(|| {
                if instance.is_empty() {
                    tr("Choisir une entité…").to_owned()
                } else {
                    instance.clone()
                }
            });
        egui::ComboBox::from_id_salt(("plugin_state_instance", depth))
            .selected_text(current_label)
            .show_ui(ui, |ui| {
                for opt in options {
                    if !needle.is_empty()
                        && !opt.label.to_ascii_lowercase().contains(&needle)
                        && !opt.id.to_ascii_lowercase().contains(&needle)
                    {
                        continue;
                    }
                    let text = format!("{} ({})", opt.label, opt.id);
                    changed |= ui
                        .selectable_value(instance, opt.id.clone(), text)
                        .changed();
                }
            });
        if options.is_empty() {
            if state_ctx.errors.contains(&opt_key) {
                ui.colored_label(
                    warn_color,
                    tr("Connexion ou chargement impossible. Actualiser pour réessayer."),
                );
            } else if !connected && is_loading {
                ui.label(tr("Connexion en cours…"));
            } else if !connected {
                ui.colored_label(
                    warn_color,
                    tr("Plugin déconnecté : impossible de charger les options."),
                );
            } else if is_loading {
                ui.label(tr("Chargement des options…"));
            } else {
                ui.label(tr("Aucune entité disponible."));
            }
            if !shown_configure && has_inspector && !is_loading {
                ui.horizontal(|ui| {
                    ui.colored_label(warn_color, tr("Non connecté"));
                    if ui.small_button(tr("Configurer la connexion…")).clicked() {
                        state_ctx.request_plugin_inspector(plugin);
                    }
                });
            }
        }
    } else if !instance.is_empty() {
        instance.clear();
        changed = true;
    }

    let allowed = decl.value_type.allowed_ops();
    if !allowed.contains(&op.as_str()) {
        *op = allowed[0].to_owned();
        changed = true;
    }
    ui.label(tr("Opérateur"));
    egui::ComboBox::from_id_salt(("plugin_state_op", depth))
        .selected_text(op_label(op))
        .show_ui(ui, |ui| {
            for candidate in allowed {
                changed |= ui
                    .selectable_value(op, (*candidate).to_owned(), op_label(candidate))
                    .changed();
            }
        });

    ui.label(tr("Valeur"));
    match decl.value_type {
        PluginStateType::Bool => {
            let mut b = value.as_bool().unwrap_or(true);
            if !value.is_boolean() {
                *value = Value::Bool(b);
                changed = true;
            }
            ui.horizontal(|ui| {
                let true_changed = ui.selectable_value(&mut b, true, tr("Vrai")).changed();
                let false_changed = ui.selectable_value(&mut b, false, tr("Faux")).changed();
                if true_changed || false_changed {
                    *value = Value::Bool(b);
                    changed = true;
                }
            });
        }
        PluginStateType::Number => {
            let mut n = value.as_f64().filter(|v| v.is_finite()).unwrap_or(0.0);
            if !value.is_number() {
                *value = number_to_json(n);
                changed = true;
            }
            let mut dv = egui::DragValue::new(&mut n).speed(1.0);
            if let Some(u) = decl.unit.as_deref().filter(|u| !u.is_empty()) {
                dv = dv.suffix(format!(" {u}"));
            }
            if ui.add(dv).changed() {
                *value = number_to_json(n);
                changed = true;
            }
        }
        PluginStateType::Text => {
            let mut text = value.as_str().unwrap_or("").to_owned();
            if !value.is_string() {
                *value = Value::String(text.clone());
                changed = true;
            }
            if ui.text_edit_singleline(&mut text).changed() {
                *value = Value::String(text);
                changed = true;
            }
        }
    }

    ui.horizontal(|ui| {
        ui.label(tr("Depuis ≥ (s) :"));
        changed |= ui
            .add(egui::DragValue::new(for_seconds).range(0..=86_400))
            .changed();
    });

    let live_preview = state_ctx.registry.as_ref().and_then(|reg| {
        let guard = reg.lock().ok()?;
        let now = Instant::now();
        let status = guard.get(plugin, key, instance, now);
        let eval =
            guard.evaluate_condition(plugin, key, instance, op, value, *for_seconds, now, None);
        Some((status, eval))
    });
    match live_preview {
        Some((PluginStateStatus::Known(ref actual), eval)) => {
            let actual_text = format_state_value(actual, decl.unit.as_deref());
            let verdict = match eval {
                TriState::True => tr("Vrai"),
                TriState::False => tr("Faux"),
                TriState::Unknown => tr("Inconnu"),
            };
            let color = match eval {
                TriState::True => Color32::from_rgb(90, 200, 120),
                TriState::False => Color32::from_rgb(220, 110, 110),
                TriState::Unknown => warn_color,
            };
            ui.colored_label(
                color,
                trf(
                    "Aperçu en direct : {value} ({result})",
                    &[("value", &actual_text), ("result", &verdict)],
                ),
            );
        }
        _ => {
            ui.colored_label(warn_color, tr("Aperçu en direct : inconnu"));
        }
    }

    changed
}
