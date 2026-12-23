//! Captures du magasin de plugins : la vraie fenêtre de NovyDeck, avec les touches dessinées par
//! les plugins eux-mêmes. Ne s'exécute que si NOVYDECK_STORE_SCENES désigne une liste de scènes.
//!
//! Les scènes et les images des touches viennent du dépôt novydeck-plugins (tools/store).
use super::*;
use crate::model::PluginBinding;
use serde_json::{json, Value};
use std::path::Path;

fn plugin(folder: &Path) -> crate::plugins::Plugin {
    let manifest = std::fs::read(folder.join("manifest.json")).unwrap();
    crate::plugins::parse(folder, &manifest).unwrap()
}
fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}
fn step(value: &Value) -> Step {
    match value["plugin"].as_str() {
        Some(plugin) => Step::PluginAction {
            plugin: plugin.into(),
            action: text(&value["action"]),
            settings: value["settings"].clone(),
            label: String::new(),
        },
        None => serde_json::from_value(value.clone()).unwrap(),
    }
}
/// Une scène : profil, touches, touche choisie, panneau de droite, et l'image à écrire.
fn capture(scene: &Value) {
    let lang = scene["lang"].as_str().unwrap_or("fr");
    crate::i18n::set_language(lang);
    let mut h = demo_harness();
    crate::i18n::set_language(lang);
    theme::apply(&h.ctx, true);
    h.app.preferences.reduce_motion = true;
    // Un seul profil, au nom choisi : celui de l'essai n'a rien à montrer.
    let mut profile = h.app.config.profiles[h.app.config.active].clone();
    profile.name = text(&scene["profile"]);
    h.app.config.profiles = vec![profile];
    h.app.config.active = 0;
    h.app.base_profile = 0;
    let plugins: Vec<_> = scene["plugins"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|folder| plugin(Path::new(folder.as_str().unwrap())))
        .collect();
    let keys = scene["keys"].as_array().cloned().unwrap_or_default();
    for key in &keys {
        let index = key["at"].as_u64().unwrap() as usize;
        let binding = key["plugin"].as_str().map(|plugin| PluginBinding {
            plugin: plugin.into(),
            action: text(&key["action"]),
            settings: key["settings"].clone(),
            state: key["state"].as_u64().unwrap_or(0) as u8,
        });
        h.app.config.keys_mut()[index] = Key {
            label: text(&key["label"]),
            show_label: Some(key["show_label"] == true),
            image: if binding.is_some() && key["face"] != false {
                String::new()
            } else {
                text(&key["image"])
            },
            plugin: binding,
            ..Key::default()
        };
    }
    h.app.applied = h.app.config.clone();
    let manager = crate::plugin_runtime::Manager::still(plugins.clone(), &h.app.applied);
    let contexts: std::collections::HashMap<_, _> = manager
        .visible()
        .values()
        .map(|v| (v.index, v.context.clone()))
        .collect();
    h.app.plugins = Some(manager);
    for key in &keys {
        let index = key["at"].as_u64().unwrap() as usize;
        let Some(context) = contexts.get(&index) else {
            continue;
        };
        h.app.plugin_faces.insert(
            context.clone(),
            PluginFace {
                title: text(&key["title"]),
                image_bytes: key["image"]
                    .as_str()
                    .filter(|_| key["face"] != false)
                    .map(|path| std::fs::read(path).unwrap()),
                state: key["state"].as_u64().unwrap_or(0) as u8,
                ..PluginFace::default()
            },
        );
    }
    h.app.wanted = true;
    h.app.gate.connected = true;
    h.app.gate.enabled = true;
    h.app.status = "FIFINE D6".into();
    h.app.device_model = DeviceGrid::new("FIFINE D6".into(), 15, 3, 5, false);
    h.app.gate.dirty = false;
    let revision = h.app.gate.request_apply();
    h.app.gate.applied(revision);
    h.app.selected = scene["selected"].as_u64().unwrap_or(0) as usize;
    h.app.catalog_tab = scene["tab"].as_u64().unwrap_or(3) as usize;
    if let Some(open) = scene["open"].as_str() {
        h.ctx.data_mut(|d| {
            d.insert_persisted(egui::Id::new("installed_plugin_expanded").with(open), true)
        });
    }
    h.app.plugin_inventory = Some(std::sync::Arc::new(super::plugin_store_ui::Inventory {
        installed: plugins,
        ..Default::default()
    }));
    if let Some(steps) = scene["steps"].as_array() {
        let selected = h.app.selected;
        h.app.config.keys_mut()[selected].steps = steps.iter().map(step).collect();
        h.app.show_workflow = true;
        if let Some(path) = scene["block"].as_u64() {
            h.ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("workshop_path"), vec![path as usize]);
            });
        }
    }
    let size = vec2(
        scene["width"].as_f64().unwrap_or(1600.0) as f32,
        scene["height"].as_f64().unwrap_or(1000.0) as f32,
    );
    h.ctx
        .set_pixels_per_point(scene["scale"].as_f64().unwrap_or(1.0) as f32);
    let out = settle(&mut h, size);
    let path = PathBuf::from(scene["out"].as_str().unwrap());
    h.png(size, out, &path);
    // Position des touches, pour cadrer un gros plan sur la même image.
    let rects: Vec<_> = h
        .app
        .drop_targets
        .iter()
        .map(|(rect, index)| json!([index, rect.min.x, rect.min.y, rect.max.x, rect.max.y]))
        .collect();
    std::fs::write(
        path.with_extension("json"),
        serde_json::to_vec(&rects).unwrap(),
    )
    .unwrap();
}

#[test]
fn store_scenes_are_captured_from_the_real_window() {
    let Some(path) = std::env::var_os("NOVYDECK_STORE_SCENES").map(PathBuf::from) else {
        return;
    };
    let scenes: Vec<Value> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for scene in &scenes {
        capture(scene);
    }
    crate::i18n::set_language("fr");
}
