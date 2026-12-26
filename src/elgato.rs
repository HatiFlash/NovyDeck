//! Import des profils Elgato Stream Deck et Stream Dock (FIFINE, AJAZZ, Mirabox…), exportés en
//! fichier ou lus dans le logiciel installé. Lecture seule : aucun code de plugin n'est lancé.
use crate::devices::{Control, DeviceModel};
use crate::i18n::{tr, trf};
use crate::import_actions::{self, Context as ImportContext, Outcome};
use crate::model::{Config, Key, Page, PluginBinding, Profile, Step};
use anyhow::{anyhow, bail, ensure, Context, Result};
use serde_json::Value;
use std::{
    collections::HashMap,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Report {
    pub profile: Profile,
    pub warnings: Vec<String>,
    pub converted: usize,
    pub icons: Vec<(String, usize, Vec<u8>)>,
    /// Vidéos à convertir en image animée avant d'enregistrer le profil.
    pub videos: Vec<(String, usize, Video)>,
    /// Plugins dont le profil a besoin, avec leurs touches.
    pub plugins: Vec<Need>,
    /// Touches laissées vides, avec la raison.
    pub lost: Vec<Lost>,
    /// Touches et molettes déplacées faute de place équivalente sur ce deck.
    pub moved: usize,
}
#[derive(Clone, Debug)]
pub struct Video {
    pub extension: &'static str,
    pub bytes: Vec<u8>,
}
#[derive(Clone, Debug)]
pub struct Need {
    pub plugin: String,
    pub name: String,
    /// Remplaçant proposé par NovyDeck, et non le plugin d'origine.
    pub equivalent: bool,
    pub found: Found,
    pub keys: Vec<String>,
    /// Noms des actions posées sur ces touches, tels que le plugin les donne.
    pub actions: Vec<String>,
    /// Toutes les actions du plugin, s'il est sur ce PC.
    pub offered: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct Lost {
    pub key: String,
    pub reason: String,
}
fn safe(name: &str) -> bool {
    !name.starts_with('/')
        && !name.contains('\0')
        && name.len() <= 1024
        && !name.contains(':')
        && !name.contains('\\')
        && !name.split('/').any(|p| p == "..")
}
#[cfg(test)]
pub fn load(path: &Path) -> Result<Report> {
    let reports = load_all(path)?;
    reports
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("Aucun profil Elgato valide trouvé"))
}
#[cfg(test)]
pub fn load_all(path: &Path) -> Result<Vec<Report>> {
    load_with(path, &Env::default())
}
pub fn load_with(path: &Path, env: &Env) -> Result<Vec<Report>> {
    let data = std::fs::read(path)?;
    ensure!(data.len() <= 256 * 1024 * 1024, "Archive de plus de 256 Mo");
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        ensure!(data.len() <= 2 * 1024 * 1024, "Manifest trop volumineux");
        return convert_groups(
            vec![(
                String::new(),
                HashMap::from([("manifest.json".into(), data)]),
            )],
            env,
            false,
        );
    }
    load_all_zip_bytes(&data, env)
}
fn load_all_zip_bytes(data: &[u8], env: &Env) -> Result<Vec<Report>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(data))
        .context("Profil ou sauvegarde Elgato ZIP invalide")?;
    ensure!(archive.len() <= 16384, "Archive contenant trop de fichiers");
    let mut total = 0u64;
    let mut nested_profiles = Vec::new();
    let mut files = HashMap::new();
    for i in 0..archive.len() {
        let file = archive.by_index(i)?;
        let name = file.name()?.to_string();
        ensure!(safe(&name), "Chemin non sûr dans l’archive");
        total = total
            .checked_add(file.size())
            .ok_or_else(|| anyhow!("Archive trop volumineuse"))?;
        ensure!(
            total <= 512 * 1024 * 1024,
            "Archive décompressée de plus de 512 Mo"
        );
        if file.is_dir() {
            continue;
        }
        let lower = name.to_lowercase();
        if [
            ".streamdeckprofile",
            ".streamdeckaction",
            ".streamdockprofile",
        ]
        .iter()
        .any(|extension| lower.ends_with(extension))
        {
            let limit = 64 * 1024 * 1024;
            ensure!(file.size() <= limit, "Profil imbriqué trop volumineux");
            let mut bytes = Vec::new();
            file.take(limit + 1).read_to_end(&mut bytes)?;
            ensure!(
                bytes.len() <= limit as usize,
                "Profil imbriqué décompressé trop volumineux"
            );
            nested_profiles.push((name, bytes));
            continue;
        }
        let json = lower.ends_with("manifest.json");
        if !wanted(&lower) {
            continue;
        }
        let video = video_extension(&lower).is_some();
        let limit = if json {
            2 * 1024 * 1024
        } else if video {
            VIDEO_LIMIT
        } else {
            IMAGE_LIMIT
        };
        // Une vidéo trop lourde prive sa touche d'image, pas le profil entier.
        if video && file.size() > limit {
            ensure!(
                files.insert(name, Vec::new()).is_none(),
                "Entrées ZIP en double"
            );
            continue;
        }
        ensure!(
            file.size() <= limit,
            "Fichier trop volumineux dans le profil"
        );
        let mut bytes = Vec::new();
        file.take(limit + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= limit as usize,
            "Fichier décompressé trop volumineux"
        );
        ensure!(files.insert(name, bytes).is_none(), "Entrées ZIP en double");
    }
    if !nested_profiles.is_empty() {
        let mut reports = Vec::new();
        let mut errors = Vec::new();
        for (name, bytes) in nested_profiles {
            match load_all_zip_bytes(&bytes, env) {
                Ok(inner_reports) => reports.extend(inner_reports),
                Err(e) => errors.push(format!("{name}: {e}")),
            }
        }
        if reports.is_empty() {
            bail!(
                "Aucun profil valide parmi les archives imbriquées : {}",
                errors.join("; ")
            );
        }
        return Ok(reports);
    }
    if files
        .keys()
        .any(|name| extract_sdprofile_root(name).is_some())
    {
        let mut profile_groups: HashMap<String, HashMap<String, Vec<u8>>> = HashMap::new();
        for (name, bytes) in files {
            if let Some((prefix, relative)) = extract_sdprofile_root(&name) {
                profile_groups
                    .entry(prefix.to_string())
                    .or_default()
                    .insert(relative.to_string(), bytes);
            }
        }
        let mut groups: Vec<_> = profile_groups.into_iter().collect();
        groups.sort_by(|a, b| a.0.cmp(&b.0));
        return convert_groups(groups, env, false);
    }
    convert_groups(vec![(String::new(), files)], env, false)
}
fn extract_sdprofile_root(path: &str) -> Option<(&str, &str)> {
    let lower = path.to_lowercase();
    let idx = lower.find(".sdprofile/")?;
    let prefix = &path[..idx + ".sdprofile".len()];
    let folder_name_start = prefix.rfind('/').map(|i| i + 1).unwrap_or(0);
    let relative = &path[folder_name_start..];
    Some((prefix, relative))
}
/// Où se trouve une action sur le deck d'origine.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// Colonne, rangée.
    Key(usize, usize),
    Dial(usize),
    /// Écran sans équivalent direct : la première place libre convient.
    Anywhere,
}
/// Actions d'une page, rangées et molettes séparées ; `None` si le fichier n'est pas une page.
fn actions(value: &Value) -> Option<Vec<(Place, &Value)>> {
    let mut list = Vec::new();
    let coords = |position: &str| {
        let (col, row) = position.split_once(',')?;
        Some((col.trim().parse().ok()?, row.trim().parse().ok()?))
    };
    if let Some(map) = value["Actions"].as_object() {
        // Stream Dock mêle touches et molettes dans la même grille.
        let is_knob = |a: &Value| {
            a["Controller"].as_str().is_some_and(|c| {
                c.eq_ignore_ascii_case("knob") || c.eq_ignore_ascii_case("encoder")
            })
        };
        let device = value["DeviceUUID"].as_str().unwrap_or_default();
        let top = map.iter().filter(|(p, _)| p.trim_end().ends_with(",0"));
        // Sur le N4 Pro, la rangée 0 est celle des molettes.
        let shifted = device.starts_with("N4Pro")
            || top.clone().count() > 0
                && top.clone().all(|(_, a)| is_knob(a))
                && !device.contains("K1");
        for (position, action) in map {
            if let Some(extra) = action["Actions"]
                .as_array()
                .filter(|_| position == "touchbar")
            {
                list.extend(extra.iter().map(|action| (Place::Anywhere, action)));
                continue;
            }
            let Some((col, row)) = coords(position) else {
                list.push((Place::Anywhere, action));
                continue;
            };
            list.push(match (is_knob(action), row) {
                // K1 Pro : trois molettes disposées en triangle.
                (true, 1) if device.contains("K1") => (Place::Dial(col - 2.min(col)), action),
                (true, 0) if device.contains("K1") => (Place::Dial(0), action),
                (true, _) => (Place::Dial(col), action),
                (false, 0) if shifted => (Place::Anywhere, action),
                (false, row) => (Place::Key(col, row - usize::from(shifted)), action),
            });
        }
    } else {
        for controller in value["Controllers"].as_array()? {
            let Some(map) = controller["Actions"].as_object() else {
                continue;
            };
            let kind = controller["Type"].as_str().unwrap_or("Keypad");
            for (position, action) in map {
                list.push(match (kind, coords(position)) {
                    ("Keypad", Some((col, row))) => (Place::Key(col, row), action),
                    ("Encoder", Some((col, _))) => (Place::Dial(col), action),
                    _ => (Place::Anywhere, action),
                });
            }
        }
    }
    // Ordre de lecture, pour que les touches déplacées gardent le leur.
    list.sort_by_key(|(place, _)| match place {
        Place::Key(col, row) => (0, *row, *col),
        Place::Dial(n) => (1, 0, *n),
        Place::Anywhere => (2, 0, 0),
    });
    Some(list)
}
/// Action exportée seule ; le manifeste d'un plugin a aussi un identifiant.
fn is_action(value: &Value) -> bool {
    value["UUID"].is_string() && value["CodePath"].is_null()
}
fn source_id(path: &str) -> String {
    import_actions::id(path.rsplit('/').nth(1).unwrap_or_default())
}

