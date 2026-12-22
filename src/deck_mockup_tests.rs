use super::*;
use crate::devices::MODELS;

/// Every configurable input of every known deck can be seen and clicked on its mockup.
#[test]
fn every_input_of_every_deck_has_its_own_place() {
    for model in MODELS {
        let mockup = of(model);
        assert_eq!(mockup.slots.len(), model.inputs(), "{}", model.id);
        let frame = Rect::from_min_size(Pos2::ZERO, mockup.size);
        for (index, slot) in mockup.slots.iter().enumerate() {
            assert!(
                frame.contains_rect(slot.rect),
                "{} : {} sort du boîtier ({:?} hors de {:?})",
                model.id,
                model.badge(index),
                slot.rect,
                mockup.size
            );
            assert!(slot.rect.width() >= 24.0 && slot.rect.height() >= 24.0);
            assert_eq!(
                slot.kind.has_screen(),
                index < model.displays(),
                "{} : {}",
                model.id,
                model.badge(index)
            );
            for (other, b) in mockup.slots.iter().enumerate().skip(index + 1) {
                let shared = slot.rect.intersect(b.rect);
                assert!(
                    shared.width() <= 0.5 || shared.height() <= 0.5,
                    "{} : {} et {} se chevauchent",
                    model.id,
                    model.badge(index),
                    model.badge(other)
                );
            }
        }
    }
}
#[test]
fn a_mockup_keeps_its_proportions_inside_the_window() {
    for model in MODELS {
        let mockup = of(model);
        for area in [vec2(1200.0, 640.0), vec2(620.0, 260.0)] {
            let available = Rect::from_min_size(pos2(30.0, 50.0), area);
            let placed = Placed::fit(mockup.size, available);
            assert!(available.contains_rect(placed.rect), "{}", model.id);
            let last = placed.map(mockup.slots[mockup.slots.len() - 1].rect);
            assert!(placed.rect.expand(0.01).contains_rect(last), "{}", model.id);
        }
    }
}
#[test]
fn an_unknown_grid_still_gets_a_simple_case() {
    let mockup = generic(4, 8);
    assert_eq!(mockup.slots.len(), 32);
    assert!(mockup.slots.iter().all(|slot| slot.kind == Kind::Key));
}
