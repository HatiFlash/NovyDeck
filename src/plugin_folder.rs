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

/// A temporary overlay: positions are deck keys, not persisted profile bindings.
/// The first key goes back; the last two change page (13 and 14 on a fifteen-key deck).
const DEFAULT_KEYS: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderSlot<'a> {
    Back,
    Item { index: usize, item_id: &'a str },
    Previous,
    Next,
}

/// Borrows the validated folder; never copies item settings into a profile.
pub struct FolderPage<'a> {
    folder: &'a Folder,
    page: usize,
    keys: usize,
}

impl<'a> FolderPage<'a> {
    pub fn new(folder: &'a Folder) -> Self {
        Self::for_keys(folder, DEFAULT_KEYS)
    }
    /// Uses every key of the deck grid; at least one key always shows an item.
    pub fn for_keys(folder: &'a Folder, keys: usize) -> Self {
        Self {
            folder,
            page: 0,
            keys: keys.max(4),
        }
    }
    fn page_items(&self) -> usize {
        self.keys - 3
    }

    /// A new session (including a changed context or generation) starts at page zero.
    pub fn set_folder(&mut self, folder: &'a Folder) {
        if self.folder.plugin != folder.plugin
            || self.folder.action != folder.action
            || self.folder.context != folder.context
            || self.folder.generation != folder.generation
            || self.folder.id != folder.id
        {
            self.page = 0;
        }
        self.folder = folder;
        self.set_page(self.page);
    }

    pub fn page_count(&self) -> usize {
        self.folder.items.len().div_ceil(self.page_items()).max(1)
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn set_page(&mut self, page: usize) {
        self.page = page.min(self.page_count() - 1);
    }

    pub fn previous(&mut self) {
        self.page = self.page.saturating_sub(1);
    }

    pub fn next(&mut self) {
        self.set_page(self.page.saturating_add(1));
    }

    /// None means an empty key; item indices and IDs refer to the current folder.
    pub fn slot(&self, key: usize) -> Option<FolderSlot<'_>> {
        let (previous, next) = (self.keys - 2, self.keys - 1);
        match key {
            0 => Some(FolderSlot::Back),
            _ if key < previous => {
                let index = self.page * self.page_items() + key - 1;
                self.folder.items.get(index).map(|item| FolderSlot::Item {
                    index,
                    item_id: &item.id,
                })
            }
            _ if key == previous && self.page_count() > 1 => Some(FolderSlot::Previous),
            _ if key == next && self.page_count() > 1 => Some(FolderSlot::Next),
            _ => None,
        }
    }

