//! Installed animated icon catalog; the selected asset is always copied into the user's assets.
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::{Component, Path, PathBuf};

#[derive(Deserialize)]
struct Catalog {
    schema_version: u32,
    lots: Vec<Lot>,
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
    let exe = std::env::current_exe()?;
    let beside = exe.with_file_name("res").join("animated-icons");
    if beside.is_dir() {
        return Ok(beside);
    }
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    if exe.starts_with(checkout.join("target")) {
        return Ok(checkout.join("res/animated-icons"));
    }
    Ok(beside)
}

pub fn load(root: &Path, english: bool) -> Result<Vec<Entry>> {
    let bytes = std::fs::read(root.join("catalog.json")).context("catalogue animé absent")?;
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
    let bytes = std::fs::read(root.join("catalog.json")).ok()?;
    if bytes.len() > 2_000_000 {
        return None;
    }
    let catalog: Catalog = serde_json::from_slice(&bytes).ok()?;
    let icon = catalog
        .lots
        .iter()
        .find(|lot| lot.id == "audio")?
        .icons
        .iter()
        .find(|icon| icon.id == icon_id)?;
    let rest = checked_path(
        root,
        &icon.states.iter().find(|state| state.id == to)?.file,
        "png",
    )
    .ok()?;
    let transition = if reduced {
        None
    } else {
        from.filter(|from| *from != to)
            .and_then(|from| {
                icon.animations
                    .iter()
                    .find(|animation| animation.from == from && animation.to == to)
            })
            .and_then(|animation| checked_path(root, &animation.file, "gif").ok())
    };
    Some((rest, transition))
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
        let (_, absent) = audio_face(
            &root,
            "output-switch",
            Some("soundbar"),
            "headphones",
            false,
        )
        .unwrap();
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

fn checked_path(root: &Path, relative: &str, extension: &str) -> Result<PathBuf> {
    let p = Path::new(relative);
    if !p.components().all(|c| matches!(c, Component::Normal(_)))
        || !p
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
    {
        bail!("chemin de ressource invalide : {relative}");
    }
    let path = root.join(p);
    if !path.is_file() {
        bail!("ressource animée absente : {relative}");
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn missing_or_invalid_catalog_is_not_loaded() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path(), false).is_err());
        std::fs::write(dir.path().join("catalog.json"), b"not json").unwrap();
        assert!(load(dir.path(), false).is_err());
    }
}
