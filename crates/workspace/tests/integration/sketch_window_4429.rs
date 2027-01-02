// SPDX-License-Identifier: GPL-2.0-only
//! Ctrl+A and a window select the entities of the open sketch (#4429).

use crate::host_caller::call;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE, METHOD_SKETCH_EDIT,
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::json;

struct OneGuid;

impl GuidSource for OneGuid {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        Ok("aaaa4429-0000-4000-8000-000000000078".parse().unwrap())
    }
}

/// A line and a circle on the left, a line and a free point on the right, in centimeters. A new
/// sketch has also the projected origin as a free point.
fn sketch() -> Workspace<MemoryDocumentFiles> {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = OneGuid;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let part = json!({"type": "part", "name": "Plate"});
    call(&host, METHOD_DOCUMENTS_CREATE, part);
    call(&host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    for (kind, points, radius) in [
        ("line", json!([[-4.0, 0.0], [-2.0, 0.0]]), ""),
        ("circle", json!([[-3.0, 2.0]]), "5 mm"),
        ("line", json!([[1.0, 0.0], [3.0, 0.0]]), ""),
        ("point", json!([[2.0, 2.0]]), ""),
    ] {
        let entity = json!({"sketchIndex": 0, "kind": kind, "points": points, "radius": radius});
        call(&host, METHOD_SKETCH_ADD_ENTITY, entity);
    }
    call(&host, METHOD_SKETCH_EDIT, json!({"sketchIndex": 0}));
    ws
}

/// The number of selected entities after a window from the lower left to the upper right corner.
fn select(
    ws: &mut Workspace<MemoryDocumentFiles>,
    [[left, bottom], [right, top]]: [[f64; 2]; 2],
    crossing: bool,
    extend: bool,
) -> usize {
    let corners = [[left, bottom], [right, bottom], [right, top], [left, top]];
    ws.select_sketch_window(corners, crossing, 0.001, extend)
}

#[test]
fn select_all_takes_each_curve_and_each_free_point_and_delete_removes_them() {
    let mut ws = sketch();
    let count = ws.select_all_sketch_entities();
    assert_eq!(count, 5, "{:?}", ws.selected_sketch_entities());
    ws.delete_sketch_selection().unwrap();
    assert_eq!(ws.select_all_sketch_entities(), 0);
}

#[test]
fn a_window_takes_complete_entities_and_a_crossing_window_also_parts_of_them() {
    let mut ws = sketch();
    assert_eq!(
        select(&mut ws, [[-5.0, -1.0], [-1.0, 3.0]], false, false),
        2
    );
    // The top of the circle and the right end of the right line are outside. The window has the
    // left line and the origin.
    let low = [[-5.0, -1.0], [1.5, 2.2]];
    assert_eq!(select(&mut ws, low, false, false), 2);
    assert_eq!(select(&mut ws, low, true, false), 4);
    // The free point comes to the selection.
    assert_eq!(select(&mut ws, [[1.9, 1.9], [2.1, 2.1]], false, true), 5);
    assert_eq!(select(&mut ws, [[8.0, 8.0], [9.0, 9.0]], true, false), 0);
}
