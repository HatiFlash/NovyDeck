//! Diagnostic complet : un deck simulé, avec ses défauts, parcouru comme le ferait un utilisateur.
use super::*;
use crate::devices::checkup::{Check, Outcome, Pattern, Speed, SCREENS};
use crate::devices::{HidInfo, InputEvent};
use crate::ui::diagnostic_ui::Step as At;

const SIZE: Vec2 = vec2(1280.0, 800.0);
fn deck(id: &str) -> &'static crate::devices::DeviceModel {
    crate::devices::MODELS.iter().find(|m| m.id == id).unwrap()
}
fn send(h: &mut Harness, event: Event) {
    h.app.hold_events.send(event).unwrap();
    h.app.events();
}
/// NovyDeck avec un deck ouvert par le pilote `id`, test en cours.
fn running(id: &str) -> (Harness, mpsc::Receiver<Command>) {
    let mut h = Harness::new();
    let (tx, commands) = mpsc::channel();
    h.app.device = tx;
    let model = deck(id);
    h.app.open_diagnostic();
    h.app.refresh_diagnostic_devices(vec![HidInfo {
        vid: model.vid,
        pid: model.pid,
        usage_page: 0xffa0,
        usage: 1,
        interface: 0,
        product: Some("HOTSPOTEKUSB HID DEMO".into()),
        manufacturer: None,
        path: String::new(),
    }]);
    open(&mut h, model);
    h.warm(SIZE);
    // Le test se lance en arrivant sur les écrans, sans autre bouton.
    click(&mut h, "Continuer");
    assert_eq!(h.app.diagnostic.step, At::Screens);
    assert!(h.app.hardware_test.as_ref().unwrap().active);
    send(
        &mut h,
        Event::HardwareTestIdentity(vec![format!("Pilote : {}", model.name)]),
    );
    send(
        &mut h,
        Event::HardwareTestSpeed(Speed {
            images: 60,
            ms: 2500,
            slowest: 48,
        }),
    );
    (h, commands)
}
fn open(h: &mut Harness, model: &crate::devices::DeviceModel) {
    send(h, Event::DeviceUsb(model.vid, model.pid));
    send(
        h,
        Event::DeviceModel {
            name: model.name.into(),
            keys: model.keys,
            rows: model.rows,
            cols: model.cols,
            experimental: true,
        },
    );
    send(h, Event::Device(true, format!("{} connecté", model.name)));
}
fn click(h: &mut Harness, label: &str) {
    let out = settle(h, SIZE);
    let at = text_position(&out.shapes, label).unwrap_or_else(|| panic!("« {label} » absent"))
        + vec2(4.0, 6.0);
    h.frame(SIZE, vec![Input::PointerMoved(at)]);
    h.frame(SIZE, vec![button(at, true)]);
    h.frame(SIZE, vec![button(at, false)]);
    h.warm(SIZE);
}
fn shot(h: &mut Harness, name: &str) {
    let out = settle(h, SIZE);
    if let Some(dir) = std::env::var_os("NOVYDECK_UI_OUTPUT").map(PathBuf::from) {
        std::fs::create_dir_all(&dir).unwrap();
        h.png(SIZE, out, &dir.join(format!("controle-{name}.png")));
    }
}
fn patterns(commands: &mpsc::Receiver<Command>) -> Vec<Pattern> {
    commands
        .try_iter()
        .filter_map(|c| match c {
            Command::TestPattern(pattern) => Some(pattern),
            _ => None,
        })
        .collect()
}
fn outcome(h: &Harness, check: Check) -> Option<Outcome> {
    h.app.diagnostic.checkup.get(check)
}

