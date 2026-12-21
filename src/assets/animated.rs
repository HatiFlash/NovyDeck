//! Installed animated icon catalog; the selected asset is always copied into the user's assets.
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

static AUDIO_CATALOGS: OnceLock<Mutex<std::collections::HashMap<PathBuf, Arc<Catalog>>>> =
    OnceLock::new();

fn audio_catalog(root: &Path) -> Option<Arc<Catalog>> {
    let cache = AUDIO_CATALOGS.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    if let Some(catalog) = cache.lock().ok()?.get(root).cloned() {
        return Some(catalog);
    }
    let bytes = std::fs::read(checked_path(root, "catalog.json", "json").ok()?).ok()?;
    if bytes.len() > 2_000_000 {
        return None;
    }
    let mut catalog: Catalog = serde_json::from_slice(&bytes).ok()?;
    if catalog.schema_version != 1 || catalog.lots.is_empty() {
        return None;
    }
    catalog.validated_paths = validated_audio_paths(root, &catalog);
    let catalog = Arc::new(catalog);
    Some(
        cache
            .lock()
            .ok()?
            .entry(root.to_path_buf())
            .or_insert(catalog)
            .clone(),
    )
}

#[derive(Deserialize)]
struct Catalog {
    schema_version: u32,
    lots: Vec<Lot>,
    #[serde(skip)]
    validated_paths: std::collections::HashMap<String, PathBuf>,
}

fn validated_audio_paths(
    root: &Path,
    catalog: &Catalog,
) -> std::collections::HashMap<String, PathBuf> {
    let mut paths = std::collections::HashMap::new();
    let mut seen = std::collections::HashSet::new();
    for icon in catalog
        .lots
        .iter()
        .filter(|lot| lot.id == "audio")
        .flat_map(|lot| &lot.icons)
    {
        for (file, extension) in icon
            .states
            .iter()
            .map(|state| (state.file.as_str(), "png"))
            .chain(
                icon.animations
                    .iter()
                    .map(|animation| (animation.file.as_str(), "gif")),
            )
        {
            if seen.insert((file, extension)) {
                if let Ok(path) = checked_path(root, file, extension) {
                    paths.insert(file.to_owned(), path);
                }
            }
        }
    }
    paths
}
#[derive(Deserialize)]
struct Lot {
    id: String,
    label_fr: String,
    label_en: String,
    icons: Vec<CatalogIcon>,
}
#[derive(Deserialize)]
struct CatalogIcon {
    id: String,
    label_fr: String,
    label_en: String,
    #[serde(default)]
    keywords_fr: Vec<String>,
    #[serde(default)]
    keywords_en: Vec<String>,
    states: Vec<State>,
    animations: Vec<Animation>,
}
#[derive(Deserialize)]
struct State {
    id: String,
    file: String,
    fr: String,
    en: String,
}
#[derive(Deserialize)]
struct Animation {
    id: String,
    from: String,
    to: String,
    file: String,
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub lot: String,
    pub name: String,
    pub keywords: String,
    pub path: PathBuf,
    pub preview: PathBuf,
}

/// The executable directory takes priority for both the installer and portable ZIP.
/// The checkout is used only when running from a development build (including tests).
pub fn installed_root() -> Result<PathBuf> {
    Ok(root_for_style(
        installed_mono_root()?,
        crate::base_icons::style(),
    ))
}

fn root_for_style(root: PathBuf, style: crate::model::IconStyle) -> PathBuf {
    if style == crate::model::IconStyle::Ios {
        root.with_file_name("animated-icons-ios")
    } else {
        root
    }
}

fn installed_mono_root() -> Result<PathBuf> {
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    if let Some(root) = ROOT.get() {
        return Ok(root.clone());
    }
    let exe = std::env::current_exe()?;
    let beside = exe.with_file_name("res").join("animated-icons");
    let root = if beside.is_dir() {
        beside
    } else {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
        if exe.starts_with(checkout.join("target")) {
            checkout.join("res/animated-icons")
        } else {
            beside
        }
    };
    Ok(ROOT.get_or_init(|| root).clone())
}

