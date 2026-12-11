//! Déclencheurs d'état : évaluation sérialisée par touche, sans lecture réseau ni état persistant.
use crate::{
    conditions::Condition,
    desktop::Trigger,
    model::{Key, Step},
    plugin_states::{
        ConditionHoldTracker, PluginStateRegistry, PluginStateStatus, StateKey, TriState,
    },
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    time::{Duration, Instant},
};

const COALESCE: Duration = Duration::from_millis(200);
/// Delays before each new attempt after an execution failure (then give up).
const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_secs(5),
    Duration::from_secs(15),
    Duration::from_secs(60),
];

fn dependencies(condition: &Condition, out: &mut HashSet<StateKey>) {
    match condition {
        Condition::PluginState {
            plugin,
            key,
            instance,
            ..
        } => {
            out.insert(StateKey::new(plugin, key, instance));
        }
        Condition::Not { condition } => dependencies(condition, out),
        Condition::All { conditions } | Condition::Any { conditions } => {
            for child in conditions {
                dependencies(child, out);
            }
        }
        _ => {}
    }
}

/// A separate automatic rule never runs on a physical press. Legacy keys retain their rule.
fn rule(key: &Key) -> Option<(&Condition, &[Step], &[Step])> {
    match key.automatic_steps.as_deref().unwrap_or(&key.steps) {
        [Step::IfCondition {
            condition,
            then_steps,
            else_steps,
        }] => Some((condition, then_steps, else_steps)),
        _ => None,
    }
}

#[derive(Default)]
struct Slot {
    dependencies: HashSet<StateKey>,
    seen: HashMap<StateKey, Option<(Instant, Instant)>>,
    tracker: ConditionHoldTracker,
    pending: Option<Instant>,
    decision: Option<bool>,
    last_path: Option<bool>,
    previous_path: Option<bool>,
    unknown: bool,
    /// A failure not yet scheduled (the next tick knows the time).
    failed: bool,
    retries: usize,
    retry_at: Option<Instant>,
    in_flight: Option<bool>,
    manual_generation: u64,
    dispatched_generation: u64,
    /// Identity of the run currently in flight (0 = none); a stale `finished` is ignored.
    run_id: u64,
}

/// No trigger event is emitted for a manual key press or for an OLED state change.
#[derive(Default)]
pub struct Evaluator {
    slots: HashMap<(String, String, usize), Slot>,
    notes: Vec<String>,
    /// Last value (None = absent/stale) journaled per dependency, shared by all triggers.
    reported: HashMap<StateKey, Option<PluginStateStatus>>,
    live: Vec<(String, String, usize)>,
    /// Monotonic across purges, so a recreated slot never reuses the id of a previous run.
    next_run: u64,
}

/// Automation needs no device: while nothing is connected the apply never completes, so a
/// pending apply must not block it (the saved config is then the source of truth).
pub fn automation_allowed(
    enabled: bool,
    invalid: bool,
    dirty: bool,
    pending: bool,
    connected: bool,
) -> bool {
    enabled && !invalid && !dirty && !(pending && connected)
}

impl Evaluator {
    pub fn clear(&mut self) {
        self.slots.clear();
        self.reported.clear();
        self.live.clear();
    }

    /// Drops the slots of triggers that no longer exist (key/profile deleted or renamed), so a
    /// recreated key never inherits a stale `last_path`. One purge per change of the set.
    /// Merely suspending the automation (edit, pending apply) must NOT reset anything: it
    /// keeps `last_path`, retry counters and `in_flight` (the ACK/timeout releases it).
    /// Returns true when at least one slot was purged.
    pub fn retain_live(&mut self, live: &[(String, String, usize)]) -> bool {
        if self.live == live {
            return false;
        }
        self.live = live.to_vec();
        let keep: HashSet<&(String, String, usize)> = live.iter().collect();
        let before = self.slots.len();
        self.slots.retain(|id, _| keep.contains(id));
        // A dependency no longer used by any trigger is forgotten: its return is journaled.
        let used: HashSet<&StateKey> = self
            .slots
            .values()
            .flat_map(|slot| slot.dependencies.iter())
            .collect();
        self.reported.retain(|dep, _| used.contains(dep));
        self.slots.len() != before
    }

    /// Rule invalid/empty: not evaluable. The slot is kept (and `in_flight` untouched), but the
    /// executed path is forgotten so the current decision runs once the rule is valid again.
    fn not_evaluable(&mut self, trigger: &Trigger) {
        if let Some(slot) =
            self.slots
                .get_mut(&(trigger.profile.clone(), trigger.page.clone(), trigger.key))
        {
            slot.last_path = None;
            slot.previous_path = None;
            slot.decision = None;
            slot.failed = false;
            slot.retries = 0;
            slot.retry_at = None;
        }
    }

    /// Identity of the run in flight for this trigger (0 when none).
    pub fn run_id(&self, profile: &str, page: &str, index: usize) -> u64 {
        self.slots
            .get(&(profile.to_owned(), page.to_owned(), index))
            .map_or(0, |slot| slot.run_id)
    }