/// Un deck qui a tous les défauts d'affichage est réparé question après question.
#[test]
fn every_screen_fault_is_repaired_from_the_answers() {
    let (mut h, commands) = running("akp153");
    shot(&mut h, "sens");
    click(&mut h, "Tournés d’un quart de tour à droite");
    assert_eq!(h.app.deck_fix().turned, 90);
    // La question revient tant que l'image n'est pas droite.
    click(&mut h, "À l’endroit");
    assert_eq!(outcome(&h, Check::Direction), Some(Outcome::Fixed));

    shot(&mut h, "taille");
    click(&mut h, "Il est coupé");
    click(&mut h, "+ 5");
    shot(&mut h, "taille-reglage");
    let size = deck("akp153").image.width;
    assert_eq!(h.app.deck_fix().size, size + 5);
    click(&mut h, "C’est bon maintenant");
    assert_eq!(outcome(&h, Check::Size), Some(Outcome::Fixed));

    shot(&mut h, "couleurs");
    click(&mut h, "Le rouge et le bleu sont échangés");
    assert!(h.app.deck_fix().swap_red_blue);
    click(&mut h, "Oui, les mêmes");
    assert_eq!(outcome(&h, Check::Colours), Some(Outcome::Fixed));

    shot(&mut h, "place");
    click(&mut h, "Oui, au même endroit");
    shot(&mut h, "ecrans-annexes");
    click(&mut h, "Il y a du noir entre les images");
    shot(&mut h, "ecrans-annexes-reglage");
    assert_eq!(h.app.deck_fix().side, crate::devices::fix::SIDE_FULL);
    click(&mut h, "C’est bon maintenant");
    assert_eq!(outcome(&h, Check::Sides), Some(Outcome::Fixed));
    click(&mut h, "Non, rien n’a changé");
    assert_eq!(outcome(&h, Check::Brightness), Some(Outcome::Problem));

    shot(&mut h, "fluidite");
    click(&mut h, "Des images sont mélangées ou cassées");
    assert_eq!(h.app.deck_fix().pause, 5);
    click(&mut h, "Fluide");
    assert_eq!(outcome(&h, Check::Motion), Some(Outcome::Fixed));
    assert_eq!(h.app.diagnostic.checkup.next(&SCREENS), None);
    let shown = patterns(&commands);
    for wanted in [Pattern::Frame, Pattern::Colours, Pattern::Motion] {
        assert!(shown.contains(&wanted), "{wanted:?} jamais affichée");
    }
    // Tout arrive dans le rapport, avec de quoi reprendre la correction.
    let diagnosis = h.app.diagnosis();
    assert!(diagnosis
        .checks
        .iter()
        .any(|(name, outcome, _)| name == "Couleurs" && outcome == "réparé"));
    assert!(diagnosis.fix.contains("swap_red_blue"));
    assert!(diagnosis
        .identity
        .iter()
        .any(|line| line.contains("24 images/s")));
}

/// Images mélangées : après les touches, le deck s'allume écran par écran.
#[test]
fn mixed_up_images_are_put_back_by_touching_the_lit_key() {
    let (mut h, commands) = running("fifine_d6");
    for check in [Check::Direction, Check::Size, Check::Colours] {
        h.app.diagnostic.checkup.set(check, Outcome::Ok, "");
    }
    click(&mut h, "Non, ils sont mélangés");
    h.app.diagnostic.step = At::Keys;
    h.warm(SIZE);
    shot(&mut h, "touches");
    for index in 0..15 {
        assert!(!h.app.needs_lighting());
        send(&mut h, Event::HardwareTestPress("01".into(), index));
    }
    assert_eq!(outcome(&h, Check::Keys), Some(Outcome::Ok));
    assert!(h.app.needs_lighting());
    h.warm(SIZE);
    shot(&mut h, "allumee");
    assert!(patterns(&commands).contains(&Pattern::Lit(0)));
    // Le deck échange les images 0 et 14.
    for lit in 0..15 {
        let place = [14, lit, 0][usize::from(lit != 0) + usize::from(lit == 14)];
        send(&mut h, Event::HardwareTestPress("01".into(), place));
    }
    assert_eq!(h.app.deck_fix().screens, [(0, 14), (14, 0)]);
    assert_eq!(outcome(&h, Check::Placement), Some(Outcome::Fixed));
    assert_eq!(patterns(&commands).last(), Some(&Pattern::Numbers));
    assert!(!h.app.needs_lighting());
}

/// Un appui avant l'étape des touches ne compte pas comme une réponse.
#[test]
fn stray_presses_do_not_advance_the_key_test() {
    let (mut h, _commands) = running("fifine_d6");
    send(&mut h, Event::HardwareTestPress("01".into(), 7));
    let test = h.app.hardware_test.as_ref().unwrap();
    assert_eq!((test.next, test.mismatches.len()), (0, 0));
}