pub fn load(root: &Path, english: bool) -> Result<Vec<Entry>> {
    let bytes = std::fs::read(checked_path(root, "catalog.json", "json")?)
        .context("catalogue animé absent")?;
    if bytes.len() > 2_000_000 {
        bail!("catalogue animé trop volumineux");
    }
    let catalog: Catalog = serde_json::from_slice(&bytes).context("catalogue animé invalide")?;
    if catalog.schema_version != 1 || catalog.lots.is_empty() {
        bail!("version ou lots du catalogue animé invalides");
    }
    let mut entries = Vec::new();
    for lot in catalog.lots {
        let label = if english { lot.label_en } else { lot.label_fr };
        for icon in lot.icons {
            let name = if english {
                icon.label_en
            } else {
                icon.label_fr
            };
            let keywords = if english {
                icon.keywords_en
            } else {
                icon.keywords_fr
            }
            .join(" ");
            let preview = icon
                .states
                .first()
                .context("icône sans état de repos")?
                .file
                .clone();
            let preview = checked_path(root, &preview, "png")?;
            let state_labels: std::collections::HashMap<_, _> = icon
                .states
                .iter()
                .map(|s| {
                    (
                        s.id.as_str(),
                        if english {
                            s.en.as_str()
                        } else {
                            s.fr.as_str()
                        },
                    )
                })
                .collect();
            for state in icon.states.iter() {
                let path = checked_path(root, &state.file, "png")?;
                let state_name = if english {
                    state.en.as_str()
                } else {
                    state.fr.as_str()
                };
                entries.push(Entry {
                    lot: label.clone(),
                    name: format!("{name} · {state_name}"),
                    keywords: keywords.clone(),
                    path: path.clone(),
                    preview: path,
                });
            }
            for animation in icon.animations {
                let path = checked_path(root, &animation.file, "gif")?;
                let from = state_labels
                    .get(animation.from.as_str())
                    .context("état de départ absent")?;
                let to = state_labels
                    .get(animation.to.as_str())
                    .context("état de fin absent")?;
                entries.push(Entry {
                    lot: label.clone(),
                    name: format!("{name} · {from} → {to}"),
                    keywords: format!("{keywords} {}", animation.id),
                    path,
                    preview: preview.clone(),
                });
            }
        }
    }
    if entries.is_empty() {
        bail!("catalogue animé vide");
    }
    Ok(entries)
}

pub fn audio_face(
    root: &Path,
    icon_id: &str,
    from: Option<&str>,
    to: &str,
    reduced: bool,
) -> Option<(PathBuf, Option<PathBuf>)> {
    let catalog = audio_catalog(root)?;
    let icon = catalog
        .lots
        .iter()
        .find(|lot| lot.id == "audio")?
        .icons
        .iter()
        .find(|icon| icon.id == icon_id)?;
    let rest = catalog
        .validated_paths
        .get(&icon.states.iter().find(|state| state.id == to)?.file)?
        .clone();
    let transition = if reduced {
        None
    } else {
        from.filter(|from| *from != to)
            .and_then(|from| {
                icon.animations
                    .iter()
                    .find(|animation| animation.from == from && animation.to == to)
            })
            .and_then(|animation| catalog.validated_paths.get(&animation.file).cloned())
    };
    Some((rest, transition))
}

/// Nearest catalog stop; ties round upward. Mute is not inferred from a zero level.
pub fn volume_stop(level: f32) -> &'static str {
    let level = if level.is_finite() {
        level.clamp(0.0, 100.0)
    } else {
        0.0
    };
    match ((level / 25.0).round() as u8).min(4) {
        0 => "0",
        1 => "25",
        2 => "50",
        3 => "75",
        _ => "100",
    }
}

pub fn volume_face(
    root: &Path,
    icon: &str,
    previous: Option<f32>,
    level: f32,
    reduced: bool,
) -> Option<(PathBuf, Option<PathBuf>)> {
    volume_face_state(
        root,
        icon,
        previous.map(|level| (level, Some(false))),
        level,
        Some(false),
        reduced,
    )
}

/// Muet inconnu : ne jamais déduire le muet du niveau zéro.
pub fn volume_face_state(
    root: &Path,
    icon: &str,
    previous: Option<(f32, Option<bool>)>,
    level: f32,
    muted: Option<bool>,
    reduced: bool,
) -> Option<(PathBuf, Option<PathBuf>)> {
    if !matches!(
        icon,
        "app-generic-ring"
            | "app-generic-bar"
            | "app-browser-ring"
            | "app-game-ring"
            | "app-voice-ring"
            | "app-music-ring"
            | "master-speaker-ring"
            | "master-speaker-bar"
    ) {
        return None;
    }
    audio_face(
        root,
        icon,
        previous.and_then(|(level, mute)| {
            mute.map(|mute| if mute { "muet" } else { volume_stop(level) })
        }),
        if muted == Some(true) {
            "muet"
        } else {
            volume_stop(level)
        },
        reduced,
    )
}

