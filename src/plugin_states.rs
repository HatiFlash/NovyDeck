//! Registre volatile et protocole d'états de plugins (contrat NovyDeck 0.21).
//!
//! Aucune donnée personnelle ni valeur d'état n'est persistée sur disque ou journalisée.
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Version du protocole `pluginStates` annoncée dans `novydeckCapabilities`.
pub const CAPABILITY_PLUGIN_STATES_VERSION: u32 = 1;
/// Fraîcheur par défaut pour les signaux PC locaux (10 s).
pub const DEFAULT_FRESHNESS_PC: Duration = Duration::from_secs(10);
/// Fraîcheur par défaut pour les entités Home Assistant (60 s).
pub const DEFAULT_FRESHNESS_HA: Duration = Duration::from_secs(60);
/// Décalage futur maximal accepté pour `observedAt` (5 min).
pub const MAX_OBSERVED_FUTURE_SKEW_SECS: i64 = 300;
/// Ancienneté maximale acceptée pour `observedAt` (24 h).
pub const MAX_OBSERVED_PAST_AGE_SECS: i64 = 86_400;
/// Nombre maximal d'états déclarés par plugin.
pub const MAX_DECLARED_STATES: usize = 128;
/// Nombre maximal d'options renvoyées par `novydeckStateOptions`.
pub const MAX_STATE_OPTIONS: usize = 1000;

/// Type strict d'un état de plugin déclaré dans le manifeste (`novydeckStates`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PluginStateType {
    Bool,
    Number,
    Text,
}

impl PluginStateType {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "bool" => Some(Self::Bool),
            "number" => Some(Self::Number),
            "text" => Some(Self::Text),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Number => "number",
            Self::Text => "text",
        }
    }

    /// Opérateurs autorisés par le contrat pour ce type strict.
    pub fn allowed_ops(self) -> &'static [&'static str] {
        match self {
            Self::Bool | Self::Text => &["equals", "not_equals"],
            Self::Number => &["equals", "not_equals", "less", "greater", "greater_equal"],
        }
    }
}

/// Libellés localisés (FR/EN) d'un état déclaré.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginStateLabel {
    pub fr: String,
    pub en: String,
}

impl PluginStateLabel {
    /// Retourne le libellé adapté au code langue actif (repli FR/EN garanti).
    pub fn for_lang(&self, lang: &str) -> &str {
        if lang.eq_ignore_ascii_case("fr") {
            if !self.fr.is_empty() {
                &self.fr
            } else {
                &self.en
            }
        } else if !self.en.is_empty() {
            &self.en
        } else {
            &self.fr
        }
    }
}

/// Déclaration d'un état dans `manifest.json` (`novydeckStates`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginStateDecl {
    pub key: String,
    pub value_type: PluginStateType,
    pub label: PluginStateLabel,
    pub unit: Option<String>,
    pub instance_selector: Option<String>,
}

impl PluginStateDecl {
    pub fn is_dynamic(&self) -> bool {
        self.instance_selector.is_some()
    }

    pub fn default_freshness(&self) -> Duration {
        if self.instance_selector.as_deref() == Some("home_assistant_entity")
            || self.key.starts_with("ha.")
        {
            DEFAULT_FRESHNESS_HA
        } else {
            DEFAULT_FRESHNESS_PC
        }
    }
}

/// Valeur typée strictement validée (aucune coercition implicite).
#[derive(Clone, Debug, PartialEq)]
pub enum PluginStateValue {
    Bool(bool),
    Number(f64),
    Text(String),
}

impl PluginStateValue {
    pub fn value_type(&self) -> PluginStateType {
        match self {
            Self::Bool(_) => PluginStateType::Bool,
            Self::Number(_) => PluginStateType::Number,
            Self::Text(_) => PluginStateType::Text,
        }
    }
}

/// Statut d'un état dans le cache volatile.
#[derive(Clone, Debug, PartialEq)]
pub enum PluginStateStatus {
    Known(PluginStateValue),
    Unknown,
}

/// Logique à trois valeurs (Kleene) pour les conditions sur états de plugins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriState {
    True,
    False,
    Unknown,
}

impl From<bool> for TriState {
    fn from(value: bool) -> Self {
        if value {
            Self::True
        } else {
            Self::False
        }
    }
}

impl TriState {
    /// NON : `NON V = F`, `NON F = V`, `NON ? = ?`.
    pub fn not(self) -> Self {
        match self {
            Self::True => Self::False,
            Self::False => Self::True,
            Self::Unknown => Self::Unknown,
        }
    }

    /// ET : `F` domine, puis `?`, puis `V`.
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::False, _) | (_, Self::False) => Self::False,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            (Self::True, Self::True) => Self::True,
        }
    }

    /// OU : `V` domine, puis `?`, puis `F`.
    pub fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::True, _) | (_, Self::True) => Self::True,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            (Self::False, Self::False) => Self::False,
        }
    }

    /// ET sur une tranche (vide = V par identité de la conjonction).
    pub fn all(values: &[Self]) -> Self {
        values.iter().copied().fold(Self::True, Self::and)
    }

    /// OU sur une tranche (vide = F par identité de la disjonction).
    pub fn any(values: &[Self]) -> Self {
        values.iter().copied().fold(Self::False, Self::or)
    }

    /// Politique sûre : seul `True` active une action protégée (`Unknown` ne déclenche jamais ON).
    pub fn is_definitely_true(self) -> bool {
        matches!(self, Self::True)
    }
}

