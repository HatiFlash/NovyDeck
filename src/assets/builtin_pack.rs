//! Built-in static icon pack ("NovyDeck Essentials") shipped alongside the executable.
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

pub const PACK_DIR: &str = "novydeck-essentials";
pub const PACK_NAME: &str = "NovyDeck Essentials";

static CATALOG_CACHE: OnceLock<Mutex<HashMap<(PathBuf, bool), Arc<Vec<Entry>>>>> = OnceLock::new();
static KEYWORDS_CACHE: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();

#[derive(Deserialize)]
struct Catalog {
    schema_version: u32,
    name: String,
    categories: Vec<Category>,
    icons: Vec<CatalogIcon>,
}

#[derive(Deserialize)]
struct Category {
    id: String,
    en: String,
    fr: String,
}

#[derive(Deserialize)]
struct CatalogIcon {
    id: String,
    file: String,
    cat: String,
    name: String,
    #[serde(default)]
    kw_en: String,
    #[serde(default)]
    kw_fr: String,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub pack: String,
    pub category: String,
    pub name: String,
    pub keywords: String,
    pub path: PathBuf,
}

/// Resolve the built-in pack root from the executable path and Cargo manifest directory.
/// The executable directory takes priority for both the installer and portable ZIP;
/// the checkout is used only when running from a development build (including tests).
pub fn resolve_root(exe: &Path, manifest_dir: &Path) -> PathBuf {
    let beside = exe.with_file_name("res").join("icon-packs").join(PACK_DIR);
    if beside.is_dir() {
        beside
    } else if exe.starts_with(manifest_dir.join("target")) {
        manifest_dir.join("res/icon-packs").join(PACK_DIR)
    } else {
        beside
    }
}

pub fn installed_root() -> Result<PathBuf> {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    if let Some(root) = ROOT.get() {
        return Ok(root.clone());
    }
    let exe = std::env::current_exe()?;
    let root = resolve_root(&exe, Path::new(env!("CARGO_MANIFEST_DIR")));
    Ok(ROOT.get_or_init(|| root).clone())
}

// Windows reparse tags: mount point (junction) and symbolic link. Cloud/WOF tags
// are not links and must remain usable in portable installations.
#[cfg(any(windows, test))]
fn is_link_tag(tag: u32) -> bool {
    matches!(tag, 0xA000_0003 | 0xA000_000C)
}

#[cfg(windows)]
fn windows_link(path: &Path) -> Result<bool> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        FileAttributeTagInfo, GetFileInformationByHandleEx, FILE_ATTRIBUTE_TAG_INFO,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    };

    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let mut info = FILE_ATTRIBUTE_TAG_INFO {
        FileAttributes: 0,
        ReparseTag: 0,
    };
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileAttributeTagInfo,
            (&mut info as *mut FILE_ATTRIBUTE_TAG_INFO).cast(),
            std::mem::size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(is_link_tag(info.ReparseTag))
}

fn check_not_link(path: &Path, relative: &str) -> Result<std::fs::Metadata> {
    let metadata = std::fs::symlink_metadata(path)
        .with_context(|| format!("ressource du pack absente : {relative}"))?;
    if metadata.file_type().is_symlink() {
        bail!("lien symbolique interdit : {relative}");
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 && windows_link(path)? {
            bail!("lien de réanalyse interdit : {relative}");
        }
    }
    Ok(metadata)
}

fn checked_file(root: &Path, relative: &str, extension: &str) -> Result<PathBuf> {
    let p = Path::new(relative);
    if !p.components().all(|c| matches!(c, Component::Normal(_)))
        || !p
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
    {
        bail!("chemin de ressource invalide : {relative}");
    }
    let mut path = root.to_path_buf();
    for component in p.components() {
        path.push(component);
        check_not_link(&path, relative)?;
    }
    if !path.is_file() {
        bail!("ressource du pack absente : {relative}");
    }
    Ok(path)
}

fn checked_icon_path(
    root: &Path,
    relative: &str,
    verified_dirs: &mut HashSet<PathBuf>,
) -> Result<PathBuf> {
    let p = Path::new(relative);
    if !p.components().all(|c| matches!(c, Component::Normal(_)))
        || !p
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        bail!("chemin d'icône invalide : {relative}");
    }
    let mut path = root.to_path_buf();
    let components: Vec<_> = p.components().collect();
    for (idx, component) in components.iter().enumerate() {
        path.push(component);
        let is_last = idx + 1 == components.len();
        if is_last {
            let meta = check_not_link(&path, relative)?;
            if !meta.is_file() {
                bail!("icône du pack absente : {relative}");
            }
        } else if verified_dirs.insert(path.clone()) {
            let meta = check_not_link(&path, relative)?;
            if !meta.is_dir() {
                bail!("dossier d'icône invalide : {relative}");
            }
        }
    }
    Ok(path)
}

