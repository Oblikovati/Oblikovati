// SPDX-License-Identifier: GPL-2.0-only
//! Project Geometry takes edges, vertices, curves, and origin axes, and stays active (#4430).
use super::call_wire;
use super::model_selection_tests::{Runtime, runtime_over_box};
use crate::runtime::project_geometry::PROJECT_GEOMETRY;
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE, METHOD_SKETCH_EDIT, METHOD_SKETCH_ENTITIES,
    METHOD_SKETCH_EXIT_EDIT, METHOD_SKETCH_PROJECT, METHOD_SKETCH_SET_PROPERTY,
    METHOD_SKETCH_TRANSFORM,
};
use serde_json::json;

/// The height of the box, in centimeters.
const TOP: f64 = 0.5;

/// The sketch of the box is 0; the test projects into sketch 1, on the same plane.
fn projecting() -> Runtime {
    let mut rt = runtime_over_box();
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    rt.start_command(PROJECT_GEOMETRY).expect("the command");
    rt.step_frame([1280, 800], [1.0; 2], 0.016).expect("frame");
    rt
}

/// The number of lines and of points in sketch 1. The ends of a line are not in the list, and the
/// center point of the sketch is.
fn kinds(rt: &mut Runtime) -> [usize; 2] {
    let listed = call_wire(rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 1}));
    let rows = listed["entities"].as_array().expect("entities").clone();
    ["line", "point"].map(|kind| rows.iter().filter(|row| row["kind"] == kind).count())
}

/// The pixel of a place on the top face of the box.
fn top_pixel(rt: &Runtime, [x, y]: [f64; 2]) -> [i32; 2] {
    let extent = rt.frame.pick.extent.expect("the size of the view");
    let pixel = rt.current_camera.model_pixel([x, y, TOP], extent);
    pixel.expect("a camera").expect("in the view")
}

fn is_active(rt: &Runtime) -> bool {
    rt.active_sketch_tool().as_deref() == Some(PROJECT_GEOMETRY)
}

#[test]
fn an_axis_and_the_center_point_come_from_the_browser_one_time() {
    let _lease = crate::test_context::acquire();
    let mut rt = projecting();
    let axis = rt.project_browser_row("origin/axis/x");
    assert_eq!(axis, Some(Ok(())));
    assert_eq!(kinds(&mut rt)[0], 1);
    let center = rt.project_browser_row("origin/center");
    assert_eq!(center, Some(Ok(())));
    assert!(is_active(&rt), "the next item can follow");
    assert_eq!(rt.project_browser_row("feature:1"), None);
}

#[test]
fn a_free_place_and_a_curve_of_the_open_sketch_add_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = projecting();
    let line = json!({"sketchIndex": 1, "kind": "line", "points": [[-3.0, -2.0], [-3.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    let before = kinds(&mut rt);
    for [x, y] in [[-3.0, 0.5], [-3.5, 0.0]] {
        let extent = rt.frame.pick.extent.expect("the size of the view");
        let pixel = rt.current_camera.model_pixel([x, y, 0.0], extent);
        let pixel = pixel.expect("a camera").expect("in the view");
        assert!(rt.project_item_at(pixel));
        assert_eq!(kinds(&mut rt), before, "{x}, {y}");
        assert!(rt.status_message().starts_with("Select an edge"));
    }
}

#[test]
fn an_edge_and_a_vertex_of_the_solid_go_onto_the_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = projecting();
    let (middle, corner) = ([1.0, 1.0], [2.0, 1.0]);
    for (place, expected) in [(middle, [1, 1]), (corner, [1, 2])] {
        let pixel = top_pixel(&rt, place);
        assert!(rt.project_item_at(pixel));
        assert_eq!(
            kinds(&mut rt),
            expected,
            "{place:?}: {}",
            rt.status_message()
        );
    }
    let pixel = top_pixel(&rt, middle);
    assert!(rt.project_item_at(pixel));
    assert_eq!(kinds(&mut rt)[0], 1, "the same edge is projected one time");
}

/// The ends of the lines of sketch 1, in centimeters.
fn projected_ends(rt: &mut Runtime) -> Vec<serde_json::Value> {
    let listed = call_wire(rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 1}));
    let rows = listed["entities"].as_array().expect("entities");
    let lines = rows.iter().filter(|row| row["kind"] == "line");
    lines.map(|row| row["points"].clone()).collect()
}

#[test]
fn the_menu_of_the_command_has_ok_and_ok_ends_the_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = projecting();
    assert!(rt.open_projection_menu(top_pixel(&rt, [1.0, 1.0])));
    let menu = rt.viewport_menu().expect("a menu");
    let ok = menu.sectors.iter().find(|sector| sector.row.label == "OK");
    let action = ok.expect("OK").row.action.clone();
    rt.handle_shell_action(&action);
    assert!(!is_active(&rt));
    assert!(!rt.open_projection_menu(top_pixel(&rt, [1.0, 1.0])));
}

#[test]
fn projections_follow_a_moved_curve_of_the_source_sketch_and_its_solid() {
    let _lease = crate::test_context::acquire();
    let mut rt = projecting();
    let pixel = top_pixel(&rt, [1.0, 1.0]);
    assert!(rt.project_item_at(pixel));
    let listed = call_wire(&mut rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}));
    let rows = listed["entities"].as_array().expect("entities").clone();
    // The origin holds the lower corner of the rectangle, thus only its top line moves.
    let is_top = |row: &&serde_json::Value| {
        row["kind"] == "line" && row["points"][1][1] == 1.0 && row["points"][0][1] == 1.0
    };
    let line = rows.iter().find(is_top);
    let curve = json!({"sketchIndex": 1, "refs": [line.expect("a line")["id"].to_string()]});
    call_wire(&mut rt, METHOD_SKETCH_PROJECT, curve);
    let before = projected_ends(&mut rt);
    assert_eq!(before.len(), 2);

    let ids: Vec<_> = rows.iter().map(|row| row["id"].clone()).collect();
    let moved = json!({"sketchIndex": 0, "op": "move", "entities": ids, "vector": [0.0, 1.0]});
    call_wire(&mut rt, METHOD_SKETCH_TRANSFORM, moved);
    let after = projected_ends(&mut rt);
    for (was, now) in before.iter().zip(&after) {
        let height = |line: &serde_json::Value| line[0][1].as_f64().expect("a number");
        let rise = height(now) - height(was);
        assert!((rise - 1.0).abs() < 1.0e-6, "{was} to {now}");
    }
}

#[test]
fn a_hidden_sketch_is_in_the_view_only_during_its_edit() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let curve = json!({"plane": "xy"});
    call_wire(&mut rt, METHOD_SKETCH_CREATE, curve);
    let line = json!({"sketchIndex": 1, "kind": "line", "points": [[-3.0, -2.0], [-3.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    let hide = json!({"sketchIndex": 1, "property": "visible", "value": "false"});
    call_wire(&mut rt, METHOD_SKETCH_SET_PROPERTY, hide);
    let strokes = |rt: &mut Runtime| {
        rt.sync_display_from_workspace().expect("the scene");
        rt.frame.sketches.model_points().into_iter().count()
    };
    let during = strokes(&mut rt);
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({"sketchIndex": 1}));
    let after = strokes(&mut rt);
    assert!(during > after, "{during} during the edit, {after} after it");
    call_wire(&mut rt, METHOD_SKETCH_EDIT, json!({"sketchIndex": 1}));
    assert_eq!(strokes(&mut rt), during);
}