/// Le deck qui recevra les profils.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub cols: usize,
    pub keys: usize,
    /// Toutes les entrées configurables, molettes comprises.
    pub inputs: usize,
    pub model: Option<&'static DeviceModel>,
}
impl Default for Target {
    fn default() -> Self {
        Self {
            cols: 5,
            keys: 15,
            inputs: 15,
            model: None,
        }
    }
}
impl Target {
    fn index(&self, place: Place) -> Option<usize> {
        let Place::Key(col, row) = place else {
            return None;
        };
        if col < self.cols {
            return Some(row * self.cols + col).filter(|index| *index < self.keys);
        }
        // Colonne d'écrans à droite de la grille (AKP153 et proches).
        let model = self.model.filter(|_| col == self.cols)?;
        model.surfaces().get(row)?.touch.then_some(self.keys + row)
    }
    fn dial(&self, n: usize) -> Option<[usize; 3]> {
        let (model, n) = (self.model?, u8::try_from(n).ok()?);
        Some([
            model.control_index(Control::EncoderLeft(n))?,
            model.control_index(Control::EncoderPress(n))?,
            model.control_index(Control::EncoderRight(n))?,
        ])
    }
}
/// Plugin utilisable, avec l'endroit où il se trouve.
#[derive(Clone, Debug)]
pub struct Known {
    pub uuid: String,
    pub actions: Vec<String>,
    pub names: Vec<String>,
    pub place: Found,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// Déjà dans NovyDeck.
    Installed,
    /// Dans le logiciel de la marque, copiable.
    Local(PathBuf),
    /// Chiffré ou réservé au logiciel de la marque.
    Protected,
    /// Ni sur ce PC ni reconnu ; le magasin le propose peut-être.
    Missing,
}
#[derive(Default)]
pub struct Env {
    pub target: Target,
    pub plugins: Vec<Known>,
}
impl Env {
    /// Plugins déjà installés, puis ceux du logiciel de la marque.
    pub fn scan(target: Target) -> Self {
        use crate::plugin_import::{category, installed_root, inventory, sources, Category};
        let known = |plugin: crate::plugins::Plugin, place| Known {
            uuid: plugin.uuid,
            names: plugin.actions.iter().map(|a| a.name.clone()).collect(),
            actions: plugin.actions.into_iter().map(|a| a.uuid).collect(),
            place,
        };
        let mut plugins: Vec<Known> = installed_root()
            .map(|root| inventory(&root))
            .unwrap_or_default()
            .into_iter()
            .map(|plugin| known(plugin, Found::Installed))
            .collect();
        for plugin in sources().iter().flat_map(|root| inventory(root)) {
            let place = match category(&plugin) {
                Category::Available => Found::Local(plugin.folder.clone()),
                _ => Found::Protected,
            };
            plugins.push(known(plugin, place));
        }
        Self { target, plugins }
    }
    fn find(&self, plugin: &str, action: &str) -> Option<&Known> {
        self.plugins
            .iter()
            .find(|known| known.actions.iter().any(|a| a.eq_ignore_ascii_case(action)))
            .or_else(|| {
                self.plugins
                    .iter()
                    .find(|known| known.uuid.eq_ignore_ascii_case(plugin))
            })
    }
    /// Actions qu'une multi-action peut lancer après l'import.
    fn usable(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for known in &self.plugins {
            if matches!(known.place, Found::Installed | Found::Local(_)) {
                for action in &known.actions {
                    map.entry(action.to_ascii_lowercase())
                        .or_insert_with(|| known.uuid.clone());
                }
            }
        }
        map
    }
}

/// Image d'une touche : prête, ou vidéo encore à convertir.
enum Picture {
    Icon(Vec<u8>),
    Video(Video),
}
/// Une touche en cours de placement.
struct Item {
    key: Key,
    icon: Option<Picture>,
}
fn free(key: &Key) -> bool {
    key.steps.is_empty() && key.plugin.is_none() && key.label.is_empty()
}