#[test]
fn gestures_are_measured_and_long_press_is_unlocked() {
    let (mut h, _commands) = running("akp153");
    assert!(!h.app.can_hold(0), "relâchements jamais annoncés d'origine");
    h.app.diagnostic.step = At::Gestures;
    h.warm(SIZE);
    shot(&mut h, "appui-long");
    let tap = |index| vec![InputEvent(index, true), InputEvent(index, false)];
    // Le deck envoie en réalité un second rapport au relâchement.
    h.app.diagnostic.checkup.receive(1000, vec![65, 1], tap(4));
    h.app.diagnostic.checkup.receive(3100, vec![65], tap(4));
    h.app.judge_gesture(Check::Hold, 3100);
    assert_eq!(outcome(&h, Check::Hold), Some(Outcome::Fixed));
    assert!(h.app.deck_fix().releases && h.app.can_hold(0));

    // Trois appuis sur cinq : NovyDeck demande avant de conclure.
    h.warm(SIZE);
    let now = h.app.started.elapsed().as_millis() as u64;
    for n in 0..3 {
        let events = vec![InputEvent(1, true)];
        h.app
            .diagnostic
            .checkup
            .receive(now + n * 120, vec![1], events);
    }
    h.app.judge_gesture(Check::Fast, now + 5000);
    assert_eq!(outcome(&h, Check::Fast), None);
    shot(&mut h, "doute");
    click(&mut h, "Oui, c’est ce que j’ai fait");
    assert_eq!(outcome(&h, Check::Fast), Some(Outcome::Problem));
    assert!(h
        .app
        .diagnostic
        .checkup
        .detail(Check::Fast)
        .contains("3 appuis reçus sur 5"));

    h.warm(SIZE);
    for index in [2, 3] {
        let events = vec![InputEvent(index, true)];
        h.app
            .diagnostic
            .checkup
            .receive(now + 9000, vec![1], events);
    }
    h.app.judge_gesture(Check::Together, now + 9100);
    assert_eq!(outcome(&h, Check::Together), Some(Outcome::Ok));
    click(&mut h, "Le logo de la marque est revenu");
    assert_eq!(outcome(&h, Check::Stays), Some(Outcome::Problem));

    // Débranchement : le test s'arrête, le deck part, revient, et l'utilisateur confirme.
    shot(&mut h, "debranchement");
    click(&mut h, "Je suis prêt");
    assert!(!h.app.hardware_test.as_ref().unwrap().active);
    send(&mut h, Event::Device(false, "Connexion interrompue".into()));
    shot(&mut h, "rebranche");
    open(&mut h, deck("akp153"));
    click(&mut h, "Oui");
    assert_eq!(outcome(&h, Check::Replug), Some(Outcome::Ok));
    assert_eq!(h.app.diagnostic.step, At::Gestures);
    let left: Vec<_> = h
        .app
        .missing()
        .into_iter()
        .filter(|c| !SCREENS.contains(c))
        .collect();
    assert_eq!(left, [Check::Keys]);
}

/// Deck inconnu : les pilotes sont essayés jusqu'à voir une image.
#[test]
fn an_unknown_deck_tries_drivers_until_one_shows_something() {
    let mut h = Harness::new();
    let (tx, commands) = mpsc::channel();
    h.app.device = tx;
    h.app.open_diagnostic();
    h.app.refresh_diagnostic_devices(vec![HidInfo {
        vid: 0x0300,
        pid: 0x9999,
        usage_page: 0xffa0,
        usage: 1,
        interface: 0,
        product: None,
        manufacturer: None,
        path: String::new(),
    }]);
    shot(&mut h, "modele");
    click(&mut h, "Trouver mon modèle tout seul");
    h.app.start_finder(15);
    let list = h.app.diagnostic.finder.as_ref().unwrap().list.clone();
    assert!(list.len() > 1 && list.iter().all(|m| m.keys == 15));
    assert_eq!(h.app.preferences.deck_fixes[0].model, list[0].id);
    // Le premier pilote s'ouvre : le test se lance tout seul.
    open(&mut h, list[0]);
    h.app.device_usb = Some((0x0300, 0x9999));
    commands.try_iter().for_each(drop);
    shot(&mut h, "recherche");
    assert!(commands.try_iter().any(|c| matches!(c, Command::TestStart)));
    click(&mut h, "Non, essayer le suivant");
    assert_eq!(h.app.preferences.deck_fixes[0].model, list[1].id);
    open(&mut h, list[1]);
    h.app.device_usb = Some((0x0300, 0x9999));
    click(&mut h, "Oui, même de travers");
    assert!(h.app.diagnostic.finder.is_none());
    assert_eq!(h.app.diagnostic.step, At::Screens);
    assert_eq!(h.app.diagnostic.model, list[1].id);
    let findings = h.app.diagnosis().findings.join("\n");
    assert!(findings.contains(&format!("{} — rien de lisible", list[0].name)));
    assert!(findings.contains(&format!("{} — images visibles", list[1].name)));
}