/// Clé d'indexation du cache : `(plugin_uuid, key, instance)`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StateKey {
    pub plugin: String,
    pub key: String,
    pub instance: String,
}

impl StateKey {
    pub fn new(
        plugin: impl Into<String>,
        key: impl Into<String>,
        instance: impl Into<String>,
    ) -> Self {
        Self {
            plugin: plugin.into(),
            key: key.into(),
            instance: instance.into(),
        }
    }
}

/// Entrée du cache volatile d'états.
#[derive(Clone, Debug)]
pub struct StateEntry {
    pub status: PluginStateStatus,
    /// Horloge monotone locale de réception (utilisée pour fraîcheur et délais).
    pub received_at: Instant,
    /// Horloge monotone locale du dernier changement de valeur/statut.
    pub changed_at: Instant,
    /// Horodatage source UTC RFC 3339 (diagnostic uniquement).
    pub observed_at: Option<String>,
    pub freshness_ttl: Duration,
}

/// Option retournée par un plugin en réponse à `novydeckStateOptions`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateOption {
    pub id: String,
    pub label: String,
}

/// Réponse validée d'un plugin à `novydeckStateOptions`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateOptionsResponse {
    pub plugin: String,
    pub key: String,
    pub request_id: String,
    pub options: Vec<StateOption>,
}

/// Résultat de traitement d'un événement `setPluginState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateUpdateOutcome {
    /// Événement ignoré (malformé, non déclaré, type invalide, instance non abonnée, horodatage invalide).
    Ignored(&'static str),
    /// Valeur/statut inchangés : fraîcheur rafraîchie sans provoquer de transition.
    Refreshed,
    /// Valeur ou statut modifié : transition réelle.
    Changed,
}

/// Suivi du maintien continu (« depuis ≥ N s ») par identifiant de condition.
#[derive(Clone, Debug, Default)]
pub struct ConditionHoldTracker {
    true_since: HashMap<String, Instant>,
}

impl ConditionHoldTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self, id: &str) {
        self.true_since.remove(id);
    }

    pub fn clear_all(&mut self) {
        self.true_since.clear();
    }

    /// Enregistre que la condition `id` est vraie à `now` et vérifie si `for_seconds` est atteint.
    pub fn check_true(&mut self, id: &str, now: Instant, for_seconds: u64) -> bool {
        let start = *self.true_since.entry(id.to_owned()).or_insert(now);
        now.saturating_duration_since(start) >= Duration::from_secs(for_seconds)
    }
}

/// Valide une clé d'état : ASCII `[a-z][a-z0-9_.-]*`, longueur 1..=128.
pub fn valid_state_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'-'))
}

/// Valide un identifiant d'instance (chaîne vide autorisée pour état non paramétré).
pub fn valid_instance(instance: &str) -> bool {
    instance.len() <= 256 && !instance.chars().any(char::is_control)
}

/// Valide un identifiant de plugin (UUID manifeste).
pub fn valid_plugin_uuid(uuid: &str) -> bool {
    !uuid.trim().is_empty()
        && uuid.trim() == uuid
        && uuid.len() <= 128
        && !uuid.chars().any(char::is_control)
}

fn valid_selector(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'-')
        })
}

fn valid_label_text(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.len() <= max && !s.chars().any(char::is_control)
}

/// Parse la section optionnelle `novydeckStates` d'un `manifest.json`.
/// Rétrocompatible : un manifeste sans `novydeckStates` retourne une liste vide.
pub fn parse_manifest_states(manifest: &Value) -> Vec<PluginStateDecl> {
    let Some(items) = manifest.get("novydeckStates").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for item in items.iter().take(MAX_DECLARED_STATES) {
        let Some(key) = item.get("key").and_then(Value::as_str) else {
            continue;
        };
        if !valid_state_key(key) || !seen.insert(key.to_owned()) {
            continue;
        }
        let Some(value_type) = item
            .get("type")
            .and_then(Value::as_str)
            .and_then(PluginStateType::parse)
        else {
            continue;
        };
        let fr = item
            .get("label")
            .and_then(|l| l.get("fr"))
            .and_then(Value::as_str)
            .filter(|s| valid_label_text(s, 128))
            .unwrap_or(key)
            .to_owned();
        let en = item
            .get("label")
            .and_then(|l| l.get("en"))
            .and_then(Value::as_str)
            .filter(|s| valid_label_text(s, 128))
            .unwrap_or(&fr)
            .to_owned();
        let unit = match item.get("unit") {
            None | Some(Value::Null) => None,
            Some(Value::String(u)) if valid_label_text(u, 32) => Some(u.clone()),
            _ => continue,
        };
        let instance_selector = match item.get("instanceSelector") {
            None | Some(Value::Null) => None,
            Some(Value::String(sel)) if valid_selector(sel) => Some(sel.clone()),
            _ => continue,
        };
        out.push(PluginStateDecl {
            key: key.to_owned(),
            value_type,
            label: PluginStateLabel { fr, en },
            unit,
            instance_selector,
        });
    }
    out
}

/// Construit l'événement hôte → plugin d'annonce de capacités à l'enregistrement.
///
/// `ownEffects` : un `showOk` ou `showAlert` avec `novydeckAnimated` ne joue pas l'effet de
/// NovyDeck, car le plugin dessine déjà sa propre réponse à l'appui.
pub fn capabilities_event() -> Value {
    json!({
        "event": "novydeckCapabilities",
        "payload": {
            "pluginStates": CAPABILITY_PLUGIN_STATES_VERSION,
            "actionAck": 1,
            "ownEffects": 1
        }
    })
}

