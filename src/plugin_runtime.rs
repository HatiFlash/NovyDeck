//! Cycle de vie des actions Stream Deck visibles (aucun I/O dans le verrou App).
use crate::{
    conditions::Condition,
    model::{Config, Step},
    plugin_host::Host,
    plugin_states::PluginStateRegistry,
    plugins::Plugin,
};
use std::sync::{Arc, Mutex};

// Dépendances de toutes les pages du profil actif : les conditions inactives à l'écran
// doivent quand même garder leur capteur disponible.
type StateSubscriptions = HashMap<(String, String), HashSet<String>>;
fn condition_states(condition: &Condition, out: &mut StateSubscriptions) {
    match condition {
        Condition::PluginState {
            plugin,
            key,
            instance,
            ..
        } => {
            out.entry((plugin.clone(), key.clone()))
                .or_default()
                .insert(instance.clone());
        }
        Condition::Not { condition } => condition_states(condition, out),
        Condition::All { conditions } | Condition::Any { conditions } => {
            for condition in conditions {
                condition_states(condition, out);
            }
        }
        _ => {}
    }
}
fn step_states(steps: &[Step], out: &mut StateSubscriptions) {
    for step in steps {
        match step {
            Step::WaitUntil { condition, .. } => condition_states(condition, out),
            Step::IfCondition {
                condition,
                then_steps,
                else_steps,
            } => {
                condition_states(condition, out);
                step_states(then_steps, out);
                step_states(else_steps, out);
            }
            Step::IfWindow {
                then_steps,
                else_steps,
                ..
            }
            | Step::IfVariable {
                then_steps,
                else_steps,
                ..
            } => {
                step_states(then_steps, out);
                step_states(else_steps, out);
            }
            Step::Repeat { steps, .. } => step_states(steps, out),
            Step::Toggle { a, b } => {
                step_states(a, out);
                step_states(b, out);
            }
            _ => {}
        }
    }
}
/// Arrêt différé : 30 s sans visibilité, jamais tant qu'une condition cite le plugin.
fn idle_evictable(id: &str, elapsed: Duration, subscriptions: &StateSubscriptions) -> bool {
    elapsed >= Duration::from_secs(30) && !subscriptions.keys().any(|(plugin, _)| plugin == id)
}
/// Arme la minuterie d'arrêt différé de tout hôte devenu non référencé, et la retire pour les
/// hôtes encore référencés (abonnement de condition ou touche visible).
fn refresh_idle<'a>(
    hosts: impl Iterator<Item = &'a String>,
    referenced: impl Fn(&str) -> bool,
    idle: &mut HashMap<String, Instant>,
) {
    for plugin in hosts {
        if referenced(plugin) {
            idle.remove(plugin);
        } else {
            idle.entry(plugin.clone()).or_insert_with(Instant::now);
        }
    }
}
/// Plugins requis par les conditions du profil actif (toutes pages, chemins manuel, automatique
/// et long). Un profil inactif ne démarre rien.
fn config_states(config: &Config) -> StateSubscriptions {
    let mut out = StateSubscriptions::new();
    for profile in config.profiles.get(config.active) {
        for key in profile
            .keys
            .iter()
            .chain(profile.pages.iter().flat_map(|p| &p.keys))
        {
            if let Some(display) = &key.state_display {
                condition_states(&display.condition, &mut out);
            }
            step_states(&key.steps, &mut out);
            if let Some(automatic_steps) = &key.automatic_steps {
                step_states(automatic_steps, &mut out);
            }
            step_states(&key.long_steps, &mut out);
        }
    }
    out
}
fn sync_state_subscriptions(
    states: &Arc<Mutex<PluginStateRegistry>>,
    subscriptions: &StateSubscriptions,
    hosts: &HashMap<String, Host>,
) {
    let mut registry = states.lock().unwrap();
    for ((plugin, key), instances) in subscriptions {
        if let Some(event) = registry.set_subscriptions(plugin, key, instances.iter().cloned()) {
            if let Some(host) = hosts.get(plugin) {
                let _ = host.send(event);
            }
        }
    }
}
#[path = "plugin_folder.rs"]
mod plugin_folder;
pub use plugin_folder::{Folder, FolderPage, FolderSlot};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    collections::{HashMap, HashSet},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);
pub fn set_shutting_down(value: bool) {
    SHUTTING_DOWN.store(value, Ordering::SeqCst);
}
pub fn shutting_down() -> bool {
    if SHUTTING_DOWN.load(Ordering::SeqCst) {
        return true;
    }
    #[cfg(windows)]
    unsafe {
        if windows_sys::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
            windows_sys::Win32::UI::WindowsAndMessaging::SM_SHUTTINGDOWN,
        ) != 0
        {
            return true;
        }
    }
    false
}
/// Only forward well-formed brightness feedback; other feedback remains unsupported.
fn feedback_brightness(payload: &Value) -> Option<u8> {
    if !matches!(payload["state"].as_str(), Some("on" | "off")) {
        return None;
    }
    payload["brightness"]
        .as_u64()
        .filter(|&brightness| brightness <= 100)
        .map(|brightness| brightness as u8)
}

/// Parse a well-formed brightness feedback payload:
/// - `Some(Some(0..=100))` for `state: "on" | "off"` with an integer brightness in `0..=100`
/// - `Some(None)` for `state: "unknown" | "unavailable"` with `brightness: null` (clears live level)
/// - `None` for any unsupported or malformed payload
pub(crate) fn feedback_brightness_update(payload: &Value) -> Option<Option<u8>> {
    if let Some(brightness) = feedback_brightness(payload) {
        return Some(Some(brightness));
    }
    if matches!(payload["state"].as_str(), Some("unknown" | "unavailable"))
        && payload.get("brightness").is_some_and(Value::is_null)
    {
        return Some(None);
    }
    None
}

#[cfg(test)]
mod brightness_feedback_tests {
    use super::*;

    #[test]
    fn accepts_integer_brightness_boundaries_and_valid_states() {
        assert_eq!(
            feedback_brightness(&json!({"brightness": 0, "state": "off"})),
            Some(0)
        );
        assert_eq!(
            feedback_brightness(&json!({"brightness": 100, "state": "on"})),
            Some(100)
        );
    }

    #[test]
    fn ignores_out_of_bounds_and_non_numeric_feedback() {
        for brightness in [json!(-1), json!(101), json!(null), json!(42.5), json!("80")] {
            assert_eq!(
                feedback_brightness(&json!({"brightness": brightness, "state": "on"})),
                None
            );
        }
        assert_eq!(
            feedback_brightness(&json!({"brightness": 80, "state": "unknown"})),
            None
        );
    }

    #[test]
    fn accepts_unavailable_null_reset_and_off_zero_update() {
        assert_eq!(
            feedback_brightness_update(&json!({"brightness": null, "state": "unavailable"})),
            Some(None)
        );
        assert_eq!(
            feedback_brightness_update(&json!({"brightness": null, "state": "unknown"})),
            Some(None)
        );
        assert_eq!(
            feedback_brightness_update(&json!({"brightness": 0, "state": "off"})),
            Some(Some(0))
        );
        for invalid in [
            json!({"brightness": null, "state": "on"}),
            json!({"brightness": null, "state": "off"}),
            json!({"brightness": 80, "state": "unavailable"}),
            json!({"brightness": 80, "state": "unknown"}),
            json!({"state": "unavailable"}),
            json!({"brightness": 101, "state": "on"}),
        ] {
            assert_eq!(feedback_brightness_update(&invalid), None);
        }
    }
}

fn restart_delay(attempts: usize) -> Duration {
    Duration::from_secs(5 * (1u64 << attempts.saturating_sub(1).min(3)))
}
fn may_restart(shutdown: bool, attempts: usize) -> bool {
    !shutdown && attempts < 3
}