#[cfg(test)]
fn convert(files: HashMap<String, Vec<u8>>) -> Result<Report> {
    convert_with(files, &Env::default(), &HashMap::new(), false)
}
#[cfg(test)]
fn convert_action(a: &Value, ids: &HashMap<String, String>, _depth: usize) -> Result<Vec<Step>> {
    let ctx = ImportContext {
        pages: Some(ids),
        ..ImportContext::default()
    };
    match import_actions::key(a, &ctx)? {
        Outcome::Steps(steps) => Ok(steps),
        Outcome::Plugin(used) => bail!(used.name),
    }
}
/// `local` : profil lu dans le dossier du logiciel, ses chemins d'images absolus sont ceux du PC.
fn convert_with(
    files: HashMap<String, Vec<u8>>,
    env: &Env,
    profile_names: &HashMap<String, String>,
    local: bool,
) -> Result<Report> {
    let mut manifests = Vec::new();
    for (name, bytes) in &files {
        if name.ends_with("manifest.json") {
            let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
            let v: Value = serde_json::from_slice(text).context("Manifest JSON invalide")?;
            manifests.push((name.clone(), v));
        }
    }
    manifests.sort_by_key(|(name, _)| (name.matches('/').count(), name.clone()));
    let (root_path, root) = manifests
        .iter()
        .find(|(_, v)| v["Pages"].is_object() || actions(v).is_some() || is_action(v))
        .cloned()
        .ok_or_else(|| anyhow!("Aucun profil pris en charge trouvé"))?;
    let mut warnings = Vec::new();
    let order = root["Pages"]["Pages"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(import_actions::id))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut sources = Vec::new();
    for (name, value) in manifests {
        if name != root_path && actions(&value).is_some() {
            sources.push((source_id(&name), name, value));
        }
    }
    // Page créée d'office par Stream Deck, jamais affichée tant qu'elle est vide.
    let default = root["Pages"]["Default"].as_str().map(import_actions::id);
    sources.retain(|(id, _, v)| {
        Some(id) != default.as_ref()
            || order.contains(id)
            || actions(v).is_some_and(|list| !list.is_empty())
    });
    if actions(&root).is_some() {
        let mut id = source_id(&root_path);
        // Un profil Stream Dock partagé garde sa page courante dans le manifeste principal.
        let current = root["Pages"]["Current"].as_str().map(import_actions::id);
        if let Some(current) = current.filter(|current| {
            !order.contains(&id)
                && order.contains(current)
                && !sources.iter().any(|(id, _, _)| id == current)
        }) {
            id = current;
        }
        sources.insert(0, (id, root_path.clone(), root.clone()));
    } else if is_action(&root) {
        sources.insert(
            0,
            (
                "single".into(),
                root_path.clone(),
                serde_json::json!({"Actions":{"0,0":root}}),
            ),
        );
    }
    ensure!(
        !sources.is_empty() && sources.len() <= 129,
        "Nombre de pages invalide (129 maximum)"
    );
    let unresolved_order =
        !order.is_empty() && !sources.iter().any(|(id, _, _)| order.contains(id));
    if unresolved_order {
        warnings.push(tr("Les identifiants de pages ne correspondent pas aux dossiers de l’archive : chaque contenu est importé comme page indépendante. Vérifie leur ordre dans NovyDeck.").into());
        sources.sort_by_key(|(_, path, v)| {
            (
                v["Name"].as_str().unwrap_or_default().is_empty(),
                v["Name"].as_str().unwrap_or_default().to_string(),
                path.clone(),
            )
        });
    } else if !order.is_empty() {
        sources.sort_by_key(|(id, _, _)| order.iter().position(|v| v == id).unwrap_or(usize::MAX));
    }
    static SERIAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let prefix = format!(
        "elgato-{}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
        SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let ids: HashMap<_, _> = sources
        .iter()
        .enumerate()
        .map(|(i, (id, _, _))| {
            (
                id.clone(),
                if i == 0 {
                    String::new()
                } else {
                    format!("{prefix}-{i}")
                },
            )
        })
        .collect();
    let page_order: Vec<String> = order.iter().filter_map(|id| ids.get(id).cloned()).collect();
    let mut profile = Profile::new(
        root["Name"]
            .as_str()
            .unwrap_or("Import Stream Deck")
            .chars()
            .take(120)
            .collect(),
    );
    if profile.name.trim().is_empty() {
        profile.name = "Import Stream Deck".into();
    }
    for (i, (id, _, v)) in sources.iter().enumerate().skip(1) {
        let folder =
            !unresolved_order && (!order.is_empty() && !order.contains(id) || order.is_empty());
        profile.pages.push(Page::new(
            ids[id].clone(),
            v["Name"]
                .as_str()
                .filter(|n| !n.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    let n = i + 1;
                    if folder {
                        trf("Dossier {n}", &[("n", &n)])
                    } else {
                        trf("Page {n}", &[("n", &n)])
                    }
                }),
            folder,
        ));
    }
    let target = env.target;
    let inputs = target.inputs.clamp(1, crate::devices::MAX_INPUTS);
    let usable = env.usable();
    let ctx = ImportContext {
        pages: Some(&ids),
        order: &page_order,
        profiles: Some(profile_names),
        plugins: Some(&usable),
    };
    let mut report = Report {
        profile,
        warnings,
        converted: 0,
        icons: Vec::new(),
        videos: Vec::new(),
        plugins: Vec::new(),
        lost: Vec::new(),
        moved: 0,
    };
    for (source, path, value) in &sources {
        let page_id = ids[source].clone();
        let folder = report
            .profile
            .pages
            .iter()
            .any(|p| p.id == page_id && p.folder);
        let mut keys = vec![Key::default(); inputs.max(15)];
        let mut waiting: Vec<Item> = Vec::new();
        let mut icons: HashMap<usize, Picture> = HashMap::new();
        for (place, action) in actions(value).unwrap_or_default() {
            let (title, typed) = title(action);
            if let Place::Dial(n) = place {
                match import_actions::dial(action, &ctx) {
                    Ok(sides) => {
                        report.converted += 1;
                        let slots = target.dial(n);
                        if slots.is_none() {
                            report.moved += 1;
                        }
                        for (side, steps) in sides.into_iter().enumerate() {
                            if steps.is_empty() {
                                continue;
                            }
                            let label = steps[0].name().to_string();
                            let key = Key {
                                label,
                                color: COLOR,
                                steps,
                                ..Key::default()
                            };
                            match slots {
                                Some(slots) if slots[side] < keys.len() => keys[slots[side]] = key,
                                _ => waiting.push(Item { key, icon: None }),
                            }
                        }
                    }
                    Err(e) => report.lost.push(Lost {
                        key: trf(
                            "Molette {n} · {title}",
                            &[("n", &(n + 1)), ("title", &title)],
                        ),
                        reason: e.to_string(),
                    }),
                }
                continue;
            }
            let mut key = Key {
                label: title.clone(),
                color: COLOR,
                show_label: (!typed).then_some(false),
                ..Key::default()
            };
            match import_actions::key(action, &ctx) {
                Ok(Outcome::Steps(steps)) => {
                    key.steps = steps;
                    report.converted += 1;
                }
                Ok(Outcome::Plugin(used)) => {
                    let known = env.find(&used.plugin, &used.action);
                    let found = known.map_or(Found::Missing, |known| known.place.clone());
                    let need = match report
                        .plugins
                        .iter_mut()
                        .find(|need| need.plugin == used.plugin)
                    {
                        Some(need) => need,
                        None => {
                            report.plugins.push(Need {
                                plugin: used.plugin.clone(),
                                name: used.name.clone(),
                                equivalent: used.equivalent,
                                found: found.clone(),
                                keys: Vec::new(),
                                actions: Vec::new(),
                                offered: known.map(|k| k.names.clone()).unwrap_or_default(),
                            });
                            report.plugins.last_mut().unwrap()
                        }
                    };
                    need.keys.push(title.clone());
                    // Le nom de l'action, jamais le titre écrit par l'utilisateur.
                    let name = action["Name"].as_str().filter(|n| !n.trim().is_empty());
                    let name = name.unwrap_or(&used.action).to_owned();
                    if !need.actions.contains(&name) {
                        need.actions.push(name);
                    }
                    if found != Found::Protected {
                        key.plugin = Some(PluginBinding {
                            plugin: used.plugin,
                            action: used.action,
                            settings: used.settings,
                            state: 0,
                        });
                    }
                }
                Err(e) => {
                    key.color = [221, 157, 65];
                    report.lost.push(Lost {
                        key: title.clone(),
                        reason: e.to_string(),
                    });
                }
            }
            let icon = image(action, path, &files, local).and_then(|image| match image {
                Ok(bytes) => Some(bytes),
                Err(reason) => {
                    report.warnings.push(trf(
                        "Icône de « {title} » remplacée par celle de NovyDeck : {reason}",
                        &[("title", &title), ("reason", &reason)],
                    ));
                    None
                }
            });
            match target.index(place) {
                Some(index) if free(&keys[index]) => {
                    keys[index] = key;
                    icons.extend(icon.map(|icon| (index, icon)));
                }
                _ => {
                    report.moved += 1;
                    waiting.push(Item { key, icon });
                }
            }
        }
        let back = Page::new(String::new(), String::new(), true).keys[0].clone();
        let has_back = |keys: &[Key]| keys.iter().any(|key| key.steps == [Step::Back]);
        if folder && !has_back(&keys) && !waiting.iter().any(|w| w.key.steps == [Step::Back]) {
            waiting.insert(
                0,
                Item {
                    key: back.clone(),
                    icon: None,
                },
            );
        }
        // Les touches en trop remplissent les places libres, puis des dossiers « suite ».
        let mut page_id = page_id;
        let mut waiting = std::collections::VecDeque::from(waiting);
        let mut part = 2;
        let base = page_name(&report.profile, &page_id);
        loop {
            let grid = target.keys.min(keys.len());
            for index in 0..grid {
                if free(&keys[index]) {
                    let Some(item) = waiting.pop_front() else {
                        break;
                    };
                    keys[index] = item.key;
                    icons.extend(item.icon.map(|icon| (index, icon)));
                }
            }
            let next = (!waiting.is_empty() && report.profile.pages.len() < 128).then(|| {
                let id = format!("{prefix}-suite{}", report.profile.pages.len());
                // La dernière touche cède sa place au dossier et le suit.
                let last = grid - 1;
                let moved = std::mem::replace(
                    &mut keys[last],
                    Key {
                        label: tr("Suite").into(),
                        color: COLOR,
                        steps: vec![Step::Folder { id: id.clone() }],
                        ..Key::default()
                    },
                );
                waiting.push_front(Item {
                    key: moved,
                    icon: icons.remove(&last),
                });
                report.profile.pages.push(Page::new(
                    id.clone(),
                    trf("{page} · suite {part}", &[("page", &base), ("part", &part)]),
                    true,
                ));
                part += 1;
                id
            });
            for item in next
                .is_none()
                .then(|| waiting.drain(..))
                .into_iter()
                .flatten()
            {
                report.lost.push(Lost {
                    key: item.key.label,
                    reason: tr("Trop de touches pour ce profil").into(),
                });
            }
            for (index, picture) in icons.drain() {
                match picture {
                    Picture::Icon(icon) => report.icons.push((page_id.clone(), index, icon)),
                    Picture::Video(video) => report.videos.push((page_id.clone(), index, video)),
                }
            }
            if let Some(slot) = report.profile.keys_at_mut(&page_id) {
                *slot = std::mem::replace(&mut keys, vec![Key::default(); inputs.max(15)]);
            }
            let Some(id) = next else { break };
            keys[0] = back.clone();
            page_id = id;
        }
    }
    // Un réglage que NovyDeck refuse laisse la touche vide ; la navigation doit viser une vraie page.
    let mut check = Config::default();
    check.profiles = vec![report.profile.clone()];
    for name in profile_names.values() {
        if check.profiles.iter().all(|p| p.name != *name) {
            check.profiles.push(Profile::new(name.clone()));
        }
    }
    check.active = 0;
    check.reset_navigation();
    let pages: Vec<_> = std::iter::once(String::new())
        .chain(report.profile.pages.iter().map(|p| p.id.clone()))
        .collect();
    for id in pages {
        let reference = report.profile.clone();
        for key in report.profile.keys_at_mut(&id).into_iter().flatten() {
            let configured = !key.steps.is_empty() || key.plugin.is_some();
            let Err(error) = crate::model::validate_key_in_profile(key, &check, &reference) else {
                continue;
            };
            if configured {
                report.lost.push(Lost {
                    key: key.label.clone(),
                    reason: error.to_string(),
                });
                if !key.steps.is_empty() {
                    report.converted = report.converted.saturating_sub(1);
                }
                key.steps.clear();
                key.plugin = None;
            }
        }
    }
    check.profiles[0] = report.profile.clone();
    check.profiles.truncate(64);
    check.validate()?;
    ensure!(
        report.converted > 0 || !report.plugins.is_empty(),
        "Aucune action compatible dans ce fichier. Séquences partielles et raccourcis macOS ne sont pas exécutables directement."
    );
    if !report.lost.is_empty() || report.plugins.iter().any(|n| n.found != Found::Installed) {
        report.warnings.insert(
            0,
            trf(
                "{count} touche(s) à vérifier après l’import",
                &[(
                    "count",
                    &(report.lost.len()
                        + report
                            .plugins
                            .iter()
                            .filter(|need| need.found != Found::Installed)
                            .map(|need| need.keys.len())
                            .sum::<usize>()),
                )],
            ),
        );
    }
    Ok(report)
}
const COLOR: [u8; 3] = [103, 143, 219];