#[cfg(test)]
mod volume_tests {
    use super::*;

    #[test]
    fn mute_known_unknown_and_catalog_transition() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let icon = "master-speaker-ring";
        let (rest, transition) = volume_face_state(
            &root,
            icon,
            Some((50., Some(false))),
            50.,
            Some(true),
            false,
        )
        .unwrap();
        assert!(rest.ends_with("rest-muet.png"));
        assert!(transition.unwrap().ends_with("mute.gif"));
        let (rest, transition) = volume_face_state(
            &root,
            icon,
            Some((50., Some(true))),
            50.,
            Some(false),
            false,
        )
        .unwrap();
        assert!(rest.ends_with("rest-50.png"));
        assert!(transition.unwrap().ends_with("unmute.gif"));
        let (rest, transition) =
            volume_face_state(&root, icon, Some((0., None)), 0., None, false).unwrap();
        assert!(rest.ends_with("rest-0.png"));
        assert!(transition.is_none());
        let (_, transition) =
            volume_face_state(&root, icon, Some((50., Some(false))), 50., Some(true), true)
                .unwrap();
        assert!(transition.is_none());
    }

    #[test]
    fn volume_transitions_require_exact_from_and_to() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        for icon in ["app-generic-ring", "master-speaker-bar"] {
            for (from, to, muted) in [
                (0., 0., Some(true)),
                (100., 50., Some(true)),
                (50., 75., Some(false)),
                (50., 25., Some(false)),
                (100., 75., Some(false)),
            ] {
                let (rest, transition) =
                    volume_face_state(&root, icon, Some((from, Some(false))), to, muted, false)
                        .unwrap();
                assert!(rest.is_file());
                assert!(transition.is_none(), "{icon}: {from} -> {to}");
            }
            let (_, transition) = volume_face_state(
                &root,
                icon,
                Some((50., Some(true))),
                25.,
                Some(false),
                false,
            )
            .unwrap();
            assert!(transition.is_none(), "{icon}: muet -> 25");
        }
    }

    #[test]
    fn stops_and_real_catalog_transitions() {
        for (level, stop) in [
            (0., "0"),
            (12., "0"),
            (13., "25"),
            (37., "25"),
            (38., "50"),
            (62., "50"),
            (63., "75"),
            (87., "75"),
            (88., "100"),
            (100., "100"),
        ] {
            assert_eq!(volume_stop(level), stop);
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        for icon in [
            "app-generic-ring",
            "app-generic-bar",
            "app-browser-ring",
            "app-game-ring",
            "app-voice-ring",
            "app-music-ring",
            "master-speaker-ring",
            "master-speaker-bar",
        ] {
            let (rest, up) = volume_face(&root, icon, Some(25.), 75., false).unwrap();
            assert!(rest.ends_with("rest-75.png"));
            assert!(up.unwrap().ends_with("raise.gif"));
            let (_, down) = volume_face(&root, icon, Some(75.), 25., false).unwrap();
            assert!(down.unwrap().ends_with("lower.gif"));
            let (_, absent) = volume_face(&root, icon, Some(0.), 75., false).unwrap();
            assert!(absent.is_none());
            let (_, reduced) = volume_face(&root, icon, Some(25.), 75., true).unwrap();
            assert!(reduced.is_none());
        }
        assert!(volume_face(&root, "output-switch", None, 50., false).is_none());
    }
}

#[cfg(test)]
mod audio_switch_tests {
    use super::*;

    #[test]
    fn catalog_switch_pairs_and_fallbacks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let (rest, transition) = audio_face(
            &root,
            "output-switch",
            Some("headphones"),
            "speakers",
            false,
        )
        .unwrap();
        assert!(rest.ends_with("rest-speakers.png"));
        assert!(transition.unwrap().ends_with("to-speakers.gif"));
        let (_, absent) =
            audio_face(&root, "output-switch", Some("soundbar"), "speakers", false).unwrap();
        assert!(absent.is_none());
        let (_, reduced) =
            audio_face(&root, "output-switch", Some("headphones"), "speakers", true).unwrap();
        assert!(reduced.is_none());
        let (lost, animation) =
            audio_face(&root, "disconnected", None, "indisponible", false).unwrap();
        assert!(lost.ends_with("rest-indisponible.png"));
        assert!(animation.is_none());
    }
}