pub fn load(root: &Path, english: bool) -> Result<Vec<Entry>> {
    let catalog_path = checked_file(root, "catalog.json", "json")?;
    let bytes = std::fs::read(&catalog_path).context("catalogue du pack intégré absent")?;
    if bytes.len() > 8_000_000 {
        bail!("catalogue du pack intégré trop volumineux");
    }
    let catalog: Catalog =
        serde_json::from_slice(&bytes).context("catalogue du pack intégré invalide")?;
    if catalog.schema_version != 1 || catalog.icons.is_empty() {
        bail!("version ou contenu du catalogue intégré invalides");
    }
    let categories: HashMap<&str, (&str, &str)> = catalog
        .categories
        .iter()
        .map(|c| (c.id.as_str(), (c.en.as_str(), c.fr.as_str())))
        .collect();
    let pack_name = if catalog.name.trim().is_empty() {
        PACK_NAME.to_string()
    } else {
        catalog.name.clone()
    };
    let mut verified_dirs = HashSet::new();
    let mut entries = Vec::with_capacity(catalog.icons.len());
    for icon in &catalog.icons {
        let path = checked_icon_path(root, &icon.file, &mut verified_dirs)?;
        let (cat_en, cat_fr) = categories
            .get(icon.cat.as_str())
            .copied()
            .unwrap_or((icon.cat.as_str(), icon.cat.as_str()));
        let category = if english { cat_en } else { cat_fr };
        let keywords = format!(
            "{cat_en} {cat_fr} {} {} {}",
            icon.id, icon.kw_en, icon.kw_fr
        )
        .to_lowercase();
        entries.push(Entry {
            pack: pack_name.clone(),
            category: category.to_string(),
            name: icon.name.clone(),
            keywords,
            path,
        });
    }
    Ok(entries)
}

fn load_cached(root: &Path, english: bool) -> Result<Arc<Vec<Entry>>> {
    let cache = CATALOG_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (root.to_path_buf(), english);
    if let Some(entries) = cache.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return Ok(entries);
    }
    let loaded = Arc::new(load(root, english)?);
    if let Ok(mut kw_map) = KEYWORDS_CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
    {
        for entry in loaded.iter() {
            kw_map.insert(
                entry.path.clone(),
                format!("{} {}", entry.category, entry.keywords),
            );
        }
    }
    if let Ok(mut map) = cache.lock() {
        map.insert(key, Arc::clone(&loaded));
    }
    Ok(loaded)
}

pub fn load_installed_icons(english: bool) -> Vec<crate::assets::Icon> {
    let Ok(root) = installed_root() else {
        return Vec::new();
    };
    let Ok(entries) = load_cached(&root, english) else {
        return Vec::new();
    };
    entries
        .iter()
        .map(|entry| crate::assets::Icon {
            pack: entry.pack.clone(),
            name: entry.name.clone(),
            path: entry.path.clone(),
        })
        .collect()
}

pub fn matches_query(pack: &str, name: &str, keywords: &str, query: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    let haystack = format!("{pack} {name} {keywords}").to_lowercase();
    trimmed
        .to_lowercase()
        .split_whitespace()
        .all(|token| haystack.contains(token))
}

pub fn matches_icon(icon: &crate::assets::Icon, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let keywords = KEYWORDS_CACHE
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|m| m.get(&icon.path).cloned())
        .unwrap_or_default();
    matches_query(&icon.pack, &icon.name, &keywords, query)
}

