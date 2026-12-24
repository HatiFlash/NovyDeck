use crate::model::Config;
use anyhow::{Context, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_BACKUPS: usize = 5;

fn load_one(path: &Path) -> Result<Config> {
    let data = fs::read(path).context("Lecture de la configuration impossible")?;
    anyhow::ensure!(data.len() <= 8_000_000, "Configuration trop volumineuse");
    let mut c: Config = serde_json::from_slice(&data).context("Configuration JSON invalide")?;
    c.validate_structure()?;
    if c.schema == 1 {
        c.schema = 2;
    }
    c.blacken_factory_keys();
    for key in c.profiles.iter_mut().flat_map(|p| p.all_keys_mut()) {
        crate::audio::automatic_icon(key);
    }
    Ok(c)
}

pub fn list_backups(path: &Path) -> Vec<PathBuf> {
    let Some(parent) = path.parent() else {
        return Vec::new();
    };
    let backup_dir = parent.join("backups");
    let Ok(entries) = fs::read_dir(backup_dir) else {
        return Vec::new();
    };
    let mut backups = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("config-") && name.ends_with(".bak") {
                    backups.push(p);
                }
            }
        }
    }
    backups.sort();
    backups
}

#[allow(dead_code)]
pub fn restore_backup(target_path: &Path, backup_path: &Path) -> Result<Config> {
    let config = load_one(backup_path)?;
    save(target_path, &config)?;
    Ok(config)
}

pub fn load(path: &Path) -> Result<Config> {
    match load_one(path) {
        Ok(config) => Ok(config),
        Err(error) if path.extension().is_some_and(|e| e == "json") => {
            let backup = path.with_extension("json.bak");
            let backup_res = load_one(&backup);
            if let Ok(config) = backup_res {
                let message = format!(
                    "NovyDeck : configuration illisible ({error}); sauvegarde {} restaurée en mémoire (fichier original conservé)\n",
                    backup.display()
                );
                eprintln!("{message}");
                let _ = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path.with_file_name("novydeck-error.log"))
                    .and_then(|mut file| file.write_all(message.as_bytes()));
                return Ok(config);
            }
            for b in list_backups(path).into_iter().rev() {
                if let Ok(config) = load_one(&b) {
                    let message = format!(
                        "NovyDeck : configuration illisible ({error}); point de restauration {} utilisé en mémoire\n",
                        b.display()
                    );
                    eprintln!("{message}");
                    return Ok(config);
                }
            }
            Err(error).with_context(|| {
                format!(
                    "Configuration invalide et aucune sauvegarde fonctionnelle trouvée pour {}",
                    path.display()
                )
            })
        }
        Err(error) => Err(error),
    }
}

fn rotate_backups(backup_dir: &Path, path: &Path, content: &[u8]) -> Result<()> {
    fs::create_dir_all(backup_dir)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let new_backup = backup_dir.join(format!("config-{now}.bak"));
    let mut tmp = tempfile::NamedTempFile::new_in(backup_dir)?;
    tmp.write_all(content)?;
    tmp.as_file().sync_all()?;
    tmp.persist(&new_backup).map_err(|e| e.error)?;

    let mut existing = list_backups(path);
    if existing.len() > MAX_BACKUPS {
        let to_remove = existing.len() - MAX_BACKUPS;
        for p in existing.drain(..to_remove) {
            let _ = fs::remove_file(p);
        }
    }
    Ok(())
}

/// F-02 : lit un fichier JSON dont la racine est un objet. Absent → `{}` ; illisible ou non-objet → erreur (jamais écrasé en silence).
pub fn read_json_object(path: &Path) -> Result<serde_json::Value> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(serde_json::json!({})),
        Err(e) => return Err(e).with_context(|| format!("{} illisible", path.display())),
    };
    let value: serde_json::Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("{} n'est pas un JSON valide", path.display()))?;
    anyhow::ensure!(
        value.is_object(),
        "{} ne contient pas un objet JSON",
        path.display()
    );
    Ok(value)
}

