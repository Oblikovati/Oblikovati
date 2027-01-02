// SPDX-License-Identifier: GPL-2.0-only
//! The menu rows for the line format and the Fix constraints of the selection (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, pixel},
    viewport_menu_tests::{choose, right_click, rows},
};
use oblikovati_api::wire::*;
use oblikovati_gui::GuiViewportMenuRow;
use serde_json::json;

const ON_CIRCLE: [f64; 2] = [3.0, 1.0];
const ON_LINE: [f64; 2] = [-2.0, 1.2];
const FREE: [f64; 2] = [-1.0, -2.0];

/// A circle and a line that do not touch each other.
fn circle_and_line() -> Runtime {
    let mut rt = open_sketch();
    for shape in [
        json!({"sketchIndex": 0, "kind": "circle", "points": [[2.0, 1.0]], "radius": "10 mm"}),
        json!({"sketchIndex": 0, "kind": "line", "points": [[-2.0, -1.0], [-2.0, 2.0]]}),
    ] {
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, shape);
    }
    frame(&mut rt);
    rt
}

/// Click the curve, then open the menu at a free place, where the selection stays.
fn menu_of(rt: &mut Runtime, curve: [f64; 2]) -> Vec<GuiViewportMenuRow> {
    // The window reports the menu that was open for two frames more, and it takes the click.
    rt.close_viewport_menu();
    frame(rt);
    frame(rt);
    // A click on a curve that is already selected would remove it from the selection.
    click(rt, FREE);
    click(rt, curve);
    let free = pixel(rt, FREE);
    right_click(rt, free);
    rows(rt)
}

/// The check mark of the row; `None` without the row.
fn check_of(menu: &[GuiViewportMenuRow], label: &str) -> Option<bool> {
    let row = menu.iter().find(|row| row.label == label);
    row.map(|row| row.checked)
}

#[test]
fn the_construction_row_tells_the_format_and_a_circle_has_no_centerline_row() {
    let _lease = crate::test_context::acquire();
    let mut rt = circle_and_line();
    let menu = menu_of(&mut rt, ON_CIRCLE);
    assert_eq!(check_of(&menu, "Construction"), Some(false));
    assert_eq!(check_of(&menu, "Centerline"), None);
    choose(&mut rt, "Construction");
    let menu = menu_of(&mut rt, ON_CIRCLE);
    assert_eq!(check_of(&menu, "Construction"), Some(true));
}

#[test]
fn the_centerline_row_changes_a_line_and_tells_its_format() {
    let _lease = crate::test_context::acquire();
    let mut rt = circle_and_line();
    let menu = menu_of(&mut rt, ON_LINE);
    assert_eq!(check_of(&menu, "Centerline"), Some(false));
    choose(&mut rt, "Centerline");
    assert_eq!(rt.active_sketch_tool(), None, "{}", rt.status_message());
    let menu = menu_of(&mut rt, ON_LINE);
    assert_eq!(check_of(&menu, "Centerline"), Some(true));
    assert_eq!(check_of(&menu, "Construction"), Some(false));
}

/// A fixed center holds its circle, as the fixture of centerline-14 has it.
#[test]
fn a_fixed_circle_offers_to_remove_its_fix() {
    let _lease = crate::test_context::acquire();
    const REMOVE: &str = "Remove Fix Constraints";
    let mut rt = circle_and_line();
    assert_eq!(check_of(&menu_of(&mut rt, ON_CIRCLE), REMOVE), None);
    let circle = entities(&mut rt, "circle")[0]["id"].clone();
    let fix = json!({"sketchIndex": 0, "kind": "ground", "entities": [circle]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, fix);
    frame(&mut rt);
    assert_eq!(check_of(&menu_of(&mut rt, ON_LINE), REMOVE), None);
    assert_eq!(check_of(&menu_of(&mut rt, ON_CIRCLE), REMOVE), Some(false));
    choose(&mut rt, REMOVE);
    assert_eq!(rt.status_message(), "Deleted 1 constraint");
    assert_eq!(check_of(&menu_of(&mut rt, ON_CIRCLE), REMOVE), None);
}

/// Point-06: the row of a point tells if the point is a center point.
#[test]
fn the_center_point_row_tells_the_format_of_the_point() {
    let _lease = crate::test_context::acquire();
    const CENTER: &str = "Center Point";
    let place = [0.0, 1.0];
    let mut rt = circle_and_line();
    let point = json!({"sketchIndex": 0, "kind": "point", "points": [place]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, point);
    frame(&mut rt);
    for is_center in [false, true, false] {
        assert_eq!(check_of(&menu_of(&mut rt, place), CENTER), Some(is_center));
        choose(&mut rt, CENTER);
    }
}
