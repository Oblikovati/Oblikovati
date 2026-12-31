// SPDX-License-Identifier: GPL-2.0-only
//! Project to 3D Sketch from an open 2D sketch: the panel, its row, and Break Link (#4430).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, runtime_over_box},
};
use crate::runtime::{DesktopRuntime, planar_projection::PROJECT_TO_3D_SKETCH};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
};
use oblikovati_command_core::OriginItem;
use oblikovati_gui::{GuiBrowserChoice, GuiModelBrowser, GuiShellAction, Sketch3DPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with_circle() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Projection"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let circle =
        json!({"sketchIndex": 0, "kind": "circle", "points": [[0.5, 0.62]], "radius": "4 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    rt
}

fn is_xy(item: &OriginItem) -> bool {
    item.reference() == "origin/plane/xy"
}

fn browser(rt: &mut Runtime) -> GuiModelBrowser {
    // A frame reads the document again before it draws the browser.
    rt.refresh_document_projection();
    rt.build_frame_commands().browser.expect("a browser")
}

fn project_to_xy(rt: &mut Runtime) {
    rt.start_command(PROJECT_TO_3D_SKETCH).expect("the command");
    let plane = GuiBrowserChoice::Origin(OriginItem::ALL.into_iter().find(is_xy).unwrap());
    assert!(rt.try_route_sketch3d_browser_choice(&plane));
    rt.commit_sketch3d_panel(false).expect("OK");
}

#[test]
fn ok_makes_a_linked_3d_sketch_and_keeps_the_2d_sketch_open() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_circle();
    project_to_xy(&mut rt);
    assert_eq!(rt.status_message(), "Ready");
    assert!(rt.active_sketch().is_some());
    assert_eq!(rt.active_sketch3d_panel(), None);
    let listed = browser(&mut rt);
    let [row] = listed.projected_2d_sketches.as_slice() else {
        panic!("expected one row, got {:?}", listed.projected_2d_sketches);
    };
    assert_eq!(row.label, "Project from Sketch1");
}

#[test]
fn a_selected_row_marks_its_curves_while_the_3d_sketch_is_closed() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_circle();
    project_to_xy(&mut rt);
    let listed = browser(&mut rt);
    let row = listed.projected_2d_sketches[0].id;
    let document = rt.workspace.active_document_id().unwrap().raw();
    let choice = GuiBrowserChoice::SpatialCurve(row);
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    assert_eq!(rt.projection_strokes(&format!("entity:{}", row.0)).len(), 1);
    let listed = browser(&mut rt);
    assert!(listed.projected_2d_sketches[0].selected);
}

#[test]
fn cancel_adds_nothing_and_ok_needs_a_target() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_circle();
    rt.start_command(PROJECT_TO_3D_SKETCH).expect("the command");
    let open = rt.active_sketch3d_panel();
    assert_eq!(open, Some(Sketch3DPanelKind::ProjectTo3DSketch));
    assert!(rt.commit_sketch3d_panel(false).is_none(), "no target");
    assert!(rt.cancel_sketch3d_panel());
    let listed = browser(&mut rt);
    assert!(listed.projected_2d_sketches.is_empty());
    assert!(rt.active_sketch().is_some());
}

#[test]
fn the_command_needs_an_open_2d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let refused = rt.start_command(PROJECT_TO_3D_SKETCH);
    assert!(refused.is_err() || rt.status_message().contains("2D sketch"));
    assert_eq!(rt.active_sketch3d_panel(), None);
}

/// The open 2D sketch took the click before (#4430).
#[test]
fn a_click_on_a_face_is_a_target_while_the_2d_sketch_is_open() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    rt.start_command(PROJECT_TO_3D_SKETCH).expect("the command");
    click_at(&mut rt, [1.5, 0.75]);
    let picks = rt.sketch3d_panels.selector_picks("faces");
    let [(_, face)] = picks else {
        panic!("expected one face, got {picks:?}");
    };
    assert!(face.starts_with("face:"), "{face}");
}