/// F-02 : écriture atomique (fichier temporaire du même dossier, sync, copie `.bak` de l'ancien contenu, rename).
pub fn write_json_atomic(path: &Path, value: &serde_json::Value) -> Result<()> {
    let parent = path.parent().context("Dossier invalide")?;
    fs::create_dir_all(parent)?;
    let bytes = serde_json::to_vec_pretty(value)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(&bytes)?;
    tmp.as_file().sync_all()?;
    if let Ok(old) = fs::read(path) {
        let mut backup = tempfile::NamedTempFile::new_in(parent)?;
        backup.write_all(&old)?;
        backup.as_file().sync_all()?;
        backup
            .persist(path.with_extension("json.bak"))
            .map_err(|e| e.error)?;
    }
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// F-02 : fusionne les réglages globaux d'un plugin dans `plugin-settings.json` sans jamais écraser un fichier illisible.
pub fn set_plugin_settings(path: &Path, plugin: &str, settings: &serde_json::Value) -> Result<()> {
    let mut all = read_json_object(path)?;
    all[plugin] = settings.clone();
    write_json_atomic(path, &all)
}

/// Écriture disque unique : un seul `save_inner` à la fois, et par chemin la dernière génération
/// écrite. Une écriture plus ancienne (ticket < dernier ticket écrit) qui arrive après une plus
/// récente est abandonnée : elle ne peut pas écraser la dernière version.
static DISK: std::sync::Mutex<Option<std::collections::HashMap<PathBuf, u64>>> =
    std::sync::Mutex::new(None);
static TICKET: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Génération à prendre au moment de copier la config (avant d'écrire hors verrou applicatif).
pub fn next_ticket() -> u64 {
    TICKET.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
}

/// Écrit `c` (copie prise au `ticket`) de façon sérialisée. `Ok(())` aussi si une génération plus
/// récente est déjà sur disque (écriture périmée ignorée).
pub fn save_ticketed(path: &Path, c: &Config, ticket: u64, rotate: bool) -> Result<()> {
    let mut guard = DISK.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(Default::default);
    if map.get(path).is_some_and(|last| *last > ticket) {
        return Ok(());
    }
    save_inner(path, c, rotate)?;
    map.insert(path.to_path_buf(), ticket);
    Ok(())
}

pub fn save(path: &Path, c: &Config) -> Result<()> {
    save_ticketed(path, c, next_ticket(), true)
}

/// F-01 : sauvegarde regroupée des réglages de plugin. Même écriture atomique et même copie `.bak`,
/// mais sans copie horodatée dans `backups/` (une par rafale serait de toute façon du bruit).
pub fn save_light(path: &Path, c: &Config) -> Result<()> {
    save_ticketed(path, c, next_ticket(), false)
}

fn save_inner(path: &Path, c: &Config, rotate: bool) -> Result<()> {
    c.validate_structure()?;
    let parent = path.parent().context("Dossier de configuration invalide")?;
    fs::create_dir_all(parent)?;
    let bytes = serde_json::to_vec_pretty(c)?;
    anyhow::ensure!(bytes.len() <= 8_000_000, "Configuration trop volumineuse");
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(&bytes)?;
    tmp.as_file().sync_all()?;
    if path.exists() {
        // Ne jamais remplacer une sauvegarde saine par un fichier source corrompu.
        if load_one(path).is_ok() {
            let existing_data = fs::read(path)?;
            let mut backup = tempfile::NamedTempFile::new_in(parent)?;
            backup.write_all(&existing_data)?;
            backup.as_file().sync_all()?;
            backup
                .persist(path.with_extension("json.bak"))
                .map_err(|e| e.error)?;
            if rotate {
                let _ = rotate_backups(&parent.join("backups"), path, &existing_data);
            }
        }
    }
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_ticket_never_overwrites_a_newer_generation_and_concurrent_saves_stay_valid() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut v1 = Config::default();
        v1.keys_mut()[6].label = "v1".into();
        let mut v2 = v1.clone();
        v2.keys_mut()[6].label = "v2".into();
        let (t1, t2) = (next_ticket(), next_ticket());
        save_ticketed(&path, &v2, t2, true).unwrap();
        save_ticketed(&path, &v1, t1, true).unwrap(); // périmée : ignorée
        assert_eq!(load_one(&path).unwrap().keys()[6].label, "v2");
        let handles: Vec<_> = (0..8)
            .map(|i| {
                let (path, mut c) = (path.clone(), v1.clone());
                c.keys_mut()[6].label = format!("g{i}");
                let t = next_ticket();
                std::thread::spawn(move || save_ticketed(&path, &c, t, i % 2 == 0).unwrap())
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        let last = load_one(&path).unwrap();
        assert_eq!(last.keys()[6].label, "g7");
        assert!(load_one(&path.with_extension("json.bak")).is_ok());
    }

    #[test]
    fn old_keys_keep_their_background_and_no_fill_preserves_the_saved_color() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut legacy = serde_json::to_value(Config::default()).unwrap();
        for key in legacy["profiles"][0]["keys"].as_array_mut().unwrap() {
            key.as_object_mut().unwrap().remove("background");
            key["color"] = serde_json::json!([137, 165, 218]);
        }
        legacy.as_object_mut().unwrap().remove("black_keys");
        std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
        let mut config = load(&path).unwrap();
        assert!(config.keys().iter().all(|k| k.background));
        let original = config.keys()[1].color;
        config.keys_mut()[1].background = false;
        save(&path, &config).unwrap();
        let saved = load(&path).unwrap();
        assert!(!saved.keys()[1].background);
        assert_eq!(saved.keys()[1].color, original);
        assert!(saved.keys()[0].background);
    }

    #[test]
    fn only_empty_keys_turn_black_once_and_later_openings_change_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut old = serde_json::to_value(Config::default()).unwrap();
        old.as_object_mut().unwrap().remove("black_keys");
        for key in old["profiles"][0]["keys"].as_array_mut().unwrap() {
            key["background"] = true.into();
            for (field, value) in [
                ("label", serde_json::json!("")),
                ("image", serde_json::json!("")),
                ("steps", serde_json::json!([])),
                ("color", serde_json::json!([35, 44, 60])),
            ] {
                key[field] = value;
            }
        }
        old["profiles"][0]["keys"][3]["color"] = serde_json::json!([137, 165, 218]);
        old["profiles"][0]["keys"][4]["label"] = "Ma touche".into();
        std::fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        let mut config = load(&path).unwrap();
        for (index, key) in config.keys().iter().enumerate() {
            assert_eq!(key.background, index == 3 || index == 4, "touche {index}");
        }
        config.keys_mut()[5].background = true;
        config.keys_mut()[6].background = true;
        config.keys_mut()[6].color = [200, 30, 30];
        // Plusieurs ouvertures de suite : les fonds réglés à la main ne bougent plus.
        for _ in 0..3 {
            save(&path, &config).unwrap();
            let reopened = load(&path).unwrap();
            for (before, after) in config.keys().iter().zip(reopened.keys()) {
                assert_eq!(
                    (before.background, before.color),
                    (after.background, after.color)
                );
            }
            config = reopened;
        }
    }

    #[test]
    fn old_configuration_migrates_without_losing_keys_or_images() {
        let mut old = serde_json::to_value(Config::default()).unwrap();
        old["schema"] = 1.into();
        old.as_object_mut().unwrap().remove("page");
        old.as_object_mut().unwrap().remove("trail");
        old["profiles"][0].as_object_mut().unwrap().remove("pages");
        old["profiles"][0]["keys"][0]["image"] = "C:\\icons\\my-image.png".into();
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("config.json");
        let original = serde_json::to_vec(&old).unwrap();
        fs::write(&path, &original).unwrap();
        let c = load(&path).unwrap();
        assert_eq!(c.schema, 2);
        assert_eq!(c.keys()[0].image, "C:\\icons\\my-image.png");
        assert_eq!(c.keys()[1].label, "Lecture");
        assert_eq!(fs::read(&path).unwrap(), original);
        save(&path, &c).unwrap();
        assert_eq!(fs::read(path.with_extension("json.bak")).unwrap(), original);
    }

    #[test]
    fn save_replaces_and_preserves_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut c = Config::default();
        save(&path, &c).unwrap();
        c.brightness = 42;
        save(&path, &c).unwrap();
        assert_eq!(load(&path).unwrap().brightness, 42);
        assert_eq!(
            load(&path.with_extension("json.bak")).unwrap().brightness,
            70
        );
    }

    #[test]
    fn corrupted_main_recovers_backup_and_never_overwrites_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut c = Config::default();
        save(&path, &c).unwrap();
        c.brightness = 42;
        save(&path, &c).unwrap();
        let backup = path.with_extension("json.bak");
        let original_backup = fs::read(&backup).unwrap();
        fs::write(&path, b"{invalid").unwrap();
        assert_eq!(load(&path).unwrap().brightness, 70);
        save(&path, &c).unwrap();
        assert_eq!(fs::read(&backup).unwrap(), original_backup);
        assert_eq!(load(&path).unwrap().brightness, 42);
    }

    #[test]
    fn invalid_save_leaves_good_config_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut c = Config::default();
        save(&path, &c).unwrap();
        c.active = 999;
        assert!(save(&path, &c).is_err());
        assert_eq!(load(&path).unwrap().active, 0);
    }

    #[test]
    fn rotates_and_restores_timestamped_backups() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut c = Config::default();
        save(&path, &c).unwrap();
        for b in 1..=7 {
            c.brightness = b * 10;
            save(&path, &c).unwrap();
        }
        let backups = list_backups(&path);
        assert!(backups.len() <= MAX_BACKUPS);
        assert!(!backups.is_empty());
        let restored = restore_backup(&path, &backups[0]).unwrap();
        assert_eq!(load(&path).unwrap().brightness, restored.brightness);
    }

    #[test]
    fn plugin_settings_merge_atomically_and_never_overwrite_unreadable_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("plugin-settings.json");
        set_plugin_settings(&path, "a", &serde_json::json!({"x": 1})).unwrap();
        assert!(
            !path.with_extension("json.bak").exists(),
            "pas d'ancien contenu à sauvegarder"
        );
        set_plugin_settings(&path, "b", &serde_json::json!({"y": 2})).unwrap();
        let all = read_json_object(&path).unwrap();
        assert_eq!(all, serde_json::json!({"a": {"x": 1}, "b": {"y": 2}}));
        assert_eq!(
            read_json_object(&path.with_extension("json.bak")).unwrap(),
            serde_json::json!({"a": {"x": 1}})
        );
        let truncated = b"{\"a\": {\"x\": 1".to_vec();
        fs::write(&path, &truncated).unwrap();
        assert!(set_plugin_settings(&path, "c", &serde_json::json!({})).is_err());
        assert_eq!(
            fs::read(&path).unwrap(),
            truncated,
            "fichier tronqué intact"
        );
        fs::write(&path, b"[1,2]").unwrap();
        assert!(
            read_json_object(&path).is_err()
                && set_plugin_settings(&path, "c", &serde_json::json!({})).is_err()
        );
        assert_eq!(
            read_json_object(&dir.path().join("absent.json")).unwrap(),
            serde_json::json!({})
        );
    }
}