/// Identité SDK d'un appareil physique, ou de l'appareil virtuel d'essai.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub columns: usize,
    pub rows: usize,
    pub kind: u8,
}
/// `deviceInfo.type` du SDK Stream Deck : la forme de deck la plus proche.
fn sdk_type(model: &crate::devices::DeviceModel) -> u8 {
    use crate::devices::Layout;
    match model.layout {
        Layout::ElgatoPedal => 5,
        Layout::ElgatoPlus => 7,
        Layout::ElgatoNeo => 9,
        Layout::ElgatoStudio => 10,
        _ => match model.keys {
            6 => 1,
            32 => 2,
            _ => 0,
        },
    }
}
impl Device {
    pub fn virtual_device() -> Self {
        let model = &crate::devices::MODELS[0];
        Self {
            id: "deckforge-virtual".into(),
            name: format!("{} (virtuel)", model.name),
            columns: model.cols as usize,
            rows: model.rows as usize,
            kind: 0,
        }
    }
    pub fn from_grid(name: String, columns: usize, rows: usize) -> Self {
        let kind = crate::devices::MODELS
            .iter()
            .find(|m| m.name == name && m.cols as usize == columns && m.rows as usize == rows)
            .map_or(0, |m| sdk_type(m));
        Self {
            id: format!("deckforge-{}x{}", columns, rows),
            name,
            columns,
            rows,
            kind,
        }
    }
    pub fn info(&self) -> Value {
        json!({"id":self.id,"name":self.name,"size":{"columns":self.columns,"rows":self.rows},"type":self.kind})
    }
    fn event(&self, name: &str) -> Value {
        json!({"event":name,"device":self.id,"deviceInfo":{"name":self.name,"size":{"columns":self.columns,"rows":self.rows},"type":self.kind}})
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Visible {
    pub context: String,
    pub plugin: String,
    pub action: String,
    pub index: usize,
    pub settings: Value,
    pub state: u8,
}
/// Dernier visuel envoyé par le plugin pour chaque touche : la fenêtre de réglages montre la
/// touche telle qu'elle est, dès son ouverture puis en direct.
#[derive(Default)]
struct Looks {
    seen: HashMap<String, Look>,
}
#[derive(Default)]
struct Look {
    image: Option<String>,
    title: String,
    fresh: bool,
    sent: Option<Instant>,
}
impl Looks {
    const MAX_IMAGE: usize = 512 * 1024;
    /// Une touche animée change sans arrêt : dix images par seconde suffisent à l'aperçu.
    const PACE: Duration = Duration::from_millis(100);
    fn note(&mut self, v: &Visible, message: &Value) {
        let payload = &message["payload"];
        if payload["state"]
            .as_u64()
            .is_some_and(|s| s != v.state as u64)
        {
            return;
        }
        let look = self.seen.entry(v.context.clone()).or_default();
        if message["event"] == "setImage" {
            // Sans image (ou trop lourde), la page montre l'icône de l'action.
            look.image = payload["image"]
                .as_str()
                .filter(|i| i.starts_with("data:image/") && i.len() <= Self::MAX_IMAGE)
                .map(str::to_owned);
        } else {
            look.title = payload["title"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(120)
                .collect();
        }
        look.fresh = true;
    }
    /// Une fenêtre vient de s'ouvrir : lui montrer la touche telle qu'elle est.
    fn touch(&mut self, context: &str) {
        if let Some(look) = self.seen.get_mut(context) {
            look.fresh = true;
        }
    }
    fn keep(&mut self, current: &HashMap<String, Visible>) {
        self.seen.retain(|context, _| current.contains_key(context));
    }
    fn due(&mut self, now: Instant) -> Vec<(String, Value)> {
        self.seen
            .iter_mut()
            .filter(|(_, look)| {
                look.fresh
                    && look
                        .sent
                        .is_none_or(|t| now.saturating_duration_since(t) >= Self::PACE)
            })
            .map(|(context, look)| {
                look.fresh = false;
                look.sent = Some(now);
                (
                    context.clone(),
                    json!({"image":look.image,"title":look.title}),
                )
            })
            .collect()
    }
}
pub fn visible(config: &Config) -> HashMap<String, Visible> {
    config
        .keys()
        .iter()
        .enumerate()
        .filter_map(|(index, key)| {
            let binding = key.plugin.as_ref()?;
            let context = format!("deckforge-{}-{}-{}", config.active, config.page, index);
            Some((
                context.clone(),
                Visible {
                    context,
                    plugin: binding.plugin.clone(),
                    action: binding.action.clone(),
                    index,
                    settings: binding.settings.clone(),
                    state: binding.state,
                },
            ))
        })
        .collect()
}
fn same_instance(a: &Visible, b: &Visible) -> bool {
    a.context == b.context && a.plugin == b.plugin && a.action == b.action && a.index == b.index
}
/// `configured` records binding defaults, never plugin reports. A report survives a
/// redundant config sync only for the same action/settings/default; a changed binding resets it.
fn reconcile_state(
    next: &mut Visible,
    old: Option<&Visible>,
    configured: &mut HashMap<String, Visible>,
) {
    let previous = configured.get(&next.context);
    let keep = old.zip(previous).is_some_and(|(old, previous)| {
        same_instance(old, next)
            && old.settings == next.settings
            && previous.settings == next.settings
            && previous.state == next.state
    });
    if keep {
        next.state = old.unwrap().state;
    }
    configured.insert(
        next.context.clone(),
        Visible {
            state: if keep {
                previous.unwrap().state
            } else {
                next.state
            },
            ..next.clone()
        },
    );
}
fn state_owner<'a>(
    current: &'a HashMap<String, Visible>,
    plugin: &str,
    value: &Value,
) -> Option<&'a Visible> {
    current.get(value["context"].as_str()?).filter(|v| {
        v.plugin == plugin
            && value
                .get("action")
                .is_none_or(|action| action.as_str() == Some(&v.action))
    })
}
pub fn diff(
    old: &HashMap<String, Visible>,
    new: &HashMap<String, Visible>,
) -> (Vec<Visible>, Vec<Visible>) {
    let gone = old
        .iter()
        .filter(|(id, v)| !new.get(*id).is_some_and(|next| same_instance(v, next)))
        .map(|(_, v)| v.clone())
        .collect();
    let added = new
        .iter()
        .filter(|(id, v)| !old.get(*id).is_some_and(|before| same_instance(before, v)))
        .map(|(_, v)| v.clone())
        .collect();
    (gone, added)
}
pub(crate) fn event(name: &str, v: &Visible, device: &Device) -> Value {
    let mut payload = json!({"settings":v.settings,"coordinates":{"column":v.index%device.columns,"row":v.index/device.columns},"state":v.state,"isInMultiAction":false,"resources":{}});
    if matches!(
        name,
        "willAppear" | "willDisappear" | "didReceiveSettings" | "keyDown" | "keyUp"
    ) {
        payload["controller"] = json!("Keypad");
    }
    json!({"event":name,"action":v.action,"context":v.context,"device":device.id,"payload":payload})
}
pub(crate) fn key_direction_events(
    v: &Visible,
    device: &Device,
    down: bool,
    up: bool,
) -> Vec<Value> {
    let mut overridden = v.clone();
    if !overridden.settings.is_object() {
        overridden.settings = json!({});
    }
    overridden.settings["direction"] = json!(if up { "up" } else { "down" });
    let mut messages = Vec::with_capacity(if down { 2 } else { 1 });
    if down {
        messages.push(event("didReceiveSettings", &overridden, device));
    }
    messages.push(event(
        if down { "keyDown" } else { "keyUp" },
        &overridden,
        device,
    ));
    messages
}
pub(crate) fn title_event(v: &Visible, device: &Device, title: &str) -> Value {
    json!({"event":"titleParametersDidChange","action":v.action,"context":v.context,"device":device.id,
        "payload":{"controller":"Keypad","settings":v.settings,"resources":{},"title":title,"titleParameters":{"fontFamily":"","fontSize":14,"fontStyle":"Regular","fontUnderline":false,"showTitle":true,"titleAlignment":"middle","titleColor":"#ffffff"},"state":v.state,"coordinates":{"column":v.index%device.columns,"row":v.index/device.columns}}})
}
fn settings_notifications(
    old: &HashMap<String, Visible>,
    new: &HashMap<String, Visible>,
    inspectors: &HashMap<String, Visible>,
    device: &Device,
    origin: Option<(&str, bool)>,
) -> Vec<(String, Value)> {
    let mut result = Vec::new();
    for (context, v) in new {
        if !old
            .get(context)
            .is_some_and(|previous| same_instance(previous, v) && previous.settings != v.settings)
        {
            continue;
        }
        let source = origin
            .filter(|(id, _)| *id == context)
            .map(|(_, from_pi)| from_pi);
        if source != Some(false) {
            result.push((v.plugin.clone(), event("didReceiveSettings", v, device)));
        }
        if source != Some(true) {
            for (id, inspector) in inspectors {
                if same_instance(v, inspector) {
                    let mut message = event("didReceiveSettings", v, device);
                    message["__pi"] = json!(id);
                    result.push((v.plugin.clone(), message));
                }
            }
        }
    }
    result
}
/// ApplicationsToMonitor : compare les exécutables surveillés aux processus en cours (noms
/// insensibles à la casse) et produit applicationDidLaunch/Terminate, comme Stream Deck.
pub(crate) fn application_events(
    watch: &[String],
    running: &[String],
    before: &std::collections::BTreeSet<String>,
) -> (std::collections::BTreeSet<String>, Vec<Value>) {
    let now = watch
        .iter()
        .filter(|w| running.iter().any(|r| r.eq_ignore_ascii_case(w)))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    let mut events = Vec::new();
    for app in now.difference(before) {
        events.push(json!({"event":"applicationDidLaunch","payload":{"application":app}}));
    }
    for app in before.difference(&now) {
        events.push(json!({"event":"applicationDidTerminate","payload":{"application":app}}));
    }
    (now, events)
}
pub(crate) const PLUGIN_INSPECTOR_PREFIX: &str = "novydeck-inspector-plugin-";

pub(crate) fn plugin_has_inspector(plugin: &Plugin) -> bool {
    plugin.inspector.is_some() || plugin.actions.iter().any(|a| a.inspector.is_some())
}

enum Request {
    Sync(
        HashMap<String, Visible>,
        HashMap<String, (String, String, Value)>,
        Option<(String, bool)>,
    ),
    Subscriptions(StateSubscriptions),
    Virtual(Visible),
    VirtualAck(Visible, Sender<Result<Vec<String>, String>>),
    VirtualSettings(String, Value),
    OpenVirtualInspector(Visible),
    CloseVirtualInspector(String),
    OpenPluginInspector(String),
    #[cfg(test)]
    SimulateInspectors(Sender<()>),
    #[cfg(test)]
    TestSessions(Sender<Vec<(String, String, u16)>>),
    Device(Device),
    Key(String, bool),
    KeyDirection(String, bool, bool),
    Title(String, String),
    Send(String, Value),
    StateOptions(String, String, Value),
    SelectFolder(String, u64, usize, String),
    CloseFolder(String, u64),
    Open(String),
    Catalog(Vec<Plugin>),
    Pause(
        String,
        Sender<Result<(), String>>,
        std::sync::Arc<std::sync::atomic::AtomicBool>,
    ),
    Resume(String, Sender<Result<(), String>>),
    Stop,
}
static VIRTUAL_SENDER: std::sync::OnceLock<std::sync::Mutex<Option<Sender<Request>>>> =
    std::sync::OnceLock::new();
fn virtual_sender() -> &'static std::sync::Mutex<Option<Sender<Request>>> {
    VIRTUAL_SENDER.get_or_init(|| std::sync::Mutex::new(None))
}
/// Le moteur tourne sur un autre thread ; aucune exécution du plugin dans ce thread.
pub fn press_virtual(v: Visible) -> Result<(), String> {
    let tx = virtual_sender()
        .lock()
        .map_err(|e| e.to_string())?
        .clone()
        .ok_or("Hôte de plugins indisponible")?;
    tx.send(Request::Virtual(v))
        .map_err(|_| "Hôte de plugins arrêté".into())
}
/// Phase B may call this from the engine; only a correlated plugin ACK proves completion.
/// The result contains screen identifiers still owned by the automation, never all hidden screens.
pub fn press_virtual_ack(v: Visible) -> Result<Vec<String>, String> {
    press_virtual_ack_cancel(v, &std::sync::atomic::AtomicBool::new(false))
}
/// Only engine workers may wait here; cancellation does not block the UI thread.
pub fn press_virtual_ack_cancel(
    v: Visible,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Vec<String>, String> {
    if cancel.load(Ordering::SeqCst) {
        return Err("Action de plugin annulée".into());
    }
    let tx = virtual_sender()
        .lock()
        .map_err(|_| "Hôte de plugins indisponible")?
        .clone()
        .ok_or("Hôte de plugins indisponible")?;
    let (answer, wait) = mpsc::channel();
    tx.send(Request::VirtualAck(v, answer))
        .map_err(|_| "Hôte de plugins arrêté")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err("Action de plugin annulée".into());
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("ACK plugin absent ou hôte arrêté".into());
        }
        match wait.recv_timeout(remaining.min(Duration::from_millis(50))) {
            Ok(result) => return result,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err("Hôte de plugins arrêté".into());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

static ACTION_REQUEST_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
const ACTION_ACK_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_PENDING_ACTIONS_PER_PLUGIN: usize = 32;

struct PendingAction {
    visible: Visible,
    sender: Sender<Result<Vec<String>, String>>,
    deadline: Instant,
    session: Option<u64>,
    sent: bool,
}

fn fail_actions(pending: &mut HashMap<String, PendingAction>, plugin: &str, reason: &str) {
    pending.retain(|_, action| {
        if action.visible.plugin == plugin {
            let _ = action.sender.send(Err(reason.into()));
            false
        } else {
            true
        }
    });
}

fn action_ack_result(value: &Value) -> Result<Vec<String>, String> {
    let payload = &value["payload"];
    let screens = payload["ownedScreens"]
        .as_array()
        .filter(|items| items.len() <= 32)
        .and_then(|items| {
            items
                .iter()
                .map(|item| {
                    item.as_str()
                        .filter(|s| !s.is_empty() && s.len() <= 128)
                        .map(str::to_owned)
                })
                .collect::<Option<Vec<_>>>()
        })
        .ok_or_else(|| "ACK plugin invalide".to_owned())?;
    if payload["ok"] == true {
        Ok(screens)
    } else if payload["ok"] == false {
        // Never forward untrusted plugin text to UI or logs.
        Err("Action refusée par le plugin".into())
    } else {
        Err("ACK plugin invalide".into())
    }
}

/// Keep the physical identity unchanged for saved profiles and existing plugin state.
/// Automatic ON/OFF use independent identities, including for repeated executions.
pub fn automatic_identity(key: &str, on: bool) -> String {
    format!("{key}\0auto\0{}", if on { "on" } else { "off" })
}

pub fn virtual_context(key: &str, path: &[usize]) -> String {
    let hex = key
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    format!(
        "novydeck-block-{hex}-{}",
        path.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(".")
    )
}
fn sync_virtual_bindings(
    next: &mut HashMap<String, Visible>,
    current: &HashMap<String, Visible>,
    configured: &HashMap<String, Visible>,
    bindings: HashMap<String, (String, String, Value)>,
) {
    for (context, (plugin, action, settings)) in bindings {
        let mut v = current
            .get(&context)
            .filter(|v| v.plugin == plugin && v.action == action)
            .cloned()
            .unwrap_or_else(|| Visible {
                context: context.clone(),
                plugin,
                action,
                index: 0,
                settings: Value::Null,
                state: 0,
            });
        v.settings = settings;
        v.state = configured.get(&context).map_or(v.state, |c| c.state);
        next.insert(context, v);
    }
}
fn virtual_bindings(config: &Config) -> HashMap<String, (String, String, Value)> {
    fn walk(
        steps: &[crate::model::Step],
        key: &str,
        path: &[usize],
        out: &mut HashMap<String, (String, String, Value)>,
    ) {
        use crate::model::Step;
        for (index, step) in steps.iter().enumerate() {
            if step.is_disabled() {
                continue;
            }
            let mut p = path.to_vec();
            p.push(index);
            match step {
                Step::PluginAction {
                    plugin,
                    action,
                    settings,
                    ..
                } => {
                    out.insert(
                        virtual_context(key, &p),
                        (plugin.clone(), action.clone(), settings.clone()),
                    );
                }
                Step::Repeat { steps, .. } => {
                    p.push(0);
                    walk(steps, key, &p, out);
                }
                Step::Toggle { a, b } => {
                    let mut branch = p.clone();
                    branch.push(0);
                    walk(a, key, &branch, out);
                    p.push(1);
                    walk(b, key, &p, out);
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
                    let mut branch = p.clone();
                    branch.push(0);
                    walk(then_steps, key, &branch, out);
                    p.push(1);
                    walk(else_steps, key, &p, out);
                }
                _ => {}
            }
        }
    }
    let mut out = HashMap::new();
    let profile = &config.profiles[config.active];
    for (index, key) in config.keys().iter().enumerate() {
        let identity = crate::engine::identity(&profile.name, &config.page, index);
        walk(&key.steps, &identity, &[], &mut out);
        // Pre-register both automatic branches under their execution identities.
        // This keeps settings and contexts stable across profile syncs and edits;
        // the physical/legacy context remains untouched for existing profiles.
        for on in [true, false] {
            if let Some(branch) = crate::plugin_state_triggers::Evaluator::branch(key, on) {
                walk(
                    &branch.steps,
                    &automatic_identity(&identity, on),
                    &[],
                    &mut out,
                );
            }
        }
    }
    out
}
pub fn virtual_step_path(config: &Config, context: &str) -> Option<(usize, Vec<usize>)> {
    fn walk(
        steps: &[crate::model::Step],
        key: &str,
        parent: &[usize],
        context: &str,
    ) -> Option<Vec<usize>> {
        use crate::model::Step;
        for (i, step) in steps.iter().enumerate() {
            if step.is_disabled() {
                continue;
            }
            let mut path = parent.to_vec();
            path.push(i);
            if matches!(step, Step::PluginAction { .. }) && virtual_context(key, &path) == context {
                return Some(path);
            }
            let branches: Vec<&[Step]> = match step {
                Step::Repeat { steps, .. } => vec![steps],
                Step::Toggle { a, b } => vec![a, b],
                Step::IfWindow {
                    then_steps,
                    else_steps,
                    ..
                }
                | Step::IfVariable {
                    then_steps,
                    else_steps,
                    ..
                }
                | Step::IfCondition {
                    then_steps,
                    else_steps,
                    ..
                } => vec![then_steps, else_steps],
                _ => vec![],
            };
            for (branch, steps) in branches.into_iter().enumerate() {
                let mut nested = path.clone();
                nested.push(branch);
                if let Some(p) = walk(steps, key, &nested, context) {
                    return Some(p);
                }
            }
        }
        None
    }
    for (index, key) in config.keys().iter().enumerate() {
        let identity =
            crate::engine::identity(&config.profiles[config.active].name, &config.page, index);
        if let Some(path) = walk(&key.steps, &identity, &[], context) {
            return Some((index, path));
        }
    }
    None
}
pub enum Reply {
    Message(String, Value),
    Error(String, String),
    PluginOptionsRefresh(String),
}
/// Handle clonable pour l'opération disque sur un thread de travail. Ne garde pas le gestionnaire UI verrouillé.
#[derive(Clone)]
pub struct PluginControl {
    tx: Sender<Request>,
}
impl PluginControl {
    fn command(&self, id: &str, pause: bool) -> Result<(), String> {
        if id.is_empty() {
            return Err("UUID vide".into());
        }
        let (tx, rx) = mpsc::channel();
        let cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.tx
            .send(if pause {
                Request::Pause(id.into(), tx, cancelled.clone())
            } else {
                Request::Resume(id.into(), tx)
            })
            .map_err(|_| "Runtime arrêté".to_string())?;
        match rx.recv_timeout(Duration::from_secs(10)) {
            Ok(result) => result,
            Err(_) => {
                if pause {
                    cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
                    // A pause completing at the timeout boundary must be undone as well.
                    let (ack, _rx) = mpsc::channel();
                    let _ = self.tx.send(Request::Resume(id.into(), ack));
                }
                Err("Acquittement runtime absent : ne pas modifier le disque".into())
            }
        }
    }
    /// Succès = processus ciblé et inspecteurs terminés ; échec/timeout = AUCUNE mutation disque permise.
    pub fn pause_plugin(&self, id: &str) -> Result<(), String> {
        self.command(id, true)
    }
    /// À appeler après set_catalog (ou rollback), pour reprendre uniquement ce plugin.
    pub fn resume_plugin(&self, id: &str) -> Result<(), String> {
        self.command(id, false)
    }
}
/// Page déjà envoyée au runtime. Comparer les touches ne coûte presque rien ; reconstruire puis
/// renvoyer leurs contextes à chaque tick de 50 ms occupait 3 % d'un cœur sans rien changer.
struct SyncedPage {
    active: usize,
    profile: String,
    page: String,
    keys: Vec<crate::model::Key>,
    at: Instant,
}
impl SyncedPage {
    /// Un contexte déclenché sur une autre page n'est retiré que par une synchronisation.
    const REFRESH: Duration = Duration::from_secs(5);

    fn new(config: &Config) -> Self {
        Self {
            active: config.active,
            profile: config.profiles[config.active].name.clone(),
            page: config.page.clone(),
            keys: config.keys().to_vec(),
            at: Instant::now(),
        }
    }
    fn is_current(&self, config: &Config) -> bool {
        self.at.elapsed() < Self::REFRESH
            && self.active == config.active
            && self.page == config.page
            && self.profile == config.profiles[config.active].name
            && crate::model::keys_same(&self.keys, config.keys())
    }
}
pub struct Manager {
    tx: Sender<Request>,
    synced: Option<SyncedPage>,
    pub rx: Receiver<Reply>,
    folder: std::sync::Arc<std::sync::Mutex<Option<Folder>>>,
    visible: HashMap<String, Visible>,
    /// Abonnements issus de la configuration éditée (indépendants de l'application au périphérique).
    conditions_external: bool,
    conditions_sent: StateSubscriptions,
    titles: HashMap<String, String>,
    pub catalog: Vec<Plugin>,
    inventory: std::sync::Arc<Vec<Plugin>>,
    states: Arc<Mutex<PluginStateRegistry>>,
}
impl Manager {
    #[cfg(test)]
    pub fn new(plugins: Vec<Plugin>) -> Self {
        Self::new_with_config(plugins, None)
    }
    /// Catalogue et touches visibles sans démarrer aucun plugin, pour les captures.
    #[cfg(test)]
    pub fn still(plugins: Vec<Plugin>, config: &Config) -> Self {
        let mut manager = Self::new(Vec::new());
        manager.tx = mpsc::channel().0;
        manager.rx = mpsc::channel().1;
        manager.catalog = plugins.clone();
        manager.inventory = std::sync::Arc::new(plugins);
        manager.visible = visible(config);
        manager
    }
    pub fn new_with_config(plugins: Vec<Plugin>, config_path: Option<std::path::PathBuf>) -> Self {
        let (tx, requests) = mpsc::channel();
        let (reply, rx) = mpsc::channel();
        let catalog = plugins.clone();
        let inventory = std::sync::Arc::new(plugins.clone());
        let folder = std::sync::Arc::new(std::sync::Mutex::new(None));
        let worker_folder = folder.clone();
        let mut registry = PluginStateRegistry::new();
        for plugin in &plugins {
            registry.register_plugin(plugin);
        }
        let states = Arc::new(Mutex::new(registry));
        let worker_states = states.clone();
        thread::spawn(move || {
            run(
                plugins,
                requests,
                reply,
                config_path,
                worker_folder,
                worker_states,
            )
        });
        if let Ok(mut sender) = virtual_sender().lock() {
            *sender = Some(tx.clone());
        }
        Self {
            tx,
            synced: None,
            rx,
            folder,
            visible: HashMap::new(),
            conditions_external: false,
            conditions_sent: StateSubscriptions::new(),
            titles: HashMap::new(),
            catalog,
            inventory,
            states,
        }
    }
    /// Registre partagé pour l'évaluateur ; ne pas tenir le verrou pendant une opération hôte.
    pub fn state_registry(&self) -> Arc<Mutex<PluginStateRegistry>> {
        self.states.clone()
    }
    /// Snapshot sans I/O ; `None` signifie verrou momentanément occupé.
    pub fn try_folder(&self) -> Option<Option<Folder>> {
        Some(self.folder.try_lock().ok()?.clone())
    }
    pub fn folder(&self) -> Option<Folder> {
        self.folder.lock().ok()?.clone()
    }
    /// Demande de sélection : l'acteur runtime revalide l'instance et la connexion.
    pub fn select_folder(&self, folder_id: &str, generation: u64, index: usize, item_id: &str) {
        let _ = self.tx.send(Request::SelectFolder(
            folder_id.into(),
            generation,
            index,
            item_id.into(),
        ));
    }
    /// Fermeture explicitement utilisable par la future UI (retour, profil, page).
    pub fn close_folder(&self, folder_id: &str, generation: u64) {
        let _ = self
            .tx
            .send(Request::CloseFolder(folder_id.into(), generation));
    }
    pub fn control(&self) -> PluginControl {
        PluginControl {
            tx: self.tx.clone(),
        }
    }
    pub fn pause_plugin(&self, id: &str) -> Result<(), String> {
        self.control().pause_plugin(id)
    }
    pub fn resume_plugin(&self, id: &str) -> Result<(), String> {
        self.control().resume_plugin(id)
    }
    pub fn device(&self, device: Device) {
        let _ = self.tx.send(Request::Device(device));
    }
    /// Plugins importés pendant l'exécution : visibles sans redémarrer NovyDeck.
    /// Inventaire partagé : même `Arc` d'une image à l'autre, remplacé uniquement par `set_catalog`
    /// (installation, mise à jour, désinstallation). L'Atelier ne rescanne ni ne clone la liste.
    pub fn inventory(&self) -> std::sync::Arc<Vec<Plugin>> {
        self.inventory.clone()
    }
    pub fn set_catalog(&mut self, plugins: Vec<Plugin>) {
        self.catalog = plugins.clone();
        self.inventory = std::sync::Arc::new(plugins.clone());
        let _ = self.tx.send(Request::Catalog(plugins));
    }
    pub fn sync(&mut self, config: &Config) {
        self.sync_with_origin(config, None);
    }
    /// Forces a Sync even when the visible set is unchanged: automatic contexts
    /// (`\0auto\0on/off`) live only in the runtime's `current`; a Sync classifies them as gone
    /// and sends willDisappear. The `idle` logic is intentionally untouched: a plugin stays
    /// started while a condition depends on it (subscriptions), not because of these contexts.
    pub fn force_sync(&mut self, config: &Config) {
        let next = visible(config);
        let bindings = virtual_bindings(config);
        self.visible = next.clone();
        let _ = self.tx.send(Request::Sync(next, bindings, None));
    }
    pub fn sync_settings(&mut self, config: &Config, context: &str, from_pi: bool) {
        self.sync_with_origin(config, Some((context.to_owned(), from_pi)));
    }
    /// Les conditions du profil actif maintiennent leurs plugins même sans périphérique appliqué :
    /// l'UI fournit la configuration éditée, `sync` n'écrase plus les abonnements.
    pub fn sync_conditions(&mut self, config: &Config) {
        self.conditions_external = true;
        let next = config_states(config);
        if next != self.conditions_sent {
            self.conditions_sent = next.clone();
            let _ = self.tx.send(Request::Subscriptions(next));
        }
    }
    fn sync_with_origin(&mut self, config: &Config, origin: Option<(String, bool)>) {
        if !self.conditions_external {
            let _ = self.tx.send(Request::Subscriptions(config_states(config)));
        }
        if origin.is_none() && self.synced.as_ref().is_some_and(|s| s.is_current(config)) {
            return;
        }
        let next = visible(config);
        let bindings = virtual_bindings(config);
        self.synced = Some(SyncedPage::new(config));
        if next != self.visible || !bindings.is_empty() {
            self.visible = next.clone();
            let _ = self.tx.send(Request::Sync(next.clone(), bindings, origin));
        }
        let titles = next
            .iter()
            .map(|(id, v)| (id.clone(), config.keys()[v.index].label.clone()))
            .collect::<HashMap<_, _>>();
        for (id, title) in &titles {
            if self.titles.get(id) != Some(title) {
                let _ = self.tx.send(Request::Title(id.clone(), title.clone()));
            }
        }
        self.titles = titles;
    }
    pub fn key(&self, index: usize, down: bool) {
        if let Some(v) = self.visible.values().find(|v| v.index == index) {
            let _ = self.tx.send(Request::Key(v.context.clone(), down));
        }
    }
    pub fn key_direction(&self, index: usize, down: bool, up: bool) {
        if let Some(v) = self.visible.values().find(|v| v.index == index) {
            let _ = self
                .tx
                .send(Request::KeyDirection(v.context.clone(), down, up));
        }
    }
    pub fn inspector_path(&self, index: usize) -> Option<String> {
        let v = self.visible.values().find(|v| v.index == index)?;
        let p = self.catalog.iter().find(|p| p.uuid == v.plugin)?;
        p.actions
            .iter()
            .find(|a| a.uuid == v.action)
            .and_then(|a| a.inspector.clone())
            .or_else(|| p.inspector.clone())
    }
    pub fn open_inspector(&self, index: usize) {
        if let Some(v) = self.visible.values().find(|v| v.index == index) {
            let _ = self.tx.send(Request::Open(v.context.clone()));
        }
    }
    pub fn send(&self, plugin: &str, value: Value) {
        let _ = self.tx.send(Request::Send(plugin.to_owned(), value));
    }
    /// Demande d'options de l'Atelier : démarre uniquement le plugin concerné et attend son enregistrement.
    pub fn request_state_options(&self, plugin: &str, key: &str, value: Value) {
        let _ = self
            .tx
            .send(Request::StateOptions(plugin.into(), key.into(), value));
    }
    pub fn virtual_settings(&self, context: &str, settings: Value) {
        let _ = self
            .tx
            .send(Request::VirtualSettings(context.to_owned(), settings));
    }
    /// Enqueues a new block's PI; success does not imply that the WebView opened.
    /// The caller owns the unique `novydeck-inspector-block-` context until close.
    pub fn open_virtual_inspector(&self, v: Visible) -> Result<(), String> {
        if !v.context.starts_with("novydeck-inspector-block-")
            || v.context.len() < "novydeck-inspector-block-".len() + 1
            || v.index >= crate::devices::MAX_INPUTS
        {
            return Err("Contexte d'inspecteur de bloc invalide".into());
        }
        self.tx
            .send(Request::OpenVirtualInspector(v))
            .map_err(|_| "Runtime arrêté".into())
    }
    pub fn close_virtual_inspector(&self, context: &str) -> Result<(), String> {
        if !context.starts_with("novydeck-inspector-block-") {
            return Err("Contexte d'inspecteur de bloc invalide".into());
        }
        self.tx
            .send(Request::CloseVirtualInspector(context.into()))
            .map_err(|_| "Runtime arrêté".into())
    }
    /// Démarre le plugin à la demande et ouvre ses réglages globaux sans modifier aucune touche.
    pub fn open_plugin_inspector(&self, plugin: &str) -> Result<(), String> {
        if plugin.trim().is_empty() {
            return Err("Plugin invalide".into());
        }
        self.tx
            .send(Request::OpenPluginInspector(plugin.to_owned()))
            .map_err(|_| "Runtime arrêté".into())
    }
    pub fn visible(&self) -> &HashMap<String, Visible> {
        &self.visible
    }
}
impl Drop for Manager {
    fn drop(&mut self) {
        let _ = self.tx.send(Request::Stop);
    }
}
fn run(
    mut plugins: Vec<Plugin>,
    requests: Receiver<Request>,
    reply: Sender<Reply>,
    config_path: Option<std::path::PathBuf>,
    folder: std::sync::Arc<std::sync::Mutex<Option<Folder>>>,
    states: Arc<Mutex<PluginStateRegistry>>,
) {
    let mut subscriptions = StateSubscriptions::new();
    let mut generation: u64 = 0;
    let mut hosts: HashMap<String, Host> = HashMap::new();
    let mut pending_actions: HashMap<String, PendingAction> = HashMap::new();
    let mut sessions: HashMap<String, u64> = HashMap::new();
    let mut ack_capable: HashSet<String> = HashSet::new();
    let mut manual_presses: HashMap<String, String> = HashMap::new();
    // Une seule requête récente par état ; les requêtes ne sont pas envoyées avant registerPlugin.
    let mut options_waiting: HashMap<(String, String), (Value, Instant)> = HashMap::new();
    let mut current: HashMap<String, Visible> = HashMap::new();
    let mut configured: HashMap<String, Visible> = HashMap::new();
    let mut drafts: HashMap<String, Visible> = HashMap::new();
    #[cfg(test)]
    let mut simulate_inspectors = false;
    let mut device = Device::virtual_device();
    let mut inspectors: HashMap<String, Visible> = HashMap::new();
    let mut idle: HashMap<String, Instant> = HashMap::new();
    let mut restarts: HashMap<String, Vec<Instant>> = HashMap::new();
    let mut retry_at: HashMap<String, Instant> = HashMap::new();
    let mut monitored: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();
    let mut last_poll: Option<Instant> = None;
    let mut paused = HashSet::<String>::new();
    let mut looks = Looks::default();
    loop {
        if shutting_down() {
            break;
        }
        match requests.recv_timeout(Duration::from_millis(50)) {
            Ok(Request::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                states
                    .lock()
                    .unwrap()
                    .clone_from(&PluginStateRegistry::new());
                *folder.lock().unwrap() = None;
                break;
            }
            Ok(Request::Subscriptions(next)) => {
                if next != subscriptions {
                    let mut merged = next.clone();
                    for key in subscriptions.keys() {
                        merged.entry(key.clone()).or_default();
                    }
                    sync_state_subscriptions(&states, &merged, &hosts);
                    subscriptions = next;
                    refresh_idle(
                        hosts.keys(),
                        |plugin| {
                            subscriptions.keys().any(|(id, _)| id == plugin)
                                || current.values().any(|v| v.plugin == plugin)
                        },
                        &mut idle,
                    );
                }
            }
            Ok(Request::Pause(id, ack, cancelled)) => {
                if cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                    continue;
                }
                paused.insert(id.clone());
                fail_actions(&mut pending_actions, &id, "Plugin suspendu");
                sessions.remove(&id);
                ack_capable.remove(&id);
                {
                    let mut opened = folder.lock().unwrap();
                    if opened.as_ref().is_some_and(|f| f.plugin == id) {
                        *opened = None;
                        generation = generation.wrapping_add(1);
                    }
                }
                drafts.retain(|_, v| v.plugin != id);
                current.retain(|ctx, v| {
                    !ctx.starts_with("novydeck-inspector-block-") || v.plugin != id
                });
                configured.retain(|ctx, _| current.contains_key(ctx));
                inspectors.retain(|_, v| v.plugin != id);
                monitored.remove(&id);
                idle.remove(&id);
                states.lock().unwrap().mark_disconnected(&id);
                restarts.remove(&id);
                drop(hosts.remove(&id)); // Targeted child and inspectors only.
                if ack.send(Ok(())).is_err() || cancelled.load(std::sync::atomic::Ordering::SeqCst)
                {
                    paused.remove(&id);
                    if current.values().any(|v| v.plugin == id) {
                        if let Some(p) = plugins.iter().find(|p| p.uuid == id) {
                            match Host::start_with_config(p, &device, config_path.as_deref()) {
                                Ok(h) => {
                                    let _ = h.send(device.event("deviceDidConnect"));
                                    for v in current.values().filter(|v| v.plugin == id) {
                                        let _ = h.send(event("willAppear", v, &device));
                                    }
                                    hosts.insert(id.clone(), h);
                                }
                                Err(e) => {
                                    let _ = reply.send(Reply::Error(
                                        id.clone(),
                                        format!("Reprise après pause abandonnée impossible : {e}"),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            Ok(Request::Resume(id, ack)) => {
                if !paused.remove(&id) {
                    let _ = ack.send(Err("Plugin non suspendu".into()));
                    continue;
                }
                let mut result = Ok(());
                if current.values().any(|v| v.plugin == id) {
                    if let Some(p) = plugins.iter().find(|p| p.uuid == id) {
                        match Host::start_with_config(p, &device, config_path.as_deref()) {
                            Ok(h) => {
                                let _ = h.send(device.event("deviceDidConnect"));
                                for v in current.values().filter(|v| v.plugin == id) {
                                    let _ = h.send(event("willAppear", v, &device));
                                }
                                hosts.insert(id.clone(), h);
                            }
                            Err(e) => {
                                let message = e.to_string();
                                let _ = reply.send(Reply::Error(id.clone(), message.clone()));
                                result = Err(message);
                            }
                        }
                    } else {
                        result = Err("Plugin installé introuvable".into());
                    }
                }
                let _ = ack.send(result);
            }
            #[cfg(test)]
            Ok(Request::SimulateInspectors(ack)) => {
                simulate_inspectors = true;
                for host in hosts.values() {
                    host.simulate_inspectors();
                }
                let _ = ack.send(());
            }
            #[cfg(test)]
            Ok(Request::TestSessions(ack)) => {
                let _ = ack.send(
                    inspectors
                        .iter()
                        .filter_map(|(id, v)| {
                            hosts
                                .get(&v.plugin)
                                .map(|h| (id.clone(), v.context.clone(), h.ws_port))
                        })
                        .collect(),
                );
            }
            Ok(Request::OpenVirtualInspector(mut v)) => {
                if !v.context.starts_with("novydeck-inspector-block-")
                    || v.context.len() < "novydeck-inspector-block-".len() + 1
                    || v.index >= crate::devices::MAX_INPUTS
                    || current.contains_key(&v.context) && !drafts.contains_key(&v.context)
                {
                    let _ = reply.send(Reply::Error(
                        v.plugin.clone(),
                        "Contexte de brouillon invalide ou déjà utilisé".into(),
                    ));
                    continue;
                }
                if paused.contains(&v.plugin) {
                    let _ = reply.send(Reply::Error(v.plugin.clone(), "Plugin suspendu".into()));
                    continue;
                }
                let Some(p) = plugins.iter().find(|p| p.uuid == v.plugin) else {
                    let _ = reply.send(Reply::Error(
                        v.plugin.clone(),
                        "Plugin installé introuvable".into(),
                    ));
                    continue;
                };
                let Some(action) = p.actions.iter().find(|a| a.uuid == v.action) else {
                    let _ = reply.send(Reply::Error(v.plugin.clone(), "Action introuvable".into()));
                    continue;
                };
                let Some(path) = action.inspector.as_ref().or(p.inspector.as_ref()) else {
                    let _ = reply.send(Reply::Error(
                        v.plugin.clone(),
                        "Action sans inspecteur".into(),
                    ));
                    continue;
                };
                if let Some(previous) = drafts.get(&v.context) {
                    if previous.plugin != v.plugin || previous.action != v.action {
                        let _ = reply.send(Reply::Error(
                            v.plugin.clone(),
                            "Contexte déjà réservé à une autre action".into(),
                        ));
                        continue;
                    }
                    // The active WebView already owns this context. Do not overwrite its settings.
                    if inspectors.iter().any(|(id, seen)| {
                        seen.context == v.context
                            && hosts.get(&v.plugin).is_some_and(|h| h.inspector_active(id))
                    }) {
                        continue;
                    }
                    v.settings = previous.settings.clone();
                    v.state = current.get(&v.context).map_or(v.state, |old| old.state);
                }
                if !hosts.contains_key(&v.plugin) {
                    match Host::start_with_config(p, &device, config_path.as_deref()) {
                        Ok(h) => {
                            #[cfg(test)]
                            if simulate_inspectors {
                                h.simulate_inspectors();
                            }
                            let _ = h.send(device.event("deviceDidConnect"));
                            hosts.insert(v.plugin.clone(), h);
                        }
                        Err(e) => {
                            let _ = reply.send(Reply::Error(
                                v.plugin.clone(),
                                format!("Plugin indisponible : {e}"),
                            ));
                            continue;
                        }
                    }
                }
                let host = &hosts[&v.plugin];
                let info = json!({"action":v.action,"context":v.context,"device":device.id,"payload":{"settings":v.settings,"coordinates":{"column":v.index%device.columns,"row":v.index/device.columns}}});
                let title = crate::plugin_host::inspector_title(&p.name, action.display_name());
                match host.open_inspector_with_title(path, info, &title) {
                    Ok(id) => {
                        if !current.contains_key(&v.context) {
                            reconcile_state(&mut v, None, &mut configured);
                            let _ = host.send(event("willAppear", &v, &device));
                        }
                        idle.remove(&v.plugin);
                        current.insert(v.context.clone(), v.clone());
                        drafts.insert(v.context.clone(), v.clone());
                        inspectors.insert(id, v);
                    }
                    Err(e) => {
                        let _ =
                            reply.send(Reply::Error(v.plugin.clone(), format!("Inspecteur : {e}")));
                    }
                }
            }
            Ok(Request::CloseVirtualInspector(context)) => {
                {
                    let mut opened = folder.lock().unwrap();
                    if opened.as_ref().is_some_and(|f| f.context == context) {
                        *opened = None;
                    }
                }
                if let Some(v) = drafts.remove(&context) {
                    if let Some(host) = hosts.get(&v.plugin) {
                        for (id, _) in inspectors
                            .iter()
                            .filter(|(_, seen)| seen.context == context)
                        {
                            host.close_inspector(id);
                        }
                        let _ = host.send(event("willDisappear", &v, &device));
                    }
                    inspectors.retain(|_, seen| seen.context != context);
                    current.remove(&context);
                    configured.remove(&context);
                    if !current.values().any(|seen| seen.plugin == v.plugin) {
                        idle.insert(v.plugin, Instant::now());
                    }
                }
            }
            Ok(Request::OpenPluginInspector(plugin_id)) => {
                if paused.contains(&plugin_id) {
                    let _ = reply.send(Reply::Error(plugin_id, "Plugin suspendu".into()));
                    continue;
                }
                let Some(p) = plugins.iter().find(|p| p.uuid == plugin_id) else {
                    let _ = reply.send(Reply::Error(
                        plugin_id,
                        "Plugin installé introuvable".into(),
                    ));
                    continue;
                };
                let (action_uuid, path) = if let Some(path) = p.inspector.as_ref() {
                    let action_uuid = p
                        .actions
                        .first()
                        .map(|a| a.uuid.clone())
                        .unwrap_or_default();
                    (action_uuid, path)
                } else if let Some(action) = p.actions.iter().find(|a| a.inspector.is_some()) {
                    (
                        action.uuid.clone(),
                        action.inspector.as_ref().expect("checked is_some"),
                    )
                } else {
                    let _ = reply.send(Reply::Error(plugin_id, "Plugin sans inspecteur".into()));
                    continue;
                };
                let context = format!("{PLUGIN_INSPECTOR_PREFIX}{plugin_id}");
                if inspectors.iter().any(|(id, seen)| {
                    seen.context == context
                        && hosts
                            .get(&plugin_id)
                            .is_some_and(|h| h.inspector_active(id))
                }) {
                    continue;
                }
                if !hosts.contains_key(&plugin_id) {
                    match Host::start_with_config(p, &device, config_path.as_deref()) {
                        Ok(h) => {
                            #[cfg(test)]
                            if simulate_inspectors {
                                h.simulate_inspectors();
                            }
                            let _ = h.send(device.event("deviceDidConnect"));
                            hosts.insert(plugin_id.clone(), h);
                        }
                        Err(e) => {
                            let _ = reply.send(Reply::Error(
                                plugin_id,
                                format!("Plugin indisponible : {e}"),
                            ));
                            continue;
                        }
                    }
                }
                let mut v = Visible {
                    context: context.clone(),
                    plugin: plugin_id.clone(),
                    action: action_uuid,
                    index: 0,
                    settings: json!({}),
                    state: 0,
                };
                let host = &hosts[&plugin_id];
                let info = json!({
                    "action": v.action,
                    "context": v.context,
                    "device": device.id,
                    "payload": {
                        "settings": v.settings,
                        "coordinates": {"column": 0, "row": 0}
                    }
                });
                let title =
                    crate::plugin_host::inspector_title(&p.name, crate::i18n::tr("Connexion"));
                match host.open_inspector_with_title(path, info, &title) {
                    Ok(id) => {
                        if !current.contains_key(&v.context) {
                            reconcile_state(&mut v, None, &mut configured);
                            let _ = host.send(event("willAppear", &v, &device));
                        }
                        idle.remove(&plugin_id);
                        current.insert(v.context.clone(), v.clone());
                        drafts.insert(v.context.clone(), v.clone());
                        inspectors.insert(id, v);
                    }
                    Err(e) => {
                        let _ = reply.send(Reply::Error(plugin_id, format!("Inspecteur : {e}")));
                    }
                }
            }
            Ok(Request::Title(context, title)) => {
                if let Some(v) = current.get(&context) {
                    if let Some(host) = hosts.get(&v.plugin) {
                        let _ = host.send(title_event(v, &device, &title));
                    }
                }
            }
            Ok(Request::Device(next)) => {
                if next != device {
                    for host in hosts.values() {
                        let _ = host.send(device.event("deviceDidDisconnect"));
                        let _ = host.send(next.event("deviceDidConnect"));
                    }
                    device = next;
                }
            }
            Ok(Request::Sync(mut next, bindings, origin)) => {
                sync_virtual_bindings(&mut next, &current, &configured, bindings);
                for (context, v) in &drafts {
                    next.insert(
                        context.clone(),
                        current.get(context).cloned().unwrap_or_else(|| v.clone()),
                    );
                }
                for v in next.values_mut() {
                    let context = v.context.clone();
                    reconcile_state(v, current.get(&context), &mut configured);
                }
                configured.retain(|context, _| next.contains_key(context));
                let notifications = settings_notifications(
                    &current,
                    &next,
                    &inspectors,
                    &device,
                    origin.as_ref().map(|(id, from_pi)| (id.as_str(), *from_pi)),
                );
                let (gone, added) = diff(&current, &next);
                {
                    let mut opened = folder.lock().unwrap();
                    if opened.as_ref().is_some_and(|f| {
                        !next
                            .get(&f.context)
                            .is_some_and(|v| v.plugin == f.plugin && v.action == f.action)
                            || gone.iter().any(|v| v.context == f.context)
                    }) {
                        *opened = None;
                    }
                }
                for v in gone {
                    if let Some(host) = hosts.get(&v.plugin) {
                        let _ = host.send(event("willDisappear", &v, &device));
                    }
                }
                for v in added {
                    if paused.contains(&v.plugin)
                        || retry_at.contains_key(&v.plugin)
                        || restarts.get(&v.plugin).is_some_and(|a| {
                            a.len() >= 3
                                && a.last()
                                    .is_some_and(|t| t.elapsed() < Duration::from_secs(300))
                        })
                    {
                        continue;
                    }
                    if !hosts.contains_key(&v.plugin) {
                        if let Some(p) = plugins.iter().find(|p| p.uuid == v.plugin) {
                            match Host::start_with_config(p, &device, config_path.as_deref()) {
                                Ok(h) => {
                                    let _ = h.send(device.event("deviceDidConnect"));
                                    hosts.insert(v.plugin.clone(), h);
                                }
                                Err(e) => {
                                    let _ =
                                        reply.send(Reply::Error(v.plugin.clone(), e.to_string()));
                                }
                            }
                        } else {
                            let _ = reply.send(Reply::Error(
                                v.plugin.clone(),
                                "Plugin installé introuvable".into(),
                            ));
                        }
                    }
                    if let Some(host) = hosts.get(&v.plugin) {
                        let _ = host.send(event("willAppear", &v, &device));
                    }
                }
                current = next;
                let stale = inspectors
                    .iter()
                    .filter(|(_, v)| {
                        !current
                            .get(&v.context)
                            .is_some_and(|now| same_instance(v, now))
                    })
                    .map(|(id, v)| (id.clone(), v.plugin.clone()))
                    .collect::<Vec<_>>();
                for (id, plugin) in stale {
                    if let Some(host) = hosts.get(&plugin) {
                        host.close_inspector(&id);
                    }
                    inspectors.remove(&id);
                }
                for v in inspectors.values_mut() {
                    if let Some(now) = current.get(&v.context) {
                        *v = now.clone();
                    }
                }
                for (plugin, message) in notifications {
                    if let Some(host) = hosts.get(&plugin) {
                        let _ = host.send(message);
                    }
                }
                for plugin in hosts.keys() {
                    if current.values().any(|v| &v.plugin == plugin)
                        || subscriptions.keys().any(|(id, _)| id == plugin)
                    {
                        idle.remove(plugin);
                    } else {
                        idle.entry(plugin.clone()).or_insert_with(Instant::now);
                    }
                }
            }
            Ok(Request::VirtualAck(v, sender)) => {
                if paused.contains(&v.plugin)
                    || !plugins
                        .iter()
                        .any(|p| p.uuid == v.plugin && p.actions.iter().any(|a| a.uuid == v.action))
                {
                    let _ = sender.send(Err("Action de plugin indisponible".into()));
                    continue;
                }
                if pending_actions
                    .values()
                    .filter(|a| a.visible.plugin == v.plugin)
                    .count()
                    >= MAX_PENDING_ACTIONS_PER_PLUGIN
                {
                    let _ = sender.send(Err("Trop d'actions en attente".into()));
                    continue;
                }
                if !hosts.contains_key(&v.plugin) {
                    let plugin = plugins.iter().find(|p| p.uuid == v.plugin).unwrap();
                    match Host::start_with_config(plugin, &device, config_path.as_deref()) {
                        Ok(host) => {
                            let _ = host.send(device.event("deviceDidConnect"));
                            hosts.insert(v.plugin.clone(), host);
                        }
                        Err(_) => {
                            let _ = sender.send(Err("Hôte de plugin indisponible".into()));
                            continue;
                        }
                    }
                }
                let request_id = format!(
                    "{:x}-{:x}",
                    std::process::id(),
                    ACTION_REQUEST_ID.fetch_add(1, Ordering::Relaxed)
                );
                idle.remove(&v.plugin);
                pending_actions.insert(
                    request_id,
                    PendingAction {
                        visible: v,
                        sender,
                        deadline: Instant::now() + ACTION_ACK_TIMEOUT,
                        session: None,
                        sent: false,
                    },
                );
            }
            Ok(Request::Virtual(mut v)) => {
                if paused.contains(&v.plugin) {
                    let _ = reply.send(Reply::Error(v.plugin.clone(), "Plugin suspendu".into()));
                    continue;
                }
                let Some(p) = plugins
                    .iter()
                    .find(|p| p.uuid == v.plugin && p.actions.iter().any(|a| a.uuid == v.action))
                else {
                    let _ = reply.send(Reply::Error(
                        v.plugin.clone(),
                        format!("Action de plugin introuvable ou désactivée : {}", v.action),
                    ));
                    continue;
                };
                if !hosts.contains_key(&v.plugin) {
                    match Host::start_with_config(p, &device, config_path.as_deref()) {
                        Ok(h) => {
                            let _ = h.send(device.event("deviceDidConnect"));
                            hosts.insert(v.plugin.clone(), h);
                        }
                        Err(e) => {
                            let _ = reply.send(Reply::Error(
                                v.plugin.clone(),
                                format!("Action de plugin indisponible : {e}"),
                            ));
                            continue;
                        }
                    }
                }
                let old = current.get(&v.context).cloned();
                if let Some(old) = old
                    .as_ref()
                    .filter(|old| old.plugin != v.plugin || old.action != v.action)
                {
                    if let Some(host) = hosts.get(&old.plugin) {
                        let _ = host.send(event("willDisappear", old, &device));
                    }
                }
                if let Some(old) = old
                    .as_ref()
                    .filter(|old| old.plugin == v.plugin && old.action == v.action)
                {
                    v.settings = old.settings.clone();
                    v.state = configured.get(&v.context).map_or(v.state, |c| c.state);
                }
                reconcile_state(&mut v, old.as_ref(), &mut configured);
                let host = &hosts[&v.plugin];
                if !old.as_ref().is_some_and(|old| same_instance(old, &v)) {
                    let _ = host.send(event("willAppear", &v, &device));
                }
                for name in ["keyDown", "keyUp"] {
                    if let Err(e) = host.send(event(name, &v, &device)) {
                        let _ = reply.send(Reply::Error(
                            v.plugin.clone(),
                            format!("Action de plugin non envoyée : {e}"),
                        ));
                        break;
                    }
                }
                idle.remove(&v.plugin);
                current.insert(v.context.clone(), v);
            }
            Ok(Request::VirtualSettings(context, settings)) => {
                // Les brouillons sont déjà à jour ici, dès le message du plugin ou de sa fenêtre.
                if drafts.contains_key(&context) {
                    continue;
                }
                if let Some(v) = current.get_mut(&context) {
                    if v.settings != settings {
                        v.state = configured.get(&context).map_or(v.state, |c| c.state);
                    }
                    v.settings = settings.clone();
                    if let Some(default) = configured.get_mut(&context) {
                        default.settings = settings;
                    }
                }
            }
            Ok(Request::Open(context)) => {
                if let Some(v) = current.get(&context) {
                    if let (Some(p), Some(host)) = (
                        plugins.iter().find(|p| p.uuid == v.plugin),
                        hosts.get(&v.plugin),
                    ) {
                        let path = p
                            .actions
                            .iter()
                            .find(|a| a.uuid == v.action)
                            .and_then(|a| a.inspector.as_ref())
                            .or(p.inspector.as_ref());
                        if let Some(path) = path {
                            let action_info = json!({"action":v.action,"context":v.context,"device":device.id,"payload":{"settings":v.settings,"coordinates":{"column":v.index%device.columns,"row":v.index/device.columns}}});
                            let title = crate::plugin_host::inspector_title(
                                &p.name,
                                &p.actions
                                    .iter()
                                    .find(|a| a.uuid == v.action)
                                    .map(|a| a.name.as_str())
                                    .unwrap_or(""),
                            );
                            match host.open_inspector_with_title(path, action_info, &title) {
                                Ok(id) => {
                                    inspectors.insert(id, v.clone());
                                }
                                Err(e) => {
                                    let _ = reply.send(Reply::Error(
                                        v.plugin.clone(),
                                        format!("Inspecteur : {e}"),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            Ok(Request::Key(context, down)) => {
                if let Some(v) = current.get(&context) {
                    if let Some(host) = hosts.get(&v.plugin) {
                        let mut message = event(if down { "keyDown" } else { "keyUp" }, v, &device);
                        if ack_capable.contains(&v.plugin) {
                            let id = if down {
                                let id = format!(
                                    "{:x}-{:x}",
                                    std::process::id(),
                                    ACTION_REQUEST_ID.fetch_add(1, Ordering::Relaxed)
                                );
                                manual_presses.insert(context.clone(), id.clone());
                                id
                            } else {
                                manual_presses.remove(&context).unwrap_or_else(|| {
                                    format!(
                                        "{:x}-{:x}",
                                        std::process::id(),
                                        ACTION_REQUEST_ID.fetch_add(1, Ordering::Relaxed)
                                    )
                                })
                            };
                            message["payload"]["novydeckAction"] = json!({
                                "version":1,"requestId":id,"source":"manual"
                            });
                        }
                        let _ = host.send(message);
                    }
                }
            }
            Ok(Request::KeyDirection(context, down, up)) => {
                if let Some(v) = current.get(&context) {
                    if let Some(host) = hosts.get(&v.plugin) {
                        let mut messages = key_direction_events(v, &device, down, up);
                        if ack_capable.contains(&v.plugin) {
                            if let Some(message) = messages.last_mut() {
                                let id = if down {
                                    let id = format!(
                                        "{:x}-{:x}",
                                        std::process::id(),
                                        ACTION_REQUEST_ID.fetch_add(1, Ordering::Relaxed)
                                    );
                                    manual_presses.insert(context.clone(), id.clone());
                                    id
                                } else {
                                    manual_presses.remove(&context).unwrap_or_else(|| {
                                        format!(
                                            "{:x}-{:x}",
                                            std::process::id(),
                                            ACTION_REQUEST_ID.fetch_add(1, Ordering::Relaxed)
                                        )
                                    })
                                };
                                message["payload"]["novydeckAction"] = json!({
                                    "version":1,"requestId":id,"source":"manual"
                                });
                            }
                        }
                        for message in messages {
                            let _ = host.send(message);
                        }
                    }
                }
            }
            Ok(Request::SelectFolder(id, requested_generation, index, item_id)) => {
                let current_folder = folder.lock().unwrap().clone();
                let selected = current_folder.and_then(|f| {
                    let v = current.get(&f.context)?;
                    if drafts.contains_key(&f.context)
                        || paused.contains(&f.plugin)
                        || !hosts.contains_key(&f.plugin)
                        || !plugins.iter().any(|p| {
                            p.uuid == f.plugin && p.actions.iter().any(|a| a.uuid == f.action)
                        })
                    {
                        return None;
                    }
                    let message = f.selection(
                        &v.plugin,
                        &v.context,
                        &v.action,
                        requested_generation,
                        &id,
                        index,
                        &item_id,
                    )?;
                    Some((f, message))
                });
                if let Some((f, message)) = selected {
                    if hosts
                        .get(&f.plugin)
                        .is_some_and(|host| host.send(message).is_ok())
                        && f.close_on_select
                    {
                        let mut opened = folder.lock().unwrap();
                        if opened
                            .as_ref()
                            .is_some_and(|cur| cur.id == f.id && cur.generation == f.generation)
                        {
                            *opened = None;
                        }
                    }
                }
            }
            Ok(Request::CloseFolder(id, requested_generation)) => {
                let mut open = folder.lock().unwrap();
                if open
                    .as_ref()
                    .is_some_and(|f| f.id == id && f.generation == requested_generation)
                {
                    *open = None;
                }
            }
            Ok(Request::StateOptions(plugin, key, value)) => {
                // Ne jamais lancer un plugin arbitraire depuis l'Atelier : état dynamique déclaré seulement.
                let valid = plugins.iter().any(|p| {
                    p.uuid == plugin && p.states.iter().any(|s| s.key == key && s.is_dynamic())
                });
                if valid {
                    if let Some(host) = hosts
                        .get(&plugin)
                        .filter(|_| states.lock().unwrap().is_connected(&plugin))
                    {
                        if host.send(value.clone()).is_ok() {
                            options_waiting.remove(&(plugin.clone(), key.clone()));
                            if !current.values().any(|v| v.plugin == plugin)
                                && !subscriptions.keys().any(|(id, _)| id == &plugin)
                            {
                                idle.insert(plugin.clone(), Instant::now());
                            }
                            continue;
                        }
                    }
                    options_waiting.insert((plugin, key), (value, Instant::now()));
                }
            }
            Ok(Request::Send(plugin, value)) => {
                if let Some(host) = hosts.get(&plugin) {
                    if value["__pi"].as_str() == Some("*") {
                        for (id, v) in &inspectors {
                            if v.plugin == plugin {
                                let mut m = value.clone();
                                m["__pi"] = json!(id);
                                let _ = host.send(m);
                            }
                        }
                    } else {
                        let _ = host.send(value);
                    }
                }
            }
            Ok(Request::Catalog(next)) => {
                {
                    let mut opened = folder.lock().unwrap();
                    if opened.as_ref().is_some_and(|f| {
                        !next.iter().any(|p| {
                            p.uuid == f.plugin && p.actions.iter().any(|a| a.uuid == f.action)
                        })
                    }) {
                        *opened = None;
                    }
                }
                let previous = plugins
                    .iter()
                    .map(|p| p.uuid.clone())
                    .collect::<HashSet<_>>();
                let remaining = next.iter().map(|p| p.uuid.clone()).collect::<HashSet<_>>();
                {
                    let mut registry = states.lock().unwrap();
                    for id in previous.difference(&remaining) {
                        registry.unregister_plugin(id);
                    }
                    for plugin in &next {
                        registry.register_plugin(plugin);
                    }
                }
                for id in previous.difference(&remaining) {
                    hosts.remove(id);
                    idle.remove(id);
                    retry_at.remove(id);
                    options_waiting.retain(|(plugin, _), _| plugin != id);
                }
                sync_state_subscriptions(&states, &subscriptions, &hosts);
                plugins = next;
                let waiting = current
                    .values()
                    .filter(|v| {
                        !paused.contains(&v.plugin)
                            && !retry_at.contains_key(&v.plugin)
                            && !restarts.get(&v.plugin).is_some_and(|a| {
                                a.len() >= 3
                                    && a.last()
                                        .is_some_and(|t| t.elapsed() < Duration::from_secs(300))
                            })
                            && !hosts.contains_key(&v.plugin)
                    })
                    .map(|v| v.plugin.clone())
                    .collect::<std::collections::BTreeSet<_>>();
                for id in waiting {
                    if let Some(p) = plugins.iter().find(|p| p.uuid == id) {
                        match Host::start_with_config(p, &device, config_path.as_deref()) {
                            Ok(h) => {
                                let _ = h.send(device.event("deviceDidConnect"));
                                for v in current.values().filter(|v| v.plugin == id) {
                                    let _ = h.send(event("willAppear", v, &device));
                                }
                                hosts.insert(id, h);
                            }
                            Err(e) => {
                                let _ = reply.send(Reply::Error(id, e.to_string()));
                            }
                        }
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        for (plugin, host) in &hosts {
            while let Ok(mut value) = host.incoming.try_recv() {
                let msg_session = value
                    .as_object_mut()
                    .and_then(|obj| obj.remove("__session"))
                    .and_then(|v| v.as_u64());
                let name = value["event"].as_str().unwrap_or("").to_owned();
                if name == "__hostError" {
                    fail_actions(
                        &mut pending_actions,
                        plugin,
                        "Erreur de communication plugin",
                    );
                    let _ = reply.send(Reply::Error(
                        plugin.clone(),
                        value["reason"]
                            .as_str()
                            .unwrap_or("Message invalide")
                            .into(),
                    ));
                    continue;
                }
                // Commandes des molettes/écrans tactiles : sans objet pour une touche.
                if matches!(name.as_str(), "setFeedbackLayout" | "setTriggerDescription") {
                    continue;
                }
                if name == "setFeedback" {
                    let Some(update) = feedback_brightness_update(&value["payload"]) else {
                        continue;
                    };
                    value["payload"]["brightness"] = match update {
                        Some(brightness) => json!(brightness),
                        None => Value::Null,
                    };
                }
                if !matches!(
                    name.as_str(),
                    "registerPlugin"
                        | "logMessage"
                        | "setTitle"
                        | "setFeedback"
                        | "setImage"
                        | "setState"
                        | "setPluginState"
                        | "novydeckStateOptions"
                        | "novydeckStateUnknown"
                        | "novydeckCapabilities"
                        | "novydeckActionAck"
                        | "__pluginDisconnected"
                        | "showOk"
                        | "showAlert"
                        | "novydeckTrigger"
                        | "novydeckOpenFolder"
                        | "novydeckCloseFolder"
                        | "novydeckPress"
                        | "setSettings"
                        | "getSettings"
                        | "setGlobalSettings"
                        | "getGlobalSettings"
                        | "sendToPlugin"
                        | "sendToPropertyInspector"
                        | "switchToProfile"
                        | "propertyInspectorDidAppear"
                        | "propertyInspectorDidDisappear"
                        | "openUrl"
                ) {
                    let _ = reply.send(Reply::Error(
                        plugin.clone(),
                        format!("Evenement plugin non pris en charge : {name}"),
                    ));
                    continue;
                }
                if name == "registerPlugin" {
                    pending_actions.retain(|_, action| {
                        if action.visible.plugin == *plugin && action.session.is_some() {
                            let _ = action
                                .sender
                                .send(Err("Session de plugin remplacée".into()));
                            false
                        } else {
                            true
                        }
                    });
                    ack_capable.remove(plugin);
                    if let Some(session) = msg_session {
                        sessions.insert(plugin.clone(), session);
                    } else {
                        sessions.remove(plugin);
                    }
                    let mut registry = states.lock().unwrap();
                    registry.mark_connected(plugin);
                    for event in registry.subscription_events_for_plugin(plugin) {
                        let _ = host.send(event);
                    }
                    drop(registry);
                    options_waiting.retain(|(id, _), (request, _)| {
                        id != plugin || host.send(request.clone()).is_err()
                    });
                    if !current.values().any(|v| v.plugin == *plugin)
                        && !subscriptions.keys().any(|(id, _)| id == plugin)
                    {
                        idle.insert(plugin.clone(), Instant::now());
                    } else {
                        idle.remove(plugin);
                    }
                }
                if name == "novydeckCapabilities" {
                    if value.get("__pi").is_none()
                        && msg_session.is_some()
                        && sessions.get(plugin).copied() == msg_session
                        && value["payload"]["actionAck"] == 1
                    {
                        ack_capable.insert(plugin.clone());
                    }
                    continue;
                }
                if name == "novydeckActionAck" {
                    if let Some(request_id) = value["payload"]["requestId"].as_str() {
                        if let Some(action) = pending_actions.get(request_id) {
                            if action.sent
                                && action.visible.plugin == *plugin
                                && value.get("__pi").is_none()
                                && action.session == msg_session
                                && sessions.get(plugin).copied() == action.session
                                && value["context"].as_str() == Some(&action.visible.context)
                                && value["action"].as_str() == Some(&action.visible.action)
                                && value["payload"]["version"] == 1
                                && Instant::now() < action.deadline
                            {
                                if let Some(action) = pending_actions.remove(request_id) {
                                    let _ = action.sender.send(action_ack_result(&value));
                                }
                            }
                        }
                    }
                    continue;
                }
                if name == "__pluginDisconnected" {
                    if sessions.get(plugin).copied() == msg_session {
                        fail_actions(&mut pending_actions, plugin, "Plugin déconnecté");
                        sessions.remove(plugin);
                        ack_capable.remove(plugin);
                    }
                    states.lock().unwrap().mark_disconnected(plugin);
                }
                if name == "setPluginState" {
                    if value.get("__pi").is_none() {
                        let now_utc = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs().min(i64::MAX as u64) as i64)
                            .unwrap_or_default();
                        states.lock().unwrap().handle_set_plugin_state(
                            plugin,
                            &value,
                            Instant::now(),
                            now_utc,
                        );
                    }
                    continue; // Ne jamais transmettre ni journaliser la valeur observée.
                }
                if matches!(name.as_str(), "novydeckOpenFolder" | "novydeckCloseFolder") {
                    let context = value["context"].as_str().unwrap_or("");
                    let owner = current.get(context).filter(|v| {
                        v.plugin == *plugin
                            && !drafts.contains_key(context)
                            && plugins.iter().any(|p| {
                                p.uuid == *plugin && p.actions.iter().any(|a| a.uuid == v.action)
                            })
                            && value
                                .get("action")
                                .is_none_or(|a| a.as_str() == Some(&v.action))
                            && value.get("__pi").is_none()
                    });
                    if let Some(v) = owner {
                        if name == "novydeckOpenFolder" {
                            let foreign_active = folder
                                .lock()
                                .unwrap()
                                .as_ref()
                                .is_some_and(|f| f.plugin != *plugin);
                            if foreign_active {
                                let _ = reply.send(Reply::Error(
                                    plugin.clone(),
                                    "Dossier actif détenu par un autre plugin".into(),
                                ));
                            } else {
                                let next_gen = generation.wrapping_add(1);
                                match Folder::parse(plugin, &v.action, context, next_gen, &value) {
                                    Ok(opened) => {
                                        generation = next_gen;
                                        *folder.lock().unwrap() = Some(opened);
                                    }
                                    Err(reason) => {
                                        let _ =
                                            reply.send(Reply::Error(plugin.clone(), reason.into()));
                                    }
                                }
                            }
                        } else {
                            let valid_root = value.as_object().is_some_and(|obj| {
                                obj.keys().all(|k| {
                                    matches!(k.as_str(), "event" | "context" | "action" | "payload")
                                })
                            });
                            let mut opened = folder.lock().unwrap();
                            if valid_root
                                && value["payload"].as_object().is_some_and(|p| p.len() == 1)
                                && opened.as_ref().is_some_and(|f| {
                                    f.plugin == *plugin
                                        && f.context == context
                                        && f.action == v.action
                                        && value["payload"]["folderId"].as_str() == Some(&f.id)
                                })
                            {
                                *opened = None;
                            }
                        }
                    } else {
                        let _ = reply.send(Reply::Error(
                            plugin.clone(),
                            "Contexte ou action de dossier étranger".into(),
                        ));
                    }
                    continue;
                }
                if let Some(id) = value["__pi"].as_str().map(str::to_owned) {
                    let Some(v) = inspectors
                        .get(&id)
                        .filter(|v| v.plugin == *plugin && host.inspector_active(&id))
                        .cloned()
                    else {
                        inspectors.remove(&id);
                        continue;
                    };
                    if !value
                        .get("action")
                        .is_none_or(|action| action.as_str() == Some(&v.action))
                    {
                        let _ = reply.send(Reply::Error(plugin.clone(), "Action étrangère".into()));
                        continue;
                    }
                    if name == "propertyInspectorDidDisappear" {
                        inspectors.remove(&id);
                    }
                    if name == "propertyInspectorDidAppear" {
                        // Comme Stream Dock/Stream Deck : le PI reçoit tout de suite les réglages de sa touche.
                        let _=host.send(json!({"event":"didReceiveSettings","action":v.action,"context":v.context,"device":device.id,"__pi":id,
                        "payload":event("didReceiveSettings",&v,&device)["payload"]}));
                        looks.touch(&v.context);
                    }
                    if name == "novydeckPress" {
                        // La fenêtre n'essaie que sa propre touche, et seulement chez son plugin.
                        for press in ["keyDown", "keyUp"] {
                            let _ = host.send(event(press, &v, &device));
                        }
                        continue;
                    }
                    if !matches!(
                        name.as_str(),
                        "setState"
                            | "novydeckStateUnknown"
                            | "setSettings"
                            | "getSettings"
                            | "setGlobalSettings"
                            | "getGlobalSettings"
                            | "sendToPlugin"
                            | "propertyInspectorDidAppear"
                            | "propertyInspectorDidDisappear"
                    ) {
                        continue;
                    }
                    value["context"] = json!(v.context);
                    value["action"] = json!(v.action);
                    if name == "sendToPlugin" || name.starts_with("propertyInspectorDid") {
                        let mut command = value.clone();
                        if let Some(obj) = command.as_object_mut() {
                            obj.remove("__pi");
                        }
                        let _ = host.send(command);
                        continue;
                    }
                } else if name == "sendToPropertyInspector" {
                    if let Some(ctx) = value["context"].as_str() {
                        if current.get(ctx).is_some_and(|v| {
                            v.plugin == *plugin
                                && value
                                    .get("action")
                                    .is_none_or(|a| a.as_str() == Some(&v.action))
                        }) {
                            for (id, v) in &inspectors {
                                if v.context == ctx
                                    && v.plugin == *plugin
                                    && host.inspector_active(id)
                                {
                                    let mut message = value.clone();
                                    message["action"] = json!(v.action);
                                    message["__pi"] = json!(id);
                                    let _ = host.send(message);
                                }
                            }
                            if ctx.starts_with(PLUGIN_INSPECTOR_PREFIX)
                                && (value["payload"]["connected"] == true
                                    || value["payload"]["status"] == "ok")
                            {
                                let _ = reply.send(Reply::PluginOptionsRefresh(plugin.clone()));
                            }
                        }
                    }
                    continue;
                }
                // PI messages carry a session ID, not necessarily a canonical action context.
                // Validate that session and rewrite its context above BEFORE checking ownership.
                if matches!(
                    name.as_str(),
                    "setTitle"
                        | "setFeedback"
                        | "setImage"
                        | "setState"
                        | "novydeckStateUnknown"
                        | "showOk"
                        | "showAlert"
                        | "setSettings"
                        | "getSettings"
                ) && !current
                    .get(value["context"].as_str().unwrap_or(""))
                    .is_some_and(|v: &Visible| v.plugin == *plugin)
                {
                    let _ = reply.send(Reply::Error(
                        plugin.clone(),
                        "Contexte étranger ou absent".into(),
                    ));
                    continue;
                }
                if matches!(name.as_str(), "setImage" | "setTitle") {
                    if let Some(v) = current.get(value["context"].as_str().unwrap_or("")) {
                        looks.note(v, &value);
                    }
                }
                if name == "getSettings" {
                    if let Some(v) = current.get(value["context"].as_str().unwrap_or("")) {
                        let mut message = event("didReceiveSettings", v, &device);
                        if let Some(id) = value["__pi"].as_str() {
                            message["__pi"] = json!(id);
                        }
                        let _ = host.send(message);
                    }
                }
                if name == "setSettings" {
                    if let Some(context) = value["context"].as_str().map(str::to_owned) {
                        if drafts.contains_key(&context) {
                            if let Some(v) = current.get_mut(&context) {
                                let before = v.clone();
                                v.settings = value["payload"].clone();
                                if before.settings != v.settings {
                                    v.state = configured.get(&context).map_or(v.state, |c| c.state);
                                }
                                if let Some(default) = configured.get_mut(&context) {
                                    default.settings = v.settings.clone();
                                }
                                drafts.insert(context.clone(), v.clone());
                                let origin = value
                                    .get("__pi")
                                    .map(|_| (context.as_str(), true))
                                    .or(Some((context.as_str(), false)));
                                for (owner, message) in settings_notifications(
                                    &HashMap::from([(context.clone(), before)]),
                                    &HashMap::from([(context.clone(), v.clone())]),
                                    &inspectors,
                                    &device,
                                    origin,
                                ) {
                                    if let Some(h) = hosts.get(&owner) {
                                        let _ = h.send(message);
                                    }
                                }
                            }
                        }
                    }
                }
                if matches!(name.as_str(), "setState" | "novydeckStateUnknown") {
                    let Some(v) = state_owner(&current, plugin, &value) else {
                        let _ = reply.send(Reply::Error(
                            plugin.clone(),
                            "Action ou contexte étranger".into(),
                        ));
                        continue;
                    };
                    let context = v.context.clone();
                    if name == "novydeckStateUnknown" {
                        if let (Some(now), Some(default)) =
                            (current.get_mut(&context), configured.get(&context))
                        {
                            now.state = default.state;
                        }
                    } else if let Some(state) = value["payload"]["state"]
                        .as_u64()
                        .filter(|s| *s <= u8::MAX as u64)
                    {
                        if let Some(now) = current.get_mut(&context) {
                            now.state = state as u8;
                        }
                    }
                }
                if name == "switchToProfile" {
                    let _ = reply.send(Reply::Error(
                        plugin.clone(),
                        "switchToProfile non pris en charge : profil non vérifié".into(),
                    ));
                    continue;
                }
                let _ = reply.send(Reply::Message(plugin.clone(), value));
            }
        }
        looks.keep(&current);
        for (context, payload) in looks.due(Instant::now()) {
            // Message propre aux pages NovyDeck : celles des autres plugins ne le connaissent pas.
            for (id, v) in inspectors
                .iter()
                .filter(|(_, v)| v.context == context && v.plugin.starts_with("com.novydeck."))
            {
                if let Some(host) = hosts.get(&v.plugin).filter(|h| h.inspector_active(id)) {
                    let _ = host.send(json!({"event":"novydeckPreview","context":context,"__pi":id,"payload":payload}));
                }
            }
        }
        // A draft is alive only while one of its PI sessions remains valid.
        // Dispatch only after the authenticated socket explicitly confirms actionAck:1.
        // A successful WS queue write does not complete the request.
        pending_actions.retain(|_, action| {
            if Instant::now() >= action.deadline {
                let _ = action
                    .sender
                    .send(Err("ACK plugin absent ou capacité non confirmée".into()));
                false
            } else {
                true
            }
        });
        for (request_id, action) in &mut pending_actions {
            if action.sent || !ack_capable.contains(&action.visible.plugin) {
                continue;
            }
            let Some(session) = sessions.get(&action.visible.plugin).copied() else {
                continue;
            };
            let Some(host) = hosts.get(&action.visible.plugin) else {
                continue;
            };
            let mut failed = false;
            // Like the manual path: the plugin must know the context (willAppear) before the
            // press, otherwise it refuses with UNKNOWN_CONTEXT (plugin freshly started on demand).
            match current.get(&action.visible.context) {
                Some(old) if same_instance(old, &action.visible) => {
                    if old.settings != action.visible.settings {
                        let _ = host.send(event("didReceiveSettings", &action.visible, &device));
                    }
                }
                _ => {
                    let _ = host.send(event("willAppear", &action.visible, &device));
                }
            }
            current.insert(action.visible.context.clone(), action.visible.clone());
            for name in ["keyDown", "keyUp"] {
                let mut message = event(name, &action.visible, &device);
                message["payload"]["novydeckAction"] = json!({
                    "version": 1, "requestId": request_id, "source": "auto"
                });
                if host.send(message).is_err() {
                    failed = true;
                    break;
                }
            }
            action.sent = true;
            action.session = Some(session);
            if failed {
                action.deadline = Instant::now();
                let _ = action
                    .sender
                    .send(Err("Envoi de commande plugin échoué".into()));
            }
        }
        pending_actions.retain(|_, action| action.deadline > Instant::now());
        let invalid = drafts
            .iter()
            .filter(|(context, v)| {
                !inspectors.iter().any(|(id, seen)| {
                    seen.context == **context
                        && hosts
                            .get(&v.plugin)
                            .is_some_and(|host| host.inspector_active(id))
                })
            })
            .map(|(context, _)| context.clone())
            .collect::<Vec<_>>();
        for context in invalid {
            if let Some(v) = drafts.remove(&context) {
                if let Some(host) = hosts.get(&v.plugin) {
                    let _ = host.send(event("willDisappear", &v, &device));
                }
                inspectors.retain(|_, seen| seen.context != context);
                current.remove(&context);
                configured.remove(&context);
            }
        }
        let exited = hosts
            .iter_mut()
            .filter_map(|(id, host)| {
                // Déjà arrêté : il attend son redémarrage avec sa fenêtre de réglages ouverte.
                if !retry_at.contains_key(id)
                    && (current.values().any(|v| v.plugin == *id)
                        || subscriptions.keys().any(|(plugin, _)| plugin == id))
                    && host.exited()
                {
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for id in exited {
            {
                let mut opened = folder.lock().unwrap();
                if opened.as_ref().is_some_and(|f| f.plugin == id) {
                    *opened = None;
                }
            }
            fail_actions(&mut pending_actions, &id, "Plugin terminé");
            sessions.remove(&id);
            ack_capable.remove(&id);
            states.lock().unwrap().mark_disconnected(&id);
            let attempts = restarts.entry(id.clone()).or_default();
            attempts.retain(|when| when.elapsed() < Duration::from_secs(300));
            let restart = may_restart(shutting_down(), attempts.len());
            // Une fenêtre de réglages ouverte reste à l'écran pendant que le plugin redémarre.
            let keep = restart
                && hosts.get(&id).is_some_and(|host| {
                    host.can_respawn()
                        && inspectors
                            .iter()
                            .any(|(pi, v)| v.plugin == id && host.inspector_active(pi))
                });
            if !keep {
                hosts.remove(&id);
                inspectors.retain(|_, v| v.plugin != id);
            }
            if !restart {
                let _=reply.send(Reply::Error(id.clone(),"Erreur : plugin arrêté après 3 redémarrages en 5 minutes (ou fermeture de session)".into()));
                continue;
            }
            attempts.push(Instant::now());
            let delay = if keep && attempts.len() == 1 {
                Duration::from_secs(1)
            } else {
                restart_delay(attempts.len())
            };
            retry_at.insert(id.clone(), Instant::now() + delay);
            let _ = reply.send(Reply::Error(
                id,
                format!(
                    "Plugin terminé inopinément ; redémarrage différé de {} s",
                    delay.as_secs()
                ),
            ));
        }
        let ready = retry_at
            .iter()
            .filter(|(_, at)| Instant::now() >= **at)
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        for id in ready {
            retry_at.remove(&id);
            if shutting_down()
                || paused.contains(&id)
                || !(current.values().any(|v| v.plugin == id)
                    || subscriptions.keys().any(|(plugin, _)| plugin == &id)
                    || options_waiting.keys().any(|(plugin, _)| plugin == &id))
            {
                if hosts.get_mut(&id).is_some_and(Host::exited) {
                    hosts.remove(&id);
                    inspectors.retain(|_, v| v.plugin != id);
                }
                continue;
            }
            if let Some(p) = plugins.iter().find(|p| p.uuid == id) {
                if let Some(host) = hosts.get_mut(&id) {
                    if !host.exited() {
                        // Relancé entre-temps (fenêtre de réglages rouverte) : ne pas le remplacer.
                        continue;
                    }
                    match host.respawn(p, &device, config_path.as_deref()) {
                        Ok(()) => {
                            let _ = host.send(device.event("deviceDidConnect"));
                            for v in current.values().filter(|v| v.plugin == id) {
                                let _ = host.send(event("willAppear", v, &device));
                            }
                            for (pi, v) in inspectors.iter().filter(|(_, v)| v.plugin == id) {
                                if host.inspector_active(pi) {
                                    let _ = host.send(json!({"event":"propertyInspectorDidAppear","action":v.action,"context":v.context,"device":device.id}));
                                }
                            }
                        }
                        Err(e) => {
                            hosts.remove(&id);
                            inspectors.retain(|_, v| v.plugin != id);
                            let _ = reply.send(Reply::Error(
                                id.clone(),
                                format!("Erreur : redémarrage impossible : {e}"),
                            ));
                        }
                    }
                    continue;
                }
                match Host::start_with_config(p, &device, config_path.as_deref()) {
                    Ok(host) => {
                        let _ = host.send(device.event("deviceDidConnect"));
                        for v in current.values().filter(|v| v.plugin == id) {
                            let _ = host.send(event("willAppear", v, &device));
                        }
                        hosts.insert(id.clone(), host);
                    }
                    Err(e) => {
                        let _ = reply.send(Reply::Error(
                            id.clone(),
                            format!("Erreur : redémarrage impossible : {e}"),
                        ));
                    }
                }
            }
        }
        // Un plugin cité par une condition fonctionne sans touche/plugin visible.
        // Une requête en attente ne doit ni survivre à l'écran ni garder un hôte indéfiniment.
        options_waiting.retain(|_, (_, at)| at.elapsed() < Duration::from_secs(10));
        let needed = subscriptions
            .keys()
            .map(|(id, _)| id.clone())
            .chain(options_waiting.keys().map(|(id, _)| id.clone()))
            .collect::<HashSet<_>>();
        for id in needed {
            if paused.contains(&id)
                || hosts.contains_key(&id)
                || retry_at.contains_key(&id)
                || restarts.get(&id).is_some_and(|a| {
                    a.len() >= 3
                        && a.last()
                            .is_some_and(|t| t.elapsed() < Duration::from_secs(300))
                })
            {
                continue;
            }
            if let Some(plugin) = plugins.iter().find(|p| p.uuid == id) {
                match Host::start_with_config(plugin, &device, config_path.as_deref()) {
                    Ok(host) => {
                        let _ = host.send(device.event("deviceDidConnect"));
                        hosts.insert(id.clone(), host);
                        idle.remove(&id);
                    }
                    Err(e) => {
                        let _ = reply.send(Reply::Error(id.clone(), e.to_string()));
                        retry_at.insert(id, Instant::now() + Duration::from_secs(5));
                    }
                }
            }
        }
        monitored.retain(|id, _| hosts.contains_key(id));
        if last_poll.is_none_or(|t| t.elapsed() >= Duration::from_secs(2))
            && hosts.keys().any(|id| {
                plugins
                    .iter()
                    .any(|p| &p.uuid == id && !p.applications.is_empty())
            })
        {
            last_poll = Some(Instant::now());
            #[cfg(windows)]
            let running = crate::conditions::running_processes()
                .map(|list| list.into_iter().map(|(_, name)| name).collect::<Vec<_>>())
                .unwrap_or_default();
            #[cfg(not(windows))]
            let running: Vec<String> = Vec::new();
            for (id, host) in &hosts {
                if let Some(p) = plugins
                    .iter()
                    .find(|p| &p.uuid == id && !p.applications.is_empty())
                {
                    let before = monitored.remove(id).unwrap_or_default();
                    let (now, events) = application_events(&p.applications, &running, &before);
                    for message in events {
                        let _ = host.send(message);
                    }
                    monitored.insert(id.clone(), now);
                }
            }
        }
        let closed_plugin_inspectors: Vec<(String, Visible)> = inspectors
            .iter()
            .filter(|(id, v)| {
                v.context.starts_with(PLUGIN_INSPECTOR_PREFIX)
                    && !hosts.get(&v.plugin).is_some_and(|h| h.inspector_active(id))
            })
            .map(|(id, v)| (id.clone(), v.clone()))
            .collect();
        for (id, v) in closed_plugin_inspectors {
            inspectors.remove(&id);
            if !inspectors.values().any(|other| other.context == v.context) {
                if drafts.remove(&v.context).is_some() {
                    if let Some(host) = hosts.get(&v.plugin) {
                        let _ = host.send(event("willDisappear", &v, &device));
                    }
                    current.remove(&v.context);
                    configured.remove(&v.context);
                    if !current.values().any(|seen| seen.plugin == v.plugin)
                        && !subscriptions.keys().any(|(pid, _)| pid == &v.plugin)
                    {
                        idle.insert(v.plugin.clone(), Instant::now());
                    }
                }
                let _ = reply.send(Reply::PluginOptionsRefresh(v.plugin));
            }
        }
        let evicted = idle
            .iter()
            .filter(|(id, at)| {
                hosts.contains_key(*id) && idle_evictable(id, at.elapsed(), &subscriptions)
            })
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        for id in evicted {
            hosts.remove(&id);
            fail_actions(&mut pending_actions, &id, "Plugin terminé");
            sessions.remove(&id);
            ack_capable.remove(&id);
            states.lock().unwrap().mark_disconnected(&id);
        }
        idle.retain(|id, _| hosts.contains_key(id));
        {
            let mut opened = folder.lock().unwrap();
            if opened
                .as_ref()
                .is_some_and(|f| !hosts.contains_key(&f.plugin))
            {
                *opened = None;
            }
        }
    }
    // Host::drop termine tout l'arbre de chaque processus.
}
#[cfg(all(test, windows))]
#[path = "plugin_block_native_tests.rs"]
mod native_pi_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Config, PluginBinding};

    /// Une touche à action de plugin renvoyait tous ses contextes 20 fois par seconde.
    #[test]
    fn an_unchanged_page_is_sent_once() {
        let action = |on: bool| Step::PluginAction {
            plugin: "com.test".into(),
            action: "com.test.action".into(),
            settings: json!({ "on": on }),
            label: String::new(),
        };
        let mut config = Config::default();
        config.keys_mut()[0].steps = vec![action(true)];
        let mut manager = Manager::still(vec![], &config);
        let (tx, rx) = mpsc::channel();
        manager.tx = tx;
        manager.conditions_external = true;
        let syncs = || {
            rx.try_iter()
                .filter(|r| matches!(r, Request::Sync(..)))
                .count()
        };
        manager.sync(&config);
        assert_eq!(syncs(), 1);
        for _ in 0..20 {
            manager.sync(&config);
        }
        assert_eq!(syncs(), 0, "page inchangée");
        config.keys_mut()[0].steps = vec![action(false)];
        manager.sync(&config);
        assert_eq!(syncs(), 1, "réglage modifié");
        config.keys_mut()[1].plugin = Some(PluginBinding {
            plugin: "com.test".into(),
            action: "com.test.action".into(),
            settings: json!({}),
            state: 0,
        });
        manager.sync(&config);
        assert_eq!(syncs(), 1, "touche ajoutée");
        manager.sync_settings(&config, "contexte", false);
        assert_eq!(syncs(), 1, "réglage venu du plugin");
        manager.synced.as_mut().unwrap().at -= SyncedPage::REFRESH;
        manager.sync(&config);
        assert_eq!(syncs(), 1, "rappel périodique");
    }

    // Fake Node WS plugin: no hardware, no OLED VM. Exercise the actual Host socket.
    fn ack_fixture(mode: &str) -> Result<Vec<String>, String> {
        ack_fixture_with_engine(mode, None).map(|result| result.unwrap_or_default())
    }
    fn ack_fixture_with_engine(
        mode: &str,
        auto_on: Option<bool>,
    ) -> Result<Option<Vec<String>>, String> {
        let source =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &source,
            &std::fs::read(source.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("action-ack.js");
        let body = r#"
const args=process.argv.slice(2), get=k=>args[args.indexOf(k)+1];
const ws=new WebSocket('ws://127.0.0.1:'+get('-port'));
const mode='SCENARIO'; let appeared=new Set();
ws.onopen=()=>ws.send(JSON.stringify({event:get('-registerEvent'),uuid:get('-pluginUUID')}));
ws.onmessage=e=>{const m=JSON.parse(e.data);
 if(m.event==='novydeckCapabilities' && m.payload.actionAck===1 && mode!=='legacy')
   ws.send(JSON.stringify({event:'novydeckCapabilities',payload:{actionAck:1}}));
 if(m.event==='willAppear') appeared.add(m.context);
 if(m.event!=='keyUp' || !m.payload.novydeckAction) return;
 const {version,requestId,source}=m.payload.novydeckAction;
 if(version!==1 || source!=='auto') throw Error('bad protocol');
 if(mode==='absent' || mode==='send-only') return;
 const ack={event:'novydeckActionAck',context:m.context,action:m.action,
   payload:{version:1,requestId,ok:mode!=='failure' && (mode!=='needs-context' || appeared.has(m.context)),ownedScreens:mode==='empty'?[]:['monitor-1']}};
 if(mode==='wrong') {ack.context='not-this-context';ws.send(JSON.stringify(ack));return;}
 if(mode==='duplicate') {ws.send(JSON.stringify(ack));ws.send(JSON.stringify(ack));return;}
 if(mode==='late') {setTimeout(()=>ws.send(JSON.stringify(ack)),5500);return;}
 if(mode==='crash') {ws.close();return;}
 ws.send(JSON.stringify(ack));
};
"#
        .replace("SCENARIO", mode);
        std::fs::write(&script, body).unwrap();
        plugin.folder = dir.path().into();
        plugin.runtime = crate::plugins::Runtime::Node(script);
        let mut manager = Manager::new(vec![plugin.clone()]);
        let mut config = Config::default();
        config.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: plugin.uuid.clone(),
            action: plugin.actions[0].uuid.clone(),
            settings: json!({}),
            state: 0,
        });
        manager.sync(&config);
        let visible = manager.visible().values().next().unwrap().clone();
        let result = if let Some(on) = auto_on {
            let mut key = crate::model::Key::default();
            key.steps = vec![crate::model::Step::PluginAction {
                plugin: plugin.uuid.clone(),
                action: plugin.actions[0].uuid.clone(),
                label: String::new(),
                settings: json!({}),
            }];
            key.runtime_id = Some("fixture-auto".into());
            key.runtime_auto = Some(("fixture".into(), "page".into(), 0, on));
            let (events, rx) = mpsc::channel();
            let engine = crate::engine::Engine::new(events);
            assert!(engine.start(key, false, 0, Default::default()));
            let finished = std::iter::from_fn(|| rx.recv_timeout(Duration::from_secs(10)).ok())
                .find_map(|event| match event {
                    crate::Event::PluginAutomationFinished { ok, .. } => Some(ok),
                    _ => None,
                })
                .expect("Engine must finish automation");
            if finished {
                Ok(None)
            } else {
                Err("Automation failed".into())
            }
        } else {
            let (sender, receiver) = mpsc::channel();
            manager
                .tx
                .send(Request::VirtualAck(visible, sender))
                .unwrap();
            receiver
                .recv_timeout(Duration::from_secs(8))
                .unwrap()
                .map(Some)
        };
        drop(manager);
        result
    }

    #[test]
    fn virtual_ack_requires_matching_authenticated_plugin_response() {
        assert_eq!(ack_fixture("correct").unwrap(), vec!["monitor-1"]);
        assert_eq!(ack_fixture("duplicate").unwrap(), vec!["monitor-1"]);
        for mode in ["failure", "wrong", "absent", "late", "crash", "legacy"] {
            assert!(ack_fixture(mode).is_err(), "{mode} must not succeed");
        }
    }

    #[test]
    fn automatic_action_announces_context_before_press() {
        // Real OLED plugin refuses a press on a context it never saw (UNKNOWN_CONTEXT).
        assert!(ack_fixture_with_engine("needs-context", Some(true)).is_ok());
        assert!(ack_fixture("needs-context").is_ok());
    }

    #[test]
    fn engine_automation_requires_effect_ack_not_just_websocket_send() {
        assert!(ack_fixture_with_engine("correct", Some(true)).is_ok());
        assert!(ack_fixture_with_engine("empty", Some(true)).is_err());
        assert!(ack_fixture_with_engine("failure", Some(true)).is_err());
        assert!(ack_fixture_with_engine("send-only", Some(true)).is_err());
        assert!(ack_fixture_with_engine("legacy", Some(true)).is_err());
        assert!(ack_fixture_with_engine("correct", Some(false)).is_ok());
        assert!(ack_fixture_with_engine("failure", Some(false)).is_err());
    }

    #[test]
    fn ack_payload_is_bounded_and_errors_do_not_leak_plugin_text() {
        let malformed = json!({"payload":{"ok":true,"ownedScreens":["" ]}});
        assert!(action_ack_result(&malformed).is_err());
        let failure = json!({"payload":{"ok":false,"ownedScreens":[],"error":"SECRET"}});
        assert!(!action_ack_result(&failure).unwrap_err().contains("SECRET"));
        let oversized = json!({"payload":{"ok":true,"ownedScreens":vec!["screen"; 33]}});
        assert!(action_ack_result(&oversized).is_err());
    }

    #[test]
    fn atelier_options_start_only_selected_plugin_and_wait_for_registration() {
        let source =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut ha = crate::plugins::parse(
            &source,
            &std::fs::read(source.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let mut other = ha.clone();
        other.uuid = "test.novydeck.unrelated".into();
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("ha-options.js");
        std::fs::write(&script, r#"
const args=process.argv.slice(2), get=k=>args[args.indexOf(k)+1];
const ws=new WebSocket('ws://127.0.0.1:'+get('-port'));
let ready=false;
ws.onopen=()=>ws.send(JSON.stringify({event:get('-registerEvent'),uuid:get('-pluginUUID')}));
ws.onmessage=e=>{const m=JSON.parse(e.data);
 if(m.event==='novydeckCapabilities' && m.payload.pluginStates===1)ready=true;
 if(m.event==='novydeckStateOptions' && ready)
  ws.send(JSON.stringify({event:'novydeckStateOptions',payload:{key:m.payload.key,requestId:m.payload.requestId,options:[{id:'binary_sensor.presence',label:'Présence bureau'}]}}));
};
"#).unwrap();
        ha.folder = dir.path().into();
        ha.runtime = crate::plugins::Runtime::Node(script);
        ha.states = vec![crate::plugin_states::PluginStateDecl {
            key: "ha.entity".into(),
            value_type: crate::plugin_states::PluginStateType::Text,
            label: crate::plugin_states::PluginStateLabel {
                fr: "État".into(),
                en: "State".into(),
            },
            unit: None,
            instance_selector: Some("home_assistant_entity".into()),
        }];
        let id = ha.uuid.clone();
        let manager = Manager::new(vec![ha, other]);
        let registry = manager.state_registry();
        assert!(!registry.lock().unwrap().is_connected(&id));
        manager.request_state_options(
            &id,
            "ha.entity",
            crate::plugin_states::state_options_request_event("ha.entity", "atelier-1"),
        );
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut registered = false;
        loop {
            assert!(
                Instant::now() < deadline,
                "options lost before registration"
            );
            match manager.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(Reply::Message(plugin, value)) if plugin == id => {
                    if value["event"] == "registerPlugin" {
                        registered = true;
                    }
                    if value["event"] == "novydeckStateOptions" {
                        assert!(registered);
                        assert_eq!(value["payload"]["requestId"], "atelier-1");
                        assert_eq!(
                            value["payload"]["options"][0]["id"],
                            "binary_sensor.presence"
                        );
                        assert!(registry.lock().unwrap().is_connected(&id));
                        break;
                    }
                }
                Ok(Reply::Error(_, error)) => panic!("plugin startup: {error}"),
                _ => {}
            }
        }
        // No visible binding, no saved profile and no subscription were necessary.
        assert!(manager.visible().is_empty());
        assert!(!registry
            .lock()
            .unwrap()
            .is_connected("test.novydeck.unrelated"));
        assert!(registry.lock().unwrap().is_connected(&id));
        manager.control().pause_plugin(&id).unwrap();
        assert!(!registry.lock().unwrap().is_connected(&id));
        manager.control().resume_plugin(&id).unwrap();
        manager.request_state_options(
            &id,
            "ha.entity",
            crate::plugin_states::state_options_request_event("ha.entity", "atelier-2"),
        );
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            assert!(Instant::now() < deadline, "reconnect options lost");
            match manager.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(Reply::Message(plugin, value))
                    if plugin == id && value["event"] == "novydeckStateOptions" =>
                {
                    assert_eq!(value["payload"]["requestId"], "atelier-2");
                    break;
                }
                Ok(Reply::Error(_, error)) => panic!("reconnect: {error}"),
                _ => {}
            }
        }
    }

    #[test]
    fn condition_subscriptions_cover_nested_steps_and_remove_instances() {
        let mut config = Config::default();
        let state = |instance: &str| Condition::PluginState {
            plugin: "plugin-a".into(),
            key: "ha.entity".into(),
            instance: instance.into(),
            op: "equals".into(),
            value: json!("on"),
            for_seconds: 0,
        };
        config.keys_mut()[0].steps.push(Step::IfCondition {
            condition: Condition::All {
                conditions: vec![state("one")],
            },
            then_steps: vec![Step::WaitUntil {
                condition: Condition::Not {
                    condition: Box::new(state("two")),
                },
                timeout_ms: 1000,
                poll_ms: 100,
            }],
            else_steps: vec![],
        });
        let first = config_states(&config);
        assert_eq!(first[&("plugin-a".into(), "ha.entity".into())].len(), 2);
        config.keys_mut()[0].steps.clear();
        assert!(config_states(&config).is_empty());
    }

    #[test]
    fn condition_subscriptions_cover_automatic_path_toggle_and_only_active_profile() {
        let state = |plugin: &str| Condition::PluginState {
            plugin: plugin.into(),
            key: "presence".into(),
            instance: String::new(),
            op: "equals".into(),
            value: json!(true),
            for_seconds: 0,
        };
        let rule = |plugin: &str| Step::IfCondition {
            condition: state(plugin),
            then_steps: vec![],
            else_steps: vec![],
        };
        let mut config = Config::default();
        let mut other = config.profiles[0].clone();
        config.keys_mut()[0].automatic_steps = Some(vec![rule("auto-plugin")]);
        config.keys_mut()[1].steps = vec![Step::Toggle {
            a: vec![rule("toggle-plugin")],
            b: vec![],
        }];
        other.name = "inactif".into();
        other.keys[2].steps = vec![rule("inactive-plugin")];
        config.profiles.push(other);
        let found = config_states(&config);
        let ids = found
            .keys()
            .map(|(id, _)| id.as_str())
            .collect::<HashSet<_>>();
        assert_eq!(ids, HashSet::from(["auto-plugin", "toggle-plugin"]));
        config.active = 1;
        let found = config_states(&config);
        assert!(found.keys().any(|(id, _)| id == "inactive-plugin"));
        assert!(!found.keys().any(|(id, _)| id == "auto-plugin"));
    }

    #[test]
    fn referenced_plugin_is_never_idle_evicted() {
        let mut subs = StateSubscriptions::new();
        assert!(idle_evictable("p", Duration::from_secs(31), &subs));
        assert!(!idle_evictable("p", Duration::from_secs(5), &subs));
        subs.insert(("p".into(), "k".into()), HashSet::new());
        assert!(!idle_evictable("p", Duration::from_secs(3600), &subs));
        assert!(idle_evictable("q", Duration::from_secs(31), &subs));
    }

    #[test]
    fn dereferenced_condition_plugin_gets_an_idle_timer_and_becomes_evictable() {
        let hosts = vec!["p".to_string()];
        let mut idle = HashMap::new();
        refresh_idle(hosts.iter(), |_| true, &mut idle);
        assert!(idle.is_empty(), "référencé : aucune minuterie");
        // Condition retirée : plus référencé ni visible.
        refresh_idle(hosts.iter(), |_| false, &mut idle);
        let armed = *idle.get("p").expect("minuterie armée");
        let none = StateSubscriptions::new();
        assert!(idle_evictable("p", Duration::from_secs(31), &none));
        assert!(!idle_evictable("p", armed.elapsed(), &none));
        // Une nouvelle référence annule l'arrêt.
        refresh_idle(hosts.iter(), |_| true, &mut idle);
        assert!(idle.is_empty());
    }

    #[test]
    fn sync_conditions_overrides_applied_subscriptions() {
        let mut manager = Manager::new(vec![]);
        manager.sync_conditions(&Config::default());
        assert!(manager.conditions_external);
    }

    #[test]
    fn registry_is_shared_and_catalog_removal_clears_declarations() {
        let source =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &source,
            &std::fs::read(source.join("manifest.json")).unwrap(),
        )
        .unwrap();
        plugin.states = vec![crate::plugin_states::PluginStateDecl {
            key: "presence".into(),
            value_type: crate::plugin_states::PluginStateType::Bool,
            label: crate::plugin_states::PluginStateLabel {
                fr: "Présence".into(),
                en: "Presence".into(),
            },
            unit: None,
            instance_selector: None,
        }];
        let id = plugin.uuid.clone();
        let mut manager = Manager::new(vec![plugin]);
        let shared = manager.state_registry();
        assert!(shared
            .lock()
            .unwrap()
            .declaration(&id, "presence")
            .is_some());
        manager.set_catalog(vec![]);
        let deadline = Instant::now() + Duration::from_secs(2);
        while shared
            .lock()
            .unwrap()
            .declaration(&id, "presence")
            .is_some()
        {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    #[test]
    fn folder_ws_routes_only_live_owner_and_exact_selection() {
        let source =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &source,
            &std::fs::read(source.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let temp = tempfile::tempdir().unwrap();
        let script = temp.path().join("folder.js");
        std::fs::write(&script, r#"
const args=process.argv.slice(2), get=k=>args[args.indexOf(k)+1];
const ws=new WebSocket('ws://127.0.0.1:'+get('-port'));
ws.onopen=()=>ws.send(JSON.stringify({event:get('-registerEvent'),uuid:get('-pluginUUID')}));
ws.onmessage=e=>{let m=JSON.parse(e.data);
 if(m.event==='willAppear') {
  const payload={folderId:'folder:1',title:'Été',items:[{id:'0',label:'Soirée'}]};
  ws.send(JSON.stringify({event:'novydeckOpenFolder',context:'foreign',payload}));
  ws.send(JSON.stringify({event:'novydeckOpenFolder',context:m.context,action:'foreign',payload}));
  ws.send(JSON.stringify({event:'novydeckOpenFolder',context:m.context,payload}));
 }
 if(m.event==='novydeckFolderSelect')ws.send(JSON.stringify({event:'logMessage',context:m.context,payload:{message:JSON.stringify(m)}}));
};
"#).unwrap();
        plugin.folder = temp.path().into();
        plugin.runtime = crate::plugins::Runtime::Node(script);
        let manager = Manager::new(vec![plugin.clone()]);
        let mut config = Config::default();
        config.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: plugin.uuid.clone(),
            action: plugin.actions[0].uuid.clone(),
            settings: json!({}),
            state: 0,
        });
        let mut manager = manager;
        manager.sync(&config);
        let deadline = Instant::now() + Duration::from_secs(12);
        let opened = loop {
            if let Some(f) = manager.folder() {
                break f;
            }
            assert!(Instant::now() < deadline, "folder not opened");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(opened.items[0].label, "Soirée");
        manager.select_folder("folder:1", opened.generation.wrapping_add(1), 0, "0");
        manager.select_folder("old", opened.generation, 0, "0");
        manager.select_folder("folder:1", opened.generation, 0, "forged");
        manager.select_folder("folder:1", opened.generation, 0, "0");
        let deadline = Instant::now() + Duration::from_secs(12);
        let mut selections = 0;
        while Instant::now() < deadline {
            match manager.rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Reply::Message(_, v)) if v["event"] == "logMessage" => {
                    let routed: Value =
                        serde_json::from_str(v["payload"]["message"].as_str().unwrap()).unwrap();
                    assert_eq!(
                        routed["payload"],
                        json!({"folderId":"folder:1","itemId":"0","index":0})
                    );
                    assert_eq!(routed["context"], opened.context);
                    selections += 1;
                    break;
                }
                _ => {}
            }
        }
        assert_eq!(selections, 1);
        assert!(manager.folder().is_none());
    }
    #[test]
    fn folder_ws_isolates_foreign_plugin_and_bumps_generation_on_reopen() {
        let source =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin_a = crate::plugins::parse(
            &source,
            &std::fs::read(source.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let mut plugin_b = plugin_a.clone();
        plugin_b.uuid = "com.novydeck.test.foreign".into();
        plugin_b.actions[0].uuid = "com.novydeck.test.foreign.action".into();
        let temp = tempfile::tempdir().unwrap();
        let script_a = temp.path().join("folder_a.js");
        std::fs::write(&script_a, r#"
const args=process.argv.slice(2), get=k=>args[args.indexOf(k)+1];
const ws=new WebSocket('ws://127.0.0.1:'+get('-port'));
ws.onopen=()=>ws.send(JSON.stringify({event:get('-registerEvent'),uuid:get('-pluginUUID')}));
ws.onmessage=e=>{let m=JSON.parse(e.data);
 if(m.event==='willAppear'){
  ws.send(JSON.stringify({event:'novydeckOpenFolder',context:m.context,payload:{folderId:'ha-folder:1',title:'Salon',closeOnSelect:true,maxItems:200,items:[{id:'0',label:'Soirée',active:false}]}}));
 }
 if(m.event==='novydeckFolderSelect')ws.send(JSON.stringify({event:'logMessage',context:m.context,payload:{message:JSON.stringify(m)}}));
};
"#).unwrap();
        let script_b = temp.path().join("folder_b.js");
        std::fs::write(&script_b, r#"
const args=process.argv.slice(2), get=k=>args[args.indexOf(k)+1];
const ws=new WebSocket('ws://127.0.0.1:'+get('-port'));
ws.onopen=()=>ws.send(JSON.stringify({event:get('-registerEvent'),uuid:get('-pluginUUID')}));
ws.onmessage=e=>{let m=JSON.parse(e.data);
 if(m.event==='willAppear'){
  ws.send(JSON.stringify({event:'novydeckCloseFolder',context:m.context,payload:{folderId:'ha-folder:1'}}));
  ws.send(JSON.stringify({event:'novydeckOpenFolder',context:m.context,payload:{folderId:'b:1',title:'Foreign',items:[{id:'0',label:'Hijack'}]}}));
  setTimeout(()=>process.exit(0),150);
 }
};
"#).unwrap();
        plugin_a.folder = temp.path().into();
        plugin_a.runtime = crate::plugins::Runtime::Node(script_a);
        plugin_b.folder = temp.path().into();
        plugin_b.runtime = crate::plugins::Runtime::Node(script_b);
        let mut manager = Manager::new(vec![plugin_a.clone(), plugin_b.clone()]);
        let mut config_a = Config::default();
        config_a.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: plugin_a.uuid.clone(),
            action: plugin_a.actions[0].uuid.clone(),
            settings: json!({}),
            state: 0,
        });
        manager.sync(&config_a);
        let deadline = Instant::now() + Duration::from_secs(12);
        let opened_a = loop {
            if let Some(f) = manager.folder() {
                break f;
            }
            assert!(Instant::now() < deadline, "folder_a not opened");
            std::thread::sleep(Duration::from_millis(20));
        };
        let mut config_ab = config_a.clone();
        config_ab.keys_mut()[1].plugin = Some(PluginBinding {
            plugin: plugin_b.uuid.clone(),
            action: plugin_b.actions[0].uuid.clone(),
            settings: json!({}),
            state: 0,
        });
        manager.sync(&config_ab);
        let deadline = Instant::now() + Duration::from_secs(12);
        let (mut saw_rejected, mut saw_exited) = (false, false);
        while Instant::now() < deadline && !(saw_rejected && saw_exited) {
            if let Ok(Reply::Error(pid, msg)) = manager.rx.recv_timeout(Duration::from_millis(100))
            {
                if pid == plugin_b.uuid && msg.contains("autre plugin") {
                    saw_rejected = true;
                }
                if pid == plugin_b.uuid && msg.contains("terminé") {
                    saw_exited = true;
                }
            }
        }
        assert!(saw_rejected, "foreign plugin open was not rejected");
        assert!(saw_exited, "foreign plugin exit not observed");
        assert_eq!(manager.folder(), Some(opened_a.clone()));
        manager.sync(&Config::default());
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && manager.folder().is_some() {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(manager.folder().is_none());
        manager.sync(&config_a);
        let deadline = Instant::now() + Duration::from_secs(12);
        let reopened_a = loop {
            if let Some(f) = manager.folder() {
                break f;
            }
            assert!(Instant::now() < deadline, "folder_a not reopened");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(reopened_a.generation > opened_a.generation);
        manager.close_folder("ha-folder:1", opened_a.generation);
        manager.select_folder("ha-folder:1", opened_a.generation, 0, "0");
        manager.select_folder("ha-folder:1", reopened_a.generation, 0, "0");
        let deadline = Instant::now() + Duration::from_secs(12);
        let mut selections = 0;
        while Instant::now() < deadline {
            match manager.rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Reply::Message(_, v)) if v["event"] == "logMessage" => {
                    let routed: Value =
                        serde_json::from_str(v["payload"]["message"].as_str().unwrap()).unwrap();
                    assert_eq!(
                        routed["payload"],
                        json!({"folderId":"ha-folder:1","itemId":"0","index":0})
                    );
                    selections += 1;
                    break;
                }
                _ => {}
            }
        }
        assert_eq!(selections, 1);
        assert!(manager.folder().is_none());
    }
    #[test]
    fn shutdown_and_restart_budget_prevent_plugin_respawn() {
        assert!(may_restart(false, 0));
        assert!(may_restart(false, 2));
        assert!(!may_restart(false, 3));
        assert!(!may_restart(true, 0));
        assert_eq!(restart_delay(1), Duration::from_secs(5));
        assert_eq!(restart_delay(2), Duration::from_secs(10));
        assert_eq!(restart_delay(3), Duration::from_secs(20));
    }
    /// Le plugin plante pendant que sa fenêtre de réglages est ouverte : la fenêtre reste, le
    /// plugin repart sur la même liaison, et d'anciens réglages ne lui reviennent jamais.
    #[test]
    fn plugin_crash_keeps_the_settings_window_and_old_settings_never_come_back() {
        use tungstenite::Message;
        let fixture =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &fixture,
            &std::fs::read(fixture.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("pi.html"), "<html></html>").unwrap();
        std::fs::write(dir.path().join("crash.js"),r#"
const args=process.argv.slice(2),val=k=>args[args.indexOf(k)+1];
const ws=new WebSocket(`ws://127.0.0.1:${val('-port')}`);
ws.addEventListener('open',()=>ws.send(JSON.stringify({event:val('-registerEvent'),uuid:val('-pluginUUID')})));
ws.addEventListener('message',m=>{let v=JSON.parse(m.data);let s=v.payload&&v.payload.settings;if(v.event==='willAppear'||v.event==='didReceiveSettings')ws.send(JSON.stringify({event:'logMessage',context:v.context,payload:{message:v.event,settings:s}}));if(v.event==='didReceiveSettings'&&s.crash)setTimeout(()=>process.exit(3),100);});
"#).unwrap();
        plugin.folder = dir.path().into();
        plugin.runtime = crate::plugins::Runtime::Node(dir.path().join("crash.js"));
        plugin.actions[0].inspector = Some("pi.html".into());
        let manager = Manager::new(vec![plugin.clone()]);
        let (ack, wait) = mpsc::channel();
        manager.tx.send(Request::SimulateInspectors(ack)).unwrap();
        wait.recv_timeout(Duration::from_secs(2)).unwrap();
        let context = "novydeck-inspector-block-crash";
        let sessions = || {
            let (tx, rx) = mpsc::channel();
            manager.tx.send(Request::TestSessions(tx)).unwrap();
            rx.recv_timeout(Duration::from_secs(3)).unwrap()
        };
        manager
            .open_virtual_inspector(Visible {
                context: context.into(),
                plugin: plugin.uuid.clone(),
                action: plugin.actions[0].uuid.clone(),
                index: 0,
                settings: json!({"n":0}),
                state: 0,
            })
            .unwrap();
        let before = sessions();
        assert_eq!(before.len(), 1);
        // Attend un message du plugin, en notant tout ce qu'il a reçu entre-temps.
        let wait_for = |event: &str, settings: Value| {
            let until = Instant::now() + Duration::from_secs(12);
            let mut seen = Vec::new();
            while Instant::now() < until {
                if let Ok(Reply::Message(_, v)) =
                    manager.rx.recv_timeout(Duration::from_millis(200))
                {
                    if v["event"] == "logMessage" {
                        seen.push(v["payload"].clone());
                        if v["payload"]["message"] == event && v["payload"]["settings"] == settings
                        {
                            return seen;
                        }
                    }
                }
            }
            panic!("{event} {settings} jamais reçu : {seen:?}");
        };
        wait_for("willAppear", json!({"n":0}));
        let (mut page, _) =
            tungstenite::connect(format!("ws://127.0.0.1:{}", before[0].2)).unwrap();
        let send = |page: &mut tungstenite::WebSocket<_>, message: Value| {
            page.send(Message::Text(message.to_string().into()))
                .unwrap()
        };
        send(
            &mut page,
            json!({"event":"registerPropertyInspector","uuid":before[0].0}),
        );
        // Deux enregistrements de suite ; l'application rejoue le premier, déjà dépassé.
        send(&mut page, json!({"event":"setSettings","payload":{"n":1}}));
        send(&mut page, json!({"event":"setSettings","payload":{"n":2}}));
        wait_for("didReceiveSettings", json!({"n":2}));
        manager.virtual_settings(context, json!({"n":1}));
        send(&mut page, json!({"event":"setSettings","payload":{"n":3}}));
        let seen = wait_for("didReceiveSettings", json!({"n":3}));
        assert_eq!(seen.len(), 1, "anciens réglages renvoyés : {seen:?}");
        // Plantage : même fenêtre, même liaison, plugin relancé avec les derniers réglages.
        send(
            &mut page,
            json!({"event":"setSettings","payload":{"n":4,"crash":true}}),
        );
        wait_for("willAppear", json!({"n":4,"crash":true}));
        assert_eq!(sessions(), before);
        send(&mut page, json!({"event":"setSettings","payload":{"n":5}}));
        wait_for("didReceiveSettings", json!({"n":5}));
        manager.close_virtual_inspector(context).unwrap();
        assert!(sessions().is_empty());
    }
    #[test]
    fn looks_follow_the_key_without_flooding_the_page() {
        let v = Visible {
            context: "a".into(),
            plugin: "com.novydeck.x".into(),
            action: "com.novydeck.x.y".into(),
            index: 0,
            settings: json!({}),
            state: 0,
        };
        let mut looks = Looks::default();
        let t = Instant::now();
        let image = |i: &str| json!({"event":"setImage","payload":{"image":i}});
        looks.note(&v, &image("data:image/png;base64,AA"));
        looks.note(&v, &json!({"event":"setTitle","payload":{"title":"42"}}));
        assert_eq!(
            looks.due(t),
            [(
                "a".to_owned(),
                json!({"image":"data:image/png;base64,AA","title":"42"})
            )]
        );
        assert!(looks.due(t + Duration::from_secs(1)).is_empty());
        // Animation : la dernière image part au rythme prévu, pas à chaque envoi.
        looks.note(&v, &image("data:image/png;base64,BB"));
        assert_eq!(looks.due(t + Looks::PACE).len(), 1);
        looks.note(&v, &image("data:image/png;base64,CC"));
        assert!(looks
            .due(t + Looks::PACE + Duration::from_millis(1))
            .is_empty());
        assert_eq!(
            looks.due(t + Looks::PACE * 2)[0].1["image"],
            "data:image/png;base64,CC"
        );
        // Un autre état de la touche ne se voit pas ; une adresse ou une image énorme non plus.
        looks.note(
            &v,
            &json!({"event":"setImage","payload":{"image":"data:image/png;base64,DD","state":1}}),
        );
        assert!(looks.due(t + Duration::from_secs(9)).is_empty());
        for refused in [
            "https://example.com/x.png".to_owned(),
            format!("data:image/png;base64,{}", "A".repeat(Looks::MAX_IMAGE)),
        ] {
            looks.note(&v, &image(&refused));
            assert_eq!(looks.seen["a"].image, None);
        }
        // Une fenêtre qui s'ouvre reçoit la touche telle qu'elle est ; une touche retirée s'oublie.
        looks.due(t + Duration::from_secs(20));
        looks.touch("a");
        assert_eq!(looks.due(t + Duration::from_secs(30)).len(), 1);
        looks.keep(&HashMap::new());
        assert!(looks.seen.is_empty());
    }
    #[test]
    fn settings_page_shows_its_key_live_and_presses_only_it() {
        use tungstenite::Message;
        let fixture =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &fixture,
            &std::fs::read(fixture.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("pi.html"), "<html></html>").unwrap();
        std::fs::write(dir.path().join("witness.js"),r#"
const args=process.argv.slice(2),val=k=>args[args.indexOf(k)+1];
const ws=new WebSocket(`ws://127.0.0.1:${val('-port')}`);
const say=(event,context,payload)=>ws.send(JSON.stringify({event,context,payload}));
ws.addEventListener('open',()=>ws.send(JSON.stringify({event:val('-registerEvent'),uuid:val('-pluginUUID')})));
ws.addEventListener('message',m=>{let v=JSON.parse(m.data);
if(v.event==='willAppear')say('setImage',v.context,{image:'data:image/png;base64,AA'});
if(v.event==='keyDown'||v.event==='keyUp')say('setTitle',v.context,{title:v.event+' '+v.context});});
"#).unwrap();
        plugin.folder = dir.path().into();
        plugin.uuid = "com.novydeck.witness".into();
        plugin.runtime = crate::plugins::Runtime::Node(dir.path().join("witness.js"));
        plugin.actions[0].inspector = Some("pi.html".into());
        let manager = Manager::new(vec![plugin.clone()]);
        let (ack, wait) = mpsc::channel();
        manager.tx.send(Request::SimulateInspectors(ack)).unwrap();
        wait.recv_timeout(Duration::from_secs(2)).unwrap();
        let context = "novydeck-inspector-block-live";
        for (index, context) in [context, "novydeck-inspector-block-other"]
            .into_iter()
            .enumerate()
        {
            manager
                .open_virtual_inspector(Visible {
                    context: context.into(),
                    plugin: plugin.uuid.clone(),
                    action: plugin.actions[0].uuid.clone(),
                    index,
                    settings: json!({}),
                    state: 0,
                })
                .unwrap();
        }
        let (tx, rx) = mpsc::channel();
        manager.tx.send(Request::TestSessions(tx)).unwrap();
        let sessions = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        let (id, _, port) = sessions.iter().find(|(_, c, _)| c == context).unwrap();
        let (mut page, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}")).unwrap();
        if let tungstenite::stream::MaybeTlsStream::Plain(stream) = page.get_ref() {
            stream
                .set_read_timeout(Some(Duration::from_secs(12)))
                .unwrap();
        }
        let mut say = |page: &mut tungstenite::WebSocket<_>, message: Value| {
            page.send(Message::Text(message.to_string().into()))
                .unwrap();
        };
        say(
            &mut page,
            json!({"event":"registerPropertyInspector","uuid":id}),
        );
        let mut next = |page: &mut tungstenite::WebSocket<_>| loop {
            if let Message::Text(text) = page.read().unwrap() {
                let message: Value = serde_json::from_str(&text).unwrap();
                if message["event"] == "novydeckPreview" {
                    assert_eq!(message["context"], context);
                    assert!(message.get("__pi").is_none());
                    return message["payload"].clone();
                }
            }
        };
        assert_eq!(next(&mut page)["image"], "data:image/png;base64,AA");
        // Le contexte annoncé par la page est ignoré : elle n'essaie que sa propre touche.
        say(
            &mut page,
            json!({"event":"novydeckPress","context":"novydeck-inspector-block-other"}),
        );
        let mut title = Value::Null;
        while title != json!(format!("keyUp {context}")) {
            title = next(&mut page)["title"].clone();
        }
    }
    #[test]
    fn draft_inspectors_are_independent_and_survive_sync_without_keypress() {
        use tungstenite::Message;
        let fixture =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &fixture,
            &std::fs::read(fixture.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("pi.html"), "<html></html>").unwrap();
        std::fs::write(dir.path().join("witness.js"),r#"
const args=process.argv.slice(2),val=k=>args[args.indexOf(k)+1];
const ws=new WebSocket(`ws://127.0.0.1:${val('-port')}`);
ws.addEventListener('open',()=>ws.send(JSON.stringify({event:val('-registerEvent'),uuid:val('-pluginUUID')})));
ws.addEventListener('message',m=>{let v=JSON.parse(m.data);if(v.event==='willAppear'||v.event==='willDisappear'||v.event==='keyDown'||v.event==='didReceiveSettings')ws.send(JSON.stringify({event:'logMessage',context:v.context,payload:{message:v.event,settings:v.payload.settings}}));});
"#).unwrap();
        plugin.folder = dir.path().into();
        plugin.runtime = crate::plugins::Runtime::Node(dir.path().join("witness.js"));
        plugin.actions[0].inspector = Some("pi.html".into());
        let manager = Manager::new(vec![plugin.clone()]);
        let (ack, wait) = mpsc::channel();
        manager.tx.send(Request::SimulateInspectors(ack)).unwrap();
        wait.recv_timeout(Duration::from_secs(2)).unwrap();
        let contexts = ["novydeck-inspector-block-a", "novydeck-inspector-block-b"];
        let sessions = || {
            let (tx, rx) = mpsc::channel();
            manager.tx.send(Request::TestSessions(tx)).unwrap();
            rx.recv_timeout(Duration::from_secs(3)).unwrap()
        };
        for (i, ctx) in contexts.iter().enumerate() {
            manager
                .open_virtual_inspector(Visible {
                    context: (*ctx).into(),
                    plugin: plugin.uuid.clone(),
                    action: plugin.actions[0].uuid.clone(),
                    index: i,
                    settings: if i == 0 {
                        Value::Null
                    } else {
                        json!({"value":2})
                    },
                    state: 0,
                })
                .unwrap();
        }
        let initial = sessions();
        assert_eq!(initial.len(), 2);
        let (first, _, port) = initial
            .iter()
            .find(|(_, ctx, _)| ctx == contexts[0])
            .unwrap()
            .clone();
        let (second, _, _) = initial
            .iter()
            .find(|(_, ctx, _)| ctx == contexts[1])
            .unwrap()
            .clone();
        // A test seam simulates ONLY WebView spawn; real Host HTTP path, registry, random sessions and sockets are used.
        let mut peers = Vec::new();
        for id in [&first, &second] {
            let (mut ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}")).unwrap();
            ws.send(Message::Text(
                json!({"event":"registerPropertyInspector","uuid":id})
                    .to_string()
                    .into(),
            ))
            .unwrap();
            peers.push(ws);
        }
        peers[0].send(Message::Text(json!({"event":"setSettings","action":"foreign.action","payload":{"rejected":true}}).to_string().into())).unwrap();
        for (index, settings) in [(0, json!({"x":10})), (1, json!({"x":20}))] {
            peers[index]
                .send(Message::Text(
                    json!({"event":"setSettings","context":"wrong","payload":settings})
                        .to_string()
                        .into(),
                ))
                .unwrap();
        }
        let until = Instant::now() + Duration::from_secs(12);
        let mut changed = HashMap::new();
        let mut appeared = HashSet::new();
        let mut foreign_rejected = false;
        while Instant::now() < until
            && (changed.len() < 2 || appeared.len() < 2 || !foreign_rejected)
        {
            match manager.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(Reply::Message(_, v)) if v["event"] == "setSettings" => {
                    changed.insert(
                        v["context"].as_str().unwrap().to_owned(),
                        v["payload"].clone(),
                    );
                }
                Ok(Reply::Message(_, v))
                    if v["event"] == "logMessage" && v["payload"]["message"] == "willAppear" =>
                {
                    appeared.insert(v["context"].as_str().unwrap().to_owned());
                }
                Ok(Reply::Message(_, v)) if v["event"] == "logMessage" => {
                    assert_ne!(v["payload"]["message"], "keyDown");
                }
                Ok(Reply::Error(_, e)) if e.contains("Action étrangère") => {
                    foreign_rejected = true;
                }
                Ok(Reply::Error(_, e)) => panic!("unexpected: {e}"),
                _ => {}
            }
        }
        assert!(foreign_rejected);
        assert_eq!(appeared.len(), 2);
        assert_eq!(changed[contexts[0]], json!({"x":10}));
        assert_eq!(changed[contexts[1]], json!({"x":20}));
        let mut config = Config::default();
        manager
            .tx
            .send(Request::Sync(
                visible(&config),
                virtual_bindings(&config),
                None,
            ))
            .unwrap();
        assert_eq!(
            sessions().len(),
            2,
            "sync with no applied blocks must preserve drafts"
        );
        manager
            .open_virtual_inspector(Visible {
                context: contexts[0].into(),
                plugin: plugin.uuid.clone(),
                action: plugin.actions[0].uuid.clone(),
                index: 0,
                settings: Value::Null,
                state: 0,
            })
            .unwrap();
        assert_eq!(sessions().len(), 2, "repeated open must reuse existing PI");
        manager.close_virtual_inspector(contexts[0]).unwrap();
        assert_eq!(sessions().len(), 1);
        peers[0]
            .send(Message::Text(
                json!({"event":"setSettings","payload":{"stale":true}})
                    .to_string()
                    .into(),
            ))
            .ok();
        manager
            .open_virtual_inspector(Visible {
                context: contexts[0].into(),
                plugin: plugin.uuid.clone(),
                action: plugin.actions[0].uuid.clone(),
                index: 0,
                settings: Value::Null,
                state: 0,
            })
            .unwrap();
        let reopened = sessions();
        assert_eq!(reopened.len(), 2);
        assert!(!reopened.iter().any(|(id, _, _)| id == &first));
        assert!(reopened.iter().any(|(id, _, _)| id == &second));
        for i in 2..4 {
            manager
                .open_virtual_inspector(Visible {
                    context: format!("novydeck-inspector-block-{i}"),
                    plugin: plugin.uuid.clone(),
                    action: plugin.actions[0].uuid.clone(),
                    index: i,
                    settings: Value::Null,
                    state: 0,
                })
                .unwrap();
        }
        assert_eq!(sessions().len(), 4);
        manager
            .open_virtual_inspector(Visible {
                context: "novydeck-inspector-block-overflow".into(),
                plugin: plugin.uuid.clone(),
                action: plugin.actions[0].uuid.clone(),
                index: 4,
                settings: Value::Null,
                state: 0,
            })
            .unwrap();
        assert_eq!(sessions().len(), 4);
        let deadline = Instant::now() + Duration::from_secs(4);
        let mut limited = false;
        while Instant::now() < deadline {
            if let Ok(Reply::Error(_, e)) = manager.rx.recv_timeout(Duration::from_millis(100)) {
                if e.contains("quatre inspecteurs") {
                    limited = true;
                    break;
                }
            }
        }
        assert!(limited);
        config.page = "main".into(); // no applied plugin binding or physical key was required
    }
    #[test]
    fn pause_targets_one_plugin_and_blocks_virtual_restart() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let first = crate::plugins::parse(
            &folder,
            &std::fs::read(folder.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let mut second = first.clone();
        second.uuid = "test.other.fixture".into();
        let mut manager = Manager::new(vec![first.clone(), second.clone()]);
        let mut config = Config::default();
        for (index, p) in [first.clone(), second.clone()].iter().enumerate() {
            config.keys_mut()[index].plugin = Some(PluginBinding {
                plugin: p.uuid.clone(),
                action: p.actions[0].uuid.clone(),
                settings: json!({}),
                state: 0,
            });
        }
        manager.sync(&config);
        let until = Instant::now() + Duration::from_secs(20);
        let mut registered = 0;
        while registered < 2 && Instant::now() < until {
            if let Ok(Reply::Message(_, value)) =
                manager.rx.recv_timeout(Duration::from_millis(200))
            {
                if value["event"] == "registerPlugin" {
                    registered += 1;
                }
            }
        }
        assert_eq!(registered, 2, "both fixtures must be active before pause");
        let control = manager.control();
        control.pause_plugin(&first.uuid).unwrap();
        let first_visible = manager
            .visible()
            .values()
            .find(|v| v.plugin == first.uuid)
            .unwrap()
            .clone();
        let second_visible = manager
            .visible()
            .values()
            .find(|v| v.plugin == second.uuid)
            .unwrap()
            .clone();
        manager.tx.send(Request::Virtual(first_visible)).unwrap();
        assert!(
            matches!(manager.rx.recv_timeout(Duration::from_secs(3)),Ok(Reply::Error(id,e)) if id==first.uuid && e.contains("suspendu"))
        );
        manager.tx.send(Request::Virtual(second_visible)).unwrap();
        let until = Instant::now() + Duration::from_secs(6);
        let mut survived = false;
        while Instant::now() < until {
            if let Ok(Reply::Message(id, value)) =
                manager.rx.recv_timeout(Duration::from_millis(200))
            {
                if id == second.uuid && value["event"] == "setTitle" {
                    survived = true;
                    break;
                }
            }
        }
        assert!(survived, "other plugin must keep responding");
        control.resume_plugin(&first.uuid).unwrap();
    }
    #[test]
    fn resume_reports_start_failure_to_caller() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let first = crate::plugins::parse(
            &folder,
            &std::fs::read(folder.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let mut second = first.clone();
        second.uuid = "test.other.fixture".into();
        let mut manager = Manager::new(vec![first.clone(), second.clone()]);
        let mut config = Config::default();
        for (index, p) in [&first, &second].iter().enumerate() {
            config.keys_mut()[index].plugin = Some(PluginBinding {
                plugin: p.uuid.clone(),
                action: p.actions[0].uuid.clone(),
                settings: json!({}),
                state: 0,
            });
        }
        manager.sync(&config);
        let until = Instant::now() + Duration::from_secs(20);
        let mut registered = 0;
        while registered < 2 && Instant::now() < until {
            if let Ok(Reply::Message(_, v)) = manager.rx.recv_timeout(Duration::from_millis(200)) {
                if v["event"] == "registerPlugin" {
                    registered += 1;
                }
            }
        }
        assert_eq!(registered, 2);
        let control = manager.control();
        control.pause_plugin(&first.uuid).unwrap();
        let mut broken = first.clone();
        broken.runtime = crate::plugins::Runtime::Exe(folder.join("nonexistent-runtime-code.exe"));
        manager.set_catalog(vec![broken, second.clone()]);
        assert!(
            control.resume_plugin(&first.uuid).is_err(),
            "failed start must fail ack"
        );
        let v = manager
            .visible()
            .values()
            .find(|v| v.plugin == second.uuid)
            .unwrap()
            .clone();
        manager.tx.send(Request::Virtual(v)).unwrap();
        let until = Instant::now() + Duration::from_secs(6);
        let mut survived = false;
        while Instant::now() < until {
            if let Ok(Reply::Message(id, value)) =
                manager.rx.recv_timeout(Duration::from_millis(200))
            {
                if id == second.uuid && value["event"] == "setTitle" {
                    survived = true;
                    break;
                }
            }
        }
        assert!(survived, "other plugin remains alive");
    }
    #[test]
    fn abandoned_pause_ack_does_not_suspend_plugin() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let first = crate::plugins::parse(
            &folder,
            &std::fs::read(folder.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let mut second = first.clone();
        second.uuid = "test.other.fixture".into();
        let mut manager = Manager::new(vec![first.clone(), second.clone()]);
        let mut config = Config::default();
        for (index, p) in [&first, &second].iter().enumerate() {
            config.keys_mut()[index].plugin = Some(PluginBinding {
                plugin: p.uuid.clone(),
                action: p.actions[0].uuid.clone(),
                settings: json!({}),
                state: 0,
            });
        }
        manager.sync(&config);
        let until = Instant::now() + Duration::from_secs(20);
        let mut registered = 0;
        while registered < 2 && Instant::now() < until {
            if let Ok(Reply::Message(_, v)) = manager.rx.recv_timeout(Duration::from_millis(200)) {
                if v["event"] == "registerPlugin" {
                    registered += 1;
                }
            }
        }
        assert_eq!(registered, 2);
        let (tx, rx) = mpsc::channel();
        drop(rx);
        manager
            .tx
            .send(Request::Pause(
                first.uuid.clone(),
                tx,
                std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            ))
            .unwrap();
        let (barrier, wait) = mpsc::channel();
        manager
            .tx
            .send(Request::Resume(first.uuid.clone(), barrier))
            .unwrap();
        assert!(
            wait.recv_timeout(Duration::from_secs(10)).unwrap().is_err(),
            "abandoned pause must not persist"
        );
        for p in [&first, &second] {
            let v = manager
                .visible()
                .values()
                .find(|v| v.plugin == p.uuid)
                .unwrap()
                .clone();
            manager.tx.send(Request::Virtual(v)).unwrap();
        }
        let until = Instant::now() + Duration::from_secs(6);
        let mut seen = HashSet::new();
        while Instant::now() < until && seen.len() < 2 {
            if let Ok(Reply::Message(id, value)) =
                manager.rx.recv_timeout(Duration::from_millis(200))
            {
                if value["event"] == "setTitle" {
                    seen.insert(id);
                }
            }
        }
        assert!(seen.contains(&first.uuid) && seen.contains(&second.uuid));
    }
    #[test]
    fn applications_launch_and_terminate_once() {
        let watch = vec!["OBS64.exe".to_string(), "Spotify.exe".to_string()];
        let (now, events) = application_events(
            &watch,
            &["obs64.exe".into(), "explorer.exe".into()],
            &Default::default(),
        );
        assert_eq!(
            events,
            vec![json!({"event":"applicationDidLaunch","payload":{"application":"OBS64.exe"}})]
        );
        let (same, none) = application_events(&watch, &["obs64.exe".into()], &now);
        assert!(none.is_empty());
        let (_, gone) = application_events(&watch, &[], &same);
        assert_eq!(
            gone,
            vec![json!({"event":"applicationDidTerminate","payload":{"application":"OBS64.exe"}})]
        );
    }
    #[test]
    fn plugin_imported_at_runtime_starts_without_restart() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let plugin = crate::plugins::parse(
            &folder,
            &std::fs::read(folder.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let mut manager = Manager::new(Vec::new());
        let mut config = Config::default();
        config.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: plugin.uuid.clone(),
            action: plugin.actions[0].uuid.clone(),
            settings: json!({}),
            state: 0,
        });
        manager.sync(&config);
        assert!(
            matches!(manager.rx.recv_timeout(Duration::from_secs(5)).unwrap(),Reply::Error(_,ref e) if e.contains("introuvable"))
        );
        manager.set_catalog(vec![plugin.clone()]);
        assert_eq!(manager.catalog.len(), 1);
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            match manager
                .rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("imported plugin did not register")
            {
                Reply::Message(id, value) if value["event"] == "registerPlugin" => {
                    assert_eq!(id, plugin.uuid);
                    break;
                }
                Reply::Error(id, e) => panic!("{id}: {e}"),
                _ => {}
            }
        }
    }
    #[test]
    fn automatic_binding_sync_preserves_manual_context_and_updates_same_branch() {
        use crate::model::Step;
        let block = |mode: &str| Step::PluginAction {
            plugin: "fixture".into(),
            action: "fixture.action".into(),
            settings: json!({"mode":mode}),
            label: String::new(),
        };
        let mut config = Config::default();
        config.keys_mut()[0].steps = vec![block("toggle")];
        let identity =
            crate::engine::identity(&config.profiles[config.active].name, &config.page, 0);
        let manual = virtual_context(&identity, &[0]);
        let old = virtual_bindings(&config);
        config.keys_mut()[0].automatic_steps = Some(vec![crate::model::Step::IfCondition {
            condition: crate::conditions::Condition::PluginState {
                plugin: "pc".into(),
                key: "idle".into(),
                instance: "".into(),
                op: "greater_equal".into(),
                value: json!(300),
                for_seconds: 0,
            },
            then_steps: vec![block("on")],
            else_steps: vec![block("off")],
        }]);
        let on = virtual_context(&automatic_identity(&identity, true), &[0]);
        let off = virtual_context(&automatic_identity(&identity, false), &[0]);
        let migrated = virtual_bindings(&config);
        assert_eq!(migrated[&manual], old[&manual]);
        assert_ne!(on, off);
        assert_eq!(migrated[&on].2["mode"], "on");
        assert_eq!(migrated[&off].2["mode"], "off");
        let mut next = HashMap::new();
        let empty = HashMap::new();
        sync_virtual_bindings(&mut next, &empty, &empty, migrated);
        if let Some([Step::IfCondition { then_steps, .. }]) = config.keys_mut()[0]
            .automatic_steps
            .as_mut()
            .map(Vec::as_mut_slice)
        {
            then_steps[0] = block("on-updated");
        }
        let mut updated = HashMap::new();
        sync_virtual_bindings(&mut updated, &next, &empty, virtual_bindings(&config));
        assert_eq!(updated[&manual].settings, next[&manual].settings);
        assert_eq!(updated[&off].settings, next[&off].settings);
        assert_eq!(updated[&on].settings["mode"], "on-updated");
        assert!(updated.contains_key(&on));
    }

    #[test]
    fn manual_toggle_and_auto_branches_keep_separate_host_settings() {
        use crate::model::Step;
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &folder,
            &std::fs::read(folder.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let temp = tempfile::tempdir().unwrap();
        let script = temp.path().join("plugin.js");
        std::fs::write(&script, r#"
const args=process.argv.slice(2), value=k=>args[args.indexOf(k)+1];
const ws=new WebSocket(`ws://127.0.0.1:${value('-port')}`);
ws.addEventListener('open',()=>ws.send(JSON.stringify({event:value('-registerEvent'),uuid:value('-pluginUUID')})));
ws.addEventListener('message',m=>{const msg=JSON.parse(m.data);if(msg.event==='keyDown')ws.send(JSON.stringify({event:'setTitle',context:msg.context,payload:{title:msg.payload.settings.mode}}));});
"#).unwrap();
        plugin.folder = temp.path().into();
        plugin.runtime = crate::plugins::Runtime::Node(script);
        let mut manager = Manager::new(vec![plugin.clone()]);
        let block = |mode: &str| Step::PluginAction {
            plugin: plugin.uuid.clone(),
            action: plugin.actions[0].uuid.clone(),
            settings: json!({"mode":mode}),
            label: String::new(),
        };
        let mut config = Config::default();
        config.keys_mut()[0].steps = vec![block("toggle")];
        config.keys_mut()[0].automatic_steps = Some(vec![Step::IfCondition {
            condition: crate::conditions::Condition::PluginState {
                plugin: "pc".into(),
                key: "idle".into(),
                instance: "".into(),
                op: "greater_equal".into(),
                value: json!(300),
                for_seconds: 0,
            },
            then_steps: vec![block("on")],
            else_steps: vec![block("off")],
        }]);
        manager.sync(&config);
        let key = &config.keys()[0];
        let identity =
            crate::engine::identity(&config.profiles[config.active].name, &config.page, 0);
        let bindings = virtual_bindings(&config);
        assert_eq!(
            bindings.len(),
            3,
            "manual and both automatic branches registered"
        );
        assert_eq!(
            bindings[&virtual_context(&identity, &[0])].2["mode"],
            "toggle"
        );
        for (on, mode) in [(true, "on"), (false, "off")] {
            assert_eq!(
                bindings[&virtual_context(&automatic_identity(&identity, on), &[0])].2["mode"],
                mode
            );
        }
        let mut contexts = std::collections::HashSet::new();
        for (on, mode) in [
            (None, "toggle"),
            (Some(true), "on"),
            (Some(false), "off"),
            (Some(false), "off"),
        ] {
            let identity =
                on.map_or_else(|| identity.clone(), |on| automatic_identity(&identity, on));
            let context = virtual_context(&identity, &[0]);
            contexts.insert(context.clone());
            let action = on.and_then(|on| crate::plugin_state_triggers::Evaluator::branch(key, on));
            let step = action.as_ref().map_or(&key.steps[0], |a| &a.steps[0]);
            let Step::PluginAction {
                plugin,
                action,
                settings,
                ..
            } = step
            else {
                panic!("expected plugin action")
            };
            manager
                .tx
                .send(Request::Virtual(Visible {
                    context: context.clone(),
                    plugin: plugin.clone(),
                    action: action.clone(),
                    index: 0,
                    settings: settings.clone(),
                    state: 0,
                }))
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(15);
            loop {
                match manager
                    .rx
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .expect("host response")
                {
                    Reply::Message(_, message)
                        if message["event"] == "setTitle" && message["context"] == context =>
                    {
                        assert_eq!(message["payload"]["title"], mode);
                        break;
                    }
                    Reply::Error(_, error) => panic!("host error: {error}"),
                    _ => {}
                }
            }
        }
        assert_eq!(contexts.len(), 3);
    }

    #[test]
    fn plugin_block_sync_appears_once_without_prior_context() {
        use crate::model::Step;
        let mut config = Config::default();
        config.keys_mut()[0].steps = vec![Step::Toggle {
            a: vec![Step::PluginAction {
                plugin: "fixture".into(),
                action: "fixture.action".into(),
                settings: json!({"mode":"on"}),
                label: String::new(),
            }],
            b: vec![],
        }];
        let bindings = virtual_bindings(&config);
        assert_eq!(bindings.len(), 1);
        let empty = HashMap::new();
        let mut next = visible(&config);
        sync_virtual_bindings(&mut next, &empty, &empty, bindings);
        let (gone, added) = diff(&empty, &next);
        assert!(gone.is_empty());
        assert_eq!(added.len(), 1);
        assert_eq!(
            event("willAppear", &added[0], &Device::virtual_device())["event"],
            "willAppear"
        );
        let mut second = visible(&config);
        sync_virtual_bindings(&mut second, &next, &empty, virtual_bindings(&config));
        assert!(diff(&next, &second).1.is_empty(), "no duplicate willAppear");
        config.keys_mut()[0].steps.clear();
        assert_eq!(
            diff(&next, &visible(&config)).0.len(),
            1,
            "willDisappear on removal"
        );
    }
    #[test]
    fn page_diff() {
        let mut c = Config::default();
        c.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: "fixture".into(),
            action: "fixture.a".into(),
            settings: json!({}),
            state: 0,
        });
        let old = visible(&c);
        c.profiles[c.active].pages.push(crate::model::Page::new(
            "other".into(),
            "Other".into(),
            false,
        ));
        c.page = "other".into();
        let next = visible(&c);
        let (gone, added) = diff(&old, &next);
        assert_eq!(gone.len(), 1);
        assert!(added.is_empty());
    }
    #[test]
    fn settings_update_preserves_action_visibility() {
        let mut config = Config::default();
        config.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: "fixture".into(),
            action: "fixture.action".into(),
            settings: json!({"count":0}),
            state: 0,
        });
        let before = visible(&config);
        config.keys_mut()[0].plugin.as_mut().unwrap().settings = json!({"count":1});
        let after = visible(&config);
        let (gone, added) = diff(&before, &after);
        assert!(
            gone.is_empty(),
            "updating settings must not emit willDisappear"
        );
        assert!(
            added.is_empty(),
            "updating settings must not emit willAppear"
        );
    }
    #[test]
    fn settings_update_targets_only_adjacent_socket() {
        let mut config = Config::default();
        config.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: "fixture".into(),
            action: "fixture.action".into(),
            settings: json!({"count":0}),
            state: 0,
        });
        let before = visible(&config);
        let context = before.keys().next().unwrap().clone();
        let inspectors = HashMap::from([("pi-a".to_owned(), before[&context].clone())]);
        config.keys_mut()[0].plugin.as_mut().unwrap().settings = json!({"count":1});
        let after = visible(&config);
        let device = Device::virtual_device();
        let from_plugin = settings_notifications(
            &before,
            &after,
            &inspectors,
            &device,
            Some((&context, false)),
        );
        assert_eq!(from_plugin.len(), 1);
        assert_eq!(from_plugin[0].0, "fixture");
        assert_eq!(from_plugin[0].1["__pi"], "pi-a");
        assert_eq!(from_plugin[0].1["event"], "didReceiveSettings");
        assert_eq!(from_plugin[0].1["payload"]["settings"], json!({"count":1}));
        let from_pi = settings_notifications(
            &before,
            &after,
            &inspectors,
            &device,
            Some((&context, true)),
        );
        assert_eq!(from_pi.len(), 1);
        assert_eq!(from_pi[0].0, "fixture");
        assert!(from_pi[0].1.get("__pi").is_none());
        assert!(settings_notifications(&after, &after, &inspectors, &device, None).is_empty());
    }
    #[test]
    fn sdk_device_and_payload_contract() {
        let d = Device::from_grid("Elgato Stream Deck XL".into(), 8, 4);
        let v = Visible {
            context: "x".into(),
            plugin: "p".into(),
            action: "a".into(),
            index: 17,
            settings: json!({"n":1}),
            state: 1,
        };
        let connect = d.event("deviceDidConnect");
        assert_eq!(connect["deviceInfo"]["size"], json!({"columns":8,"rows":4}));
        assert_eq!(connect["device"], d.id);
        for name in [
            "willAppear",
            "willDisappear",
            "didReceiveSettings",
            "keyDown",
            "keyUp",
        ] {
            let msg = event(name, &v, &d);
            assert_eq!(msg["device"], connect["device"]);
            assert_eq!(msg["payload"]["coordinates"], json!({"column":1,"row":2}));
            assert_eq!(msg["payload"]["settings"], json!({"n":1}));
            assert_eq!(msg["payload"]["resources"], json!({}));
            assert_eq!(msg["payload"]["isInMultiAction"], false);
            assert_eq!(msg["payload"]["state"], 1);
        }
        for name in [
            "willAppear",
            "willDisappear",
            "didReceiveSettings",
            "keyDown",
            "keyUp",
        ] {
            assert_eq!(event(name, &v, &d)["payload"]["controller"], "Keypad");
        }
        assert_eq!(Device::virtual_device().info()["size"]["columns"], 5);
    }
    #[test]
    fn configured_title_event() {
        let v = Visible {
            context: "ctx".into(),
            plugin: "p".into(),
            action: "a".into(),
            index: 7,
            settings: json!({}),
            state: 1,
        };
        let msg = title_event(&v, &Device::virtual_device(), "Titre configuré");
        assert_eq!(msg["event"], "titleParametersDidChange");
        assert_eq!(msg["payload"]["title"], "Titre configuré");
        assert_eq!(msg["payload"]["coordinates"], json!({"column":2,"row":1}));
        assert_eq!(msg["payload"]["controller"], "Keypad");
        assert_eq!(msg["payload"]["settings"], json!({}));
        assert_eq!(msg["payload"]["resources"], json!({}));
        assert_eq!(msg["payload"]["state"], 1);
        assert!(msg["payload"]["titleParameters"].is_object());
    }
    #[test]
    fn event_coordinates() {
        let v = Visible {
            context: "ctx".into(),
            plugin: "p".into(),
            action: "a".into(),
            index: 7,
            settings: json!({"x":1}),
            state: 2,
        };
        let message = event("keyDown", &v, &Device::virtual_device());
        assert_eq!(
            message["payload"]["coordinates"],
            json!({"column":2,"row":1})
        );
        assert_eq!(message["context"], "ctx");
    }
    #[test]
    fn configured_state_resets_on_binding_changes_and_rejects_other_owner() {
        let mut defaults = HashMap::new();
        let base = Visible {
            context: "ctx".into(),
            plugin: "p".into(),
            action: "a".into(),
            index: 0,
            settings: json!({"x":0}),
            state: 0,
        };
        let mut initial = base.clone();
        reconcile_state(&mut initial, None, &mut defaults);
        let mut reported = initial.clone();
        reported.state = 1;
        let mut same = base.clone();
        reconcile_state(&mut same, Some(&reported), &mut defaults);
        assert_eq!(same.state, 1);
        for changed in [
            Visible {
                state: 2,
                ..base.clone()
            },
            Visible {
                settings: json!({"x":1}),
                ..base.clone()
            },
            Visible {
                action: "b".into(),
                ..base.clone()
            },
            Visible {
                plugin: "other".into(),
                ..base.clone()
            },
        ] {
            let mut config = HashMap::from([("ctx".into(), base.clone())]);
            let mut next = changed.clone();
            reconcile_state(&mut next, Some(&reported), &mut config);
            assert_eq!(next.state, changed.state);
        }
        let current = HashMap::from([("ctx".into(), base)]);
        assert!(state_owner(&current, "p", &json!({"context":"ctx"})).is_some());
        for (id, message) in [
            ("other", json!({"context":"ctx"})),
            ("p", json!({"context":"missing"})),
            ("p", json!({"context":"ctx","action":"b"})),
        ] {
            assert!(state_owner(&current, id, &message).is_none());
        }
    }
    #[test]
    fn reported_state_survives_sync_and_virtual_until_unknown() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &folder,
            &std::fs::read(folder.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let temp = tempfile::tempdir().unwrap();
        let script = temp.path().join("plugin.js");
        std::fs::write(&script,r#"
const args=process.argv.slice(2), value=k=>args[args.indexOf(k)+1];
const ws=new WebSocket(`ws://127.0.0.1:${value('-port')}`);
let count=0;
ws.addEventListener('open',()=>ws.send(JSON.stringify({event:value('-registerEvent'),uuid:value('-pluginUUID')})));
ws.addEventListener('message',m=>{const msg=JSON.parse(m.data);if(msg.event!=='keyDown')return;
 count++;const context=msg.context;
 ws.send(JSON.stringify({event:'setTitle',context,payload:{title:`state-${count}-${msg.payload.state}`}}));
 if(count===1)ws.send(JSON.stringify({event:'setState',context,action:msg.action,payload:{state:1,novydeckStateSource:'local'}}));
 if(count===2){ws.send(JSON.stringify({event:'novydeckStateUnknown',context:'foreign-context'}));ws.send(JSON.stringify({event:'novydeckStateUnknown',context,action:'foreign-action'}));ws.send(JSON.stringify({event:'novydeckStateUnknown',context}));}
});
"#).unwrap();
        plugin.folder = temp.path().into();
        plugin.runtime = crate::plugins::Runtime::Node(script);
        let mut manager = Manager::new(vec![plugin.clone()]);
        let mut config = Config::default();
        config.keys_mut()[0].plugin = Some(PluginBinding {
            plugin: plugin.uuid.clone(),
            action: plugin.actions[0].uuid.clone(),
            settings: json!({}),
            state: 0,
        });
        manager.sync(&config);
        let context = manager.visible().values().next().unwrap().context.clone();
        let await_message = |manager: &Manager, name: &str| -> Value {
            let deadline = Instant::now() + Duration::from_secs(15);
            loop {
                match manager
                    .rx
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .expect(name)
                {
                    Reply::Message(_, v) if v["event"] == name => return v,
                    Reply::Error(_, error) => panic!("unexpected reply: {error}"),
                    _ => {}
                }
            }
        };
        manager.key(0, true);
        assert_eq!(
            await_message(&manager, "setTitle")["payload"]["title"],
            "state-1-0"
        );
        assert_eq!(await_message(&manager, "setState")["payload"]["state"], 1);
        manager.sync(&config);
        let v = manager.visible()[&context].clone();
        manager.tx.send(Request::Virtual(v)).unwrap();
        assert_eq!(
            await_message(&manager, "setTitle")["payload"]["title"],
            "state-2-1"
        );
        let unknown = {
            let deadline = Instant::now() + Duration::from_secs(15);
            let mut rejected = 0;
            loop {
                match manager
                    .rx
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .expect("unknown")
                {
                    Reply::Error(id, _) if id == plugin.uuid => rejected += 1,
                    Reply::Message(_, v) if v["event"] == "novydeckStateUnknown" => {
                        assert_eq!(rejected, 2, "foreign context and action rejected");
                        break v;
                    }
                    _ => {}
                }
            }
        };
        assert_eq!(unknown["context"], context);
        manager.key(0, true);
        assert_eq!(
            await_message(&manager, "setTitle")["payload"]["title"],
            "state-3-0"
        );
    }

    #[test]
    fn open_plugin_inspector_starts_on_demand_without_keys_and_refreshes_options() {
        use tungstenite::Message;
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdplugin");
        let mut plugin = crate::plugins::parse(
            &folder,
            &std::fs::read(folder.join("manifest.json")).unwrap(),
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("pi.html"), "<!doctype html>").unwrap();
        std::fs::write(
            dir.path().join("witness.js"),
            r#"
const args=process.argv.slice(2),val=k=>args[args.indexOf(k)+1];
const ws=new WebSocket(`ws://127.0.0.1:${val('-port')}`);
ws.addEventListener('open',()=>ws.send(JSON.stringify({event:val('-registerEvent'),uuid:val('-pluginUUID')})));
ws.addEventListener('message',m=>{
  const v=JSON.parse(m.data);
  if(v.event==='sendToPlugin'&&v.payload&&v.payload.op==='saveConnection'){
    ws.send(JSON.stringify({event:'sendToPropertyInspector',context:v.context,action:v.action,payload:{type:'status',connected:true}}));
  }
});
"#,
        )
        .unwrap();
        plugin.folder = dir.path().into();
        plugin.runtime = crate::plugins::Runtime::Node(dir.path().join("witness.js"));
        plugin.inspector = None;
        plugin.actions[0].inspector = Some("pi.html".into());
        assert!(plugin_has_inspector(&plugin));

        let mut no_pi = plugin.clone();
        for action in &mut no_pi.actions {
            action.inspector = None;
        }
        assert!(!plugin_has_inspector(&no_pi));

        let manager = Manager::new(vec![plugin.clone()]);
        assert!(manager.visible().is_empty());
        let (ack, wait) = mpsc::channel();
        manager.tx.send(Request::SimulateInspectors(ack)).unwrap();
        wait.recv_timeout(Duration::from_secs(2)).unwrap();

        let sessions = || {
            let (tx, rx) = mpsc::channel();
            manager.tx.send(Request::TestSessions(tx)).unwrap();
            rx.recv_timeout(Duration::from_secs(3)).unwrap()
        };

        manager.open_plugin_inspector(&plugin.uuid).unwrap();
        let expected_ctx = format!("{PLUGIN_INSPECTOR_PREFIX}{}", plugin.uuid);
        let initial = sessions();
        assert_eq!(initial.len(), 1);
        assert_eq!(initial[0].1, expected_ctx);
        assert!(manager.visible().is_empty());

        // Calling again while active does not spawn a duplicate inspector.
        manager.open_plugin_inspector(&plugin.uuid).unwrap();
        assert_eq!(sessions().len(), 1);

        let registry = manager.state_registry();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !registry.lock().unwrap().is_connected(&plugin.uuid) {
            assert!(
                Instant::now() < deadline,
                "plugin did not connect on demand"
            );
            std::thread::sleep(Duration::from_millis(25));
        }

        let (pi_id, _, port) = initial[0].clone();
        let (mut ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}")).unwrap();
        ws.send(Message::Text(
            json!({"event":"registerPropertyInspector","uuid":pi_id})
                .to_string()
                .into(),
        ))
        .unwrap();
        ws.send(Message::Text(
            json!({"event":"sendToPlugin","payload":{"op":"saveConnection"}})
                .to_string()
                .into(),
        ))
        .unwrap();

        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match manager
                .rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("expected PluginOptionsRefresh after saveConnection")
            {
                Reply::PluginOptionsRefresh(id) if id == plugin.uuid => break,
                Reply::Error(_, error) => panic!("unexpected error: {error}"),
                _ => {}
            }
        }
        assert!(manager.visible().is_empty());
    }

    #[test]
    fn key_direction_events_send_settings_before_key_down() {
        let visible = Visible {
            context: "ctx-bright".into(),
            plugin: "com.novydeck.homeassistant".into(),
            action: "com.novydeck.homeassistant.brightness".into(),
            settings: json!({"entity": "light.bureau", "direction": "up"}),
            index: 2,
            state: 0,
        };
        let device = Device::virtual_device();
        let down_events = key_direction_events(&visible, &device, true, false);
        assert_eq!(down_events.len(), 2);
        assert_eq!(down_events[0]["event"], "didReceiveSettings");
        assert_eq!(down_events[0]["payload"]["settings"]["direction"], "down");
        assert_eq!(
            down_events[0]["payload"]["settings"]["entity"],
            "light.bureau"
        );
        assert_eq!(down_events[1]["event"], "keyDown");
        assert_eq!(down_events[1]["payload"]["settings"]["direction"], "down");
        let up_events = key_direction_events(&visible, &device, false, false);
        assert_eq!(up_events.len(), 1);
        assert_eq!(up_events[0]["event"], "keyUp");
        assert_eq!(up_events[0]["payload"]["settings"]["direction"], "down");
    }
}
