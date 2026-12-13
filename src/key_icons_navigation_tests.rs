use super::*;
use crate::model::Step;
use image::AnimationDecoder;

fn key(step: Step) -> Key {
    Key {
        steps: vec![step],
        ..Key::default()
    }
}

#[test]
fn navigation_faces_are_catalogued_and_decode_to_rest() {
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../res/animated-icons/catalog.json")).unwrap();
    let system = catalog["lots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|lot| lot["id"] == "system")
        .unwrap();
    for (step, expected) in [
        (Step::PagePrevious, "system/page-previous"),
        (Step::PageNext, "system/page-next"),
        (Step::Back, "system/folder-back"),
    ] {
        let k = key(step);
        let icon = animated_default(&k).expect(expected);
        assert_eq!(icon.icon, expected);
        assert_eq!(icon.rest(false), "rest-repos.png");
        assert_eq!(icon.transition(false, true), Some("navigate.gif"));
        assert_eq!(icon.transition(false, false), None);
        let (lot, id) = expected.split_once('/').unwrap();
        assert_eq!(lot, "system");
        let entry = system["icons"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == id)
            .expect(expected);
        assert_eq!(
            entry["states"][0]["file"],
            format!("{expected}/rest-repos.png")
        );
        assert_eq!(
            entry["animations"][0]["file"],
            format!("{expected}/navigate.gif")
        );
        assert_eq!(entry["animations"][0]["frames"], 17);
        let rest = image::open(icon.path(icon.rest(false)).unwrap())
            .unwrap()
            .to_rgba8();
        let gif = std::fs::File::open(icon.path(icon.press(false)).unwrap()).unwrap();
        let frames = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(gif))
            .unwrap()
            .into_frames()
            .collect_frames()
            .unwrap();
        assert_eq!(frames.len(), 17);
        assert_eq!(rest.dimensions(), (85, 85));
        assert_eq!(frames.last().unwrap().buffer(), &rest);
        assert!(frames.iter().any(|frame| frame.buffer() != &rest));
    }
}

#[test]
fn navigation_custom_faces_take_priority() {
    for step in [Step::PagePrevious, Step::PageNext, Step::Back] {
        let mut k = key(step);
        assert!(animated_default(&k).is_some());
        k.image = "custom.png".into();
        assert!(animated_default(&k).is_none());
        k.image.clear();
        k.display_kind = Some(7);
        assert!(animated_default(&k).is_none());
    }
}
