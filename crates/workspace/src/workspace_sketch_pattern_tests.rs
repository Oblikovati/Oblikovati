// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{host::WorkspaceHost, types::CameraState};
use oblikovati_api::{client::Caller, wire::METHOD_SKETCH_EDIT};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_storage::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;

/// Sketch2 is on the top of a ring with the radii 1 and 0.5, at the height 0.5.
const RING: &str =
    include_str!("../../../test-utilities/fixtures/sketch-pattern/ring-with-seed.opd");

/// Circular Pattern in Sketch2, which waits for a boundary, seen from `eye`.
fn boundary_pick(eye: Vector, orthographic: bool) -> Workspace<MemoryDocumentFiles> {
    let mut files = MemoryDocumentFiles::default();
    files.insert("/ring.opd", RING.into()).unwrap();
    let mut ws = Workspace::new(files);
    ws.open_document_with_session_guids(Path::new("/ring.opd"), "0.1.0")
        .unwrap();
    let body = json!({"sketchIndex": 1}).to_string();
    let mut guids = oblikovati_foundation::SystemGuidSource;
    WorkspaceHost::new(&mut ws, &mut guids, "0.1.0")
        .call(METHOD_SKETCH_EDIT, body.as_bytes())
        .unwrap();
    *ws.state.camera_mut() = CameraState {
        eye,
        target: [0.0; 3],
        orthographic,
        ..Default::default()
    };
    ws.start_command_in_repl("Sketch.CircularPattern", ToolLaunchMode::Create)
        .unwrap();
    ws.edit_active_tool_field("pattern_boundary", PanelValue::Toggle(true));
    ws
}

/// The boundary regions of the tool after a click there.
fn picked(mut ws: Workspace<MemoryDocumentFiles>, at: [f64; 2]) -> Vec<Value> {
    let step = ws.pick_with_sketch_tool(at, 0.02);
    assert_eq!(step.error, "");
    let values = ws.state.repl.active_tool().unwrap().commit_values();
    match values.get("region") {
        Some(PanelValue::Text(text)) if !text.is_empty() => serde_json::from_str(text).unwrap(),
        _ => Vec::new(),
    }
}

#[test]
fn a_click_on_the_ring_selects_the_outline_of_its_face() {
    for orthographic in [true, false] {
        let regions = picked(boundary_pick([0.0, 0.0, 10.0], orthographic), [-0.75, 0.0]);
        let [region] = regions.as_slice() else {
            panic!("regions: expected one, got {regions:?}");
        };
        let ring = &region["Annulus"];
        let sizes = ["outer_radius", "inner_radius"].map(|size| ring[size].as_f64().unwrap());
        assert!((sizes[0] - 1.0).abs() < 1e-9 && (sizes[1] - 0.5).abs() < 1e-9);
    }
}

#[test]
fn a_click_in_the_hole_or_on_a_curved_face_selects_nothing() {
    assert!(picked(boundary_pick([0.0, 0.0, 10.0], true), [0.0, 0.0]).is_empty());
    // From below, the outer cylinder covers the place of the click.
    assert!(picked(boundary_pick([10.0, 0.0, -2.0], true), [0.9, 0.0]).is_empty());
}

#[test]
fn the_undone_changes_are_gone_and_the_undo_steps_stay() {
    let mut ws = boundary_pick([0.0, 0.0, 10.0], true);
    let id = ws.state.active_document_id().unwrap();
    for name in ["First", "Second"] {
        ws.state.edit_part(id, name, |_| Ok(())).unwrap();
    }
    let part = |ws: &mut Workspace<MemoryDocumentFiles>| {
        let open = ws.state.document_mut(id).unwrap();
        let part = open.as_part_mut().unwrap();
        (part.can_undo(), part.can_redo(), part.redo_labels().len())
    };
    let open = ws.state.document_mut(id).unwrap();
    open.as_part_mut().unwrap().undo().unwrap();
    assert_eq!(part(&mut ws), (true, true, 1));
    ws.forget_undone_changes();
    assert_eq!(part(&mut ws), (true, false, 0));
}