    /// Concise journal lines (no observed values), one per change.
    pub fn drain_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    /// Returns only decisions that require an action. `None` means no change to the manual state.
    pub fn tick(
        &mut self,
        trigger: &Trigger,
        key: &Key,
        registry: &PluginStateRegistry,
        now: Instant,
    ) -> Option<bool> {
        if trigger.kind != "plugin_state" || trigger.validate().is_err() {
            self.not_evaluable(trigger);
            return None;
        }
        let Some((condition, then_steps, else_steps)) = rule(key) else {
            self.not_evaluable(trigger);
            return None;
        };
        if then_steps.is_empty() || else_steps.is_empty() {
            self.not_evaluable(trigger);
            return None;
        }
        let mut deps = HashSet::new();
        dependencies(condition, &mut deps);
        if deps.is_empty() || deps.len() > 128 {
            self.not_evaluable(trigger);
            return None;
        }
        let id = (trigger.profile.clone(), trigger.page.clone(), trigger.key);
        if self.slots.get(&id).is_some_and(|s| s.dependencies != deps) {
            // In-place edit swapping dependencies: forget those no other slot still uses.
            self.slots.insert(
                id.clone(),
                Slot {
                    dependencies: deps.clone(),
                    pending: Some(now),
                    ..Default::default()
                },
            );
            let used: HashSet<&StateKey> = self
                .slots
                .values()
                .flat_map(|slot| slot.dependencies.iter())
                .collect();
            self.reported.retain(|dep, _| used.contains(dep));
        }
        let slot = self.slots.entry(id).or_default();
        if slot.dependencies != deps {
            *slot = Slot {
                dependencies: deps,
                pending: Some(now),
                ..Default::default()
            };
        }
        let mut changed = false;
        for dep in &slot.dependencies {
            let entry = registry.get_fresh_entry(&dep.plugin, &dep.key, &dep.instance, now);
            let current =
                entry.map(|entry| (entry.changed_at, entry.received_at + entry.freshness_ttl));
            // Heartbeats extend freshness, but do not reset the coalescing timer.
            let quality = current.map(|(at, _)| at);
            let previous = slot.seen.insert(dep.clone(), current);
            if previous.flatten().map(|(at, _)| at) != quality
                || previous.flatten().is_some() != current.is_some()
            {
                changed = true;
            }
            // Journal only when the value (or known/absent) really changes, once per dependency.
            let value = entry.map(|entry| &entry.status);
            let unchanged = self
                .reported
                .get(dep)
                .is_some_and(|known| known.as_ref() == value);
            if !unchanged {
                self.notes.push(format!(
                    "état plugin reçu : {}/{}/{} ({})",
                    dep.plugin,
                    dep.key,
                    dep.instance,
                    if value.is_some() {
                        "valeur fraîche"
                    } else {
                        "absent ou périmé"
                    }
                ));
                self.reported.insert(dep.clone(), value.cloned());
            }
        }
        if std::mem::take(&mut slot.failed) {
            if let Some(delay) = RETRY_DELAYS.get(slot.retries) {
                slot.retries += 1;
                slot.retry_at = Some(now + *delay);
                self.notes.push(format!(
                    "nouvel essai {}/{} dans {} s (profil {}, page {:?}, touche {})",
                    slot.retries,
                    RETRY_DELAYS.len(),
                    delay.as_secs(),
                    trigger.profile,
                    trigger.page,
                    trigger.key
                ));
            } else {
                slot.retry_at = None;
                self.notes.push(format!(
                    "abandon après {} essais (profil {}, page {:?}, touche {})",
                    RETRY_DELAYS.len(),
                    trigger.profile,
                    trigger.page,
                    trigger.key
                ));
            }
        }
        if changed {
            slot.pending = Some(now);
        }
        if slot
            .pending
            .is_some_and(|at| now.saturating_duration_since(at) < COALESCE)
        {
            return None;
        }
        slot.pending = None;
        let decision = condition
            .evaluate_tri_state(&BTreeMap::new(), registry, now, Some(&mut slot.tracker))
            .unwrap_or(TriState::Unknown);
        // Evaluate again on monotonic ticks so forSeconds and freshness expiry cannot be missed.
        // A running action has no confirmed effect yet; do not queue an opposing action.
        if slot.in_flight.is_some() {
            return None;
        }
        let known = match decision {
            TriState::True => Some(true),
            TriState::False => Some(false),
            TriState::Unknown => None,
        };
        // Unknown (absent, stale, unavailable): run no branch and keep the effect of the last
        // executed path. The comparison is made against that path, not the last evaluation.
        let Some(result) = known else {
            if !slot.unknown {
                slot.unknown = true;
                self.notes.push(format!(
                    "déclencheur automatique évalué → inconnu (profil {}, page {:?}, touche {})",
                    trigger.profile, trigger.page, trigger.key
                ));
                self.notes.push(format!(
                    "inconnu → aucun chemin (dernier : {})",
                    match slot.last_path {
                        Some(true) => "alors",
                        Some(false) => "sinon",
                        None => "aucun",
                    }
                ));
            }
            return None;
        };
        let was_unknown = std::mem::replace(&mut slot.unknown, false);
        if slot.decision != Some(result) || was_unknown {
            self.notes.push(format!(
                "déclencheur automatique évalué → {} (profil {}, page {:?}, touche {})",
                if result { "vrai" } else { "faux" },
                trigger.profile,
                trigger.page,
                trigger.key
            ));
        }
        // Startup (no executed path): a true result runs ALORS once, a false one runs nothing.
        // After a manual press the path is forgotten, so the automation never undoes it.
        let differs = if result {
            slot.last_path != Some(true)
        } else {
            slot.last_path == Some(true)
        };
        let changed_result = slot.decision != Some(result);
        slot.decision = Some(result);
        if changed_result {
            // A new decision rearms the retry budget.
            slot.failed = false;
            slot.retries = 0;
            slot.retry_at = None;
        }
        let retry_due = slot.retry_at.is_some_and(|at| now >= at);
        if !(differs && (changed_result || retry_due)) {
            return None;
        }
        slot.retry_at = None;
        slot.previous_path = slot.last_path;
        slot.last_path = Some(result);
        slot.in_flight = Some(result);
        slot.dispatched_generation = slot.manual_generation;
        self.next_run += 1;
        slot.run_id = self.next_run;
        Some(result)
    }

