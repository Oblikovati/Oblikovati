// SPDX-License-Identifier: GPL-2.0-only

use super::*;

#[test]
fn go_sketch_defaults_and_unknown_environment_are_distinct() {
    let menus = MarkingMenus::default();
    let sketch = menus.get(types::SKETCH_ENVIRONMENT);
    assert!(sketch.quadrants.unwrap().iter().any(
        |slot| slot.quadrant == types::QUADRANT_SOUTH && slot.command_id == "Sketch.Rectangle"
    ));
    assert!(menus.get(Environment(99)).quadrants.is_none());
}

#[test]
fn invalid_replacement_leaves_previous_menu_intact() {
    let mut menus = MarkingMenus::default();
    let before = menus.get(types::SKETCH_ENVIRONMENT);
    for slots in [vec![(0, "one"), (0, "two")], vec![(8, "bad")]] {
        let invalid = menu(
            types::SKETCH_ENVIRONMENT,
            &slots
                .into_iter()
                .map(|(slot, id)| (ScreenQuadrant(slot), id))
                .collect::<Vec<_>>(),
        );
        assert!(menus.set(invalid).is_err());
        assert_eq!(menus.get(types::SKETCH_ENVIRONMENT), before);
    }
    let replacement = menu(
        types::SKETCH_ENVIRONMENT,
        &[(types::QUADRANT_WEST, "future.command")],
    );
    menus.set(replacement.clone()).unwrap();
    assert_eq!(menus.get(types::SKETCH_ENVIRONMENT), replacement);
}