#[cfg(test)]
mod audio_switch_ecran_tests {
    use super::*;

    #[test]
    fn switch_audio_catalog_contains_ecran_rest_and_all_transitions() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let (rest, none) = audio_face(&root, "switch-audio", None, "ecran", false).unwrap();
        assert!(rest.is_file());
        assert!(rest.ends_with("rest-ecran.png"));
        assert!(none.is_none());
        for (from, to, expected_gif) in [
            ("ecran", "casque", "ecran-vers-casque.gif"),
            ("casque", "ecran", "casque-vers-ecran.gif"),
            ("ecran", "enceintes", "ecran-vers-enceintes.gif"),
            ("enceintes", "ecran", "enceintes-vers-ecran.gif"),
            ("ecran", "ecouteurs", "ecran-vers-ecouteurs.gif"),
            ("ecouteurs", "ecran", "ecouteurs-vers-ecran.gif"),
        ] {
            let (target_rest, transition) =
                audio_face(&root, "switch-audio", Some(from), to, false).unwrap();
            assert!(target_rest.is_file());
            assert!(target_rest.ends_with(format!("rest-{to}.png")));
            let gif = transition.expect("expected transition gif");
            assert!(gif.is_file());
            assert!(gif.ends_with(expected_gif));
            let (_, reduced) = audio_face(&root, "switch-audio", Some(from), to, true).unwrap();
            assert!(reduced.is_none());
        }
    }
}

// Windows reparse tags: mount point (junction) and symbolic link. Cloud/WOF tags
// are not links and must remain usable in portable installations.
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

