//! Demandes de plugins : envoi au relais, qui tient une seule demande publique et un compteur par
//! plugin. Rien ne part sans un clic. Le code du relais est dans `tools/report-relay`.
#![cfg(windows)]
use crate::community_plugins::Entry;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Demandes acceptées par le relais en un envoi.
const PER_CALL: usize = 20;

/// Demande existante, telle que le relais la publie.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Wish {
    pub number: u64,
    pub name: String,
    pub votes: u64,
    /// `open`, `refused` ou `done`.
    pub state: String,
    #[serde(default)]
    pub about: String,
    /// Ce PC avait déjà demandé ce plugin : sa voix n'est pas comptée deux fois.
    #[serde(default)]
    pub already: bool,
}
/// Ce qui est envoyé : une voix pour une demande existante, ou la description d'un plugin.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Ask {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<u64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Identifiant du plugin d'origine, pour une demande venant d'un import.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub plugin: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub about: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// Actions présentes sur les touches, puis toutes celles du plugin s'il est sur ce PC.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub used: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub offered: Vec<String>,
}
/// Demande faite depuis ce PC, gardée dans les préférences.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Followed {
    pub number: u64,
    pub name: String,
    /// Plugin d'origine, pour ne pas redemander le même au prochain import.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub plugin: String,
    pub notify: bool,
    /// La réponse, sortie ou refus, a déjà été annoncée.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub answered: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub refused: bool,
}
/// Ce qui a bougé côté magasin et côté demandes.
pub struct News {
    pub entries: Vec<Entry>,
    pub refused: Vec<u64>,
}
impl News {
    /// Demande → plugin du magasin qui y répond. Seul le catalogue signé en décide.
    pub fn released(&self) -> HashMap<u64, (String, String)> {
        self.entries
            .iter()
            .flat_map(|entry| {
                let plugin = (entry.id.clone(), entry.name.clone());
                entry
                    .requests
                    .iter()
                    .map(move |number| (*number, plugin.clone()))
            })
            .collect()
    }
}

#[derive(Deserialize)]
struct Reply {
    requests: Vec<Option<Wish>>,
}
fn parse(bytes: &[u8]) -> Result<Vec<Option<Wish>>> {
    let reply: Reply = serde_json::from_slice(bytes)?;
    anyhow::ensure!(reply.requests.len() <= 1000, "réponse trop longue");
    Ok(reply
        .requests
        .into_iter()
        .map(|wish| {
            wish.map(|mut wish| {
                // Texte écrit par un inconnu : une ligne courte, sans caractère de contrôle.
                let short = |text: &str, max| {
                    text.chars()
                        .filter(|c| !c.is_control())
                        .take(max)
                        .collect::<String>()
                };
                wish.name = short(&wish.name, 80);
                wish.about = short(&wish.about, 160);
                wish
            })
        })
        .collect())
}
/// Code anonyme de ce PC : une seule voix par demande, même après une réinstallation. L'identifiant de
/// Windows ne quitte pas l'ordinateur, seule son empreinte est envoyée.
fn voter() -> Result<String> {
    use sha2::{Digest, Sha256};
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6464KEY,
    };
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, name) = (
        wide("SOFTWARE\\Microsoft\\Cryptography"),
        wide("MachineGuid"),
    );
    let mut buffer = [0u16; 128];
    let mut size = std::mem::size_of_val(&buffer) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    let id = String::from_utf16_lossy(&buffer);
    let id = id.trim_end_matches('\0');
    anyhow::ensure!(
        status == 0 && !id.is_empty(),
        "identifiant de Windows illisible"
    );
    let print = Sha256::digest(format!("novydeck-demandes-1:{id}"));
    Ok(print.iter().map(|byte| format!("{byte:02x}")).collect())
}
/// Même relais que le diagnostic, à une autre adresse ; vide dans les tests.
fn address(relay: &str) -> Result<String> {
    let base = relay
        .strip_suffix("/report")
        .ok_or_else(|| anyhow::anyhow!("envoi indisponible"))?;
    Ok(format!("{base}/plugins"))
}
/// Demandes en cours, les plus attendues d'abord.
pub fn list(relay: &str) -> Result<Vec<Wish>> {
    let bytes = crate::https_get::get(&address(relay)?, 1024 * 1024)?;
    Ok(parse(&bytes)?.into_iter().flatten().collect())
}
/// Une réponse par demande, dans l'ordre ; `None` si le relais n'a pas pu l'enregistrer.
pub fn send(relay: &str, asks: &[Ask]) -> Result<Vec<Option<Wish>>> {
    let address = address(relay)?;
    let voter = voter()?;
    let mut answers = Vec::new();
    for part in asks.chunks(PER_CALL) {
        let body = serde_json::json!({ "format": 1, "voter": voter, "requests": part }).to_string();
        let result = crate::https_get::post_json(&address, &body)
            .and_then(|(status, body)| reply(status, &body, part.len()));
        match result {
            Ok(wishes) => answers.extend(wishes),
            // Un début déjà enregistré n'est pas perdu : il ne doit pas être renvoyé.
            Err(e) if answers.iter().all(Option::is_none) => return Err(e),
            Err(_) => answers.extend(part.iter().map(|_| None)),
        }
    }
    Ok(answers)
}
fn reply(status: u16, body: &[u8], count: usize) -> Result<Vec<Option<Wish>>> {
    anyhow::ensure!(
        status != 429,
        crate::i18n::tr("trop de demandes reçues, réessaie plus tard")
    );
    anyhow::ensure!(
        (200..300).contains(&status),
        "le serveur a répondu {status}"
    );
    let wishes = parse(body)?;
    anyhow::ensure!(wishes.len() == count, "réponse inattendue du serveur");
    Ok(wishes)
}
/// Catalogue signé et demandes refusées ; appelé seulement si une sortie est attendue.
pub fn news(relay: &str) -> Result<News> {
    let entries = crate::community_plugins::fetch()?;
    let refused = list(relay)
        .unwrap_or_default()
        .into_iter()
        .filter(|wish| wish.state == "refused")
        .map(|wish| wish.number)
        .collect();
    Ok(News { entries, refused })
}