    /// Dispatch an overlay key without touching any configured profile key.
    pub fn press(&mut self, key: usize) -> Option<FolderSlot<'_>> {
        match key {
            _ if key == self.keys - 2 && self.page_count() > 1 => self.previous(),
            _ if key == self.keys - 1 && self.page_count() > 1 => self.next(),
            _ => return self.slot(key),
        }
        self.slot(key)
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
    fn folder_with(count: usize, id: &str, context: &str) -> Folder {
        let mut folder = parse(&msg()).unwrap();
        folder.id = id.into();
        folder.context = context.into();
        folder.items = (0..count)
            .map(|index| Item {
                id: format!("item-{index}"),
                label: "same label".into(),
                subtitle: None,
                active: false,
            })
            .collect();
        folder
    }
    #[test]
    fn small_and_large_grids_use_all_their_keys() {
        let folder = folder_with(20, "one", "ctx");
        for keys in [6, 8, 13, 32, 36] {
            let mut seen = Vec::new();
            let pages = FolderPage::for_keys(&folder, keys).page_count();
            for page in 0..pages {
                let mut view = FolderPage::for_keys(&folder, keys);
                view.set_page(page);
                assert_eq!(view.slot(0), Some(FolderSlot::Back));
                assert_eq!(view.slot(keys), None);
                let next = (pages > 1).then_some(FolderSlot::Next);
                assert_eq!(view.slot(keys - 1), next);
                seen.extend((0..keys).filter_map(|key| match view.slot(key) {
                    Some(FolderSlot::Item { index, .. }) => Some(index),
                    _ => None,
                }));
            }
            assert_eq!(seen, (0..20).collect::<Vec<_>>());
        }
    }
    #[test]
    fn pagination_boundaries_and_stable_mapping() {
        for (count, pages) in [(0, 1), (1, 1), (12, 1), (13, 2), (24, 2), (200, 17)] {
            let folder = folder_with(count, "one", "ctx");
            let mut view = FolderPage::new(&folder);
            assert_eq!(view.page_count(), pages);
            assert_eq!(view.page(), 0);
            assert_eq!(view.slot(0), Some(FolderSlot::Back));
            assert_eq!(
                view.slot(1),
                (count > 0).then_some(FolderSlot::Item {
                    index: 0,
                    item_id: "item-0"
                })
            );
            assert_eq!(
                view.slot(12),
                (count >= 12).then_some(FolderSlot::Item {
                    index: 11,
                    item_id: "item-11"
                })
            );
            assert_eq!(
                view.slot(13),
                if pages > 1 {
                    Some(FolderSlot::Previous)
                } else {
                    None
                }
            );
            assert_eq!(
                view.slot(14),
                if pages > 1 {
                    Some(FolderSlot::Next)
                } else {
                    None
                }
            );
            view.set_page(usize::MAX);
            assert_eq!(view.page(), pages - 1);
            let last = (pages - 1) * 12;
            assert_eq!(
                view.slot(1),
                (last < count).then(|| FolderSlot::Item {
                    index: last,
                    item_id: &folder.items[last.min(count.saturating_sub(1))].id
                })
            );
            assert_eq!(
                view.slot(14),
                if pages > 1 {
                    Some(FolderSlot::Next)
                } else {
                    None
                }
            );
            view.next();
            assert_eq!(view.page(), pages - 1);
            view.previous();
            assert_eq!(view.page(), pages.saturating_sub(2));
            view.set_page(0);
            view.previous();
            assert_eq!(view.page(), 0);
            assert_eq!(view.slot(15), None);
            if count == 200 {
                assert_eq!(
                    view.press(14),
                    Some(FolderSlot::Next),
                    "page suivante toujours réservée à la navigation"
                );
                view.set_page(16);
                assert_eq!(
                    view.slot(8),
                    Some(FolderSlot::Item {
                        index: 199,
                        item_id: "item-199"
                    })
                );
                assert_eq!(view.slot(9), None);
                assert_eq!(view.slot(13), Some(FolderSlot::Previous));
            }
        }
    }
    #[test]
    fn pagination_rebind_resets_only_new_session_and_never_mutates_profiles() {
        let first = folder_with(200, "one", "ctx");
        let second = folder_with(13, "two", "ctx");
        let third = folder_with(13, "two", "other-context");
        let original = first.clone();
        let mut view = FolderPage::new(&first);
        view.set_page(9);
        view.set_folder(&first);
        assert_eq!(view.page(), 9);
        view.set_folder(&second);
        assert_eq!(view.page(), 0);
        assert_eq!(view.press(14), Some(FolderSlot::Next));
        assert_eq!(view.page(), 1);
        assert_eq!(
            view.press(1),
            Some(FolderSlot::Item {
                index: 12,
                item_id: "item-12"
            })
        );
        assert_eq!(view.press(13), Some(FolderSlot::Previous));
        assert_eq!(view.page(), 0);
        view.next();
        view.set_folder(&third);
        assert_eq!(view.page(), 0);
        let mut regenerated = third.clone();
        regenerated.generation += 1;
        view.next();
        view.set_folder(&regenerated);
        assert_eq!(view.page(), 0);
        assert_eq!(first, original);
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
