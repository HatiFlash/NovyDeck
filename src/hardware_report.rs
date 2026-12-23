//! Rapport de support local : aucune transmission automatique, aucun numéro de série HID.
use hidapi::HidApi;
use std::{
    collections::VecDeque,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use url::form_urlencoded;

const ISSUE: &str = "https://github.com/HatiFlash/NovyDeck/issues/new?template=hardware-report.yml";

/// Relais qui transforme un rapport en demande GitHub, sans compte pour l'utilisateur. Vide, ou
/// s'il ne répond pas, le diagnostic propose la demande préremplie.
/// Le code du relais est dans `tools/report-relay`.
pub const RELAY: &str = "https://novydeck-rapports.novydeck.workers.dev/report";
const MAX_PAYLOAD: usize = 400_000;

pub struct Report {
    pub text: String,
    pub issue_url: String,
    /// Champs envoyés au relais, déjà anonymisés.
    pub payload: serde_json::Value,
}
impl Report {
    /// Envoie le rapport et rend l'adresse de la demande créée.
    pub fn send(&self, relay: &str) -> anyhow::Result<String> {
        let (status, body) = crate::https_get::post_json(relay, &self.payload.to_string())?;
        reply(status, &body)
    }
}
/// Le relais répond l'adresse de la demande ; toute autre adresse est refusée.
fn reply(status: u16, body: &[u8]) -> anyhow::Result<String> {
    anyhow::ensure!(status != 429, "trop de rapports reçus, réessaie plus tard");
    anyhow::ensure!(
        (200..300).contains(&status),
        "le serveur a répondu {status}"
    );
    let value: serde_json::Value = serde_json::from_slice(body)?;
    let url = value["url"].as_str().unwrap_or_default();
    anyhow::ensure!(
        url.starts_with("https://github.com/HatiFlash/NovyDeck/issues/"),
        "réponse inattendue du serveur"
    );
    Ok(url.into())
}
fn payload(diagnosis: &Diagnosis, windows: &str, text: &str) -> serde_json::Value {
    let safe = |text: &str, max: usize| anonymize(cut(text, max));
    let checks: Vec<_> = diagnosis
        .checks
        .iter()
        .map(|(name, outcome, detail)| [name.clone(), outcome.clone(), safe(detail, 300)])
        .collect();
    serde_json::json!({
        "format": 1,
        "version": env!("CARGO_PKG_VERSION"),
        "windows": windows,
        "deck": safe(&diagnosis.chosen, 120),
        "detected": safe(&diagnosis.detected, 120),
        "usb": safe(&diagnosis.usb, 160),
        "solved": diagnosis.solved,
        "problem": safe(&diagnosis.problem, 4000),
        "contact": safe(&diagnosis.contact, 60),
        "findings": diagnosis.findings.iter().take(60).map(|line| safe(line, 300)).collect::<Vec<_>>(),
        "checks": checks,
        "fix": safe(&diagnosis.fix, 4000),
        "report": cut(text, MAX_PAYLOAD),
    })
}

fn replace_ci(text: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        return text.to_owned();
    }
    let bytes = text.as_bytes();
    let pattern = needle.as_bytes();
    let mut result = String::new();
    let mut start = 0;
    let mut i = 0;
    while i + pattern.len() <= bytes.len() {
        if bytes[i..i + pattern.len()].eq_ignore_ascii_case(pattern) {
            result.push_str(&text[start..i]);
            result.push_str(replacement);
            i += pattern.len();
            start = i;
        } else {
            i += 1;
        }
    }
    result.push_str(&text[start..]);
    result
}

fn windows_users(text: &str) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some(pos) = rest.as_bytes().windows(9).position(|w| {
        w.eq_ignore_ascii_case(b"c:\\users\\") || w.eq_ignore_ascii_case(b"c:/users/")
    }) {
        result.push_str(&rest[..pos]);
        let tail = &rest[pos + 9..];
        let name_end = tail.find(|c| c == '\\' || c == '/').unwrap_or(tail.len());
        if name_end == 0 {
            result.push_str(&rest[pos..pos + 9]);
            rest = tail;
            continue;
        }
        result.push_str("%USERPROFILE%");
        rest = &tail[name_end..];
    }
    result.push_str(rest);
    result
}

