//! Fenêtre d'installation : parcours complet et film, avec le vrai dessin.
use super::*;
use crate::setup_ui::{Order, Phase, Setup, SIZE};

struct Film {
    h: Harness,
    setup: Setup,
}
impl Film {
    fn new(order: Order) -> Self {
        let mut h = Harness::new();
        theme::install(&h.ctx);
        crate::i18n::set_language("fr");
        h.time = 1.0;
        let setup = Setup::new(order);
        Self { h, setup }
    }
    fn frame(&mut self, step: f64, events: Vec<Input>) -> egui::FullOutput {
        self.h.time += step;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
            time: Some(self.h.time),
            events,
            focused: true,
            ..Default::default()
        };
        let setup = &mut self.setup;
        let output = self.h.ctx.run(input, |ctx| setup.frame(ctx));
        self.h.keep_textures(&output);
        output
    }
    fn run(&mut self, seconds: f64) -> egui::FullOutput {
        for _ in 0..(seconds * 60.0) as usize {
            self.frame(1.0 / 60.0, vec![]);
        }
        self.frame(1.0 / 60.0, vec![])
    }
    fn click(&mut self, words: &str) {
        let out = self.run(0.1);
        let at = text_position(&out.shapes, words).unwrap_or_else(|| panic!("{words}"));
        self.frame(0.02, vec![Input::PointerMoved(at), button(at, true)]);
        self.frame(0.02, vec![button(at, false)]);
    }
}
fn order(update: bool) -> Order {
    Order {
        setup: "setup.exe".into(),
        dir: r"C:\Users\Toi\AppData\Local\Programs\NovyDeck".into(),
        update,
        answered: update,
    }
}
#[test]
fn installing_takes_one_click_and_ends_on_the_open_button() {
    let mut film = Film::new(order(false));
    let out = film.run(2.0);
    let question = "Compter mon installation et mon deck";
    assert!(text_position(&out.shapes, question).is_some());
    film.click("Installer");
    assert_eq!(film.setup.phase, Phase::Installing);
    film.setup.real = 0.6;
    let out = film.run(2.0);
    assert!(text_position(&out.shapes, "58").is_some());
    film.setup.finish();
    let out = film.run(2.0);
    assert_eq!(film.setup.phase, Phase::Done);
    assert!(text_position(&out.shapes, "Ouvrir NovyDeck").is_some());
    // Une mise à jour ne repose pas la question.
    let out = Film::new(order(true)).run(2.0);
    assert!(text_position(&out.shapes, "Mettre à jour").is_some());
    assert!(text_position(&out.shapes, question).is_none());
}
/// NovyDeck ouvert : le bouton annonce sa fermeture et reste utilisable.
#[test]
fn an_open_novydeck_does_not_block_the_update() {
    for (update, words) in [
        (true, "Fermer NovyDeck et mettre à jour"),
        (false, "Fermer NovyDeck et installer"),
    ] {
        let mut film = Film::new(order(update));
        film.setup.open = true;
        film.run(2.0);
        film.click(words);
        assert_eq!(film.setup.phase, Phase::Installing, "{words}");
    }
}
/// `NOVYDECK_FILM=<part>/<total>` : chaque lancement dessine une image sur `total`.
#[test]
fn installer_film() {
    let Ok(part) = std::env::var("NOVYDECK_FILM") else {
        return;
    };
    let (part, total) = part.split_once('/').unwrap();
    let (part, total): (usize, usize) = (part.parse().unwrap(), total.parse().unwrap());
    let dir = PathBuf::from(std::env::var_os("NOVYDECK_UI_OUTPUT").unwrap()).join("film");
    std::fs::create_dir_all(&dir).unwrap();
    let mut film = Film::new(order(false));
    let ppp: f32 = std::env::var("NOVYDECK_FILM_SCALE").map_or(1.0, |s| s.parse().unwrap());
    film.h.ctx.set_pixels_per_point(ppp);
    const FPS: f64 = 30.0;
    let start = film.h.time;
    let glide = |t: f64, from: egui::Pos2, to: egui::Pos2| {
        let t = t.clamp(0.0, 1.0) as f32;
        from + (to - from) * (t * t * (3.0 - 2.0 * t))
    };
    let (rest, over, go) = (pos2(900.0, 640.0), pos2(790.0, 250.0), pos2(150.0, 330.0));
    for index in 0..(12.5 * FPS) as usize {
        let at = index as f64 / FPS;
        let mouse = if at < 3.6 {
            glide((at - 2.0) / 0.9, rest, over)
        } else {
            glide((at - 3.6) / 0.9, over, go)
        };
        let mut events = vec![Input::PointerMoved(mouse)];
        if (at - 4.8).abs() < 0.5 / FPS {
            events.push(button(mouse, true));
        }
        if (at - 4.95).abs() < 0.5 / FPS {
            events.push(button(mouse, false));
        }
        if film.setup.phase == Phase::Installing {
            film.setup.real = ((at - 5.4) / 3.6).clamp(0.0, 1.0) as f32;
            if at > 9.2 {
                film.setup.finish();
            }
        }
        film.h.time = start + at - 1.0 / FPS;
        let out = film.frame(1.0 / FPS, events);
        if index % total == part {
            film.h.png(SIZE, out, &dir.join(format!("{index:04}.png")));
        }
    }
}