/// Construit l'événement hôte → plugin de liste complète d'abonnements (`[]` = désabonnement).
pub fn state_subscriptions_event(key: &str, instances: &[String]) -> Value {
    json!({
        "event": "novydeckStateSubscriptions",
        "payload": {
            "key": key,
            "instances": instances
        }
    })
}

/// Construit la requête hôte → plugin `novydeckStateOptions`.
pub fn state_options_request_event(key: &str, request_id: &str) -> Value {
    json!({
        "event": "novydeckStateOptions",
        "payload": {
            "key": key,
            "requestId": request_id
        }
    })
}

/// Horloge système UTC courante en secondes Unix.
pub fn current_utc_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Parse strictement un horodatage UTC RFC 3339 (`YYYY-MM-DDTHH:MM:SS[.frac](Z|+00:00|-00:00)`).
pub fn parse_rfc3339_utc_secs(input: &str) -> Option<i64> {
    let bytes = input.as_bytes();
    if bytes.len() < 20 || bytes.len() > 40 {
        return None;
    }
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year: i32 = input.get(0..4)?.parse().ok()?;
    let month: u32 = input.get(5..7)?.parse().ok()?;
    let day: u32 = input.get(8..10)?.parse().ok()?;
    let hour: u32 = input.get(11..13)?.parse().ok()?;
    let minute: u32 = input.get(14..16)?.parse().ok()?;
    let second: u32 = input.get(17..19)?.parse().ok()?;
    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let max_day = days_in_month(year, month);
    if day == 0 || day > max_day {
        return None;
    }
    let rest = &input[19..];
    let tz = if let Some(after_dot) = rest.strip_prefix('.') {
        let digits_len = after_dot.bytes().take_while(u8::is_ascii_digit).count();
        if digits_len == 0 || digits_len > 9 {
            return None;
        }
        &after_dot[digits_len..]
    } else {
        rest
    };
    // Le contrat exige UTC RFC 3339.
    if !matches!(tz, "Z" | "z" | "+00:00" | "-00:00") {
        return None;
    }
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + i64::from(hour) * 3_600 + i64::from(minute) * 60 + i64::from(second))
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Algorithme civil -> jours depuis 1970-01-01 (Howard Hinnant).
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(month);
    let d = i64::from(day);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Compare strictement une valeur connue contre une valeur attendue JSON et un opérateur du contrat.
/// Aucune coercition implicite : type mismatch ou opérateur incompatible => `None`.
pub fn compare_plugin_state_value(
    actual: &PluginStateValue,
    op: &str,
    expected: &Value,
) -> Option<bool> {
    match actual {
        PluginStateValue::Bool(a) => {
            let b = expected.as_bool()?;
            match op {
                "equals" => Some(*a == b),
                "not_equals" => Some(*a != b),
                _ => None,
            }
        }
        PluginStateValue::Number(a) => {
            if !a.is_finite() {
                return None;
            }
            let b = expected.as_f64().filter(|n| n.is_finite())?;
            match op {
                "equals" => Some(*a == b),
                "not_equals" => Some(*a != b),
                "less" => Some(*a < b),
                "greater" => Some(*a > b),
                "greater_equal" => Some(*a >= b),
                _ => None,
            }
        }
        PluginStateValue::Text(a) => {
            let b = expected.as_str()?;
            match op {
                "equals" => Some(a == b),
                "not_equals" => Some(a != b),
                _ => None,
            }
        }
    }
}

/// Valide qu'un opérateur et une valeur JSON sont cohérents pour une condition `plugin_state`.
pub fn valid_condition_op_and_value(op: &str, value: &Value) -> bool {
    match value {
        Value::Bool(_) => matches!(op, "equals" | "not_equals"),
        Value::Number(n) => {
            n.as_f64().is_some_and(f64::is_finite)
                && matches!(
                    op,
                    "equals" | "not_equals" | "less" | "greater" | "greater_equal"
                )
        }
        Value::String(s) => {
            s.len() <= 512
                && !s.chars().any(char::is_control)
                && matches!(op, "equals" | "not_equals")
        }
        _ => false,
    }
}

/// Registre volatile des états publiés par les plugins.
#[derive(Clone, Debug, Default)]
pub struct PluginStateRegistry {
    declarations: HashMap<String, HashMap<String, PluginStateDecl>>,
    connected: HashSet<String>,
    subscriptions: HashMap<(String, String), BTreeSet<String>>,
    entries: HashMap<StateKey, StateEntry>,
    freshness_overrides: HashMap<(String, String), Duration>,
}