    /// Completion, not dispatch, establishes ownership. Failed ON cannot cause an OFF.
    pub fn finished(
        &mut self,
        profile: &str,
        page: &str,
        index: usize,
        on: bool,
        ok: bool,
        run: u64,
    ) {
        let Some(slot) = self
            .slots
            .get_mut(&(profile.to_owned(), page.to_owned(), index))
        else {
            return;
        };
        if slot.in_flight != Some(on) || slot.run_id != run {
            self.notes.push(format!(
                "fin d'exécution automatique périmée ignorée (profil {profile}, page {page:?}, touche {index})"
            ));
            return;
        }
        slot.in_flight = None;
        if slot.dispatched_generation != slot.manual_generation {
            return;
        }
        if !ok {
            // The path did not run: restore the previous one; the next tick schedules a delayed retry.
            slot.last_path = slot.previous_path;
            slot.failed = true;
        }
    }

    /// Synchronous validation failure (empty/invalid branch): the configuration must be fixed,
    /// so no retry; one journal line.
    pub fn rejected(&mut self, profile: &str, page: &str, index: usize, on: bool) {
        let Some(slot) = self
            .slots
            .get_mut(&(profile.to_owned(), page.to_owned(), index))
        else {
            return;
        };
        if slot.in_flight != Some(on) {
            return;
        }
        slot.in_flight = None;
        if slot.dispatched_generation != slot.manual_generation {
            return;
        }
        slot.last_path = slot.previous_path;
        slot.failed = false;
        slot.retry_at = None;
        self.notes.push(format!(
            "chemin automatique rejeté, sans réessai (profil {profile}, page {page:?}, touche {index}, branche {})",
            if on { "alors" } else { "sinon" }
        ));
    }

    /// Never claim ownership of a manual OLED toggle: later automatic OFF must not undo it.
    pub fn manual_press(&mut self, profile: &str, page: &str, index: usize) {
        if let Some(slot) = self
            .slots
            .get_mut(&(profile.to_owned(), page.to_owned(), index))
        {
            slot.manual_generation = slot.manual_generation.wrapping_add(1);
            slot.last_path = None;
            slot.failed = false;
            slot.retries = 0;
            slot.retry_at = None;
        }
    }

    /// A key whose separate "Automatiquement" path is a single condition runs without a manual
    /// desktop trigger; the explicit trigger list only adds legacy keys (rule in `steps`).
    pub fn effective_triggers(
        explicit: &[Trigger],
        profiles: &[crate::model::Profile],
    ) -> Vec<Trigger> {
        let mut out: Vec<Trigger> = explicit
            .iter()
            .filter(|t| t.kind == "plugin_state")
            .cloned()
            .collect();
        for profile in profiles {
            let pages = std::iter::once("").chain(profile.pages.iter().map(|p| p.id.as_str()));
            for page in pages {
                let Some(keys) = profile.keys_at(page) else {
                    continue;
                };
                for (index, key) in keys.iter().enumerate() {
                    if key.automatic_steps.is_none() || rule(key).is_none() {
                        continue;
                    }
                    if out
                        .iter()
                        .any(|t| t.profile == profile.name && t.page == page && t.key == index)
                    {
                        continue;
                    }
                    let mut trigger =
                        Trigger::hotkey(profile.name.clone(), page.into(), index, "".into());
                    trigger.kind = "plugin_state".into();
                    if trigger.validate().is_ok() && out.len() < 1024 {
                        out.push(trigger);
                    }
                }
            }
        }
        out
    }

