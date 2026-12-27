use super::*;
use crate::plugin_requests::{News, Wish};
use requests_ui::Update;

const SIZE: Vec2 = Vec2::new(1600.0, 1000.0);
fn wish(number: u64, name: &str, votes: u64, state: &str) -> Wish {
    Wish {
        number,
        name: name.into(),
        votes,
        state: state.into(),
        about: "Voir le titre en cours et changer de morceau".into(),
        already: false,
    }
}
fn press(h: &mut Harness, text: &'static str) {
    let out = settle(h, SIZE);
    let at = text_position(&out.shapes, tr(text)).unwrap_or_else(|| panic!("absent : {text}"));
    h.click(SIZE, at);
}
fn shot(h: &Harness, out: egui::FullOutput, name: &str) {
    if let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT").map(PathBuf::from) {
        std::fs::create_dir_all(&dir).unwrap();
        h.png(SIZE, out, &dir.join(name));
    }
}
fn shown(out: &egui::FullOutput, text: &'static str) -> bool {
    text_position(&out.shapes, tr(text)).is_some()
}
/// Catalogue d'essai dont le premier plugin répond à la demande `number`.
fn catalogue(number: u64) -> Vec<crate::community_plugins::Entry> {
    let bytes = include_bytes!("../tests/fixtures/readme/registry.json");
    let mut value: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    value["plugins"][0]["requests"] = serde_json::json!([number]);
    crate::community_plugins::parse(&serde_json::to_vec(&value).unwrap()).unwrap()
}

#[test]
fn a_close_idea_is_offered_before_a_new_request() {
    let mut h = Harness::new();
    // Adresse refusée avant toute connexion : l'envoi échoue sans réseau.
    h.app.report_relay = "http://invalide/report".into();
    let ctx = h.ctx.clone();
    h.app.open_request(&ctx, " spotfy ");
    let _ = settle(&mut h, SIZE);
    h.app.requests.known = Some(vec![
        wish(7, "Spotify", 12, "open"),
        wish(8, "Imprimante 3D", 40, "open"),
        wish(6, "Spotify Web", 50, "done"),
    ]);
    let out = settle(&mut h, SIZE);
    assert!(shown(&out, "C’est la même idée ? Ajoute ta voix."));
    assert!(shown(&out, "Spotify") && !shown(&out, "Imprimante 3D"));
    assert!(!shown(&out, "Spotify Web"), "déjà sorti");
    shot(&h, out, "demande-formulaire.png");
    // Hors ligne : la saisie reste, avec l'erreur.
    press(&mut h, "Moi aussi");
    settle(&mut h, SIZE);
    assert_eq!(h.app.requests.form.as_ref().unwrap().name, "spotfy");
    assert!(h.app.preferences.plugin_requests.is_empty());
    let sent = Ok(vec![Some(wish(7, "Spotify", 13, "open"))]);
    h.app.requests.tx.send(Update::Form(true, sent)).unwrap();
    let out = settle(&mut h, SIZE);
    assert!(
        shown(&out, "Demande envoyée")
            && shown(
                &out,
                "Le créateur de NovyDeck essaiera de le proposer dans le magasin dès que possible."
            )
    );
    shot(&h, out, "demande-envoyee.png");
    let saved = crate::catalog::Preferences::load(&h.dir.path().join("preferences.json")).unwrap();
    assert_eq!(saved.plugin_requests.len(), 1);
    assert!(saved.plugin_requests[0].notify && !saved.plugin_requests[0].answered);
    press(&mut h, "Terminé");
    assert!(h.app.requests.form.is_none());
    // Une idée neuve : nom et description suffisent, et sa propre voix ne compte qu'une fois.
    h.app.open_request(&ctx, "Spotify");
    settle(&mut h, SIZE);
    h.app.requests.known = Some(vec![wish(7, "Spotify", 13, "open")]);
    let out = settle(&mut h, SIZE);
    assert!(shown(&out, "Déjà demandé par toi") && !shown(&out, "Moi aussi"));
    // Le même nom, écrit autrement, ne peut pas être renvoyé.
    let form = h.app.requests.form.as_mut().unwrap();
    (form.name, form.about) = ("Plugin SPOTIFY".into(), "Changer de morceau".into());
    press(&mut h, "Envoyer la demande");
    let out = settle(&mut h, SIZE);
    assert!(!shown(&out, "Envoi de la demande…") && h.app.requests.form.is_some());
    // Préférences effacées : le relais reconnaît quand même le PC.
    h.app.preferences.plugin_requests.clear();
    let sent = Wish {
        already: true,
        ..wish(7, "Spotify", 13, "open")
    };
    let sent = Ok(vec![Some(sent)]);
    h.app.requests.tx.send(Update::Form(true, sent)).unwrap();
    let out = settle(&mut h, SIZE);
    assert!(shown(
        &out,
        "Tu as déjà demandé ce plugin : ta voix est déjà comptée."
    ));
    assert_eq!(h.app.preferences.plugin_requests.len(), 1);
}