/// Mots d'un nom, sans accents ni mots qui se retrouvent partout.
fn words(text: &str, fold: fn(&str) -> String) -> Vec<String> {
    const COMMON: [&str; 26] = [
        "app",
        "application",
        "avec",
        "bouton",
        "commande",
        "control",
        "controle",
        "controler",
        "controller",
        "deck",
        "des",
        "for",
        "les",
        "logiciel",
        "mon",
        "novydeck",
        "plugin",
        "plugins",
        "pour",
        "stream",
        "streamdeck",
        "sur",
        "the",
        "touche",
        "une",
        "with",
    ];
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() > 1 && !COMMON.contains(word))
        .map(str::to_owned)
        .collect()
}
/// Mots égaux, début commun, ou une faute de frappe.
fn close(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if short == long || short.len() >= 4 && long.starts_with(&short) {
        return true;
    }
    if short.len() < 5 || long.len() - short.len() > 1 {
        return false;
    }
    let same = short.iter().zip(&long).take_while(|(a, b)| a == b).count();
    if short.len() == long.len() {
        let swapped = same + 1 < short.len()
            && short[same] == long[same + 1]
            && short[same + 1] == long[same]
            && short[same + 2..] == long[same + 2..];
        swapped || short[same + 1..] == long[same + 1..]
    } else {
        short[same..] == long[same + 1..]
    }
}
/// Même nom aux mots courants près : « Discord » et « NovyDeck Discord ».
pub fn same_name(a: &str, b: &str, fold: fn(&str) -> String) -> bool {
    let (a, b) = (words(a, fold), words(b, fold));
    let inside = |a: &[String], b: &[String]| a.iter().all(|word| b.contains(word));
    !a.is_empty() && inside(&a, &b) && inside(&b, &a)
}
/// Ressemblance de 0 à 1 entre une idée en cours de saisie et un nom connu.
pub fn likeness(name: &str, about: &str, known: &str, fold: fn(&str) -> String) -> f32 {
    let (typed, known) = (words(name, fold), words(known, fold));
    if known.is_empty() {
        return 0.0;
    }
    let share = |list: &[String], count: usize| {
        let matched = known
            .iter()
            .filter(|word| list.iter().any(|other| close(word, other)))
            .count();
        matched as f32 / count.max(1) as f32
    };
    let by_name = share(&typed, known.len().min(typed.len())).min(1.0);
    // Dans la description, tout le nom doit apparaître : elle contient beaucoup de mots.
    let details = share(&words(about, fold), known.len());
    by_name.max(if details >= 1.0 { 0.6 } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lower(text: &str) -> String {
        text.to_lowercase().replace(['é', 'è'], "e")
    }
    #[test]
    fn close_ideas_are_found_and_different_ones_are_not() {
        let score = |name, about, known| likeness(name, about, known, lower);
        assert!(score("Un plugin Spotify", "", "Spotify") >= 0.99);
        assert!(score("spotfy", "", "Spotify lecteur") >= 0.5);
        assert!(score("Lumières Hue", "", "Philips Hue") >= 0.5);
        assert!(score("Musique", "contrôler spotify depuis le deck", "Spotify") >= 0.5);
        assert!(score("Imprimante 3D", "voir la progression", "Spotify") < 0.5);
        assert!(score("Plugin pour Stream Deck", "", "Contrôle OBS") < 0.5);
        assert!(score("", "", "Spotify") < 0.5);
        assert!(same_name("Discord", "NovyDeck Discord", lower));
        assert!(!same_name("Discord Volume", "NovyDeck Discord", lower));
        assert!(!same_name("Plugin", "NovyDeck", lower));
    }
    #[test]
    fn typing_mistakes_are_one_letter_at_most() {
        for (a, b) in [
            ("spotify", "spotfiy"),
            ("spotify", "spotif"),
            ("discord", "discrod"),
            ("lampe", "lampes"),
        ] {
            assert!(close(a, b) && close(b, a), "{a} {b}");
        }
        for (a, b) in [("teams", "steam"), ("hue", "hub"), ("twitch", "switch bot")] {
            assert!(!close(a, b), "{a} {b}");
        }
    }
    #[test]
    fn server_answers_are_checked_before_use() {
        let good = br#"{"requests":[{"number":7,"name":"Spo\u0007tify","votes":3,"state":"open","ids":[]},null]}"#;
        let wishes = reply(200, good, 2).unwrap();
        assert_eq!(wishes[0].as_ref().unwrap().name, "Spotify");
        assert!(wishes[1].is_none());
        assert!(reply(200, good, 1).is_err());
        assert!(reply(429, good, 2).is_err() && reply(502, b"", 2).is_err());
        assert!(address("").is_err());
        assert_eq!(
            address(crate::hardware_report::RELAY).unwrap(),
            "https://novydeck-rapports.novydeck.workers.dev/plugins"
        );
    }
    #[test]
    fn only_filled_fields_are_sent() {
        let vote = Ask {
            number: Some(7),
            ..Ask::default()
        };
        assert_eq!(serde_json::to_string(&vote).unwrap(), r#"{"number":7}"#);
    }

    #[test]
    fn the_same_pc_always_sends_the_same_anonymous_code() {
        let code = voter().unwrap();
        assert!(code.len() == 64 && code.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(code, voter().unwrap());
    }
}
