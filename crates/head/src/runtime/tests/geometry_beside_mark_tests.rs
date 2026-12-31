// SPDX-License-Identifier: GPL-2.0-only
//! A left click on a relation mark keeps the color of the selected geometry (#4430).

use super::{
    call_wire,
    sketch_marks_tests::{center, click_mark, mark, marked_line},
    sketch_tool_input_tests::{Runtime, click, entities, frame, pixel, press},
    viewport_menu_tests::{choose, right_click},
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_viewport::ViewportPhysicalKey;
use serde_json::json;

const FREE: [f64; 2] = [-2.0, -2.5];
const ON_CIRCLE: [f64; 2] = [-1.0, -2.0];

/// A level line with its mark, and a separate circle that is selected. Gives the circle too.
fn with_selected_circle() -> (Runtime, u64) {
    let mut rt = marked_line();
    let circle = json!({"sketchIndex": 0, "kind": "circle", "points": [[-2.0, -2.0]],
        "radius": "10 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    frame(&mut rt);
    let circle = entities(&mut rt, "circle")[0]["id"].as_u64();
    click(&mut rt, ON_CIRCLE);
    let circle = circle.expect("the circle");
    assert_eq!(rt.workspace().selected_sketch_entities(), [circle]);
    (rt, circle)
}

/// In the window, the click on a row closes the menu.
fn close_menu(rt: &mut Runtime) {
    rt.close_viewport_menu();
    (0..3).for_each(|_| frame(rt));
}

fn click_level(rt: &mut Runtime) {
    let level = mark(rt, "H");
    click_mark(rt, level);
}

#[test]
fn a_click_on_a_mark_selects_the_relation_and_the_circle_stays_blue() {
    let _lease = crate::test_context::acquire();
    let (mut rt, circle) = with_selected_circle();
    click_level(&mut rt);
    assert_eq!(rt.workspace().selected_sketch_constraints().len(), 1);
    assert!(rt.workspace().selected_sketch_entities().is_empty());
    assert_eq!(rt.entities_of_marks().len(), 2, "the line and the circle");
    assert!(rt.entities_of_marks().contains(&circle));
    click_level(&mut rt);
    assert!(rt.entities_of_marks().contains(&circle), "a second click");
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(rt.entities_of_marks().is_empty());
    click_level(&mut rt);
    assert_eq!(rt.entities_of_marks().len(), 1, "only the line");
}

/// The click on the row Hide of the open menu also goes through the search for a mark.
#[test]
fn a_click_on_a_menu_keeps_the_circle_blue() {
    let _lease = crate::test_context::acquire();
    let (mut rt, circle) = with_selected_circle();
    click_level(&mut rt);
    let place = pixel(&rt, FREE);
    rt.frame.popup_open = true;
    assert!(!rt.try_route_sketch_click(place, false));
    assert!(rt.entities_of_marks().contains(&circle));
    rt.frame.popup_open = false;
    rt.try_route_sketch_click(place, false);
    assert!(rt.entities_of_marks().is_empty());
}

#[test]
fn delete_after_the_click_removes_only_the_relation() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_selected_circle();
    click_level(&mut rt);
    press(&mut rt, &[ViewportPhysicalKey::Delete]);
    assert_eq!(entities(&mut rt, "circle").len(), 1);
    assert_eq!(rt.status_message(), "Deleted 1 sketch constraint");
    assert!(rt.entities_of_marks().is_empty());
}

/// ellipse-25: Hide removes the relation from the view, and F8 brings its mark back.
#[test]
fn the_circle_stays_blue_after_hide_and_f8_until_the_next_click() {
    let _lease = crate::test_context::acquire();
    let (mut rt, circle) = with_selected_circle();
    click_level(&mut rt);
    let level = center(mark(&rt, "H"));
    right_click(&mut rt, level);
    choose(&mut rt, "Hide");
    assert_eq!(rt.entities_of_marks(), [circle]);
    press(&mut rt, &[ViewportPhysicalKey::F8]);
    assert_eq!(rt.entities_of_marks(), [circle]);
    close_menu(&mut rt);
    click(&mut rt, FREE);
    assert!(rt.entities_of_marks().is_empty());
}

#[test]
fn escape_clears_a_circle_that_is_only_blue() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_selected_circle();
    click_level(&mut rt);
    let level = center(mark(&rt, "H"));
    right_click(&mut rt, level);
    choose(&mut rt, "Hide");
    close_menu(&mut rt);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(rt.entities_of_marks().is_empty());
}

/// equation-curve-26: the menu is for the mark alone.
#[test]
fn a_right_click_on_a_mark_replaces_the_selection() {
    let _lease = crate::test_context::acquire();
    let (mut rt, circle) = with_selected_circle();
    let level = center(mark(&rt, "H"));
    right_click(&mut rt, level);
    assert_eq!(rt.workspace().selected_sketch_constraints().len(), 1);
    assert!(!rt.entities_of_marks().contains(&circle));
}
