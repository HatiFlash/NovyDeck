//! Déclencheurs d'état : évaluation sérialisée par touche, sans lecture réseau ni état persistant.
use crate::{
    conditions::Condition,
    desktop::Trigger,
    model::{Key, Step},
    plugin_states::{ConditionHoldTracker, PluginStateRegistry, StateKey, TriState},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    time::{Duration, Instant},
};

const COALESCE: Duration = Duration::from_millis(200);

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

/// Only an unambiguous top-level Si… sinon may drive a protected automatic action.
fn rule(key: &Key) -> Option<(&Condition, &[Step], &[Step])> {
    match key.steps.as_slice() {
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
    auto_on: bool,
}

/// No trigger event is emitted for a manual key press or for an OLED state change.
#[derive(Default)]
pub struct Evaluator {
    slots: HashMap<(String, String, usize), Slot>,
}

impl Evaluator {
    pub fn clear(&mut self) {
        self.slots.clear();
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
            return None;
        }
        let (condition, then_steps, else_steps) = rule(key)?;
        if then_steps.is_empty() || else_steps.is_empty() {
            return None;
        }
        let mut deps = HashSet::new();
        dependencies(condition, &mut deps);
        if deps.is_empty() || deps.len() > 128 {
            return None;
        }
        let slot = self
            .slots
            .entry((trigger.profile.clone(), trigger.page.clone(), trigger.key))
            .or_default();
        if slot.dependencies != deps {
            *slot = Slot {
                dependencies: deps,
                pending: Some(now),
                ..Default::default()
            };
        }
        let mut changed = false;
        for dep in &slot.dependencies {
            let current = registry
                .get_fresh_entry(&dep.plugin, &dep.key, &dep.instance, now)
                .map(|entry| (entry.changed_at, entry.received_at + entry.freshness_ttl));
            // Heartbeats extend freshness, but do not reset the coalescing timer.
            let quality = current.map(|(at, _)| at);
            let previous = slot.seen.insert(dep.clone(), current);
            if previous.flatten().map(|(at, _)| at) != quality
                || previous.flatten().is_some() != current.is_some()
            {
                changed = true;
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
        match decision {
            TriState::True if slot.decision != Some(true) => {
                slot.decision = Some(true);
                slot.auto_on = true;
                Some(true)
            }
            TriState::False if slot.decision != Some(false) => {
                slot.decision = Some(false);
                let was_on = slot.auto_on;
                slot.auto_on = false;
                was_on.then_some(false)
            }
            TriState::Unknown if slot.auto_on => {
                slot.decision = None;
                slot.auto_on = false;
                Some(false)
            }
            TriState::Unknown => {
                slot.decision = None;
                None
            }
            _ => None,
        }
    }

    pub fn branch(key: &Key, on: bool) -> Option<Key> {
        let (_, then_steps, else_steps) = rule(key)?;
        let mut action = key.clone();
        action.steps = if on { then_steps } else { else_steps }.to_vec();
        if action.steps.is_empty() {
            return None;
        }
        action.plugin = None;
        Some(action)
    }
}

#[cfg(test)]
mod tests {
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
            Some(false)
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
}