#[allow(dead_code)]
pub fn search<'a>(entries: &'a [Entry], query: &str, category: Option<&str>) -> Vec<&'a Entry> {
    let cat_filter = category.map(|c| c.trim().to_lowercase());
    entries
        .iter()
        .filter(|entry| {
            cat_filter
                .as_deref()
                .is_none_or(|c| c.is_empty() || entry.category.to_lowercase() == c)
                && matches_query(&entry.pack, &entry.name, &entry.keywords, query)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_catalog_loads_and_has_valid_144px_black_background_icons() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("res/icon-packs")
            .join(PACK_DIR);
        assert!(root.join("LICENSE").is_file(), "missing LICENSE");
        assert!(root.join("NOTICE.txt").is_file(), "missing NOTICE.txt");

        let entries_fr = load(&root, false).expect("builtin icon pack catalog should load");
        let entries_en = load(&root, true).expect("builtin icon pack catalog (EN) should load");
        assert_eq!(entries_fr.len(), entries_en.len());
        assert!(
            entries_fr.len() >= 5000,
            "expected at least 5000 icons, got {}",
            entries_fr.len()
        );
        for entry in &entries_fr {
            assert_eq!(entry.pack, PACK_NAME);
            assert!(!entry.name.is_empty());
            assert!(!entry.category.is_empty());
            let lower = entry.path.to_string_lossy().to_lowercase();
            assert!(
                !lower.contains("brand-") && !lower.contains("elgato") && !lower.contains("fifine"),
                "proprietary or brand icon found: {lower}"
            );
        }
        // Verify a representative sample of PNGs: 144x144, black corner background, white glyph.
        for entry in entries_fr.iter().step_by(entries_fr.len() / 25) {
            assert_eq!(
                image::image_dimensions(&entry.path).unwrap(),
                (144, 144),
                "{:?}",
                entry.path
            );
            let bytes = std::fs::read(&entry.path).unwrap();
            let decoded = crate::assets::decode_image(&bytes, 144)
                .unwrap()
                .into_rgb8();
            assert_eq!(decoded.dimensions(), (144, 144));
            assert_eq!(*decoded.get_pixel(0, 0), image::Rgb([0, 0, 0]));
            assert!(
                decoded
                    .pixels()
                    .any(|p| p[0] > 200 && p[1] > 200 && p[2] > 200),
                "expected bright white glyph pixels in {:?}",
                entry.path
            );
        }
    }

    #[test]
    fn resolve_root_prefers_beside_exe_and_falls_back_to_dev_tree() {
        let temp = tempfile::tempdir().unwrap();
        let manifest = temp.path().join("repo");
        let dev_pack = manifest.join("res/icon-packs").join(PACK_DIR);
        std::fs::create_dir_all(&dev_pack).unwrap();

        // 1. Development binary under <manifest>/target/debug/ falls back to checkout res/icon-packs.
        let dev_exe = manifest.join("target/debug/novydeck.exe");
        assert_eq!(resolve_root(&dev_exe, &manifest), dev_pack);

        // 2. Installed/portable binary with res/icon-packs beside exe uses the beside directory.
        let install_dir = temp.path().join("portable");
        let installed_pack = install_dir.join("res/icon-packs").join(PACK_DIR);
        std::fs::create_dir_all(&installed_pack).unwrap();
        let installed_exe = install_dir.join("novydeck.exe");
        assert_eq!(resolve_root(&installed_exe, &manifest), installed_pack);

        // 3. Installed binary without res/ does not leak into the build checkout.
        let bare_exe = temp.path().join("bare/novydeck.exe");
        assert_eq!(
            resolve_root(&bare_exe, &manifest),
            temp.path().join("bare/res/icon-packs").join(PACK_DIR)
        );
    }

    #[test]
    fn search_matches_name_category_and_bilingual_keywords() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("res/icon-packs")
            .join(PACK_DIR);
        let entries = load(&root, false).unwrap();

        assert!(!search(&entries, "volume", None).is_empty());
        assert!(!search(&entries, "son", None).is_empty());
        assert!(!search(&entries, "flèche", None).is_empty());
        assert!(!search(&entries, "micro", None).is_empty());
        assert!(!search(&entries, "novydeck volume", None).is_empty());
        assert!(!search(&entries, "", Some("Média")).is_empty());
        assert!(search(&entries, "zzznonexistenticon999", None).is_empty());

        // Verify installed_icons + matches_icon integration.
        let icons = load_installed_icons(false);
        assert!(icons.len() >= 5000);
        assert!(icons.iter().any(|i| matches_icon(i, "flèche")));
        assert!(icons.iter().any(|i| matches_icon(i, "volume")));
    }

    #[test]
    fn invalid_catalog_and_traversal_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path(), false).is_err());
        std::fs::write(dir.path().join("catalog.json"), b"not json").unwrap();
        assert!(load(dir.path(), false).is_err());
        std::fs::write(
            dir.path().join("catalog.json"),
            r#"{"schema_version":1,"name":"Test","categories":[],"icons":[{"id":"x","file":"../escape.png","cat":"a","name":"X"}]}"# ,
        )
        .unwrap();
        assert!(load(dir.path(), false).is_err());
    }

    #[test]
    fn reparse_decision_rejects_only_links() {
        assert!(is_link_tag(0xA000_0003));
        assert!(is_link_tag(0xA000_000C));
        assert!(!is_link_tag(0x9000_001A));
        assert!(!is_link_tag(0));
    }
}