fn mask_emails(text: &str) -> String {
    let mut output = text.to_owned();
    loop {
        let Some(at) = output.find('@') else {
            break;
        };
        let left = output[..at]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || "._%+-".contains(c)))
            .map_or(0, |n| n + 1);
        let right = at
            + 1
            + output[at + 1..]
                .find(|c: char| !(c.is_ascii_alphanumeric() || ".-".contains(c)))
                .unwrap_or(output.len() - at - 1);
        if left == at || right == at + 1 || !output[at + 1..right].contains('.') {
            // Skip this @ while leaving the remainder eligible for masking.
            let suffix = mask_emails(&output[at + 1..]);
            output.truncate(at + 1);
            output.push_str(&suffix);
            break;
        }
        output.replace_range(left..right, "<EMAIL>");
        // Already masked addresses have no @, but a malformed prefix could have one.
    }
    output
}

fn mask_serials(text: &str) -> String {
    text.lines()
        .map(|line| {
            let mut line = line.to_owned();
            for label in [
                "série=",
                "serial=",
                "serial_number=",
                "serial number:",
                "numéro de série:",
            ] {
                while let Some(at) = line.to_ascii_lowercase().find(label) {
                    let begin = at + label.len();
                    let end = line[begin..]
                        .find(|c| c == '|' || c == ';')
                        .map_or(line.len(), |i| begin + i);
                    line.replace_range(begin..end, "<SERIAL> ");
                    // Do not re-process the same label.
                    line.replace_range(at..begin, "identifiant masqué=");
                }
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn anonymize_with(text: &str, variables: &[(&str, &str)]) -> String {
    let mut out = text.to_owned();
    // Paths first, then user name and machine name (longest first, avoiding replacements inside tokens).
    for (name, token) in variables
        .iter()
        .filter(|(name, _)| *name != "USERNAME" && *name != "COMPUTERNAME")
    {
        if let Some(value) = std::env::var(*name).ok().filter(|s| !s.is_empty()) {
            for candidate in [
                value.clone(),
                value.replace('\\', "/"),
                value.replace('/', "\\"),
            ] {
                out = replace_ci(&out, &candidate, token);
            }
        }
    }
    out = windows_users(&out);
    for (name, token) in variables
        .iter()
        .filter(|(name, _)| *name == "USERNAME" || *name == "COMPUTERNAME")
    {
        if let Some(value) = std::env::var(*name).ok().filter(|s| s.len() >= 3) {
            out = replace_ci(&out, &value, token);
        }
    }
    mask_emails(&mask_serials(&out))
}

pub fn anonymize(text: &str) -> String {
    anonymize_with(
        text,
        &[
            ("USERPROFILE", "%USERPROFILE%"),
            ("APPDATA", "%APPDATA%"),
            ("LOCALAPPDATA", "%LOCALAPPDATA%"),
            ("USERNAME", "<USER>"),
            ("COMPUTERNAME", "<COMPUTER>"),
        ],
    )
}

fn windows_build() -> String {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let name = wide("CurrentBuildNumber");
    let mut value = [0u16; 32];
    let mut size = (value.len() * 2) as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            value.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if result != 0 {
        return "build indisponible".into();
    }
    let end = value.iter().position(|&c| c == 0).unwrap_or(value.len());
    String::from_utf16_lossy(&value[..end])
}

/// Résultat du diagnostic guidé, joint au rapport et prérempli dans l'issue.
#[derive(Default)]
pub struct Diagnosis {
    /// Modèle indiqué par l'utilisateur.
    pub chosen: String,
    /// Modèle reconnu par NovyDeck avant tout choix.
    pub detected: String,
    /// Appareil USB concerné : identifiants et nom.
    pub usb: String,
    pub solved: bool,
    pub problem: String,
    /// Une ligne par constat.
    pub findings: Vec<String>,
    /// Correction enregistrée sur ce PC, à reprendre dans le catalogue.
    pub fix: String,
    /// Détail appui par appui.
    pub test: String,
    /// Contrôles : nom, résultat, détail.
    pub checks: Vec<(String, String, String)>,
    /// Ce que le deck dit de lui-même, et le débit mesuré.
    pub identity: Vec<String>,
    /// Rapports bruts reçus pendant le test.
    pub trace: String,
    /// Pseudo laissé pour une réponse.
    pub contact: String,
}
impl Diagnosis {
    fn title(&self) -> String {
        let result = if self.solved {
            "réglé par le diagnostic"
        } else {
            "à corriger"
        };
        format!("[Hardware] {} : {result}", self.chosen)
    }
    fn summary(&self) -> String {
        let mut text = String::new();
        if !self.problem.trim().is_empty() {
            text.push_str(self.problem.trim());
            text.push_str("\n\n");
        }
        text.push_str(&format!(
            "Résultat : {}\nModèle indiqué : {}\nModèle détecté : {}\nAppareil USB : {}\n",
            if self.solved {
                "réglé"
            } else {
                "non réglé"
            },
            self.chosen,
            self.detected,
            self.usb
        ));
        for line in &self.findings {
            text.push_str(&format!("- {line}\n"));
        }
        for (name, outcome, detail) in &self.checks {
            text.push_str(&format!("- {name} : {outcome}"));
            if !detail.is_empty() {
                text.push_str(&format!(" ({detail})"));
            }
            text.push('\n');
        }
        text.push_str(&format!("Correction : {}\n", self.fix));
        text
    }
}
fn cut(text: &str, max: usize) -> &str {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn issue_url(environment: &str, diagnosis: Option<&Diagnosis>) -> String {
    let title = diagnosis.map_or_else(
        || "[Hardware] Problème avec mon deck".into(),
        Diagnosis::title,
    );
    // Le constat passe avant l'environnement, complet dans le fichier joint.
    let mut fields = vec![("title", anonymize(cut(&title, 200)))];
    if let Some(diagnosis) = diagnosis {
        fields.push(("deck-model", anonymize(cut(&diagnosis.chosen, 120))));
        fields.push(("problem", anonymize(cut(&diagnosis.summary(), 1800))));
    }
    let mut end = environment.len().min(5900);
    while !environment.is_char_boundary(end) {
        end -= 1;
    }
    loop {
        let encoded = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(&fields)
            .append_pair("environment", &environment[..end])
            .finish();
        let url = format!("{ISSUE}&{encoded}");
        if url.len() <= 6000 || end == 0 {
            return url;
        }
        end = environment[..end]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i);
    }
}

pub fn collect(
    config: &Path,
    status: &str,
    model: &str,
    connected: bool,
    logs: &VecDeque<String>,
    diagnosis: Option<&Diagnosis>,
) -> Report {
    let version = env!("CARGO_PKG_VERSION");
    let windows = windows_build();
    let mut hid = Vec::new();
    let mut inventory_error = None;
    match HidApi::new() {
        Ok(api) => {
            for info in api.device_list() {
                hid.push(format!("{:04X}:{:04X} · {} · fabricant : {} · usage_page={:04X} usage={:04X} interface={}",
                info.vendor_id(), info.product_id(), info.product_string().unwrap_or("inconnu"),
                info.manufacturer_string().unwrap_or("inconnu"), info.usage_page(), info.usage(), info.interface_number()));
            }
        }
        Err(e) => inventory_error = Some(format!("Inventaire HID indisponible : {e}")),
    }
    let summary = format!(
        "NovyDeck {version} · Windows build {windows} · {}",
        hid.join(" ; ")
    );
    let peripheral = crate::devices::report::latest(config)
        .ok()
        .flatten()
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_else(|| "Journal périphérique indisponible".into());
    let guided = diagnosis.map_or_else(String::new, |d| {
        format!(
            "Diagnostic guidé\n{}\n{}\nAppareil :\n{}\n\nRapports reçus pendant le test :\n{}\n",
            d.summary(),
            d.test,
            d.identity.join("\n"),
            d.trace
        )
    });
    let text = format!("Rapport matériel NovyDeck\n\n{guided}Version : {version}\nWindows : build {windows}\nArchitecture : {}\nPériphérique connu de NovyDeck : {model}\nConnecté : {}\nÉtat : {status}\nLogiciels de fabricant ouverts : {}\n\nInventaire HID (aucun numéro de série) :\n{}\n\nJournal de l'application (300 lignes maximum) :\n{}\n\nJournal périphérique :\n{}\n",
        std::env::consts::ARCH, if connected { "oui" } else { "non" },
        Some(crate::deck::vendor_names().join(", ")).filter(|names| !names.is_empty()).unwrap_or_else(|| "aucun".into()),
        inventory_error.unwrap_or_else(|| hid.join("\n")),
        logs.iter().rev().take(300).collect::<Vec<_>>().into_iter().rev().map(String::as_str).collect::<Vec<_>>().join("\n"), peripheral);
    let text = anonymize(&text);
    let environment = anonymize(&summary);
    let issue_url = issue_url(&environment, diagnosis);
    let payload = diagnosis.map_or(serde_json::Value::Null, |diagnosis| {
        payload(diagnosis, &windows, &text)
    });
    Report {
        text,
        issue_url,
        payload,
    }
}

fn timestamp(secs: u64) -> String {
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

pub fn save(config: &Path, report: &Report) -> io::Result<PathBuf> {
    let dir = config.with_file_name("reports");
    fs::create_dir_all(&dir)?;
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let stamp = timestamp(secs);
    for n in 0..100 {
        let suffix = if n == 0 {
            String::new()
        } else {
            format!("-{n}")
        };
        let path = dir.join(format!("novydeck-report-{stamp}{suffix}.txt"));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                use std::io::Write;
                file.write_all(report.text.as_bytes())?;
                return Ok(path);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Trop de rapports pour cette seconde",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Joint le vrai relais avec un rapport vide, qu'il refuse sans créer de demande.
    #[test]
    #[ignore = "demande Internet"]
    fn the_relay_answers_and_refuses_an_empty_report() {
        let (status, body) = crate::https_get::post_json(RELAY, "{}").unwrap();
        assert_eq!(status, 400, "{}", String::from_utf8_lossy(&body));
    }
    #[test]
    fn issue_encoding_and_limit() {
        let url = issue_url(&"Écran + périphérique & modèle / ".repeat(1000), None);
        assert!(url.len() <= 6000);
        let parsed = url::Url::parse(&url).unwrap();
        assert_eq!(
            parsed.query_pairs().find(|(k, _)| k == "title").unwrap().1,
            "[Hardware] Problème avec mon deck"
        );
        assert!(parsed
            .query_pairs()
            .find(|(k, _)| k == "environment")
            .unwrap()
            .1
            .starts_with("Écran +"));
    }
    #[test]
    fn guided_diagnosis_fills_the_issue_within_the_limit() {
        let diagnosis = Diagnosis {
            chosen: "AJAZZ AKP03".into(),
            detected: "aucun".into(),
            usb: "0300:9999".into(),
            problem: "é&".repeat(4000),
            ..Diagnosis::default()
        };
        let url = issue_url(&"x ; ".repeat(3000), Some(&diagnosis));
        assert!(url.len() <= 8000, "{}", url.len());
        let short = Diagnosis {
            problem: "Rien ne s'affiche. moi@example.org".into(),
            findings: vec!["Touches sans réponse : 03".into()],
            solved: true,
            ..diagnosis
        };
        let url = issue_url(&"x ; ".repeat(3000), Some(&short));
        assert!(url.len() <= 6000);
        let parsed = url::Url::parse(&url).unwrap();
        let field = |name: &str| {
            parsed
                .query_pairs()
                .find(|(k, _)| k == name)
                .unwrap()
                .1
                .into_owned()
        };
        assert_eq!(field("deck-model"), "AJAZZ AKP03");
        assert!(field("title").contains("réglé par le diagnostic"));
        let problem = field("problem");
        assert!(problem.contains("0300:9999") && problem.contains("sans réponse : 03"));
        assert!(!problem.contains("example.org"));
    }
    #[test]
    fn paths_email_and_serial_are_anonymized() {
        let text = "C:\\Users\\Alice\\test C:/Users/bob/Documents alice@example.org série=****1234 | serial=SECRET;";
        let safe = anonymize_with(text, &[]);
        assert!(!safe.contains("Alice") && !safe.contains("bob") && !safe.contains("example.org"));
        assert!(!safe.contains("1234") && !safe.contains("SECRET"));
        assert!(safe.contains("%USERPROFILE%") && safe.contains("<EMAIL>"));
    }
    #[test]
    fn the_relay_receives_anonymous_fields_and_only_github_is_trusted() {
        let diagnosis = Diagnosis {
            chosen: "AJAZZ AKP03".into(),
            problem: "écris à moi@example.org, C:\\Users\\Alice\\x".into(),
            contact: "Alex".into(),
            checks: vec![("Couleurs".into(), "réparé".into(), "bob@example.org".into())],
            ..Diagnosis::default()
        };
        let sent = payload(&diagnosis, "26100", &"é".repeat(MAX_PAYLOAD));
        let text = sent.to_string();
        assert!(!text.contains("example.org") && !text.contains("Alice"));
        assert_eq!(sent["deck"], "AJAZZ AKP03");
        assert_eq!(sent["checks"][0][1], "réparé");
        assert!(sent["report"].as_str().unwrap().len() <= MAX_PAYLOAD);
        let url = "https://github.com/HatiFlash/NovyDeck/issues/12";
        let body = |url: &str| serde_json::json!({ "url": url }).to_string().into_bytes();
        assert_eq!(reply(201, &body(url)).unwrap(), url);
        assert!(reply(201, &body("https://example.org/issues/12")).is_err());
        assert!(reply(429, b"")
            .unwrap_err()
            .to_string()
            .contains("plus tard"));
        assert!(reply(500, &body(url)).is_err() && reply(200, b"<html>").is_err());
    }
    #[test]
    fn report_filename_is_utc_and_stable() {
        assert_eq!(timestamp(0), "19700101-000000");
    }
}
