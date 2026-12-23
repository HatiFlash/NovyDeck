//! Brancher une IA : détection, un clic, échec expliqué, débranchement.
use super::*;
use crate::mcp_connect::Client;
use crate::ui::ai_link_ui::{locations, next_step};

const SIZE: Vec2 = Vec2::new(1280.0, 850.0);

/// Le vrai connecteur, quand il est compilé à part (`NOVYDECK_MCP_EXE`).
fn real_connector() -> Option<std::ffi::OsString> {
    std::env::var_os("NOVYDECK_MCP_EXE")
}
/// PC factice : Claude Desktop du Microsoft Store et Codex installés, connecteur présent.
fn computer() -> Harness {
    let mut h = Harness::new();
    install_applications(&mut h);
    h
}
pub(super) fn install_applications(h: &mut Harness) {
    let root = h.app.path.with_file_name("pc");
    for dir in ["AppData/Local/Packages/Claude_abc", ".codex"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let exe = h.app.path.with_file_name("novydeck-mcp.exe");
    match real_connector() {
        Some(real) => drop(std::fs::copy(real, exe).unwrap()),
        None => std::fs::write(exe, "").unwrap(),
    }
    h.app.ai_links.fake = Some(root);
    let server = crate::mcp_server::Server::new(h.app.path.with_file_name("mcp-connection.json"));
    h.app.assistant = Some(server.unwrap());
}
fn wait_for_the_link(h: &mut Harness) {
    let start = Instant::now();
    while h.app.ai_links.job.is_some() {
        assert!(start.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(20));
        h.frame(SIZE, vec![]);
    }
}

#[test]
fn installed_applications_come_first_and_one_click_links_them() {
    let mut h = computer();
    assert_eq!(h.app.ai_ready_to_link(), Some(Client::Desktop));
    h.app.connect_window = true;
    let output = h.warm(SIZE);
    let at = |text: &str| text_position(&output.shapes, text).unwrap_or_else(|| panic!("{text}"));
    assert!(at("Claude Desktop").y < at("ChatGPT / Codex").y);
    assert!(
        at("ChatGPT / Codex").y < at("Claude Code").y,
        "absente : après"
    );
    assert!(!h.app.assistant.as_ref().unwrap().enabled());

    // Le premier bouton de la liste est celui de Claude Desktop.
    let brancher = at("Brancher");
    h.click(SIZE, brancher);
    assert!(h.app.ai_links.job.is_some());
    assert!(
        h.app.assistant.as_ref().unwrap().enabled(),
        "le même clic autorise l'accès"
    );
    wait_for_the_link(&mut h);
    let written = h.app.path.with_file_name("pc").join(
        "AppData/Local/Packages/Claude_abc/LocalCache/Roaming/Claude/claude_desktop_config.json",
    );
    assert!(std::fs::read_to_string(written)
        .unwrap()
        .contains("novydeck-mcp.exe"));
    if real_connector().is_some() {
        let outcome = &h.app.ai_links.outcome;
        assert!(
            matches!(outcome, Some((Client::Desktop, Ok(())))),
            "{outcome:?}"
        );
        let output = h.warm(SIZE);
        assert!(text_position(&output.shapes, "Claude Desktop est relié à NovyDeck").is_some());
        assert!(text_position(&output.shapes, "Prêt").is_some());
        return;
    }
    // Le faux connecteur ne répond pas : l'échec est dit, il n'est pas pris pour un succès.
    assert!(matches!(
        &h.app.ai_links.outcome,
        Some((Client::Desktop, Err(_)))
    ));
    let output = h.warm(SIZE);
    assert!(text_position(&output.shapes, "Liaison impossible avec Claude Desktop").is_some());
}

#[test]
fn a_linked_application_can_be_paused_and_unplugged() {
    let mut h = computer();
    let places = locations(&h.app.ai_links).unwrap();
    let exe = h.app.path.with_file_name("novydeck-mcp.exe");
    crate::mcp_connect::configure(Client::Codex, &places, &exe, false).unwrap();
    assert_eq!(h.app.ai_ready_to_link(), None, "déjà une IA branchée");
    h.app.connect_window = true;
    let output = h.warm(SIZE);
    assert!(text_position(&output.shapes, "Réactiver").is_some());
    h.app.set_connected_ai(true);
    let output = h.warm(SIZE);
    assert!(text_position(&output.shapes, "Prêt").is_some());
    let unplug = text_position(&output.shapes, "Débrancher").unwrap();
    h.click(SIZE, unplug);
    wait_for_the_link(&mut h);
    let config = std::fs::read_to_string(places.path(Client::Codex)).unwrap();
    assert!(!config.contains("novydeck"));
}

#[test]
fn a_successful_link_tells_what_to_do_next() {
    let mut h = computer();
    h.app.connect_window = true;
    for client in Client::ALL {
        h.app.ai_links.outcome = Some((client, Ok(())));
        h.app.ai_links.last_call = Some(Instant::now());
        let output = h.warm(SIZE);
        for text in [
            next_step(client),
            "Copier une première demande",
            "Dernière demande de ton IA : à l’instant",
        ] {
            assert!(text_position(&output.shapes, text).is_some(), "{text}");
        }
        if let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT") {
            if client == Client::Desktop {
                std::fs::create_dir_all(&dir).unwrap();
                h.png(SIZE, output, &PathBuf::from(dir).join("ia-branchee.png"));
            }
        }
    }
}

/// Dernier écran du premier lancement : l'IA déjà installée est proposée, sans rien imposer.
#[test]
fn the_first_run_offers_to_link_an_installed_ai() {
    let mut h = computer();
    h.app.open_welcome();
    for _ in 0..3 {
        let output = h.warm(SIZE);
        let next = text_position(&output.shapes, "Continuer").unwrap();
        h.click(SIZE, next);
    }
    let output = h.warm(SIZE);
    let link = text_position(&output.shapes, "Brancher mon IA").unwrap();
    if let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT") {
        std::fs::create_dir_all(&dir).unwrap();
        h.png(
            SIZE,
            output,
            &PathBuf::from(dir).join("ia-premier-lancement.png"),
        );
    }
    assert!(!h.app.assistant.as_ref().unwrap().enabled());
    h.click(SIZE, link);
    assert!(h.app.connect_window);
}