#[test]
fn an_import_offers_to_request_missing_plugins_then_announces_the_release() {
    super::super::plugin_market_ui::test_close();
    let mut h = Harness::new();
    let mut reports = sample_import();
    reports[0].plugins.retain(|need| need.name == "Discord");
    let mut clock = reports[0].plugins[0].clone();
    // « NovyDeck Clock » est au magasin : proposé à la place d'une demande.
    (clock.name, clock.plugin) = ("Clock".into(), "com.exemple.clock".into());
    reports[0].plugins.push(clock);
    {
        let store = super::super::plugin_store_ui::community_state();
        let mut store = store.lock().unwrap();
        *store = Default::default();
        (store.asked, store.entries) = (true, catalogue(1));
    }
    // Sans relais, rien n'est promis.
    h.app.show_import(Ok(reports.clone()));
    h.app.apply_import();
    let out = settle(&mut h, SIZE);
    assert!(!shown(&out, "Demander ces plugins"));
    h.app.report_relay = "http://invalide/report".into();
    let out = settle(&mut h, SIZE);
    assert!(shown(&out, "Pas encore d’équivalent dans NovyDeck"));
    // Le nom des actions part, jamais le titre des touches.
    assert!(shown(&out, "Discord — Action") && !shown(&out, "Clock — Action"));
    assert!(shown(&out, "Déjà dans le magasin"));
    shot(&h, out, "demande-import.png");
    press(&mut h, "Demander ces plugins");
    let ask = crate::plugin_requests::Ask {
        plugin: "com.elgato.discord".into(),
        ..Default::default()
    };
    let sent = Ok(vec![Some(wish(9, "Discord", 5, "open"))]);
    settle(&mut h, SIZE);
    h.app
        .requests
        .tx
        .send(Update::Import(vec![ask], sent))
        .unwrap();
    press(&mut h, "Me prévenir quand il sort");
    let out = settle(&mut h, SIZE);
    assert!(shown(&out, "NovyDeck te préviendra à sa sortie."));
    assert!(!shown(&out, "Demander ces plugins"));
    shot(&h, out, "demande-import-envoyee.png");
    press(&mut h, "Voir mes touches");

    let news = |number| {
        Update::News(News {
            entries: catalogue(number),
            refused: vec![],
        })
    };
    h.app.requests.tx.send(news(1)).unwrap();
    let out = settle(&mut h, SIZE);
    assert!(!shown(&out, "Le plugin demandé est sorti"), "autre demande");
    h.app.requests.tx.send(news(9)).unwrap();
    let out = settle(&mut h, SIZE);
    assert!(shown(&out, "Le plugin demandé est sorti"));
    shot(&h, out, "demande-sortie.png");
    press(&mut h, "Voir dans le magasin");
    assert!(super::super::plugin_market_ui::is_open());
    let out = settle(&mut h, SIZE);
    shot(&h, out, "demande-fiche.png");
    // Annoncé une seule fois, et retenu après un redémarrage.
    super::super::plugin_market_ui::test_close();
    h.app.requests.tx.send(news(9)).unwrap();
    let out = settle(&mut h, SIZE);
    assert!(!shown(&out, "Le plugin demandé est sorti"));
    let saved = crate::catalog::Preferences::load(&h.dir.path().join("preferences.json")).unwrap();
    assert!(saved.plugin_requests[0].answered && !saved.plugin_requests[0].refused);
    *super::super::plugin_store_ui::community_state()
        .lock()
        .unwrap() = Default::default();
}

#[test]
fn a_refused_plugin_is_told_once() {
    let mut h = Harness::new();
    h.app
        .preferences
        .plugin_requests
        .push(crate::plugin_requests::Followed {
            number: 4,
            name: "Coffre".into(),
            notify: true,
            ..Default::default()
        });
    let news = Update::News(News {
        entries: vec![],
        refused: vec![4],
    });
    h.app.requests.tx.send(news).unwrap();
    let out = settle(&mut h, SIZE);
    assert!(shown(&out, "Un plugin demandé ne sera pas fait"));
    press(&mut h, "Plus tard");
    let out = settle(&mut h, SIZE);
    assert!(!shown(&out, "Un plugin demandé ne sera pas fait"));
    assert!(h.app.preferences.plugin_requests[0].refused);
}
