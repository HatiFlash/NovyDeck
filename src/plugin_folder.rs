//! Dynamic plugin folders: untrusted WS input is reduced to inert labels and opaque IDs.
use serde_json::{json, Value};
use std::collections::HashSet;

const MAX_MESSAGE: usize = 96 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub subtitle: Option<String>,
    pub active: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    pub plugin: String,
    pub action: String,
    pub context: String,
    pub generation: u64,
    pub id: String,
    pub title: String,
    pub close_on_select: bool,
    pub items: Vec<Item>,
}
fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':'))
}
fn text(s: &str, max_chars: usize) -> bool {
    !s.is_empty()
        && s.len() <= max_chars * 4
        && s.chars().count() <= max_chars
        && !s.chars().any(char::is_control)
}
impl Folder {
    /// `action` and `context` must come from the runtime's live Visible, never from the message.
    pub fn parse(
        plugin: &str,
        action: &str,
        context: &str,
        generation: u64,
        message: &Value,
    ) -> Result<Self, &'static str> {
        if serde_json::to_vec(message)
            .map_err(|_| "JSON invalide")?
            .len()
            > MAX_MESSAGE
        {
            return Err("Message trop volumineux");
        }
        let root = message.as_object().ok_or("Message invalide")?;
        if root
            .keys()
            .any(|k| !matches!(k.as_str(), "event" | "context" | "action" | "payload"))
        {
            return Err("Champ racine non autorisé");
        }
        if message["event"] != "novydeckOpenFolder"
            || message["context"].as_str() != Some(context)
            || message
                .get("action")
                .is_some_and(|a| a.as_str() != Some(action))
            || message.get("__pi").is_some()
        {
            return Err("Contexte ou action invalide");
        }
        let payload = message["payload"].as_object().ok_or("Payload invalide")?;
        if payload.keys().any(|k| {
            !matches!(
                k.as_str(),
                "folderId" | "title" | "closeOnSelect" | "maxItems" | "items"
            )
        }) {
            return Err("Champ non autorisé");
        }
        let id = payload
            .get("folderId")
            .and_then(Value::as_str)
            .filter(|s| identifier(s))
            .ok_or("ID de dossier invalide")?;
        let title = payload
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| text(s, 256))
            .ok_or("Titre invalide")?;
        let items = payload
            .get("items")
            .and_then(Value::as_array)
            .filter(|a| a.len() <= 200)
            .ok_or("Liste invalide")?;
        if payload.get("maxItems").is_some_and(|n| {
            n.as_u64()
                .is_none_or(|n| n == 0 || n > 200 || items.len() > n as usize)
        }) {
            return Err("Capacité invalide");
        }
        let close_on_select = payload
            .get("closeOnSelect")
            .map(Value::as_bool)
            .unwrap_or(Some(true))
            .ok_or("Fermeture invalide")?;
        let mut seen = HashSet::new();
        let mut parsed = Vec::with_capacity(items.len());
        for item in items {
            let fields = item.as_object().ok_or("Item invalide")?;
            if fields
                .keys()
                .any(|k| !matches!(k.as_str(), "id" | "label" | "subtitle" | "active"))
            {
                return Err("Champ d'item non autorisé");
            }
            let item_id = fields
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| identifier(s))
                .ok_or("ID d'item invalide")?;
            if !seen.insert(item_id) {
                return Err("ID d'item dupliqué");
            }
            let label = fields
                .get("label")
                .and_then(Value::as_str)
                .filter(|s| text(s, 256))
                .ok_or("Libellé invalide")?;
            let subtitle = match fields.get("subtitle") {
                Some(value) => Some(value.as_str().ok_or("Sous-titre invalide")?),
                None => None,
            };
            if subtitle.is_some_and(|s| !text(s, 256)) {
                return Err("Sous-titre invalide");
            }
            let active = fields
                .get("active")
                .map(Value::as_bool)
                .unwrap_or(Some(false))
                .ok_or("État invalide")?;
            parsed.push(Item {
                id: item_id.into(),
                label: label.into(),
                subtitle: subtitle.map(str::to_owned),
                active,
            });
        }
        Ok(Self {
            plugin: plugin.into(),
            action: action.into(),
            context: context.into(),
            generation,
            id: id.into(),
            title: title.into(),
            close_on_select,
            items: parsed,
        })
    }
    pub fn selection(
        &self,
        plugin: &str,
        context: &str,
        action: &str,
        generation: u64,
        folder_id: &str,
        index: usize,
        item_id: &str,
    ) -> Option<Value> {
        if self.plugin != plugin
            || self.context != context
            || self.action != action
            || self.generation != generation
            || self.id != folder_id
            || self.items.get(index)?.id != item_id
        {
            return None;
        }
        Some(
            json!({"event":"novydeckFolderSelect","action":self.action,"context":self.context,"payload":{"folderId":self.id,"itemId":item_id,"index":index}}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn msg() -> Value {
        json!({"event":"novydeckOpenFolder","context":"ctx","payload":{"folderId":"ha-folder:ctx:1","title":"Été","items":[{"id":"0","label":"Soirée d'été"}]}})
    }
    fn parse(v: &Value) -> Result<Folder, &'static str> {
        Folder::parse("plugin", "action", "ctx", 3, v)
    }
    #[test]
    fn bounds_and_injection() {
        assert!(parse(&msg()).is_ok());
        let mut v = msg();
        v["payload"]["items"] = json!((0..201)
            .map(|i| json!({"id":i.to_string(),"label":"x"}))
            .collect::<Vec<_>>());
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["items"][0]["id"] = json!("../run");
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["items"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"0","label":"x"}));
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["title"] = json!("x".repeat(MAX_MESSAGE));
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["url"] = json!("https://example.com");
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["context"] = json!("forged");
        assert!(parse(&v).is_err());
    }
    #[test]
    fn utf8_and_strict_fields_and_max_items() {
        let mut v = msg();
        v["payload"]["title"] = json!("É".repeat(128));
        v["payload"]["items"][0]["label"] = json!("🌅".repeat(80));
        v["payload"]["maxItems"] = json!(200);
        v["payload"]["closeOnSelect"] = json!(false);
        let ok = parse(&v).unwrap();
        assert!(!ok.close_on_select);
        let mut v = msg();
        v["url"] = json!("https://example.com");
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["__pi"] = json!("pi-1");
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["title"] = json!("line1\nline2");
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["items"][0]["subtitle"] = json!("bad\0sub");
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["maxItems"] = json!(0);
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["maxItems"] = json!(201);
        assert!(parse(&v).is_err());
        let mut v = msg();
        v["payload"]["items"] = json!([{"id":"0","label":"a"},{"id":"1","label":"b"}]);
        v["payload"]["maxItems"] = json!(1);
        assert!(parse(&v).is_err());
    }
    #[test]
    fn selection_requires_exact_session() {
        let f = parse(&msg()).unwrap();
        assert!(f
            .selection("plugin", "ctx", "action", 3, "ha-folder:ctx:1", 0, "0")
            .is_some());
        for (p, c, a, g, id, i, item) in [
            ("other", "ctx", "action", 3, "ha-folder:ctx:1", 0, "0"),
            ("plugin", "forged", "action", 3, "ha-folder:ctx:1", 0, "0"),
            ("plugin", "ctx", "action", 4, "ha-folder:ctx:1", 0, "0"),
            ("plugin", "ctx", "action", 3, "old", 0, "0"),
            ("plugin", "ctx", "action", 3, "ha-folder:ctx:1", 0, "1"),
        ] {
            assert!(f.selection(p, c, a, g, id, i, item).is_none());
        }
    }
}