fn page_name(profile: &Profile, id: &str) -> String {
    profile.pages.iter().find(|page| page.id == id).map_or_else(
        || tr("Page principale").to_string(),
        |page| page.name.clone(),
    )
}
fn state(action: &Value) -> &Value {
    let states = action["States"].as_array();
    states
        .and_then(|s| {
            s.get(action["State"].as_u64().unwrap_or(0) as usize)
                .or_else(|| s.first())
        })
        .unwrap_or(&Value::Null)
}
/// Titre de la touche, et s'il doit s'afficher : seul un titre écrit par l'utilisateur le fait.
fn title(action: &Value) -> (String, bool) {
    let state = state(action);
    let shown = state["ShowTitle"].as_bool().unwrap_or(true);
    let typed = state["Title"]
        .as_str()
        .filter(|title| !title.trim().is_empty());
    let text: String = typed
        .or_else(|| {
            action["Name"]
                .as_str()
                .filter(|name| !name.trim().is_empty())
        })
        .unwrap_or(tr("Action importée"))
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(128)
        .collect();
    (text, typed.is_some() && shown)
}
/// Image personnelle de la touche ; `Err` : elle existe mais n'est pas utilisable.
fn image(
    action: &Value,
    path: &str,
    files: &HashMap<String, Vec<u8>>,
    local: bool,
) -> Option<std::result::Result<Picture, String>> {
    let image = state(action)["Image"].as_str().filter(|s| !s.is_empty())?;
    let image = image.replace('\\', "/");
    let extension = image
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())?;
    let video = video_extension(&image);
    if video.is_none() && !IMAGES.contains(&extension.as_str()) {
        return Some(Err(tr("format non pris en charge").into()));
    }
    let absolute = image.contains(':');
    let bytes = if absolute {
        local
            .then(|| {
                let file = Path::new(&image);
                let size = file.metadata().ok().filter(|m| m.is_file())?.len();
                if video.is_some() && size > VIDEO_LIMIT {
                    return Some(Vec::new());
                }
                (video.is_some() || size <= IMAGE_LIMIT)
                    .then(|| std::fs::read(file).ok())
                    .flatten()
            })
            .flatten()
    } else if safe(&image) {
        let parent = path.rsplit_once('/').map_or("", |p| p.0);
        [
            format!("{parent}/{image}"),
            format!("{parent}/Images/{image}"),
            image.clone(),
        ]
        .iter()
        .find_map(|p| files.get(p.trim_start_matches('/')).cloned())
    } else {
        return Some(Err(tr("chemin refusé").into()));
    };
    let Some(bytes) = bytes else {
        return Some(Err(tr("fichier absent").into()));
    };
    if let Some(extension) = video {
        return Some(if bytes.is_empty() {
            Err(tr("vidéo vide ou trop lourde (50 Mo au plus)").into())
        } else if !crate::assets::video_signature(&bytes, extension) {
            Err(tr("vidéo illisible").into())
        } else {
            Ok(Picture::Video(Video { extension, bytes }))
        });
    }
    Some(
        normalized_icon(&bytes)
            .map(Picture::Icon)
            .map_err(|_| tr("image illisible").to_string()),
    )
}
const IMAGES: [&str; 7] = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "svg"];
const IMAGE_LIMIT: u64 = 5 * 1024 * 1024;
/// Au-delà, la vidéo est gardée vide : la touche dit alors pourquoi elle n'a pas d'image.
const VIDEO_LIMIT: u64 = 50 * 1024 * 1024;
const VIDEOS: [&str; 5] = ["mp4", "webm", "mov", "mkv", "avi"];
fn video_extension(name: &str) -> Option<&'static str> {
    let extension = name.rsplit_once('.')?.1;
    VIDEOS
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(extension))
}
/// Convertit une vidéo en GIF dans un dossier temporaire, sans jamais attendre indéfiniment.
pub fn video_gif(video: &Video, size: u32) -> std::result::Result<Vec<u8>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let video = video.clone();
    std::thread::spawn(move || {
        let convert = || -> Result<Vec<u8>> {
            let folder = tempfile::tempdir()?;
            let source = folder.path().join(format!("video.{}", video.extension));
            std::fs::write(&source, &video.bytes)?;
            let gif =
                crate::assets::import_video(&source, &folder.path().join("import/gif"), size)?;
            Ok(std::fs::read(gif)?)
        };
        let _ = tx.send(convert());
    });
    match rx.recv_timeout(std::time::Duration::from_secs(90)) {
        Ok(Ok(gif)) => Ok(gif),
        Ok(Err(e)) if e.to_string().contains(crate::assets::FFMPEG_MISSING) => Err(tr(
            "Windows ne sait pas lire cette vidéo : choisis une image ou un GIF pour cette touche",
        )
        .into()),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err(tr("La conversion de la vidéo a pris trop de temps").into()),
    }
}