impl PluginStateRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enregistre les déclarations `novydeckStates` d'un plugin (remplace les précédentes).
    pub fn register_plugin_decls(&mut self, plugin_uuid: &str, decls: Vec<PluginStateDecl>) {
        let mut map = HashMap::new();
        for decl in decls {
            map.insert(decl.key.clone(), decl);
        }
        self.declarations.insert(plugin_uuid.to_owned(), map);
    }

    /// Enregistre les déclarations depuis un `Plugin` parsé.
    pub fn register_plugin(&mut self, plugin: &crate::plugins::Plugin) {
        self.register_plugin_decls(&plugin.uuid, plugin.states.clone());
    }

    /// Configure un délai de fraîcheur personnalisé pour `(plugin_uuid, key)` (tests ou tuning).
    pub fn set_freshness_ttl(&mut self, plugin_uuid: &str, key: &str, ttl: Duration) {
        self.freshness_overrides
            .insert((plugin_uuid.to_owned(), key.to_owned()), ttl);
    }

    /// Marque un plugin connecté et invalide toute valeur antérieure (reconnexion => unknown).
    pub fn mark_connected(&mut self, plugin_uuid: &str) {
        self.invalidate_plugin(plugin_uuid);
        self.connected.insert(plugin_uuid.to_owned());
    }

    /// Marque un plugin déconnecté : tous ses états passent immédiatement à `Unknown`.
    pub fn mark_disconnected(&mut self, plugin_uuid: &str) {
        self.connected.remove(plugin_uuid);
        self.invalidate_plugin(plugin_uuid);
    }

    /// Retire un plugin du registre : déconnecté + états invalidés + déclarations retirées.
    pub fn unregister_plugin(&mut self, plugin_uuid: &str) {
        self.mark_disconnected(plugin_uuid);
        self.declarations.remove(plugin_uuid);
        self.subscriptions.retain(|(p, _), _| p != plugin_uuid);
        self.freshness_overrides
            .retain(|(p, _), _| p != plugin_uuid);
    }

    fn invalidate_plugin(&mut self, plugin_uuid: &str) {
        self.entries.retain(|k, _| k.plugin != plugin_uuid);
    }

    pub fn is_connected(&self, plugin_uuid: &str) -> bool {
        self.connected.contains(plugin_uuid)
    }

    pub fn declaration(&self, plugin_uuid: &str, key: &str) -> Option<&PluginStateDecl> {
        self.declarations.get(plugin_uuid)?.get(key)
    }

    /// Met à jour la liste complète d'abonnements pour `(plugin_uuid, key)` et construit le message
    /// `novydeckStateSubscriptions` (`[]` pour désabonnement).
    pub fn set_subscriptions<I, S>(
        &mut self,
        plugin_uuid: &str,
        key: &str,
        instances: I,
    ) -> Option<Value>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let decl = self.declaration(plugin_uuid, key)?;
        if !decl.is_dynamic() {
            return None;
        }
        let next: BTreeSet<String> = instances
            .into_iter()
            .map(Into::into)
            .filter(|s| !s.is_empty() && valid_instance(s))
            .collect();
        let list: Vec<String> = next.iter().cloned().collect();
        self.entries.retain(|k, _| {
            !(k.plugin == plugin_uuid && k.key == key && !next.contains(&k.instance))
        });
        self.subscriptions
            .insert((plugin_uuid.to_owned(), key.to_owned()), next);
        Some(state_subscriptions_event(key, &list))
    }

    /// Retourne les messages `novydeckStateSubscriptions` à renvoyer à un plugin après reconnexion.
    pub fn subscription_events_for_plugin(&self, plugin_uuid: &str) -> Vec<Value> {
        let mut out = Vec::new();
        for ((p, key), instances) in &self.subscriptions {
            if p == plugin_uuid {
                let list: Vec<String> = instances.iter().cloned().collect();
                out.push(state_subscriptions_event(key, &list));
            }
        }
        out
    }

    /// Valide une réponse `novydeckStateOptions` reçue d'un plugin authentifié.
    pub fn parse_state_options_response(
        &self,
        plugin_uuid: &str,
        message: &Value,
    ) -> Option<StateOptionsResponse> {
        if message.get("event").and_then(Value::as_str) != Some("novydeckStateOptions") {
            return None;
        }
        let payload = message.get("payload")?.as_object()?;
        let key = payload.get("key")?.as_str()?;
        let _decl = self.declaration(plugin_uuid, key)?;
        let request_id = payload.get("requestId")?.as_str()?;
        if !valid_label_text(request_id, 128) {
            return None;
        }
        let raw_options = payload.get("options")?.as_array()?;
        let mut options = Vec::with_capacity(raw_options.len().min(MAX_STATE_OPTIONS));
        let mut seen = HashSet::new();
        for item in raw_options.iter().take(MAX_STATE_OPTIONS) {
            let Some(id) = item.get("id").and_then(Value::as_str) else {
                continue;
            };
            let Some(label) = item.get("label").and_then(Value::as_str) else {
                continue;
            };
            if id.is_empty()
                || !valid_instance(id)
                || !valid_label_text(label, 256)
                || !seen.insert(id)
            {
                continue;
            }
            options.push(StateOption {
                id: id.to_owned(),
                label: label.to_owned(),
            });
        }
        Some(StateOptionsResponse {
            plugin: plugin_uuid.to_owned(),
            key: key.to_owned(),
            request_id: request_id.to_owned(),
            options,
        })
    }

    /// Traite un événement `setPluginState` reçu d'un plugin authentifié (`plugin_uuid` déduit de la connexion).
    pub fn handle_set_plugin_state(
        &mut self,
        plugin_uuid: &str,
        message: &Value,
        now: Instant,
        now_utc_secs: i64,
    ) -> StateUpdateOutcome {
        if message.get("event").and_then(Value::as_str) != Some("setPluginState") {
            return StateUpdateOutcome::Ignored("event_not_setPluginState");
        }
        if !self.connected.contains(plugin_uuid) {
            return StateUpdateOutcome::Ignored("plugin_not_connected");
        }
        let Some(payload) = message.get("payload").and_then(Value::as_object) else {
            return StateUpdateOutcome::Ignored("missing_payload");
        };
        let Some(key) = payload.get("key").and_then(Value::as_str) else {
            return StateUpdateOutcome::Ignored("missing_key");
        };
        let Some(decl) = self.declaration(plugin_uuid, key).cloned() else {
            return StateUpdateOutcome::Ignored("undeclared_key");
        };
        let Some(instance) = payload.get("instance").and_then(Value::as_str) else {
            return StateUpdateOutcome::Ignored("missing_instance");
        };
        if !valid_instance(instance) {
            return StateUpdateOutcome::Ignored("invalid_instance");
        }
        if decl.is_dynamic() {
            if instance.is_empty() {
                return StateUpdateOutcome::Ignored("empty_dynamic_instance");
            }
            let subscribed = self
                .subscriptions
                .get(&(plugin_uuid.to_owned(), key.to_owned()))
                .is_some_and(|set| set.contains(instance));
            if !subscribed {
                return StateUpdateOutcome::Ignored("unsubscribed_instance");
            }
        } else if !instance.is_empty() {
            return StateUpdateOutcome::Ignored("unexpected_instance");
        }
        let Some(observed_at_str) = payload.get("observedAt").and_then(Value::as_str) else {
            return StateUpdateOutcome::Ignored("missing_observed_at");
        };
        let Some(observed_secs) = parse_rfc3339_utc_secs(observed_at_str) else {
            return StateUpdateOutcome::Ignored("invalid_observed_at");
        };
        if observed_secs > now_utc_secs + MAX_OBSERVED_FUTURE_SKEW_SECS {
            return StateUpdateOutcome::Ignored("observed_at_too_far_future");
        }
        if observed_secs < now_utc_secs - MAX_OBSERVED_PAST_AGE_SECS {
            return StateUpdateOutcome::Ignored("observed_at_too_old");
        }
        let Some(status_str) = payload.get("status").and_then(Value::as_str) else {
            return StateUpdateOutcome::Ignored("missing_status");
        };
        let Some(raw_value) = payload.get("value") else {
            return StateUpdateOutcome::Ignored("missing_value");
        };
        let next_status = match status_str {
            "unknown" => {
                if !raw_value.is_null() {
                    return StateUpdateOutcome::Ignored("unknown_requires_null_value");
                }
                PluginStateStatus::Unknown
            }
            "known" => {
                let Some(parsed) = parse_typed_value(decl.value_type, raw_value) else {
                    return StateUpdateOutcome::Ignored("value_type_mismatch");
                };
                PluginStateStatus::Known(parsed)
            }
            _ => return StateUpdateOutcome::Ignored("invalid_status"),
        };

        let ttl = self
            .freshness_overrides
            .get(&(plugin_uuid.to_owned(), key.to_owned()))
            .copied()
            .unwrap_or_else(|| decl.default_freshness());
        let state_key = StateKey::new(plugin_uuid, key, instance);
        if let Some(existing) = self.entries.get_mut(&state_key) {
            let was_expired =
                now.saturating_duration_since(existing.received_at) > existing.freshness_ttl;
            let unchanged = !was_expired && existing.status == next_status;
            existing.received_at = now;
            existing.observed_at = Some(observed_at_str.to_owned());
            existing.freshness_ttl = ttl;
            if unchanged {
                return StateUpdateOutcome::Refreshed;
            }
            existing.status = next_status;
            existing.changed_at = now;
            return StateUpdateOutcome::Changed;
        }
        self.entries.insert(
            state_key,
            StateEntry {
                status: next_status,
                received_at: now,
                changed_at: now,
                observed_at: Some(observed_at_str.to_owned()),
                freshness_ttl: ttl,
            },
        );
        StateUpdateOutcome::Changed
    }

    /// Lit le statut courant d'un état à `now` : déconnecté, absent ou périmé => `Unknown`.
    pub fn get(
        &self,
        plugin_uuid: &str,
        key: &str,
        instance: &str,
        now: Instant,
    ) -> PluginStateStatus {
        let Some(entry) = self.get_fresh_entry(plugin_uuid, key, instance, now) else {
            return PluginStateStatus::Unknown;
        };
        entry.status.clone()
    }

    /// Retourne l'entrée si le plugin est connecté et la donnée non périmée.
    pub fn get_fresh_entry(
        &self,
        plugin_uuid: &str,
        key: &str,
        instance: &str,
        now: Instant,
    ) -> Option<&StateEntry> {
        if !self.connected.contains(plugin_uuid) {
            return None;
        }
        let entry = self
            .entries
            .get(&StateKey::new(plugin_uuid, key, instance))?;
        if now.saturating_duration_since(entry.received_at) > entry.freshness_ttl {
            return None;
        }
        Some(entry)
    }

    /// Évalue une condition élémentaire `plugin_state` en logique à trois valeurs (`TriState`).
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_condition(
        &self,
        plugin_uuid: &str,
        key: &str,
        instance: &str,
        op: &str,
        expected: &Value,
        for_seconds: u64,
        now: Instant,
        mut tracker: Option<(&mut ConditionHoldTracker, &str)>,
    ) -> TriState {
        let Some(entry) = self.get_fresh_entry(plugin_uuid, key, instance, now) else {
            if let Some((ref mut t, id)) = tracker {
                t.clear(id);
            }
            return TriState::Unknown;
        };
        let PluginStateStatus::Known(ref actual) = entry.status else {
            if let Some((ref mut t, id)) = tracker {
                t.clear(id);
            }
            return TriState::Unknown;
        };
        let Some(matched) = compare_plugin_state_value(actual, op, expected) else {
            if let Some((ref mut t, id)) = tracker {
                t.clear(id);
            }
            return TriState::Unknown;
        };
        if !matched {
            if let Some((ref mut t, id)) = tracker {
                t.clear(id);
            }
            return TriState::False;
        }
        if for_seconds == 0 {
            return TriState::True;
        }
        let held = if let Some((t, id)) = tracker {
            t.check_true(id, now, for_seconds)
        } else {
            now.saturating_duration_since(entry.changed_at) >= Duration::from_secs(for_seconds)
        };
        if held {
            TriState::True
        } else {
            TriState::False
        }
    }
}

