// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn panel(command: &str, boxes: [bool; 4], mode: &str) -> PropertyPanelSpec {
    let kinds = ShownKind::ALL.into_iter().zip(boxes);
    let mut controls: Vec<_> = kinds
        .map(|(kind, on)| check_box(kind.label(), on))
        .collect();
    controls.push(choice(MODE, [MODE_TOGGLE, MODE_SHOW], mode, false));
    options_panel([command, command], controls)
}

#[test]
fn toggles_changes_only_the_boxes_that_the_user_clicked() {
    let now = Kinds::from([ShownKind::Model, ShownKind::Curves]);
    let clicked = panel(TOGGLES, [true, false, true, false], MODE_SHOW);
    let expected = [(ShownKind::Curves, false), (ShownKind::Grid, true)];
    assert_eq!(changes(&clicked, &now), expected);
}

#[test]
fn show_sets_each_kind_and_its_toggle_mode_swaps_the_checked_ones() {
    let now = Kinds::from([ShownKind::Model, ShownKind::Curves]);
    let boxes = [true, false, false, true];
    let all = changes(&panel(SHOW, boxes, MODE_SHOW), &now);
    let states: Vec<bool> = all.iter().map(|(_, is_shown)| *is_shown).collect();
    assert_eq!(states, boxes);
    let swapped = changes(&panel(SHOW, boxes, MODE_TOGGLE), &now);
    let expected = [(ShownKind::Model, false), (ShownKind::Construction, true)];
    assert_eq!(swapped, expected);
}

#[test]
fn a_window_keeps_its_hidden_kinds_until_it_closes() {
    let mut kinds = ShownKinds::default();
    kinds.set(&[1, 2], ShownKind::Grid, false);
    kinds.set(&[2], ShownKind::Grid, true);
    assert_eq!(kinds.hidden_in(1), Kinds::from([ShownKind::Grid]));
    assert!(kinds.hidden_in(2).is_empty());
    kinds.forget(1);
    assert!(kinds.hidden_in(1).is_empty());
}