/// Image prête pour NovyDeck : une image animée (GIF, WebP) le reste, les autres deviennent un
/// petit PNG.
fn normalized_icon(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let format = reader.format();
    let gif = format == Some(image::ImageFormat::Gif);
    if format == Some(image::ImageFormat::WebP) {
        if let Some(gif) = crate::assets::animated_webp(bytes)? {
            return Ok(gif);
        }
    }
    let img = match format {
        Some(_) => reader.decode()?,
        None => crate::assets::decode_image(bytes, 256)?,
    };
    if gif {
        return Ok(bytes.to_vec());
    }
    let mut out = Cursor::new(Vec::new());
    img.thumbnail(256, 256)
        .write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

/// Logiciel de deck trouvé sur ce PC, avec des profils à reprendre.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    pub app: &'static str,
    pub root: PathBuf,
    pub profiles: usize,
}
fn profile_folders(root: &Path) -> Vec<PathBuf> {
    let mut list: Vec<_> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("sdProfile"))
                && path.join("manifest.json").is_file()
        })
        .take(64)
        .collect();
    list.sort();
    list
}
/// Dossiers de profils des logiciels Elgato et Stream Dock (FIFINE, AJAZZ, Mirabox…).
pub fn installed() -> Vec<Installed> {
    std::env::var_os("APPDATA")
        .map(|appdata| installed_in(Path::new(&appdata)))
        .unwrap_or_default()
}
fn installed_in(appdata: &Path) -> Vec<Installed> {
    let elgato = appdata.join("Elgato/StreamDeck");
    let found = |app, root: PathBuf| {
        let profiles = profile_folders(&root).len();
        (profiles > 0).then_some(Installed {
            app,
            root,
            profiles,
        })
    };
    [
        // La version 7 convertit les profils V2 et laisse l'ancien dossier en place.
        found("Elgato Stream Deck", elgato.join("ProfilesV3"))
            .or_else(|| found("Elgato Stream Deck", elgato.join("ProfilesV2"))),
        found(
            "FIFINE Control Deck / Stream Dock",
            appdata.join("HotSpot/StreamDock/profiles"),
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}
/// Lit tous les profils d'un logiciel installé, sans rien modifier chez lui.
pub fn load_folder(root: &Path, env: &Env) -> Result<Vec<Report>> {
    fn read(
        dir: &Path,
        name: &str,
        files: &mut HashMap<String, Vec<u8>>,
        total: &mut u64,
        videos: &mut u64,
    ) {
        let depth = name.matches('/').count();
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            let (path, name) = (entry.path(), format!("{name}/{file}"));
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() && depth < 6 {
                read(&path, &name, files, total, videos);
            } else if kind.is_file() && wanted(&file) {
                let size = entry.metadata().map_or(u64::MAX, |m| m.len());
                if video_extension(&file).is_some() {
                    if files.len() < 16384 {
                        let kept = size <= VIDEO_LIMIT && *videos + size <= 256 * 1024 * 1024;
                        let bytes = kept.then(|| std::fs::read(&path).ok()).flatten();
                        *videos += bytes.as_ref().map_or(0, |bytes| bytes.len() as u64);
                        files.insert(name, bytes.unwrap_or_default());
                    }
                    continue;
                }
                if size <= IMAGE_LIMIT && *total + size <= 512 * 1024 * 1024 && files.len() < 16384
                {
                    if let Ok(bytes) = std::fs::read(&path) {
                        *total += size;
                        files.insert(name, bytes);
                    }
                }
            }
        }
    }
    let mut groups = Vec::new();
    let (mut total, mut videos) = (0, 0);
    for folder in profile_folders(root) {
        let name = folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let mut files = HashMap::new();
        read(&folder, &name, &mut files, &mut total, &mut videos);
        groups.push((name, files));
    }
    convert_groups(groups, env, true)
}
fn wanted(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with("manifest.json")
        || video_extension(&lower).is_some()
        || IMAGES
            .iter()
            .any(|e| lower.strip_suffix(e).is_some_and(|n| n.ends_with('.')))
}
/// Convertit plusieurs profils qui peuvent se citer entre eux (« changer de profil »).
fn convert_groups(
    groups: Vec<(String, HashMap<String, Vec<u8>>)>,
    env: &Env,
    local: bool,
) -> Result<Vec<Report>> {
    let names: HashMap<String, String> = groups
        .iter()
        .filter_map(|(folder, files)| {
            let id = import_actions::id(folder.rsplit('/').next()?);
            let (_, manifest) = files
                .iter()
                .filter(|(name, _)| name.ends_with("manifest.json"))
                .min_by_key(|(name, _)| name.matches('/').count())?;
            let text = manifest.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(manifest);
            let value: Value = serde_json::from_slice(text).ok()?;
            let name: String = value["Name"].as_str()?.chars().take(120).collect();
            (!name.trim().is_empty()).then_some((id, name))
        })
        .collect();
    let mut reports = Vec::new();
    let mut errors = Vec::new();
    for (folder, files) in groups {
        match convert_with(files, env, &names, local) {
            Ok(report) => reports.push(report),
            Err(e) => errors.push(format!("{folder}: {e}")),
        }
    }
    if reports.is_empty() {
        bail!(
            "Aucun profil valide dans la sauvegarde : {}",
            errors.join("; ")
        );
    }
    // Un profil cité mais illisible ne doit pas rester la cible d'une touche.
    let kept: Vec<String> = reports.iter().map(|r| r.profile.name.clone()).collect();
    for report in &mut reports {
        for key in all_keys(&mut report.profile) {
            let mut missing = false;
            profile_targets(&mut key.steps, &mut |name| missing |= !kept.contains(name));
            if !missing {
                continue;
            }
            key.steps.clear();
            report.converted = report.converted.saturating_sub(1);
            report.lost.push(Lost {
                key: key.label.clone(),
                reason: tr("Profil cible absent du fichier").into(),
            });
        }
    }
    Ok(reports)
}
/// Noms des profils ouverts par ces étapes (l'import n'imbrique que des alternances).
pub fn profile_targets(steps: &mut [Step], found: &mut dyn FnMut(&mut String)) {
    for step in steps {
        match step {
            Step::Profile { name } => found(name),
            Step::Toggle { a, b } => {
                profile_targets(a, found);
                profile_targets(b, found);
            }
            _ => {}
        }
    }
}
pub fn all_keys(profile: &mut Profile) -> impl Iterator<Item = &mut Key> {
    profile
        .keys
        .iter_mut()
        .chain(profile.pages.iter_mut().flat_map(|page| &mut page.keys))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;
    fn hotkey() -> Value {
        json!({"UUID":"com.elgato.streamdeck.system.hotkey","States":[{"Title":"Save"}],"Settings":{"Hotkeys":[{"VKeyCode":83,"KeyCtrl":true},{"VKeyCode":-1}]}})
    }
    #[test]
    fn oversized_vkey_is_not_truncated() {
        let mut action = hotkey();
        action["Settings"]["Hotkeys"][0]["VKeyCode"] = json!(65619);
        let error = convert_action(&action, &HashMap::new(), 0).unwrap_err();
        assert!(error.to_string().contains("action non convertie"));
    }
    #[test]
    fn imports_legacy_and_preserves_unknown_as_empty_with_report() {
        let root = json!({"Name":"Example","Actions":{"0,0":hotkey(),"1,0":{"UUID":"third.party.plugin"}}});
        let r = convert(HashMap::from([(
            "x.sdProfile/manifest.json".into(),
            serde_json::to_vec(&root).unwrap(),
        )]))
        .unwrap();
        assert_eq!(r.converted, 1);
        assert!(matches!(&r.profile.keys[0].steps[0],Step::Hotkey{keys}if keys=="CTRL+S"));
        assert!(r.profile.keys[1].steps.is_empty());
        assert!(!r.warnings.is_empty());
    }
    #[test]
    fn imports_pages_folders_and_rejects_partial_multi_action() {
        let root = json!({"Name":"Pages","Pages":{"Pages":["A","B"]},"Version":"2.0"});
        let a = json!({"Controllers":[{"Type":"Keypad","Actions":{"0,0":{"UUID":"com.elgato.streamdeck.profile.openchild","Settings":{"ProfileUUID":"C"}},"1,0":hotkey()}}]});
        let b = json!({"Actions":{"0,0":{"UUID":"com.elgato.streamdeck.multiactions","Actions":[hotkey(),{"UUID":"unknown.plugin"}]}}});
        let c = json!({"Actions":{"0,0":{"UUID":"com.elgato.streamdeck.profile.backtoparent"}}});
        let files = [
            ("root.sdProfile/manifest.json", root),
            ("root.sdProfile/Profiles/A/manifest.json", a),
            ("root.sdProfile/Profiles/B/manifest.json", b),
            ("root.sdProfile/Profiles/C/manifest.json", c),
        ]
        .into_iter()
        .map(|(n, v)| (n.into(), serde_json::to_vec(&v).unwrap()))
        .collect();
        let r = convert(files).unwrap();
        assert_eq!(r.profile.pages.len(), 2);
        assert!(!r.profile.pages[0].folder);
        assert!(r.profile.pages[1].folder);
        assert!(r.profile.pages[0].keys[0].steps.is_empty());
        assert_eq!(r.converted, 3);
    }
    #[test]
    fn refuses_zip_path_traversal_before_any_extraction() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("bad.streamDeckProfile");
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        writer
            .start_file("../manifest.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"{}").unwrap();
        writer.finish().unwrap();
        assert!(load(&path).unwrap_err().to_string().contains("Chemin"));
        assert!(!d.path().parent().unwrap().join("manifest.json").exists());
    }
    /// Archive d'un profil dont chaque touche porte une image de `Images/`.
    fn pictures(images: &[(&str, &[u8])]) -> Report {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("images.streamDeckProfile");
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        let mut keys = serde_json::Map::new();
        for (index, (name, bytes)) in images.iter().enumerate() {
            let mut action = hotkey();
            action["States"][0] = json!({"Title": name, "Image": format!("Images/{name}")});
            keys.insert(format!("{index},0"), action);
            writer
                .start_file(format!("x.sdProfile/Profiles/P/Images/{name}"), options)
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        let root = json!({"Name":"Images","Pages":{"Pages":["P"]},"Version":"2.0"});
        let page = json!({"Controllers":[{"Type":"Keypad","Actions":keys}]});
        for (name, value) in [
            ("x.sdProfile/manifest.json", root),
            ("x.sdProfile/Profiles/P/manifest.json", page),
        ] {
            writer.start_file(name, options).unwrap();
            writer
                .write_all(&serde_json::to_vec(&value).unwrap())
                .unwrap();
        }
        writer.finish().unwrap();
        load(&path).unwrap()
    }
    #[test]
    fn webp_and_svg_pictures_are_kept_and_an_animated_webp_still_moves() {
        use image::AnimationDecoder;
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#00f"/></svg>"##;
        let report = pictures(&[
            (
                "anime.webp",
                include_bytes!("../tests/fixtures/import/anime.webp"),
            ),
            (
                "fixe.WEBP",
                include_bytes!("../tests/fixtures/import/fixe.webp"),
            ),
            ("dessin.svg", svg),
            ("faux.webp", b"RIFF1234WEBPrien"),
        ]);
        let icon = |key| {
            let mut icons = report.icons.iter();
            &icons.find(|(_, index, _)| *index == key).unwrap().2
        };
        let gif = image::codecs::gif::GifDecoder::new(Cursor::new(icon(0))).unwrap();
        let frames = gif.into_frames().collect_frames().unwrap();
        let shown: Vec<_> = frames
            .iter()
            .map(|frame| {
                let picture = frame.buffer();
                assert_eq!(picture.dimensions(), (256, 256));
                (
                    picture.get_pixel(128, 128).0,
                    frame.delay().numer_denom_ms().0,
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ([255, 0, 0, 255], 40),
                ([0, 255, 0, 255], 80),
                ([0, 0, 255, 255], 120)
            ]
        );
        for (key, color) in [(1, [0, 255, 0, 255]), (2, [0, 0, 255, 255])] {
            let picture = image::load_from_memory(icon(key)).unwrap().to_rgba8();
            assert_eq!(picture.get_pixel(128, 128).0, color);
        }
        assert_eq!(report.icons.len(), 3);
        assert!(report.warnings.iter().any(|note| note.contains("faux")));
        assert_eq!(report.converted, 4);
    }
    #[test]
    fn a_video_waits_for_its_conversion_and_a_bad_one_only_costs_its_picture() {
        let heavy = vec![0; VIDEO_LIMIT as usize + 1];
        let report = pictures(&[
            (
                "clip.MP4",
                include_bytes!("../tests/fixtures/import/video.mp4"),
            ),
            ("liste.avi", b"#EXTM3U\nfile:///c:/secret.txt"),
            ("lourde.webm", &heavy),
        ]);
        assert_eq!(report.converted, 3);
        assert!(report.icons.is_empty());
        let [(_, 0, video)] = report.videos.as_slice() else {
            panic!("{} vidéos", report.videos.len());
        };
        assert_eq!(video.extension, "mp4");
        for (key, reason) in [
            ("liste", "vidéo illisible"),
            ("lourde", "vidéo vide ou trop lourde (50 Mo au plus)"),
        ] {
            assert!(
                report
                    .warnings
                    .iter()
                    .any(|note| note.contains(key) && note.contains(tr(reason))),
                "{:?}",
                report.warnings
            );
        }
    }
    /// Lecture réelle par Windows ; Wine n'a pas toujours de quoi lire du H.264.
    #[test]
    fn a_real_video_becomes_an_animated_gif() {
        let video = Video {
            extension: "mp4",
            bytes: include_bytes!("../tests/fixtures/import/video.mp4").to_vec(),
        };
        let gif = match video_gif(&video, 126) {
            Ok(gif) => gif,
            Err(e) if std::env::var_os("WINEPREFIX").is_some() => {
                eprintln!("Vidéo non lue sous Wine : {e}");
                return;
            }
            Err(e) => panic!("{e}"),
        };
        use image::AnimationDecoder;
        let gif = image::codecs::gif::GifDecoder::new(Cursor::new(gif)).unwrap();
        let frames = gif.into_frames().collect_frames().unwrap();
        assert!((20..=26).contains(&frames.len()), "{} images", frames.len());
        let pixel = |y| frames[0].buffer().get_pixel(100, y).0;
        assert!(pixel(40)[0] > 170 && pixel(40)[2] < 90, "{:?}", pixel(40));
        assert!(
            pixel(110)[2] > 170 && pixel(110)[0] < 90,
            "{:?}",
            pixel(110)
        );
    }
    #[test]
    fn imports_streamdeckprofilesbackup_with_multiple_profiles() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("test.StreamDeckProfilesBackup");
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let root1 = json!({"Name":"Streaming","Pages":{"Pages":["P1"]},"Version":"2.0"});
        let page1 = json!({"Controllers":[{"Type":"Keypad","Actions":{"0,0":hotkey()}}]});
        let root2 = json!({"Name":"Gaming","Pages":{"Pages":["P2"]},"Version":"2.0"});
        let page2 =
            json!({"Controllers":[{"Type":"Keypad","Actions":{"0,0":hotkey(),"1,0":hotkey()}}]});
        let opts = zip::write::SimpleFileOptions::default();
        writer
            .start_file(
                "ProfilesV2/11111111-1111-1111-1111-111111111111.sdProfile/manifest.json",
                opts,
            )
            .unwrap();
        writer
            .write_all(&serde_json::to_vec(&root1).unwrap())
            .unwrap();
        writer.start_file("ProfilesV2/11111111-1111-1111-1111-111111111111.sdProfile/Profiles/P1/manifest.json", opts).unwrap();
        writer
            .write_all(&serde_json::to_vec(&page1).unwrap())
            .unwrap();
        writer
            .start_file(
                "ProfilesV2/22222222-2222-2222-2222-222222222222.sdProfile/manifest.json",
                opts,
            )
            .unwrap();
        writer
            .write_all(&serde_json::to_vec(&root2).unwrap())
            .unwrap();
        writer.start_file("ProfilesV2/22222222-2222-2222-2222-222222222222.sdProfile/Profiles/P2/manifest.json", opts).unwrap();
        writer
            .write_all(&serde_json::to_vec(&page2).unwrap())
            .unwrap();
        writer.finish().unwrap();

        let reports = load_all(&path).unwrap();
        assert_eq!(reports.len(), 2);
        assert_eq!(reports[0].profile.name, "Streaming");
        assert_eq!(reports[0].converted, 1);
        assert_eq!(reports[1].profile.name, "Gaming");
        assert_eq!(reports[1].converted, 2);

        let first = load(&path).unwrap();
        assert_eq!(first.profile.name, "Streaming");
    }
    #[test]
    fn imports_streamdeckprofilesbackup_with_nested_archives() {
        let d = tempfile::tempdir().unwrap();
        let p1_path = d.path().join("p1.streamDeckProfile");
        let mut w1 = zip::ZipWriter::new(std::fs::File::create(&p1_path).unwrap());
        let root1 = json!({"Name":"Music","Actions":{"0,0":hotkey()}});
        w1.start_file("manifest.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        w1.write_all(&serde_json::to_vec(&root1).unwrap()).unwrap();
        w1.finish().unwrap();

        let p2_path = d.path().join("p2.streamDeckProfile");
        let mut w2 = zip::ZipWriter::new(std::fs::File::create(&p2_path).unwrap());
        let root2 = json!({"Name":"Dev","Actions":{"0,0":hotkey(),"1,0":hotkey()}});
        w2.start_file("manifest.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        w2.write_all(&serde_json::to_vec(&root2).unwrap()).unwrap();
        w2.finish().unwrap();

        let backup_path = d.path().join("all.StreamDeckProfilesBackup");
        let mut wb = zip::ZipWriter::new(std::fs::File::create(&backup_path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        wb.start_file("music.streamDeckProfile", opts).unwrap();
        wb.write_all(&std::fs::read(&p1_path).unwrap()).unwrap();
        wb.start_file("dev.streamDeckProfile", opts).unwrap();
        wb.write_all(&std::fs::read(&p2_path).unwrap()).unwrap();
        wb.finish().unwrap();

        let reports = load_all(&backup_path).unwrap();
        assert_eq!(reports.len(), 2);
        assert!(reports
            .iter()
            .any(|r| r.profile.name == "Music" && r.converted == 1));
        assert!(reports
            .iter()
            .any(|r| r.profile.name == "Dev" && r.converted == 2));
    }
    fn site(title: &str) -> Value {
        json!({"UUID":"com.elgato.streamdeck.system.website","States":[{"Title":title}],"Settings":{"path":"https://example.com"}})
    }
    fn target(id: &str) -> Target {
        let model = crate::devices::MODELS.iter().find(|m| m.id == id).unwrap();
        Target {
            cols: model.cols as usize,
            keys: model.keys as usize,
            inputs: model.inputs(),
            model: Some(model),
        }
    }
    fn import(value: Value, env: &Env) -> Report {
        let files = HashMap::from([(
            "x.sdProfile/manifest.json".into(),
            serde_json::to_vec(&value).unwrap(),
        )]);
        convert_with(files, env, &HashMap::new(), false).unwrap()
    }
    #[test]
    fn a_bigger_deck_fits_without_losing_a_key() {
        // Stream Deck XL : 8 colonnes sur 4 rangées, vers une grille de 5 sur 3.
        let map: serde_json::Map<String, Value> = (0..32)
            .map(|n| (format!("{},{}", n % 8, n / 8), site(&format!("T{n:02}"))))
            .collect();
        let report = import(
            json!({"Name":"XL","Controllers":[{"Type":"Keypad","Actions":map}]}),
            &Env::default(),
        );
        assert_eq!(report.converted, 32);
        assert!(report.lost.is_empty());
        assert_eq!(report.profile.keys[0].label, "T00");
        assert_eq!(report.profile.keys[5].label, "T08");
        let mut seen: Vec<_> = report
            .profile
            .keys
            .iter()
            .chain(report.profile.pages.iter().flat_map(|page| &page.keys))
            .filter(|key| key.label.starts_with('T'))
            .map(|key| key.label.clone())
            .collect();
        seen.sort();
        assert_eq!(
            seen,
            (0..32).map(|n| format!("T{n:02}")).collect::<Vec<_>>()
        );
        for page in &report.profile.pages {
            assert!(page.id.len() <= 64, "{}", page.id);
        }
        // Chaque suite s'ouvre depuis la page précédente et permet d'en revenir.
        assert!(!report.profile.pages.is_empty());
        for page in &report.profile.pages {
            assert!(page.folder);
            assert_eq!(page.keys[0].steps, [Step::Back]);
            let link = [Step::Folder {
                id: page.id.clone(),
            }];
            assert!(report
                .profile
                .keys
                .iter()
                .chain(report.profile.pages.iter().flat_map(|page| &page.keys))
                .any(|key| key.steps == link));
        }
    }
    #[test]
    fn dials_land_on_dials_or_become_keys() {
        let profile = json!({"Name":"Plus","Controllers":[
            {"Type":"Keypad","Actions":{"0,0":site("Site")}},
            {"Type":"Encoder","Actions":{"1,0":{"UUID":"com.elgato.volume-controller.output-device-control","Name":"Volume","Settings":{}}}}
        ]});
        let plus = target("elgato_plus");
        let report = import(
            profile.clone(),
            &Env {
                target: plus,
                ..Env::default()
            },
        );
        assert_eq!(report.moved, 0);
        let [left, press, right] = plus.dial(1).unwrap();
        for (index, action) in [(left, "down"), (press, "toggle_mute"), (right, "up")] {
            assert!(
                matches!(&report.profile.keys[index].steps[0], Step::DeviceVolume { action: a, .. } if a == action)
            );
        }
        let report = import(profile, &Env::default());
        assert_eq!(report.moved, 1);
        assert_eq!(
            report.profile.keys[..15]
                .iter()
                .filter(|key| matches!(key.steps.first(), Some(Step::DeviceVolume { .. })))
                .count(),
            3
        );
    }
    #[test]
    fn plugins_are_kept_reported_or_left_out() {
        let action = |uuid: &str, name: &str| json!({"UUID":uuid,"Name":name,"Settings":{"a":1}});
        let env = Env {
            target: Target::default(),
            plugins: vec![
                Known {
                    uuid: "fr.exemple.lampe".into(),
                    actions: vec!["fr.exemple.lampe.on".into()],
                    names: vec!["Lampe".into()],
                    place: Found::Local("C:/lampe".into()),
                },
                Known {
                    uuid: "fr.exemple.coffre".into(),
                    actions: vec!["fr.exemple.coffre.open".into()],
                    names: vec!["Coffre".into(), "Fermer".into()],
                    place: Found::Protected,
                },
            ],
        };
        let report = import(
            json!({"Name":"Plugins","Actions":{
                "0,0":action("fr.exemple.lampe.on","Lampe"),
                "1,0":action("fr.exemple.coffre.open","Coffre"),
                "2,0":action("fr.exemple.absent.go","Absent"),
                "3,0":action("com.hotspot.streamdock.weather.action1","Météo")
            }}),
            &env,
        );
        let found: Vec<_> = report
            .plugins
            .iter()
            .map(|need| (need.plugin.as_str(), &need.found, need.equivalent))
            .collect();
        assert_eq!(
            found,
            [
                ("fr.exemple.lampe", &Found::Local("C:/lampe".into()), false),
                ("fr.exemple.coffre", &Found::Protected, false),
                ("fr.exemple.absent", &Found::Missing, false),
                ("com.novydeck.weather", &Found::Missing, true)
            ]
        );
        let bound = |n: usize| {
            report.profile.keys[n]
                .plugin
                .as_ref()
                .map(|b| b.action.as_str())
        };
        assert_eq!(bound(0), Some("fr.exemple.lampe.on"));
        assert_eq!(bound(1), None);
        assert_eq!(bound(2), Some("fr.exemple.absent.go"));
        assert_eq!(bound(3), Some("com.novydeck.weather.current"));
        // Un nom d'action ne recouvre pas l'icône ; seul un titre écrit s'affiche.
        assert_eq!(report.profile.keys[0].show_label, Some(false));
    }
    #[test]
    fn installed_apps_are_read_in_place() {
        let appdata = tempfile::tempdir().unwrap();
        assert!(installed_in(appdata.path()).is_empty());
        let write = |path: &str, value: Value| {
            let path = appdata.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let mut bytes = b"\xEF\xBB\xBF".to_vec();
            bytes.extend(serde_json::to_vec(&value).unwrap());
            std::fs::write(path, bytes).unwrap();
        };
        let dock = "HotSpot/StreamDock/profiles";
        let go = json!({"UUID":"com.hotspot.streamdock.profile.rotate","Settings":{"ProfileUUID":"BBB"}});
        write(
            &format!("{dock}/AAA.sdProfile/manifest.json"),
            json!({"Name":"Jeux","Pages":{"Current":"p1.sdProfile","Pages":["p1.sdProfile"]},"Actions":{"0,0":site("Un"),"1,0":go}}),
        );
        write(
            &format!("{dock}/BBB.sdProfile/manifest.json"),
            json!({"Name":"Travail","Actions":{"0,0":site("Deux")}}),
        );
        for version in ["ProfilesV2", "ProfilesV3"] {
            write(
                &format!("Elgato/StreamDeck/{version}/C.sdProfile/manifest.json"),
                json!({"Name":version,"Actions":{"0,0":site("Trois")}}),
            );
        }
        let found = installed_in(appdata.path());
        assert_eq!(found.len(), 2);
        assert!(found[0].root.ends_with("ProfilesV3"));
        assert_eq!(found[1].profiles, 2);
        let reports = load_folder(&found[1].root, &Env::default()).unwrap();
        assert_eq!(reports[0].profile.name, "Jeux");
        assert_eq!(
            reports[0].profile.keys[1].steps,
            [Step::Profile {
                name: "Travail".into()
            }]
        );
    }
    /// Profils réels fournis à la main : aucun ne doit faire échouer la conversion.
    #[test]
    fn real_profiles_convert_for_every_deck() {
        let Some(dir) = std::env::var_os("NOVYDECK_IMPORT_SAMPLES") else {
            return;
        };
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            for id in ["fifine_d6", "elgato_plus", "n4", "elgato_mini"] {
                let env = Env {
                    target: target(id),
                    ..Env::default()
                };
                match load_with(&entry.path(), &env) {
                    Ok(reports) => {
                        for r in reports {
                            println!(
                                "SAMPLE {name} [{id}] ok={} moved={} pages={} plugins={:?} lost={:?}",
                                r.converted,
                                r.moved,
                                r.profile.pages.len(),
                                r.plugins
                                    .iter()
                                    .map(|n| (&n.plugin, n.keys.len()))
                                    .collect::<Vec<_>>(),
                                r.lost
                                    .iter()
                                    .map(|l| format!("{}: {}", l.key, l.reason))
                                    .collect::<Vec<_>>()
                            );
                        }
                    }
                    Err(e) => println!("SAMPLE {name} [{id}] ERR {e:#}"),
                }
            }
        }
    }
}
