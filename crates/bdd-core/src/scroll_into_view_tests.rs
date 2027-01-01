// SPDX-License-Identifier: GPL-2.0-only
//! The direction of the wheel comes from the rows that the list shows (#4404).

use super::*;

/// Rows 0 to 9 of a list that shows only the rows `shown`.
fn list(shown: std::ops::Range<i16>) -> Vec<A11yNode> {
    let row = |index: i16| A11yNode {
        name: format!("Row {index}"),
        role: "list item".into(),
        bounds: shown
            .contains(&index)
            .then_some([10, 100 + 20 * index, 80, 20]),
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    };
    (0..10).map(row).collect()
}

#[test]
fn a_row_below_the_list_turns_the_wheel_down_over_the_last_row_on_the_screen() {
    let nodes = list(0..4);
    let turn = wheel_turn(&nodes, &nodes[8], false);
    let expected = WheelTurn {
        at: [50, 170],
        notches: -1,
    };
    assert_eq!(turn, Some(expected));
}

#[test]
fn a_row_above_the_list_turns_the_wheel_up() {
    let nodes = list(6..10);
    let turn = wheel_turn(&nodes, &nodes[1], false).unwrap();
    assert_eq!((turn.at, turn.notches), ([50, 230], 1));
}

#[test]
fn a_list_that_shows_no_row_gives_no_place_for_the_wheel() {
    let nodes = list(0..0);
    assert_eq!(wheel_turn(&nodes, &nodes[1], false), None);
}

#[test]
fn a_closed_list_above_the_rows_does_not_give_the_direction() {
    let mut nodes = list(6..10);
    let above = |role: &str, name: &str| A11yNode {
        name: name.into(),
        role: role.into(),
        bounds: Some([10, 40, 80, 20]),
        ..nodes[0].clone()
    };
    let controls = [
        above("list item", "Available commands"),
        above("button", "Name"),
    ];
    nodes.splice(0..0, controls);
    let turn = wheel_turn(&nodes, &nodes[2], false).unwrap();
    assert_eq!(turn.notches, 1);
}

/// The label button of a detail view was below the shown part of its panel, and OK stays at the
/// bottom of the panel: the wheel turned up for ever (#4434).
#[test]
fn a_button_below_the_shown_fields_does_not_take_its_direction_from_ok() {
    let mut nodes = list(0..4);
    let mut button = |name: &str, bounds| {
        nodes.push(A11yNode {
            name: name.into(),
            role: "button".into(),
            bounds,
            ..nodes[0].clone()
        });
    };
    button("Edit View Label", None);
    button("OK", Some([10, 400, 80, 20]));
    let turn = wheel_turn(&nodes, &nodes[10], false).unwrap();
    assert_eq!((turn.at, turn.notches), ([50, 170], -1));
}

/// A button stood between the last shown list of a panel and the next one (#4434).
#[test]
fn a_list_of_a_panel_takes_its_place_from_a_field_with_a_different_role() {
    let mut nodes = list(0..1);
    let mut control = |name: &str, role: &str, bounds| {
        nodes.push(A11yNode {
            name: name.into(),
            role: role.into(),
            bounds,
            ..nodes[0].clone()
        });
    };
    control("Show View Label", "check box", Some([10, 300, 80, 20]));
    control("Edit View Label", "button", Some([10, 330, 80, 20]));
    control("Fence Shape", "list item", None);
    nodes.last_mut().unwrap().value = "Circular".into();
    let turn = wheel_turn(&nodes, nodes.last().unwrap(), false).unwrap();
    assert_eq!((turn.at, turn.notches), ([50, 310], -1));
}

/// The Preset list stands above the part of the Simplify window that scrolls, and it is nearer to
/// the hidden list than the shown controls below are (#4433).
#[test]
fn a_turn_without_an_effect_makes_the_other_side_give_the_direction() {
    let mut nodes = list(5..10);
    nodes[0].bounds = Some([10, 40, 80, 20]);
    nodes[0].value = "Moderate".into();
    nodes[1].value = "[Primary]".into();
    let turn = |farther| wheel_turn(&nodes, &nodes[1], farther).unwrap();
    assert_eq!((turn(false).at, turn(false).notches), ([50, 50], -1));
    assert_eq!((turn(true).at, turn(true).notches), ([50, 210], 1));
}

/// The list of Evaluate is longer than the window, and each of its rows is a button (#4405).
#[test]
fn a_hidden_button_of_a_ribbon_list_takes_its_place_from_the_shown_buttons() {
    let mut nodes = list(0..4);
    for node in &mut nodes {
        node.role = "button".into();
    }
    assert_eq!(wheel_turn(&nodes, &nodes[8], false), None);
    let ribbon = A11yNode {
        name: RIBBON_LIST.into(),
        role: "tool bar".into(),
        ..nodes[0].clone()
    };
    nodes.insert(0, ribbon);
    let turn = wheel_turn(&nodes, &nodes[9], false).unwrap();
    assert_eq!((turn.at, turn.notches), ([50, 170], -1));
}
