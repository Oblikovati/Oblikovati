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
    let turn = wheel_turn(&nodes, &nodes[8]);
    let expected = WheelTurn {
        at: [50, 170],
        notches: -1,
    };
    assert_eq!(turn, Some(expected));
}

#[test]
fn a_row_above_the_list_turns_the_wheel_up() {
    let nodes = list(6..10);
    let turn = wheel_turn(&nodes, &nodes[1]).unwrap();
    assert_eq!((turn.at, turn.notches), ([50, 230], 1));
}

#[test]
fn a_list_that_shows_no_row_gives_no_place_for_the_wheel() {
    let nodes = list(0..0);
    assert_eq!(wheel_turn(&nodes, &nodes[1]), None);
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
    let turn = wheel_turn(&nodes, &nodes[2]).unwrap();
    assert_eq!(turn.notches, 1);
}