/// Envoi en un clic avec le relais, repli sur GitHub sans lui ou en cas d'échec.
#[test]
fn the_report_is_sent_in_one_click_or_falls_back_to_github() {
    let (mut h, _commands) = running("akp153e_rev2");
    for check in SCREENS {
        h.app.diagnostic.checkup.set(check, Outcome::Ok, "");
    }
    let hold = "relâchement annoncé trop tôt";
    h.app
        .diagnostic
        .checkup
        .set(Check::Hold, Outcome::Limit, hold);
    h.app
        .diagnostic
        .checkup
        .set(Check::Colours, Outcome::Fixed, "");
    h.app
        .diagnostic
        .checkup
        .set(Check::Fast, Outcome::Problem, "");
    h.app.diagnostic.step = At::Summary;
    h.app.report_relay = String::new();
    let texts = |h: &mut Harness, label: &str| {
        let out = settle(h, SIZE);
        text_position(&out.shapes, label).is_some()
    };
    // Rien n'est oublié en silence : les contrôles manquants passent avant l'envoi.
    shot(&mut h, "bilan-incomplet");
    assert!(!texts(&mut h, "Envoyer le rapport"));
    click(&mut h, "Faire les contrôles manquants");
    assert_eq!(h.app.diagnostic.step, At::Keys);
    click(&mut h, "Passer cette étape");
    assert_eq!(outcome(&h, Check::Keys), Some(Outcome::Skipped));
    assert_eq!(h.app.diagnostic.step, At::Gestures);
    h.app.diagnostic.step = At::Summary;
    click(&mut h, "Envoyer sans eux");
    assert!(h.app.missing().is_empty());
    assert!(texts(&mut h, "Préparer la demande GitHub"));
    assert!(!texts(&mut h, "Envoyer le rapport"));
    // Adresse refusée avant toute connexion : aucun envoi réel depuis un test.
    h.app.report_relay = "http://invalide".into();
    shot(&mut h, "bilan");
    assert!(!texts(&mut h, "Préparer la demande GitHub"));
    click(&mut h, "Envoyer le rapport");
    for _ in 0..200 {
        if h.app.diagnostic.sent.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        h.warm(SIZE);
    }
    assert!(matches!(h.app.diagnostic.sent, Some(Err(_))));
    assert!(texts(&mut h, "Préparer la demande GitHub"));
    h.app.diagnostic.sent = Some(Ok("https://github.com/HatiFlash/NovyDeck/issues/1".into()));
    shot(&mut h, "envoye");
    assert!(texts(&mut h, "Suivre la demande sur GitHub"));
    assert!(!texts(&mut h, "Envoyer le rapport"));
}

