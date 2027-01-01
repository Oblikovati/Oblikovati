// SPDX-License-Identifier: GPL-2.0-only

//! The open sketch shows its grid and axes, and clicks snap to the grid (#4308).

use super::{
    call_wire,
    sketch_tool_input_tests::{click, entities, frame, open_sketch},
};
use oblikovati_api::wire::*;
use oblikovati_viewport::ViewportGridLines;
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

/// Light lines are not visible on a light background.
#[test]
fn the_grid_has_dark_lines_on_a_light_background() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let light = rt.take_sketch_grid().expect("a new grid");
    let scheme = json!({"name": "Presentation"});
    call_wire(&mut rt, METHOD_COLOR_SCHEMES_SET_ACTIVE, scheme);
    let grid = rt.take_sketch_grid().expect("the lines for the background");
    assert!(light[1].color.r > 0.5 && grid[1].color.r < 0.2);
    assert_eq!(light[1].lines, grid[1].lines);
}

/// The lines of one batch: the minor grid, the major grid, the x axis, or the y axis.
fn has_line(batch: &ViewportGridLines, wanted: [[f64; 2]; 2]) -> bool {
    let wanted = wanted.map(|[x, y]| [x, y, 0.0]);
    let is_near = |line: &[[f64; 3]; 2]| {
        let mut pairs = line.iter().flatten().zip(wanted.iter().flatten());
        pairs.all(|(a, b)| (a - b).abs() < 1e-9)
    };
    batch.lines.iter().any(is_near)
}

#[test]
fn an_open_sketch_shows_the_grid_and_the_axes_in_its_plane() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    assert!(rt.build_frame_commands().active_sketch_plane.is_some());
    let grid = rt.take_sketch_grid().expect("a new grid");
    let [minor, major, x_axis, y_axis] = &grid[..] else {
        panic!("expected four batches of lines, got {}", grid.len());
    };
    assert!(has_line(x_axis, [[-20.0, 0.0], [20.0, 0.0]]));
    assert!(has_line(y_axis, [[0.0, -20.0], [0.0, 20.0]]));
    // 25 major lines in each direction, 2 cm apart; 10 minor steps for each of them, and 2 snaps
    // of 1 mm for each minor step.
    assert_eq!((major.lines.len(), minor.lines.len()), (50, 180));
    assert!(has_line(major, [[2.0, -24.0], [2.0, 24.0]]));
    assert!(rt.take_sketch_grid().is_none(), "nothing changed");
    rt.current_camera.scale *= 2.0;
    assert!(
        rt.take_sketch_grid().is_none(),
        "the camera changes nothing"
    );

    set_options(&mut rt, json!({"gridVisible": false}));
    let hidden = rt.take_sketch_grid().expect("a changed option");
    let counts: Vec<usize> = hidden.iter().map(|batch| batch.lines.len()).collect();
    assert_eq!(counts, [0, 0, 1, 1], "the axes have their own option");

    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    frame(&mut rt);
    assert!(rt.build_frame_commands().active_sketch_plane.is_none());
    assert!(rt.take_sketch_grid().expect("no sketch").is_empty());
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