fn parse_typed_value(expected_type: PluginStateType, value: &Value) -> Option<PluginStateValue> {
    match expected_type {
        PluginStateType::Bool => value.as_bool().map(PluginStateValue::Bool),
        PluginStateType::Number => value
            .as_f64()
            .filter(|n| n.is_finite())
            .map(PluginStateValue::Number),
        PluginStateType::Text => value
            .as_str()
            .filter(|s| s.len() <= 512 && !s.chars().any(char::is_control))
            .map(|s| PluginStateValue::Text(s.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest() -> Value {
        json!({
            "novydeckStates": [
                {
                    "key": "input.idle_seconds",
                    "type": "number",
                    "label": {"fr": "Inactivité clavier/souris", "en": "Keyboard/mouse idle"},
                    "unit": "s"
                },
                {
                    "key": "game.fullscreen",
                    "type": "bool",
                    "label": {"fr": "Jeu plein écran", "en": "Fullscreen game"},
                    "unit": null
                },
                {
                    "key": "ha.entity",
                    "type": "text",
                    "label": {"fr": "État d'une entité", "en": "Entity state"},
                    "unit": null,
                    "instanceSelector": "home_assistant_entity"
                }
            ]
        })
    }

    #[test]
    fn manifest_states_parsing_and_retrocompatibility() {
        assert!(parse_manifest_states(&json!({"Name": "Legacy"})).is_empty());

        let decls = parse_manifest_states(&sample_manifest());
        assert_eq!(decls.len(), 3);
        assert_eq!(decls[0].key, "input.idle_seconds");
        assert_eq!(decls[0].value_type, PluginStateType::Number);
        assert_eq!(decls[0].unit.as_deref(), Some("s"));
        assert!(!decls[0].is_dynamic());
        assert_eq!(decls[0].default_freshness(), DEFAULT_FRESHNESS_PC);

        assert_eq!(decls[2].key, "ha.entity");
        assert_eq!(decls[2].value_type, PluginStateType::Text);
        assert_eq!(
            decls[2].instance_selector.as_deref(),
            Some("home_assistant_entity")
        );
        assert!(decls[2].is_dynamic());
        assert_eq!(decls[2].default_freshness(), DEFAULT_FRESHNESS_HA);

        // Invalid keys and duplicates are ignored without failing.
        let mixed = json!({
            "novydeckStates": [
                {"key": "BadKey", "type": "bool"},
                {"key": "ok.key", "type": "bool", "label": {"fr": "OK", "en": "OK"}},
                {"key": "ok.key", "type": "text"},
                {"key": "bad.type", "type": "object"}
            ]
        });
        let parsed = parse_manifest_states(&mixed);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].key, "ok.key");
        assert_eq!(parsed[0].value_type, PluginStateType::Bool);
    }

    #[test]
    fn protocol_events_match_contract_exactly() {
        assert_eq!(
            capabilities_event(),
            json!({"event": "novydeckCapabilities", "payload": {"pluginStates": 1, "actionAck": 1, "ownEffects": 1}})
        );
        assert_eq!(
            state_subscriptions_event("ha.entity", &["binary_sensor.presence".into()]),
            json!({
                "event": "novydeckStateSubscriptions",
                "payload": {"key": "ha.entity", "instances": ["binary_sensor.presence"]}
            })
        );
        assert_eq!(
            state_subscriptions_event("ha.entity", &[]),
            json!({
                "event": "novydeckStateSubscriptions",
                "payload": {"key": "ha.entity", "instances": []}
            })
        );
        assert_eq!(
            state_options_request_event("ha.entity", "r1"),
            json!({
                "event": "novydeckStateOptions",
                "payload": {"key": "ha.entity", "requestId": "r1"}
            })
        );
    }

    #[test]
    fn registry_validation_freshness_refresh_and_disconnect() {
        let mut reg = PluginStateRegistry::new();
        let decls = parse_manifest_states(&sample_manifest());
        reg.register_plugin_decls("com.novydeck.pcactivity", decls[0..2].to_vec());
        reg.register_plugin_decls("com.novydeck.ha", vec![decls[2].clone()]);

        let t0 = Instant::now();
        let utc = parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();

        // Not connected yet => ignored.
        let msg_idle = json!({
            "event": "setPluginState",
            "payload": {
                "key": "input.idle_seconds",
                "instance": "",
                "status": "known",
                "value": 300,
                "observedAt": "2026-12-06T21:40:00Z"
            }
        });
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &msg_idle, t0, utc),
            StateUpdateOutcome::Ignored("plugin_not_connected")
        );

        reg.mark_connected("com.novydeck.pcactivity");
        // Cannot publish another plugin's key.
        let foreign = json!({
            "event": "setPluginState",
            "payload": {
                "key": "ha.entity",
                "instance": "binary_sensor.presence",
                "status": "known",
                "value": "off",
                "observedAt": "2026-12-06T21:40:00Z"
            }
        });
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &foreign, t0, utc),
            StateUpdateOutcome::Ignored("undeclared_key")
        );

        // Valid update => Changed.
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &msg_idle, t0, utc),
            StateUpdateOutcome::Changed
        );
        assert_eq!(
            reg.get("com.novydeck.pcactivity", "input.idle_seconds", "", t0),
            PluginStateStatus::Known(PluginStateValue::Number(300.0))
        );

        // Same value within TTL => Refreshed (no transition), extends freshness.
        let t5 = t0 + Duration::from_secs(5);
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &msg_idle, t5, utc + 5),
            StateUpdateOutcome::Refreshed
        );
        let t12 = t0 + Duration::from_secs(12);
        assert_eq!(
            reg.get("com.novydeck.pcactivity", "input.idle_seconds", "", t12),
            PluginStateStatus::Known(PluginStateValue::Number(300.0))
        );

        // Past 10 s TTL since t5 => Unknown.
        let t16 = t5 + Duration::from_secs(11);
        assert_eq!(
            reg.get("com.novydeck.pcactivity", "input.idle_seconds", "", t16),
            PluginStateStatus::Unknown
        );

        // Re-publish then disconnect => Unknown immediately.
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &msg_idle, t16, utc + 16),
            StateUpdateOutcome::Changed
        );
        reg.mark_disconnected("com.novydeck.pcactivity");
        assert_eq!(
            reg.get("com.novydeck.pcactivity", "input.idle_seconds", "", t16),
            PluginStateStatus::Unknown
        );
    }

    #[test]
    fn dynamic_subscriptions_and_state_options_roundtrip() {
        let mut reg = PluginStateRegistry::new();
        let decls = parse_manifest_states(&sample_manifest());
        reg.register_plugin_decls("com.novydeck.ha", vec![decls[2].clone()]);
        reg.mark_connected("com.novydeck.ha");

        let t0 = Instant::now();
        let utc = parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();
        let msg = json!({
            "event": "setPluginState",
            "payload": {
                "key": "ha.entity",
                "instance": "binary_sensor.presence",
                "status": "known",
                "value": "off",
                "observedAt": "2026-12-06T21:40:00Z"
            }
        });
        // Unsubscribed dynamic instance => ignored.
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.ha", &msg, t0, utc),
            StateUpdateOutcome::Ignored("unsubscribed_instance")
        );

        let sub_msg = reg
            .set_subscriptions("com.novydeck.ha", "ha.entity", ["binary_sensor.presence"])
            .unwrap();
        assert_eq!(
            sub_msg,
            json!({
                "event": "novydeckStateSubscriptions",
                "payload": {"key": "ha.entity", "instances": ["binary_sensor.presence"]}
            })
        );
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.ha", &msg, t0, utc),
            StateUpdateOutcome::Changed
        );
        assert_eq!(
            reg.get("com.novydeck.ha", "ha.entity", "binary_sensor.presence", t0),
            PluginStateStatus::Known(PluginStateValue::Text("off".into()))
        );

        // Unsubscribe with empty list invalidates cached entry.
        let unsub_msg = reg
            .set_subscriptions::<_, String>("com.novydeck.ha", "ha.entity", [])
            .unwrap();
        assert_eq!(unsub_msg["payload"]["instances"], json!([]));
        assert_eq!(
            reg.get("com.novydeck.ha", "ha.entity", "binary_sensor.presence", t0),
            PluginStateStatus::Unknown
        );

        // Options response validation.
        let options_resp = json!({
            "event": "novydeckStateOptions",
            "payload": {
                "key": "ha.entity",
                "requestId": "r1",
                "options": [{"id": "binary_sensor.presence", "label": "Présence bureau"}]
            }
        });
        let parsed = reg
            .parse_state_options_response("com.novydeck.ha", &options_resp)
            .unwrap();
        assert_eq!(parsed.request_id, "r1");
        assert_eq!(parsed.options.len(), 1);
        assert_eq!(parsed.options[0].id, "binary_sensor.presence");
    }

    #[test]
    fn state_options_rejects_bad_envelope_and_filters_bounded_ids() {
        let mut reg = PluginStateRegistry::new();
        let decls = parse_manifest_states(&sample_manifest());
        reg.register_plugin_decls("ha", vec![decls[2].clone()]);
        let response = json!({
            "event": "novydeckStateOptions",
            "payload": {
                "key": "ha.entity", "requestId": "r2",
                "options": [
                    {"id": "sensor.good", "label": "Good"},
                    {"id": "sensor.good", "label": "Duplicate"},
                    {"id": "bad\nname", "label": "Invalid"},
                    {"id": "", "label": "Empty"},
                    {"id": "sensor.missing_label"},
                    {"id": "sensor.second", "label": "Second"}
                ]
            }
        });
        let parsed = reg.parse_state_options_response("ha", &response).unwrap();
        assert_eq!(parsed.plugin, "ha");
        assert_eq!(parsed.request_id, "r2");
        assert_eq!(parsed.options.len(), 2);
        assert_eq!(parsed.options[1].id, "sensor.second");
        assert!(reg
            .parse_state_options_response("other", &response)
            .is_none());
        let mut invalid = response.clone();
        invalid["payload"]["requestId"] = json!("");
        assert!(reg.parse_state_options_response("ha", &invalid).is_none());
        invalid = response.clone();
        invalid["payload"]["key"] = json!("missing");
        assert!(reg.parse_state_options_response("ha", &invalid).is_none());
        invalid = response.clone();
        invalid["payload"]["options"] = json!((0..MAX_STATE_OPTIONS + 5)
            .map(|i| json!({"id": format!("sensor.{i}"), "label": "OK"}))
            .collect::<Vec<_>>());
        assert_eq!(
            reg.parse_state_options_response("ha", &invalid)
                .unwrap()
                .options
                .len(),
            MAX_STATE_OPTIONS
        );
    }

    #[test]
    fn rejects_invalid_timestamps_and_type_mismatches() {
        let mut reg = PluginStateRegistry::new();
        let decls = parse_manifest_states(&sample_manifest());
        reg.register_plugin_decls("com.novydeck.pcactivity", decls[0..2].to_vec());
        reg.mark_connected("com.novydeck.pcactivity");
        let t0 = Instant::now();
        let utc = parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();

        // Future > 5 min rejected.
        let future = json!({
            "event": "setPluginState",
            "payload": {
                "key": "game.fullscreen",
                "instance": "",
                "status": "known",
                "value": true,
                "observedAt": "2026-12-06T22:00:00Z"
            }
        });
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &future, t0, utc),
            StateUpdateOutcome::Ignored("observed_at_too_far_future")
        );

        // String for bool (no implicit coercion) rejected.
        let coerced = json!({
            "event": "setPluginState",
            "payload": {
                "key": "game.fullscreen",
                "instance": "",
                "status": "known",
                "value": "true",
                "observedAt": "2026-12-06T21:40:00Z"
            }
        });
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &coerced, t0, utc),
            StateUpdateOutcome::Ignored("value_type_mismatch")
        );

        // Unknown with non-null value rejected.
        let bad_unknown = json!({
            "event": "setPluginState",
            "payload": {
                "key": "game.fullscreen",
                "instance": "",
                "status": "unknown",
                "value": false,
                "observedAt": "2026-12-06T21:40:00Z"
            }
        });
        assert_eq!(
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &bad_unknown, t0, utc),
            StateUpdateOutcome::Ignored("unknown_requires_null_value")
        );
    }

    #[test]
    fn kleene_tristate_and_for_seconds_hold() {
        use TriState::*;
        assert_eq!(Unknown.not(), Unknown);
        assert_eq!(True.not(), False);
        assert_eq!(False.not(), True);
        assert_eq!(TriState::all(&[True, False, Unknown]), False);
        assert_eq!(TriState::all(&[True, Unknown]), Unknown);
        assert_eq!(TriState::all(&[True, True]), True);
        assert_eq!(TriState::any(&[False, True, Unknown]), True);
        assert_eq!(TriState::any(&[False, Unknown]), Unknown);
        assert_eq!(TriState::any(&[False, False]), False);
        assert!(!Unknown.is_definitely_true());

        let mut reg = PluginStateRegistry::new();
        let decls = parse_manifest_states(&sample_manifest());
        reg.register_plugin_decls("com.novydeck.pcactivity", decls[0..2].to_vec());
        reg.mark_connected("com.novydeck.pcactivity");
        let mut tracker = ConditionHoldTracker::new();
        let t0 = Instant::now();
        let utc = parse_rfc3339_utc_secs("2026-12-06T21:40:00Z").unwrap();

        let publish = |reg: &mut PluginStateRegistry, val: f64, at: Instant, u: i64| {
            let m = json!({
                "event": "setPluginState",
                "payload": {
                    "key": "input.idle_seconds",
                    "instance": "",
                    "status": "known",
                    "value": val,
                    "observedAt": "2026-12-06T21:40:00Z"
                }
            });
            reg.handle_set_plugin_state("com.novydeck.pcactivity", &m, at, u)
        };

        publish(&mut reg, 300.0, t0, utc);
        // Held 0s < 5s => False.
        assert_eq!(
            reg.evaluate_condition(
                "com.novydeck.pcactivity",
                "input.idle_seconds",
                "",
                "greater_equal",
                &json!(300),
                5,
                t0,
                Some((&mut tracker, "c1"))
            ),
            False
        );
        // Value keeps increasing (305) while staying >= 300 => still continuous hold => True at t+5s!
        let t5 = t0 + Duration::from_secs(5);
        publish(&mut reg, 305.0, t5, utc);
        assert_eq!(
            reg.evaluate_condition(
                "com.novydeck.pcactivity",
                "input.idle_seconds",
                "",
                "greater_equal",
                &json!(300),
                5,
                t5,
                Some((&mut tracker, "c1"))
            ),
            True
        );
        // Expiry resets hold and returns Unknown.
        let t20 = t5 + Duration::from_secs(15);
        assert_eq!(
            reg.evaluate_condition(
                "com.novydeck.pcactivity",
                "input.idle_seconds",
                "",
                "greater_equal",
                &json!(300),
                5,
                t20,
                Some((&mut tracker, "c1"))
            ),
            Unknown
        );
    }
}