/// Un deck à molettes : la jauge suit, le sens se corrige, et l'étape ne se saute pas en silence.
#[test]
fn knobs_are_counted_live_and_a_reversed_one_is_repaired() {
    let (mut h, commands) = running("akp03");
    click(&mut h, "Passer cette étape");
    assert_eq!(outcome(&h, Check::Motion), Some(Outcome::Skipped));
    h.app.diagnostic.step = At::Gestures;
    h.warm(SIZE);
    let knobs = crate::devices::checkup::knobs(deck("akp03"));
    let mut turn = |h: &mut Harness, right: bool| {
        for &(_, left_key, right_key) in &knobs {
            let index = if right { right_key } else { left_key };
            let now = h.app.started.elapsed().as_millis() as u64;
            let tap = vec![InputEvent(index, true), InputEvent(index, false)];
            h.app.diagnostic.checkup.receive(now, vec![1], tap);
        }
        std::thread::sleep(Duration::from_millis(45));
        h.warm(SIZE);
    };
    turn(&mut h, true);
    turn(&mut h, true);
    turn(&mut h, false);
    shot(&mut h, "molettes");
    assert!(patterns(&commands).contains(&Pattern::Level(55)));
    click(&mut h, "Le sens est inversé");
    let fix = h.app.deck_fix();
    for &(_, left, right) in &knobs {
        assert!(fix.inputs.contains(&(left, right)) && fix.inputs.contains(&(right, left)));
    }
    turn(&mut h, false);
    turn(&mut h, true);
    click(&mut h, "Oui, tout suit bien");
    assert_eq!(outcome(&h, Check::Knobs), Some(Outcome::Fixed));
}

/// Un test plus long que le délai de veille ne laisse pas le deck s'éteindre.
#[test]
fn the_deck_never_falls_asleep_during_its_test() {
    let (mut h, commands) = running("fifine_d6");
    h.app.wanted = true;
    h.app.config.sleep_after_min = 1;
    h.app.sleep.last = Instant::now() - Duration::from_secs(300);
    commands.try_iter().for_each(drop);
    h.app.housekeeping();
    assert!(!h.app.sleep.sleeping);
    assert!(!commands
        .try_iter()
        .any(|c| matches!(c, Command::Brightness(_))));
}

