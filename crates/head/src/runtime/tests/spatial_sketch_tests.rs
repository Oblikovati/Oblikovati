// SPDX-License-Identifier: GPL-2.0-only

//! 3D sketches are in the Model Browser and have their own environment (#4426).

use super::{call_wire, sketch_tool_input_tests::Runtime, *};
use oblikovati_api::types::{BASE_ENVIRONMENT, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT};
use oblikovati_api::wire::{METHOD_SKETCH_EXIT_EDIT, METHOD_SKETCH3_D_ADD_ENTITY};
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserSketch, GuiShellAction};

/// A part with a 2D sketch, which makes sure that a number of the API is not an identity.
fn part_with_a_sketch() -> Runtime {
    let mut rt = sketch_tool_input_tests::open_sketch();
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({"sketchIndex": 0}));
    rt
}

fn add_line(rt: &mut Runtime, sketch: usize) {
    let line = json!({"sketchIndex": sketch, "kind": "line", "points": [[0, 0, 0], [1, 2, 3]]});
    call_wire(rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
}

fn rows(rt: &mut Runtime) -> Vec<GuiBrowserSketch> {
    rt.sync_display_from_workspace().unwrap();
    rt.refresh_document_projection();
    let browser = rt.build_frame_commands().browser.unwrap();
    let is_spatial = |row: &GuiBrowserSketch| row.inspection.as_ref().unwrap().plane == "3D";
    browser.sketches.into_iter().filter(is_spatial).collect()
}

fn choose(rt: &mut Runtime, row: &GuiBrowserSketch) {
    let document = rt.workspace.active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::SelectBrowserSketch {
        document,
        sketch: row.id,
        toggle: false,
    });
}

#[test]
fn a_new_3d_sketch_opens_its_environment_until_it_is_finished() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_a_sketch();
    rt.start_command("Sketch3D.Start").unwrap();
    let row = rows(&mut rt).remove(0);
    let commands = rt.build_frame_commands();
    assert_eq!(commands.active_spatial_sketch, Some(row.id));
    assert_eq!(rt.workspace.active_environment(), SKETCH3_D_ENVIRONMENT);
    rt.start_command("Sketch3D.Finish").unwrap();
    assert_eq!(rt.build_frame_commands().active_spatial_sketch, None);
    assert_eq!(rt.workspace.active_environment(), BASE_ENVIRONMENT);
    let refused = rt.start_command("Sketch3D.Finish").unwrap_err();
    assert!(refused.contains("an open 3D sketch"), "{refused}");
}

#[test]
fn a_3d_sketch_that_starts_closes_the_open_2d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = sketch_tool_input_tests::open_sketch();
    assert_eq!(rt.workspace.active_environment(), SKETCH_ENVIRONMENT);
    rt.start_command("Sketch3D.Start").unwrap();
    assert_eq!(rt.workspace.active_environment(), SKETCH3_D_ENVIRONMENT);
    assert_eq!(rt.build_frame_commands().active_sketch, None);
}

#[test]
fn start_opens_the_chosen_3d_sketch_and_then_finishes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_a_sketch();
    rt.start_command("Sketch3D.Start").unwrap();
    add_line(&mut rt, 0);
    rt.start_command("Sketch3D.Start").unwrap();
    assert_eq!(rt.build_frame_commands().active_spatial_sketch, None);
    let row = rows(&mut rt).remove(0);
    choose(&mut rt, &row);
    rt.start_command("Sketch3D.Start").unwrap();
    let open = rt.build_frame_commands().active_spatial_sketch;
    assert_eq!(open, Some(row.id));
    assert_eq!(rt.status_message(), "Ready");
    assert_eq!(rows(&mut rt).len(), 1, "no second sketch");
}

#[test]
fn the_browser_opens_hides_and_deletes_the_chosen_3d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_a_sketch();
    let refused = rt.start_command("Sketch3D.Edit").unwrap_err();
    assert!(refused.contains("selected in the browser"), "{refused}");
    for sketch in 0..2 {
        rt.start_command("Sketch3D.Start").unwrap();
        add_line(&mut rt, sketch);
        rt.start_command("Sketch3D.Finish").unwrap();
    }
    let second = rows(&mut rt).remove(1);
    choose(&mut rt, &second);
    let outline = rt
        .workspace
        .item_outline(&format!("sketch:{}", second.id.0));
    assert_eq!(outline.unwrap(), [[[0., 0., 0.], [1., 2., 3.]]]);
    rt.start_command("Sketch3D.Edit").unwrap();
    assert_eq!(
        rt.build_frame_commands().active_spatial_sketch,
        Some(second.id)
    );
    let document = rt.workspace.active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::SetSketchVisibility {
        document,
        sketch: second.id,
        visible: false,
    });
    let shown: Vec<bool> = rows(&mut rt).iter().map(|row| row.visible).collect();
    assert_eq!(shown, [true, false], "{}", rt.status_message());
    let all = rt.build_frame_commands().browser.unwrap().sketches;
    let choice = GuiBrowserChoice::DeleteItems {
        sketches: all.iter().map(|row| row.id).collect(),
        features: Vec::new(),
    };
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    assert!(rows(&mut rt).is_empty(), "{}", rt.status_message());
}
