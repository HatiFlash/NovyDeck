use super::*;

/// A session is tied to the draft tree, never to an applied key or a runtime macro context.
pub(super) struct BlockInspector {
    pub context: String,
    pub profile: usize,
    pub profile_name: String,
    pub page: String,
    pub key: usize,
    pub path: Vec<usize>,
    pub automatic: bool,
    pub plugin: String,
    pub action: String,
    pub tree: serde_json::Value,
}

fn structure(steps: &[Step]) -> serde_json::Value {
    // Keep settings: two instances may have identical labels/actions but different targets.
    // Refresh this snapshot only after a successful write by this exact PI session.
    serde_json::to_value(steps).unwrap_or(serde_json::Value::Null)
}

impl App {
    pub(super) fn block_inspector_close(&mut self) {
        if let Some(old) = self.block_inspector.take() {
            if let Some(manager) = &self.plugins {
                let _ = manager.close_virtual_inspector(&old.context);
            }
        }
    }
    pub(super) fn block_inspector_valid(&self) -> bool {
        let Some(s) = self.block_inspector.as_ref() else {
            return false;
        };
        if self.config.active != s.profile
            || self
                .config
                .profiles
                .get(s.profile)
                .is_none_or(|p| p.name != s.profile_name)
            || self.config.page != s.page
            || self.selected != s.key
            || !self.show_workflow
        {
            return false;
        }
        let Some(key) = self.config.keys().get(s.key) else {
            return false;
        };
        let steps = super::extras::workshop_steps(key, s.automatic);
        let Some(Step::PluginAction { plugin, action, .. }) =
            extras::step_mut(&mut steps.to_vec(), &s.path).cloned()
        else {
            return false;
        };
        plugin == s.plugin && action == s.action && structure(steps) == s.tree
    }
    /// Le plugin vient d'écrire ses propres réglages dans la macro : la session reste la même.
    pub(super) fn block_inspector_refresh(&mut self) {
        let Some(session) = &mut self.block_inspector else {
            return;
        };
        if let Some(key) = self.config.keys().get(session.key) {
            session.tree = structure(super::extras::workshop_steps(key, session.automatic));
        }
    }
    pub(super) fn block_inspector_open(&mut self, path: Vec<usize>, automatic: bool) {
        self.block_inspector_close();
        let Some(key) = self.config.keys().get(self.selected) else {
            return;
        };
        let Some(Step::PluginAction {
            plugin,
            action,
            settings,
            ..
        }) = extras::step_mut(
            &mut super::extras::workshop_steps(key, automatic).to_vec(),
            &path,
        )
        .cloned()
        else {
            return;
        };
        let Some(manager) = self.plugins.as_ref() else {
            return;
        };
        if !manager.catalog.iter().any(|p| {
            p.uuid == plugin
                && p.prerequisite.is_none()
                && p.actions.iter().any(|a| {
                    a.uuid == action && a.inspector.as_ref().or(p.inspector.as_ref()).is_some()
                })
        }) {
            return;
        }
        self.block_inspector_nonce = self.block_inspector_nonce.wrapping_add(1);
        let context = format!(
            "novydeck-inspector-block-{}-{}",
            std::process::id(),
            self.block_inspector_nonce
        );
        let session = BlockInspector {
            context: context.clone(),
            profile: self.config.active,
            profile_name: self.config.profiles[self.config.active].name.clone(),
            page: self.config.page.clone(),
            key: self.selected,
            path,
            automatic,
            plugin: plugin.clone(),
            action: action.clone(),
            tree: structure(super::extras::workshop_steps(key, automatic)),
        };
        let visible = crate::plugin_runtime::Visible {
            context,
            plugin,
            action,
            index: 0,
            settings,
            state: 0,
        };
        match manager.open_virtual_inspector(visible) {
            Ok(()) => self.block_inspector = Some(session),
            Err(error) => self.fail(crate::i18n::trf(
                "Inspecteur indisponible : {error}",
                &[("error", &error)],
            )),
        }
    }
    /// Returns true for every reserved block-inspector context, including stale ones.
    pub(super) fn block_inspector_message(
        &mut self,
        plugin: &str,
        message: &serde_json::Value,
    ) -> bool {
        let Some(context) = message["context"].as_str() else {
            return false;
        };
        if !context.starts_with("novydeck-inspector-block-") {
            return false;
        }
        if !self.block_inspector_valid() {
            self.block_inspector_close();
            return true;
        }
        let Some(s) = self.block_inspector.as_ref() else {
            return true;
        };
        if context != s.context
            || plugin != s.plugin
            || message
                .get("action")
                .is_some_and(|a| a.as_str() != Some(s.action.as_str()))
        {
            return true;
        }
        let name = message["event"].as_str().unwrap_or("");
        if !matches!(name, "getSettings" | "setSettings") {
            return false;
        }
        if name == "getSettings" {
            let Some(Step::PluginAction { settings, .. }) = extras::step_mut(
                &mut super::extras::workshop_steps(&self.config.keys()[s.key], s.automatic)
                    .to_vec(),
                &s.path,
            )
            .cloned() else {
                return true;
            };
            let v = crate::plugin_runtime::Visible {
                context: context.into(),
                plugin: s.plugin.clone(),
                action: s.action.clone(),
                index: 0,
                settings: settings.clone(),
                state: 0,
            };
            if let Some(manager) = &self.plugins {
                manager.send(
                    plugin,
                    app_settings_event(
                        &v,
                        &crate::plugin_runtime::Device::virtual_device(),
                        &settings,
                        None,
                    ),
                );
            }
        } else if name == "setSettings" {
            let Some(payload) = message["payload"].as_object() else {
                return true;
            };
            let settings = serde_json::Value::Object(payload.clone());
            let s = self.block_inspector.as_ref().unwrap();
            let (key, path, automatic) = (s.key, s.path.clone(), s.automatic);
            let before = self.config.clone();
            if let Some(Step::PluginAction {
                settings: target, ..
            }) = extras::step_mut(
                super::extras::workshop_steps_mut(&mut self.config.keys_mut()[key], automatic),
                &path,
            ) {
                if *target == settings {
                    return true;
                }
                *target = settings.clone();
                if let Err(error) = store::save(&self.path, &self.config) {
                    self.config = before;
                    self.fail(crate::i18n::trf(
                        "Réglages du plugin non sauvegardés : {error}",
                        &[("error", &error)],
                    ));
                } else {
                    // Le moteur connaît déjà ces réglages. Les lui renvoyer ferait revenir une
                    // version dépassée au plugin quand il enregistre deux fois de suite, et il
                    // l'enregistrerait à nouveau, sans fin.
                    self.block_inspector_refresh();
                    self.edited();
                }
            }
        }
        true
    }
}