/// Une touche de plugin remplacée puis vidée ne laisse pas son image derrière elle.
#[test]
fn a_cleared_key_never_shows_the_plugin_it_replaced() {
    let ctx = egui::Context::default();
    let mut cache = super::super::key_preview::Cache::default();
    let light = Key {
        plugin: Some(crate::model::PluginBinding {
            plugin: "com.novydeck.homeassistant".into(),
            action: "com.novydeck.homeassistant.brightness".into(),
            settings: serde_json::json!({"entity": "light.bureau", "direction": "down"}),
            state: 0,
        }),
        ..Key::default()
    };
    let sound = Key {
        label: "Son".into(),
        ..Key::default()
    };
    let _ = ctx.run(Default::default(), |ctx| {
        let mut show = |key: &Key| cache.texture(ctx, 5, key, 126, None).unwrap().id();
        let plugin = show(&light);
        show(&sound);
        let empty = show(&Key::default());
        assert_ne!(empty, plugin, "l'image du plugin est revenue");
        show(&sound);
        assert_eq!(show(&Key::default()), empty);
        assert_eq!(show(&light), plugin);
    });
}
/// L'animation jouée sur le deck passe aussi dans la fenêtre, puis l'aperçu revient.
#[test]
fn deck_animations_play_in_the_window() {
    let mut h = Harness::new();
    let (tx, commands) = mpsc::channel();
    h.app.device = tx;
    open(&mut h, deck("fifine_d6"));
    h.app.gate.connected = true;
    h.app.gate.enabled = true;
    h.app.wanted = true;
    h.app.applied = h.app.config.clone();
    h.app.applied.d6_animations = true;
    h.app.pending = None;
    h.app.gate.dirty = false;
    h.app.boot_active = false;
    h.warm(SIZE);
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode(
            &[250, 0, 0].repeat(126 * 126),
            126,
            126,
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    commands.try_iter().for_each(drop);
    let key = h.app.face_id(2);
    send(
        &mut h,
        Event::AnimFrame {
            key,
            jpeg,
            effect: Some(crate::key_anim::Effect::StateFade),
        },
    );
    assert!(commands
        .try_iter()
        .any(|c| matches!(c, Command::KeyImage(2, _))));
    let face = |h: &mut Harness| {
        let key = h.app.config.keys()[2].clone();
        let ctx = h.ctx.clone();
        h.app
            .key_previews
            .texture(&ctx, 2, &key, 126, None)
            .unwrap()
    };
    let live = face(&mut h);
    assert!(live.name().starts_with("lcd-live"), "{}", live.name());
    std::thread::sleep(Duration::from_millis(1600));
    assert!(!face(&mut h).name().starts_with("lcd-live"));
}

/// Les animations avancent dans la boucle de fond : une fenêtre au repos, sans souris ni clavier,
/// doit être réveillée à chaque image.
#[test]
fn background_faces_wake_an_idle_window() {
    let mut h = Harness::new();
    h.app.device = mpsc::channel().0;
    open(&mut h, deck("fifine_d6"));
    h.app.gate.connected = true;
    h.app.gate.enabled = true;
    h.app.wanted = true;
    h.app.applied = h.app.config.clone();
    h.app.applied.d6_animations = true;
    h.app.pending = None;
    h.app.gate.dirty = false;
    h.app.boot_active = false;
    h.warm(SIZE);
    let (tx, events) = mpsc::channel();
    h.app.events = events;
    let key = h.app.face_id(2);
    let generation = h.app.state_generation;
    for (name, event) in [
        (
            "animation",
            Event::AnimFrame {
                key,
                jpeg: vec![1],
                effect: Some(crate::key_anim::Effect::StateFade),
            },
        ),
        ("état", Event::StateDisplay(generation, 2, true)),
        ("widget", Event::Widgets),
    ] {
        // Une fenêtre au repos : rien n'est demandé avant l'événement.
        h.app.window = egui::Context::default();
        for _ in 0..3 {
            let _ = h.app.window.run(Default::default(), |_| {});
        }
        assert!(!h.app.window.has_requested_repaint());
        tx.send(event).unwrap();
        h.app.events();
        assert!(h.app.window.has_requested_repaint(), "{name}");
    }
}
/// Délai avant la première image de chaque animation du catalogue (à la demande).
#[test]
#[ignore]
fn first_frame_delay_of_catalog_clips() {
    let root = crate::assets::animated::installed_root().unwrap();
    let font = crate::key_render::font().unwrap();
    let mut times = Vec::new();
    let mut folders = vec![root];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "gif") {
                let key = Key {
                    image: path.to_string_lossy().into_owned(),
                    ..Key::default()
                };
                let start = Instant::now();
                let frames = crate::key_render::animated(&key, 126, &font).unwrap().len();
                times.push((start.elapsed().as_millis(), frames, path));
            }
        }
    }
    times.sort();
    for at in [50, 90, 95, 99] {
        println!("p{at} : {:?}", times[times.len() * at / 100]);
    }
    println!("{} clips, max {:?}", times.len(), times.last());
    println!(
        "au-delà de 150 ms : {}",
        times.iter().filter(|t| t.0 >= 150).count()
    );
}

/// Un écran d'affichage dit ce qu'il est, propose des widgets et les dessine.
#[test]
fn a_display_only_screen_offers_widgets() {
    let mut h = Harness::new();
    let (tx, commands) = mpsc::channel();
    h.app.device = tx;
    open(&mut h, deck("akp153"));
    h.app.selected = 16;
    h.app.wanted = true;
    h.warm(SIZE);
    shot(&mut h, "ecran-vide");
    click(&mut h, "Processeur");
    assert_eq!(crate::widgets::of(&h.app.config.keys()[16]), Some("cpu"));
    for (index, kind) in [(15, 47), (17, 50), (0, 48), (1, 51), (2, 52)] {
        let action = crate::catalog::library_action(kind, "Bureau");
        h.app.assign(DragItem::Action(action), index);
    }
    h.app.selected = 16;
    shot(&mut h, "widgets");
    assert!(h.app.shows_only(16) && !h.app.shows_only(3));
    // Une nouvelle valeur ne renvoie que les touches qui l'affichent.
    h.app.applied = h.app.config.clone();
    h.app.pending = None;
    h.app.gate.dirty = false;
    commands.try_iter().for_each(drop);
    send(&mut h, Event::Widgets);
    let mut sent: Vec<_> = commands
        .try_iter()
        .filter_map(|c| match c {
            Command::KeyImage(index, _) => Some(index),
            _ => None,
        })
        .collect();
    sent.sort_unstable();
    assert_eq!(sent, [0, 1, 2, 15, 16, 17]);
}
