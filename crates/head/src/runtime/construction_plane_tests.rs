// SPDX-License-Identifier: GPL-2.0-only
//! The construction plane on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use oblikovati_api::wire::{
    METHOD_CONSTRUCTION_PLANE_GET, METHOD_CONSTRUCTION_PLANE_SET, METHOD_DOCUMENTS_SET_UNITS,
    METHOD_FEATURES_DELETE, METHOD_TRANSACTION_UNDO, METHOD_WORK_PLANES_CREATE,
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Add a plane that is square to the X axis at `x` cm.
fn add_plane(rt: &mut Runtime, x: f64) {
    let plane = json!({
        "kind": "fixed-frame", "origin": [x, 0.0, 0.0],
        "xaxis": [0.0, 1.0, 0.0], "yaxis": [0.0, 0.0, 1.0],
    });
    call_wire(rt, METHOD_WORK_PLANES_CREATE, plane);
    frame(rt);
}

fn origin(rt: &Runtime) -> Option<f64> {
    rt.working_plane().map(|plane| plane.origin[0])
}

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

#[test]
fn toggle_takes_the_newest_plane_and_then_changes_to_the_world_axes_and_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    run(&mut rt, TOGGLE);
    assert_eq!((origin(&rt), rt.status_message.as_str()), (None, NO_PLANE));
    add_plane(&mut rt, 1.0);
    add_plane(&mut rt, 2.0);
    run(&mut rt, TOGGLE);
    assert_eq!(origin(&rt), Some(2.0));
    let state = rt.workspace.active_document().unwrap().generation();
    run(&mut rt, TOGGLE);
    assert_eq!((origin(&rt), rt.status_message.as_str()), (None, WORLD));
    run(&mut rt, TOGGLE);
    assert_eq!(origin(&rt), Some(2.0));
    let after = rt.workspace.active_document().unwrap().generation();
    assert_eq!(after, state, "a toggle does not change the document");
}

#[test]
fn a_deleted_plane_gives_the_world_axes_and_undo_gives_the_plane_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    add_plane(&mut rt, 2.0);
    let plane = rt.newest_plane().unwrap();
    run(&mut rt, SET);
    assert_eq!(rt.status_message, PROMPT);
    rt.offer_construction_plane(&plane).unwrap().unwrap();
    frame(&mut rt);
    assert_eq!(origin(&rt), Some(2.0));
    assert!(rt.offer_construction_plane(&plane).is_none(), "one pick");
    let id: u64 = plane.strip_prefix("plane/").unwrap().parse().unwrap();
    call_wire(&mut rt, METHOD_FEATURES_DELETE, json!({ "id": id }));
    frame(&mut rt);
    assert_eq!((origin(&rt), rt.status_message.as_str()), (None, WORLD));
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    frame(&mut rt);
    assert_eq!(origin(&rt), Some(2.0));
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    frame(&mut rt);
    assert_eq!(origin(&rt), None, "undo of the command");
}

#[test]
fn typed_points_are_in_the_axes_of_the_plane_and_in_the_unit_of_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_SET_UNITS,
        json!({"lengthUnit": "in"}),
    );
    add_plane(&mut rt, 2.0);
    run(&mut rt, TOGGLE);
    let reply = rt.submit_expanded_line("CVCURVE 0,0,0 1,0,0 1,2,3");
    assert_eq!(reply.error, "");
    let tool = rt.workspace.repl().active_tool().expect("the curve tool");
    let Some(PanelValue::Selection(points)) = tool.commit_values().remove("points") else {
        panic!("expected points");
    };
    let numbers = points.iter().flat_map(|point| point.split(','));
    let numbers = numbers.map(|number| number.parse::<f64>().unwrap());
    let wanted = [2.0, 0.0, 0.0, 2.0, 2.54, 0.0, 9.62, 2.54, 5.08];
    for (read, wanted) in numbers.zip(wanted) {
        assert!((read - wanted).abs() < 1e-12, "{points:?}");
    }
    assert_eq!(points.len(), 3);
}

#[test]
fn a_request_and_the_window_use_one_plane() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    add_plane(&mut rt, 2.0);
    let plane = rt.newest_plane().unwrap();
    let set = json!({ "workPlaneRef": plane });
    call_wire(&mut rt, METHOD_CONSTRUCTION_PLANE_SET, set.clone());
    frame(&mut rt);
    assert_eq!(origin(&rt), Some(2.0));
    run(&mut rt, TOGGLE);
    let read = call_wire(&mut rt, METHOD_CONSTRUCTION_PLANE_GET, json!({}));
    assert_eq!(read["workPlaneRef"], "", "the window uses the world axes");
    call_wire(&mut rt, METHOD_CONSTRUCTION_PLANE_SET, set);
    frame(&mut rt);
    assert_eq!(origin(&rt), Some(2.0));
}
