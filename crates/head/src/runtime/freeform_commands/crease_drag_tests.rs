// SPDX-License-Identifier: GPL-2.0-only
//! A drag of a selected edge changes its sharpness (#4405).
use super::*;
use crate::runtime::{
    freeform_commands::tests::{click_at, get_cage, runtime_over_sheet},
    tests::{call_wire, lock_gui_runtime},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A place on the edge that goes from the center to the right side of the sheet.
const ON_EDGE: [f64; 3] = [1.0, 0.1, 0.0];

#[test]
fn the_larger_movement_counts_and_the_sharpness_has_limits() {
    assert_eq!(dragged(10.0, [-50, 3]), 5.0);
    assert_eq!(dragged(1.0, [3, 40]), 3.0);
    assert_eq!(dragged(1.0, [-90, 0]), 0.0);
    assert_eq!(dragged(1.0, [0, 400]), 10.0);
}

fn button(position: [i32; 2], pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: Default::default(),
    })
}

/// Press on the edge, move, and release. True when the drag took the press.
fn drag(rt: &mut Runtime, moved: [i32; 2]) -> bool {
    let from = rt.view_pixel(ON_EDGE).expect("in the view");
    let to = [from[0] + moved[0], from[1] + moved[1]];
    let taken = rt.try_route_crease_drag(&button(from, true));
    let motion = ViewportInput::Motion {
        position: to,
        modifiers: Default::default(),
    };
    rt.try_route_crease_drag(&ViewportEvent::Input(motion));
    rt.try_route_crease_drag(&button(to, false));
    taken
}

fn sharpness(rt: &mut Runtime, id: u64) -> Vec<f64> {
    let creased = get_cage(rt, id).creased_edges.unwrap_or_default();
    creased.iter().map(|edge| edge.sharpness).collect()
}

#[test]
fn a_drag_starts_from_the_sharpness_of_the_edge_and_is_one_step() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_over_sheet();
    rt.start_command("Freeform.Crease").unwrap();
    assert!(!drag(&mut rt, [40, 0]), "the edge is not selected");
    click_at(&mut rt, ON_EDGE, false);
    assert!(drag(&mut rt, [40, 0]));
    assert_eq!(sharpness(&mut rt, id), [0.5], "from the initial sharpness");
    click_at(&mut rt, ON_EDGE, false);
    drag(&mut rt, [0, 40]);
    assert_eq!(sharpness(&mut rt, id), [0.3], "down makes it less");
    call_wire(&mut rt, "transaction.undo", json!({}));
    assert_eq!(sharpness(&mut rt, id), [0.5]);
}

#[test]
fn a_press_without_a_movement_takes_the_edge_out() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_over_sheet();
    rt.start_command("Freeform.Crease").unwrap();
    click_at(&mut rt, ON_EDGE, false);
    assert!(drag(&mut rt, [2, 1]));
    assert!(rt.frame.pending_freeform_refs.is_empty());
    assert!(sharpness(&mut rt, id).is_empty());
}