fn checked_path(root: &Path, relative: &str, extension: &str) -> Result<PathBuf> {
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
        let metadata = std::fs::symlink_metadata(&path)
            .with_context(|| format!("ressource animée absente : {relative}"))?;
        if metadata.file_type().is_symlink() {
            bail!("lien symbolique interdit : {relative}");
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 && windows_link(&path)? {
                bail!("lien de réanalyse interdit : {relative}");
            }
        }
    }
    if !path.is_file() {
        bail!("ressource animée absente : {relative}");
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_share_files_and_catalog_entries() {
        fn files(root: &Path) -> std::collections::BTreeSet<PathBuf> {
            fn visit(root: &Path, dir: &Path, out: &mut std::collections::BTreeSet<PathBuf>) {
                for item in std::fs::read_dir(dir).unwrap() {
                    let path = item.unwrap().path();
                    if path.is_dir() {
                        visit(root, &path, out);
                    } else {
                        out.insert(path.strip_prefix(root).unwrap().to_path_buf());
                    }
                }
            }
            let mut out = std::collections::BTreeSet::new();
            visit(root, root, &mut out);
            out
        }
        let mono = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let ios = root_for_style(mono.clone(), crate::model::IconStyle::Ios);
        assert_eq!(files(&mono), files(&ios));
        assert_eq!(files(&mono).len(), 640);
        let mono_catalog: serde_json::Value =
            serde_json::from_slice(&std::fs::read(mono.join("catalog.json")).unwrap()).unwrap();
        let ios_catalog: serde_json::Value =
            serde_json::from_slice(&std::fs::read(ios.join("catalog.json")).unwrap()).unwrap();
        assert_eq!(mono_catalog, ios_catalog);
        for root in [&mono, &ios] {
            assert_eq!(mono_catalog["schema_version"], 1);
            let entries = load(root, false).unwrap();
            assert!(!entries.is_empty());
            for entry in entries {
                assert!(entry.path.is_file());
                assert!(entry.preview.is_file());
            }
        }
    }

    #[test]
    fn style_selects_animation_root_and_defaults_to_mono() {
        let mono = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        assert_eq!(
            crate::model::IconStyle::default(),
            crate::model::IconStyle::Monochrome
        );
        assert_eq!(
            root_for_style(mono.clone(), crate::model::IconStyle::default()),
            mono
        );
        let ios = root_for_style(mono.clone(), crate::model::IconStyle::Ios);
        assert_eq!(ios, mono.with_file_name("animated-icons-ios"));
        let mono_rest = audio_face(&mono, "switch-audio", None, "ecran", true)
            .unwrap()
            .0;
        let ios_rest = audio_face(&ios, "switch-audio", None, "ecran", true)
            .unwrap()
            .0;
        assert!(mono_rest.starts_with(&mono));
        assert!(ios_rest.starts_with(&ios));
        assert_ne!(mono_rest, ios_rest);
        let previous = crate::base_icons::style();
        crate::base_icons::set_style(crate::model::IconStyle::Ios);
        assert_eq!(installed_root().unwrap(), ios);
        crate::base_icons::set_style(crate::model::IconStyle::Monochrome);
        assert_eq!(installed_root().unwrap(), mono);
        crate::base_icons::set_style(previous);
    }

    #[test]
    fn reparse_decision_rejects_only_links() {
        assert!(is_link_tag(0xA000_0003)); // junction
        assert!(is_link_tag(0xA000_000C)); // symlink
        assert!(!is_link_tag(0x9000_001A)); // cloud placeholder
        assert!(!is_link_tag(0x8000_0017)); // WOF
        assert!(!is_link_tag(0));
    }

    #[test]
    fn checked_path_rejects_symlink_components() {
        let dir = tempfile::tempdir().unwrap();
        let actual = dir.path().join("actual");
        std::fs::create_dir(&actual).unwrap();
        std::fs::write(actual.join("still.png"), b"png").unwrap();
        assert!(checked_path(dir.path(), "actual/still.png", "png").is_ok());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&actual, dir.path().join("linked")).unwrap();
            std::os::unix::fs::symlink(actual.join("still.png"), dir.path().join("alias.png"))
                .unwrap();
            assert!(checked_path(dir.path(), "linked/still.png", "png").is_err());
            assert!(checked_path(dir.path(), "alias.png", "png").is_err());
        }
    }

    #[test]
    fn real_catalog_files_are_85_square() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons");
        let entries = load(&root, false).unwrap();
        assert!(!entries.is_empty());
        for entry in entries {
            assert_eq!(
                image::image_dimensions(&entry.path).unwrap(),
                (85, 85),
                "{:?}",
                entry.path
            );
        }
    }

    #[test]
    fn audio_catalog_cached_per_root_and_rejects_unknown_schema() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/animated-icons/catalog.json");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalog.json");
        let mut catalog: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&source).unwrap()).unwrap();
        catalog["schema_version"] = 2.into();
        std::fs::write(&path, serde_json::to_vec(&catalog).unwrap()).unwrap();
        assert!(audio_catalog(dir.path()).is_none());
        std::fs::copy(source, &path).unwrap();
        let first = audio_catalog(dir.path()).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(Arc::ptr_eq(&first, &audio_catalog(dir.path()).unwrap()));
    }

    #[test]
    fn audio_paths_are_validated_once_per_root() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("rest.png"), b"png").unwrap();
        std::fs::write(dir.path().join("change.gif"), b"gif").unwrap();
        std::fs::write(
            dir.path().join("catalog.json"),
            r#"{"schema_version":1,"lots":[{"id":"audio","label_fr":"","label_en":"","icons":[{"id":"test","label_fr":"","label_en":"","states":[{"id":"rest","file":"rest.png","fr":"","en":""}],"animations":[{"id":"change","from":"other","to":"rest","file":"change.gif"}]}]}]}"#,
        )
        .unwrap();
        let first = audio_face(dir.path(), "test", Some("other"), "rest", false).unwrap();
        assert_eq!(first.0, dir.path().join("rest.png"));
        assert_eq!(first.1, Some(dir.path().join("change.gif")));
        std::fs::remove_file(first.0.clone()).unwrap();
        std::fs::remove_file(first.1.clone().unwrap()).unwrap();
        assert_eq!(
            audio_face(dir.path(), "test", Some("other"), "rest", false),
            Some(first)
        );
    }

    #[cfg(unix)]
    #[test]
    fn catalog_symlink_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let actual = dir.path().join("actual.json");
        std::fs::write(&actual, b"{}").unwrap();
        std::os::unix::fs::symlink(actual, dir.path().join("catalog.json")).unwrap();
        assert!(audio_catalog(dir.path()).is_none());
        assert!(load(dir.path(), false).is_err());
    }

    #[test]
    fn missing_or_invalid_catalog_is_not_loaded() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path(), false).is_err());
        std::fs::write(dir.path().join("catalog.json"), b"not json").unwrap();
        assert!(load(dir.path(), false).is_err());
    }
}
