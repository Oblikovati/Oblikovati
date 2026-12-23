// SPDX-License-Identifier: GPL-2.0-only

//! The open sketch shows its grid and axes, and clicks snap to the grid (#4308).

use super::{
    call_wire,
    sketch_tool_input_tests::{click, entities, frame, open_sketch, pixel},
};
use oblikovati_api::wire::*;
use serde_json::json;

fn set_options(rt: &mut super::sketch_tool_input_tests::Runtime, change: serde_json::Value) {
    let group = json!({"group": OPTION_GROUP_SKETCH});
    let mut view = call_wire(rt, METHOD_OPTIONS_GET_GROUP, group);
    for (key, value) in change.as_object().expect("options") {
        view["sketch"][key] = value.clone();
    }
    call_wire(rt, METHOD_OPTIONS_SET_GROUP, view);
    frame(rt);
}

/// The test helper cuts the fraction of a pixel off, and the window rounds it.
fn is_at(line: &[[i32; 2]; 2], expected: &[[i32; 2]; 2]) -> bool {
    let mut pairs = line.iter().flatten().zip(expected.iter().flatten());
    pairs.all(|(a, b)| (a - b).abs() <= 1)
}

#[test]
fn an_open_sketch_shows_the_grid_and_the_axes_at_their_pixels() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let state = rt.build_frame_commands();
    assert!(state.active_sketch_plane.is_some());
    let across = [pixel(&rt, [-20.0, 0.0]), pixel(&rt, [20.0, 0.0])];
    assert!(is_at(&state.sketch_axes[0], &across));
    // 25 major lines in each direction, 1 cm apart; 10 minor steps for each of them.
    assert_eq!(state.sketch_grid.major.len(), 50);
    assert_eq!(state.sketch_grid.minor.len(), 180);
    let through_two = [pixel(&rt, [2.0, -12.0]), pixel(&rt, [2.0, 12.0])];
    let mut major = state.sketch_grid.major.iter();
    assert!(major.any(|line| is_at(line, &through_two)));

    set_options(&mut rt, json!({"gridVisible": false}));
    let hidden = rt.build_frame_commands();
    assert!(hidden.sketch_grid.major.is_empty() && hidden.sketch_grid.minor.is_empty());
    assert_eq!(
        hidden.sketch_axes.len(),
        2,
        "the axes have their own option"
    );

    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    frame(&mut rt);
    let closed = rt.build_frame_commands();
    assert!(closed.active_sketch_plane.is_none() && closed.sketch_axes.is_empty());
}

#[test]
fn a_click_goes_to_the_grid_only_while_grid_snap_is_on() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Point").expect("point tool");
    click(&mut rt, [2.03, 1.04]);
    assert_eq!(entities(&mut rt, "point")[1]["points"], json!([[2.0, 1.0]]));
    set_options(&mut rt, json!({"snapToGrid": false}));
    click(&mut rt, [3.03, 1.04]);
    let free = &entities(&mut rt, "point")[2]["points"][0];
    let x = free[0].as_f64().expect("x");
    assert!((x - 3.0).abs() > 0.01, "{free}");
}

#[test]
fn the_status_bar_gets_the_free_dimensions_of_the_open_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let circle = json!({"sketchIndex": 0, "kind": "circle", "points": [[1, 1]], "radius": "5 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    frame(&mut rt);
    // The centre has two free positions, and the circle has a free size.
    assert_eq!(rt.build_frame_commands().dimensions_needed, Some(3));
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    frame(&mut rt);
    assert_eq!(rt.build_frame_commands().dimensions_needed, None);
}