    pub fn branch(key: &Key, on: bool) -> Option<Key> {
        let (_, then_steps, else_steps) = rule(key)?;
        let mut action = key.clone();
        action.steps = if on { then_steps } else { else_steps }.to_vec();
        action.automatic_steps = None;
        if action.steps.is_empty() {
            return None;
        }
        action.plugin = None;
        // This is a transient action, not the configured key: direct and block
        // display sources belong to the original manual path. Even a matching
        // index in this flattened branch is not necessarily the same source.
        action.plugin_state = None;
        Some(action)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn automation_runs_without_device_despite_pending_apply() {
        // RED before: pending blocked automation forever when no device is connected.
        assert!(super::automation_allowed(true, false, false, true, false));
        assert!(!super::automation_allowed(true, false, false, true, true));
        assert!(!super::automation_allowed(
            false, false, false, false, false
        ));
        assert!(!super::automation_allowed(true, true, false, false, false));
        assert!(!super::automation_allowed(true, false, true, false, false));
    }
    use super::*;
    use crate::plugin_states::{PluginStateDecl, PluginStateLabel, PluginStateType};
    use serde_json::json;
    fn fixture() -> (Trigger, Key, PluginStateRegistry, Instant) {
        let mut trigger = Trigger::hotkey("profile".into(), "".into(), 0, "".into());
        trigger.kind = "plugin_state".into();
        let mut key = Key::default();
        key.steps = vec![Step::IfCondition {
            condition: Condition::PluginState {
                plugin: "pc".into(),
                key: "idle".into(),
                instance: "".into(),
                op: "greater_equal".into(),
                value: json!(300),
                for_seconds: 1,
            },
            then_steps: vec![Step::Delay { ms: 1 }],
            else_steps: vec![Step::Delay { ms: 1 }],
        }];
        let mut reg = PluginStateRegistry::new();
        reg.register_plugin_decls(
            "pc",
            vec![PluginStateDecl {
                key: "idle".into(),
                value_type: PluginStateType::Number,
                label: PluginStateLabel {
                    fr: "Idle".into(),
                    en: "Idle".into(),
                },
                unit: None,
                instance_selector: None,
            }],
        );
        let now = Instant::now();
        (trigger, key, reg, now)
    }
    #[test]
    fn automatic_path_runs_without_manual_trigger() {
        let (_, mut key, _, _) = fixture();
        key.automatic_steps = Some(std::mem::take(&mut key.steps));
        let mut legacy = Key::default();
        legacy.steps = key.automatic_steps.clone().unwrap();
        let mut profile = crate::model::Profile {
            name: "profile".into(),
            keys: vec![key, legacy],
            pages: vec![],
            apps: vec![],
        };
        let triggers = Evaluator::effective_triggers(&[], std::slice::from_ref(&profile));
        assert_eq!(triggers.len(), 1);
        assert_eq!((triggers[0].page.as_str(), triggers[0].key), ("", 0));
        // Explicit trigger on the same key is not duplicated; legacy key still needs one.
        let explicit = Trigger {
            key: 1,
            ..triggers[0].clone()
        };
        let both = Evaluator::effective_triggers(
            &[explicit, triggers[0].clone()],
            std::slice::from_ref(&profile),
        );
        assert_eq!(both.len(), 2);
        profile.keys[0].automatic_steps = None;
        assert!(Evaluator::effective_triggers(&[], &[profile]).is_empty());
    }
    #[test]
    fn known_hold_unknown_and_manual_are_independent() {
        let (trigger, key, mut reg, t) = fixture();
        let mut e = Evaluator::default();
        reg.mark_connected("pc");
        let publish = |reg: &mut PluginStateRegistry, value: serde_json::Value, at: Instant| {
            let status = if value.is_null() { "unknown" } else { "known" };
            let msg = json!({"event":"setPluginState","payload":{
                "key":"idle","instance":"","status":status,"value":value,
                "observedAt":"2026-12-06T21:40:00Z"}});
            let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
            reg.handle_set_plugin_state("pc", &msg, at, utc)
        };
        publish(&mut reg, json!(300), t);
        assert_eq!(e.tick(&trigger, &key, &reg, t), None);
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(200)),
            None
        );
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_secs(1)),
            None
        );
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(1200)),
            Some(true)
        );
        e.finished("profile", "", 0, true, true, e.run_id("profile", "", 0));
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(1250)),
            None
        );
        publish(&mut reg, json!(null), t + Duration::from_millis(1300));
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(1300)),
            None
        );
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(1500)),
            None // unknown keeps the last executed path
        );
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(1800)),
            None
        );
    }

    #[test]
    fn trigger_json_round_trip_and_nested_dependencies() {
        let (trigger, mut key, _, _) = fixture();
        assert_eq!(
            serde_json::to_value(&trigger).unwrap()["kind"],
            "plugin_state"
        );
        let decoded: Trigger =
            serde_json::from_value(serde_json::to_value(&trigger).unwrap()).unwrap();
        assert_eq!(decoded, trigger);
        let (condition, _, _) = rule(&key).unwrap();
        let mut deps = HashSet::new();
        dependencies(
            &Condition::Not {
                condition: Box::new(Condition::All {
                    conditions: vec![condition.clone()],
                }),
            },
            &mut deps,
        );
        assert!(deps.contains(&StateKey::new("pc", "idle", "")));
        key.steps.push(Step::Delay { ms: 1 });
        assert!(Evaluator::branch(&key, true).is_none());
    }

    #[test]
    fn separate_automatic_rule_preserves_manual_json_and_branch() {
        let (_, mut key, _, _) = fixture();
        let automatic = key.steps.clone();
        key.steps = vec![Step::Delay { ms: 42 }];
        key.automatic_steps = Some(automatic);
        let encoded = serde_json::to_value(&key).unwrap();
        assert_eq!(encoded["steps"][0]["ms"], 42);
        assert_eq!(encoded["automatic_steps"][0]["type"], "if_condition");
        let decoded: Key = serde_json::from_value(encoded).unwrap();
        assert!(matches!(decoded.steps.as_slice(), [Step::Delay { ms: 42 }]));
        assert!(matches!(
            Evaluator::branch(&decoded, true).unwrap().steps.as_slice(),
            [Step::Delay { ms: 1 }]
        ));
        assert!(Evaluator::branch(&decoded, false)
            .unwrap()
            .automatic_steps
            .is_none());
        let legacy: Key = serde_json::from_value(
            json!({"label":"", "color":[35,44,60], "image":"", "repeat":1, "steps":[]}),
        )
        .unwrap();
        assert!(legacy.automatic_steps.is_none());
        assert!(serde_json::to_value(legacy)
            .unwrap()
            .get("automatic_steps")
            .is_none());
    }

    #[test]
    fn branch_drops_sources_removed_by_auto_execution_before_validation() {
        use crate::model::{Config, PluginBinding, PluginStateTarget};
        let (_, mut key, _, _) = fixture();
        key.automatic_steps = Some(key.steps.clone());
        key.steps = vec![Step::Delay { ms: 42 }];
        key.plugin = Some(PluginBinding {
            plugin: "fixture".into(),
            action: "fixture.action".into(),
            settings: json!({}),
            state: 0,
        });
        for target in [
            PluginStateTarget::Direct,
            PluginStateTarget::Block { path: vec![0] },
        ] {
            if matches!(target, PluginStateTarget::Block { .. }) {
                key.steps = vec![Step::PluginAction {
                    plugin: "fixture".into(),
                    action: "fixture.action".into(),
                    settings: json!({}),
                    label: String::new(),
                }];
            }
            key.plugin_state = Some(target);
            assert!(crate::plugin_state_display::target_valid(
                &key,
                key.plugin_state.as_ref().unwrap()
            ));
            let branch = Evaluator::branch(&key, true).unwrap();
            assert!(branch.plugin_state.is_none());
            assert!(crate::model::validate_key(&branch, &Config::default()).is_ok());
        }
        assert!(
            key.plugin_state.is_some(),
            "source on the original key is retained"
        );
    }

    #[test]
    fn invalid_branch_completion_releases_in_flight_without_unknown_off() {
        let (trigger, mut key, mut reg, t) = fixture();
        if let Step::IfCondition {
            condition: Condition::PluginState { for_seconds, .. },
            ..
        } = &mut key.steps[0]
        {
            *for_seconds = 0;
        }
        // A stale saved branch can fail runtime validation even when the rule matches.
        key.title_size = 0;
        reg.mark_connected("pc");
        let message = json!({"event":"setPluginState","payload":{
            "key":"idle","instance":"","status":"known","value":300,
            "observedAt":"2026-12-06T21:40:00Z"}});
        let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
        reg.handle_set_plugin_state("pc", &message, t, utc);
        let mut evaluator = Evaluator::default();
        assert_eq!(evaluator.tick(&trigger, &key, &reg, t), None);
        assert_eq!(
            evaluator.tick(&trigger, &key, &reg, t + COALESCE),
            Some(true)
        );
        let branch = Evaluator::branch(&key, true).unwrap();
        assert!(crate::model::validate_key(&branch, &crate::model::Config::default()).is_err());
        evaluator.finished(
            "profile",
            "",
            0,
            true,
            false,
            evaluator.run_id("profile", "", 0),
        );
        reg.mark_disconnected("pc");
        assert_eq!(evaluator.tick(&trigger, &key, &reg, t + COALESCE * 2), None);
        assert_eq!(evaluator.tick(&trigger, &key, &reg, t + COALESCE * 3), None);
    }

    #[test]
    fn failed_on_and_manual_press_never_produce_spurious_off() {
        let (trigger, mut key, mut reg, t) = fixture();
        key.automatic_steps = Some(key.steps.clone());
        key.steps = vec![Step::Delay { ms: 42 }];
        if let Some(
            [Step::IfCondition {
                condition: Condition::PluginState { for_seconds, .. },
                ..
            }],
        ) = key.automatic_steps.as_mut().map(Vec::as_mut_slice)
        {
            *for_seconds = 0;
        }
        reg.mark_connected("pc");
        let publish = |reg: &mut PluginStateRegistry, value: serde_json::Value, at: Instant| {
            let msg = json!({"event":"setPluginState","payload":{
                "key":"idle","instance":"","status":"known","value":value,
                "observedAt":"2026-12-06T21:40:00Z"}});
            let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
            reg.handle_set_plugin_state("pc", &msg, at, utc);
        };
        let mut e = Evaluator::default();
        assert_eq!(e.tick(&trigger, &key, &reg, t), None); // initial unknown
        publish(&mut reg, json!(300), t);
        assert_eq!(e.tick(&trigger, &key, &reg, t), None);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE), Some(true));
        publish(&mut reg, json!(0), t + COALESCE);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE), None); // pending ON
        e.finished("profile", "", 0, true, false, e.run_id("profile", "", 0));
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE * 2), None);
        publish(&mut reg, json!(300), t + COALESCE * 3);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE * 3), None);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE * 4), Some(true));
        e.finished("profile", "", 0, true, true, e.run_id("profile", "", 0));
        e.manual_press("profile", "", 0);
        publish(&mut reg, json!(0), t + COALESCE * 5);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE * 5), None);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE * 6), None);
        reg.mark_disconnected("pc");
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE * 7), None);
    }

    /// Zero-delay rule, state published once at `t`; returns what is needed to tick later.
    fn retry_fixture(value: i64) -> (Trigger, Key, PluginStateRegistry, Instant, Evaluator) {
        let (trigger, mut key, mut reg, t) = fixture();
        if let Step::IfCondition {
            condition: Condition::PluginState { for_seconds, .. },
            ..
        } = &mut key.steps[0]
        {
            *for_seconds = 0;
        }
        reg.mark_connected("pc");
        reg.set_freshness_ttl("pc", "idle", Duration::from_secs(3600));
        let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
        let msg = json!({"event":"setPluginState","payload":{
            "key":"idle","instance":"","status":"known","value":value,
            "observedAt":"2026-12-06T21:40:00Z"}});
        reg.handle_set_plugin_state("pc", &msg, t, utc);
        (trigger, key, reg, t, Evaluator::default())
    }

    /// Ticks every 100 ms for `secs` seconds, failing each dispatch; returns dispatch offsets (s).
    fn drive_failing(
        e: &mut Evaluator,
        trigger: &Trigger,
        key: &Key,
        reg: &PluginStateRegistry,
        from: Instant,
        start_ms: u64,
        secs: u64,
        reject: bool,
    ) -> Vec<u64> {
        let mut out = Vec::new();
        for ms in (start_ms..=secs * 1000).step_by(100) {
            let at = from + Duration::from_millis(ms);
            if let Some(on) = e.tick(trigger, key, reg, at) {
                out.push(ms);
                if reject {
                    e.rejected("profile", "", 0, on);
                } else {
                    e.finished("profile", "", 0, on, false, e.run_id("profile", "", 0));
                }
            }
        }
        out
    }

    #[test]
    fn failing_else_retries_with_growing_delay_then_gives_up() {
        // Start false-after-true: ALORS ok first, then SINON fails forever.
        let (trigger, key, mut reg, t, mut e) = retry_fixture(300);
        e.tick(&trigger, &key, &reg, t);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE), Some(true));
        e.finished("profile", "", 0, true, true, e.run_id("profile", "", 0));
        let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
        let msg = json!({"event":"setPluginState","payload":{
            "key":"idle","instance":"","status":"known","value":0,
            "observedAt":"2026-12-06T21:40:00Z"}});
        let t0 = t + Duration::from_secs(1);
        reg.handle_set_plugin_state("pc", &msg, t0, utc);
        let hits = drive_failing(&mut e, &trigger, &key, &reg, t0, 0, 200, false);
        assert_eq!(hits.len(), 4, "1 + 3 retries max: {hits:?}");
        let gaps: Vec<u64> = hits.windows(2).map(|w| (w[1] - w[0]) / 1000).collect();
        assert_eq!(gaps, [5, 15, 60]);
        let notes = e.drain_notes().join("\n");
        assert!(notes.contains("nouvel essai 1/3 dans 5 s"), "{notes}");
        assert!(notes.contains("nouvel essai 3/3 dans 60 s"), "{notes}");
        assert_eq!(notes.matches("abandon après 3 essais").count(), 1);
    }

    #[test]
    fn synchronous_rejection_runs_once_without_retry() {
        let (trigger, key, reg, t, mut e) = retry_fixture(300);
        let hits = drive_failing(&mut e, &trigger, &key, &reg, t, 0, 200, true);
        assert_eq!(hits.len(), 1, "{hits:?}");
        let notes = e.drain_notes();
        assert_eq!(notes.iter().filter(|n| n.contains("rejeté")).count(), 1);
        assert!(!notes.iter().any(|n| n.contains("nouvel essai")));
    }

    #[test]
    fn failed_then_ok_on_first_retry_for_then_path() {
        let (trigger, key, reg, t, mut e) = retry_fixture(300);
        e.tick(&trigger, &key, &reg, t);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE), Some(true));
        e.finished("profile", "", 0, true, false, e.run_id("profile", "", 0));
        // The next tick schedules the retry 5 s later (t + 0.3 s + 5 s).
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(300)),
            None
        );
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_secs(2)),
            None
        );
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_secs(5)),
            None
        );
        assert_eq!(
            e.tick(&trigger, &key, &reg, t + Duration::from_millis(5300)),
            Some(true)
        );
        e.finished("profile", "", 0, true, true, e.run_id("profile", "", 0));
        let late = t + Duration::from_secs(300);
        assert_eq!(e.tick(&trigger, &key, &reg, late), None);
    }

    #[test]
    fn decision_change_and_manual_press_rearm_retries() {
        let (trigger, key, mut reg, t, mut e) = retry_fixture(300);
        // Exhaust the budget on ALORS.
        let hits = drive_failing(&mut e, &trigger, &key, &reg, t, 0, 200, false);
        assert_eq!(hits.len(), 4);
        // Manual press rearms: ALORS stays owned by nobody, so only a decision change reruns.
        e.manual_press("profile", "", 0);
        let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
        let publish = |reg: &mut PluginStateRegistry, v: i64, at: Instant| {
            let msg = json!({"event":"setPluginState","payload":{
                "key":"idle","instance":"","status":"known","value":v,
                "observedAt":"2026-12-06T21:40:00Z"}});
            reg.handle_set_plugin_state("pc", &msg, at, utc);
        };
        let t1 = t + Duration::from_secs(300);
        publish(&mut reg, 0, t1);
        e.tick(&trigger, &key, &reg, t1);
        e.tick(&trigger, &key, &reg, t1 + COALESCE);
        publish(&mut reg, 300, t1 + Duration::from_secs(1));
        let hits = drive_failing(&mut e, &trigger, &key, &reg, t1, 1000, 400, false);
        assert_eq!(
            hits.len(),
            4,
            "counter rearmed by decision change: {hits:?}"
        );
    }

    /// Drives a zero-delay rule through known/unknown steps; returns the dispatched branch per step.
    fn run(steps: &[Option<i64>]) -> Vec<Option<bool>> {
        let (trigger, mut key, mut reg, t) = fixture();
        if let Step::IfCondition {
            condition: Condition::PluginState { for_seconds, .. },
            ..
        } = &mut key.steps[0]
        {
            *for_seconds = 0;
        }
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
        let mut out = Vec::new();
        for (i, value) in steps.iter().enumerate() {
            let at = t + COALESCE * (2 * i as u32 + 1);
            let msg = json!({"event":"setPluginState","payload":{
                "key":"idle","instance":"",
                "status": if value.is_some() { "known" } else { "unknown" },
                "value": value, "observedAt":"2026-12-06T21:40:00Z"}});
            reg.handle_set_plugin_state("pc", &msg, at, utc);
            e.tick(&trigger, &key, &reg, at);
            let r = e.tick(&trigger, &key, &reg, at + COALESCE);
            if let Some(on) = r {
                e.finished("profile", "", 0, on, true, e.run_id("profile", "", 0));
            }
            out.push(r);
        }
        out
    }

    #[test]
    fn unknown_runs_nothing_and_resumes_from_last_executed_path() {
        // 300 = true (ALORS), 0 = false (SINON), None = unknown.
        // off(true) -> unknown -> on(false): SINON runs (bug B).
        assert_eq!(
            run(&[Some(300), None, Some(0)]),
            [Some(true), None, Some(false)]
        );
        // off -> unknown -> off: nothing more.
        assert_eq!(run(&[Some(300), None, Some(300)]), [Some(true), None, None]);
        // on -> unknown -> off after a SINON already ran: ALORS runs.
        assert_eq!(
            run(&[Some(300), Some(0), None, Some(300)]),
            [Some(true), Some(false), None, Some(true)]
        );
        // Startup: first known true runs ALORS once; a first false runs nothing.
        assert_eq!(run(&[None, Some(300)]), [None, Some(true)]);
        assert_eq!(run(&[Some(0), Some(0)]), [None, None]);
    }

    fn publish_idle(reg: &mut PluginStateRegistry, value: i64, at: Instant) {
        let msg = json!({"event":"setPluginState","payload":{
            "key":"idle","instance":"","status":"known","value":value,
            "observedAt":"2026-12-06T21:40:00Z"}});
        let utc = crate::plugin_states::parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
        reg.handle_set_plugin_state("pc", &msg, at, utc);
    }
    fn zero_hold(key: &mut Key) {
        if let Step::IfCondition {
            condition: Condition::PluginState { for_seconds, .. },
            ..
        } = &mut key.steps[0]
        {
            *for_seconds = 0;
        }
    }

    #[test]
    fn suspension_keeps_in_flight_and_does_not_replay_after_resume() {
        // A: the UI no longer calls clear() when merely suspended (edit, pending apply).
        let (trigger, mut key, mut reg, t) = fixture();
        zero_hold(&mut key);
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        publish_idle(&mut reg, 300, t);
        assert_eq!(e.tick(&trigger, &key, &reg, t), None);
        let t1 = t + COALESCE;
        assert_eq!(e.tick(&trigger, &key, &reg, t1), Some(true));
        // Suspension: no tick for a while; nothing is reset. In flight, no second run.
        let t2 = t1 + Duration::from_secs(2);
        assert_eq!(e.tick(&trigger, &key, &reg, t2), None);
        assert_eq!(e.tick(&trigger, &key, &reg, t2 + COALESCE), None);
        e.finished("profile", "", 0, true, true, e.run_id("profile", "", 0));
        // Same decision after the edit: ALORS is not replayed.
        assert_eq!(e.tick(&trigger, &key, &reg, t2 + COALESCE * 2), None);
        assert_eq!(e.tick(&trigger, &key, &reg, t2 + COALESCE * 4), None);
    }

    #[test]
    fn retain_live_purges_removed_triggers_without_inherited_last_path() {
        let (trigger, mut key, mut reg, t) = fixture();
        zero_hold(&mut key);
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        let id = ("profile".to_string(), String::new(), 0usize);
        publish_idle(&mut reg, 300, t);
        e.tick(&trigger, &key, &reg, t);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE), Some(true));
        e.finished("profile", "", 0, true, true, e.run_id("profile", "", 0));
        assert!(!e.retain_live(std::slice::from_ref(&id)));
        // Key deleted: the slot is purged (one purge per change, then stable).
        assert!(e.retain_live(&[]));
        assert!(!e.retain_live(&[]));
        // Recreated with the same dependencies: ALORS runs again, no stale last_path.
        assert!(!e.retain_live(std::slice::from_ref(&id)));
        let t2 = t + Duration::from_secs(5);
        e.tick(&trigger, &key, &reg, t2);
        assert_eq!(e.tick(&trigger, &key, &reg, t2 + COALESCE), Some(true));
    }

    #[test]
    fn state_journal_one_line_per_value_change_whatever_the_triggers() {
        let (trigger, mut key, mut reg, t) = fixture();
        zero_hold(&mut key);
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        let other = Trigger {
            key: 1,
            ..trigger.clone()
        };
        let count = |e: &mut Evaluator| {
            e.drain_notes()
                .iter()
                .filter(|n| n.starts_with("état plugin reçu"))
                .count()
        };
        for i in 0..10u32 {
            let at = t + Duration::from_millis(10 * u64::from(i));
            publish_idle(&mut reg, 300, at); // same value, changed_at may move
            e.tick(&trigger, &key, &reg, at);
            e.tick(&other, &key, &reg, at);
        }
        assert_eq!(count(&mut e), 1);
        let at = t + Duration::from_secs(1);
        publish_idle(&mut reg, 0, at);
        e.tick(&trigger, &key, &reg, at);
        e.tick(&other, &key, &reg, at);
        assert_eq!(count(&mut e), 1);
    }

    fn set_else_empty(key: &mut Key, empty: bool) {
        if let Step::IfCondition { else_steps, .. } = &mut key.steps[0] {
            *else_steps = if empty {
                Vec::new()
            } else {
                vec![Step::Delay { ms: 1 }]
            };
        }
    }

    #[test]
    fn invalid_rule_forgets_last_path_and_replays_when_valid_again() {
        let (trigger, mut key, mut reg, t) = fixture();
        zero_hold(&mut key);
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        publish_idle(&mut reg, 300, t);
        e.tick(&trigger, &key, &reg, t);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE), Some(true));
        e.finished("profile", "", 0, true, true, e.run_id("profile", "", 0));
        // Rule becomes invalid: nothing runs.
        set_else_empty(&mut key, true);
        let t1 = t + COALESCE * 2;
        assert_eq!(e.tick(&trigger, &key, &reg, t1), None);
        assert_eq!(e.tick(&trigger, &key, &reg, t1 + COALESCE), None);
        // Valid again: the current decision runs again.
        set_else_empty(&mut key, false);
        let t2 = t1 + COALESCE * 2;
        let first = e.tick(&trigger, &key, &reg, t2);
        let second = e.tick(&trigger, &key, &reg, t2 + COALESCE);
        assert!(
            first == Some(true) || second == Some(true),
            "{first:?} {second:?}"
        );
    }

    #[test]
    fn stale_finished_after_slot_recreation_does_not_release_new_run() {
        let (trigger, mut key, mut reg, t) = fixture();
        zero_hold(&mut key);
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        let id = ("profile".to_string(), String::new(), 0usize);
        publish_idle(&mut reg, 300, t);
        e.retain_live(std::slice::from_ref(&id));
        e.tick(&trigger, &key, &reg, t);
        assert_eq!(e.tick(&trigger, &key, &reg, t + COALESCE), Some(true));
        let old = e.run_id("profile", "", 0);
        // Purge then recreation: the new run has another identity.
        assert!(e.retain_live(&[]));
        e.retain_live(std::slice::from_ref(&id));
        let t2 = t + Duration::from_secs(5);
        e.tick(&trigger, &key, &reg, t2);
        assert_eq!(e.tick(&trigger, &key, &reg, t2 + COALESCE), Some(true));
        let new = e.run_id("profile", "", 0);
        assert_ne!(old, new);
        // Old completion: ignored, the new run stays in flight (no opposing action).
        e.finished("profile", "", 0, true, true, old);
        publish_idle(&mut reg, 0, t2 + COALESCE * 2);
        e.tick(&trigger, &key, &reg, t2 + COALESCE * 2);
        assert_eq!(e.tick(&trigger, &key, &reg, t2 + COALESCE * 4), None);
        // Matching completion releases it.
        let t3 = t2 + COALESCE * 5;
        publish_idle(&mut reg, 0, t3);
        e.tick(&trigger, &key, &reg, t3);
        e.finished("profile", "", 0, true, true, new);
        assert_eq!(e.tick(&trigger, &key, &reg, t3 + COALESCE), Some(false));
    }

    #[test]
    fn unused_dependency_is_forgotten_so_its_return_is_journaled() {
        let (trigger, mut key, mut reg, t) = fixture();
        zero_hold(&mut key);
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        let id = ("profile".to_string(), String::new(), 0usize);
        let count = |e: &mut Evaluator| {
            e.drain_notes()
                .iter()
                .filter(|n| n.starts_with("état plugin reçu"))
                .count()
        };
        publish_idle(&mut reg, 300, t);
        e.retain_live(std::slice::from_ref(&id));
        e.tick(&trigger, &key, &reg, t);
        e.tick(&trigger, &key, &reg, t + COALESCE);
        assert_eq!(count(&mut e), 1);
        // The trigger disappears, then comes back with the same value.
        assert!(e.retain_live(&[]));
        e.retain_live(std::slice::from_ref(&id));
        e.tick(&trigger, &key, &reg, t + COALESCE * 2);
        assert_eq!(count(&mut e), 1);
    }

    #[test]
    fn in_place_dependency_swap_forgets_the_old_dependency() {
        let (trigger, mut key, mut reg, t) = fixture();
        zero_hold(&mut key);
        reg.mark_connected("pc");
        let mut e = Evaluator::default();
        let id = ("profile".to_string(), String::new(), 0usize);
        publish_idle(&mut reg, 300, t);
        e.retain_live(std::slice::from_ref(&id));
        e.tick(&trigger, &key, &reg, t);
        e.tick(&trigger, &key, &reg, t + COALESCE);
        let old = StateKey::new("pc", "idle", "");
        assert!(e.reported.contains_key(&old));
        // Same live set, but the rule is edited in place: dependency idle -> other.
        let mut other = key.clone();
        if let Step::IfCondition {
            condition: Condition::PluginState { key: k, .. },
            ..
        } = &mut other.steps[0]
        {
            *k = "other".into();
        }
        assert!(!e.retain_live(std::slice::from_ref(&id)));
        e.tick(&trigger, &other, &reg, t + COALESCE * 2);
        assert!(!e.reported.contains_key(&old));
    }
}
