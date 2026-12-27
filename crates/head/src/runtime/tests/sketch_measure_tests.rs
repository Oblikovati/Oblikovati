// SPDX-License-Identifier: GPL-2.0-only

//! Measure takes the clicks in the open sketch, and its panel shows the report (#4430).

use super::{
    sketch_annotation_tests::dimensioned_line,
    sketch_tool_input_tests::{Runtime, click, entities, frame, press},
};
use oblikovati_gui::{GuiMeasureChoice, GuiShellAction};
use oblikovati_viewport::ViewportPhysicalKey;

fn rows(rt: &Runtime) -> Option<Vec<String>> {
    let panel = rt.build_frame_commands().measure_panel;
    panel.map(|panel| panel.rows)
}

fn measuring() -> Runtime {
    let mut rt = dimensioned_line();
    rt.start_command("Inspect.Measure").expect("measure");
    assert_eq!(rows(&rt), Some(Vec::new()));
    rt
}

#[test]
fn a_click_measures_and_does_not_show_the_cue() {
    let _lease = crate::test_context::acquire();
    let mut rt = measuring();
    click(&mut rt, [4.0, 1.0]);
    let shown = rows(&rt).expect("panel");
    assert_eq!(shown[0], "Selection 1: Point");
    assert_eq!(rt.build_frame_commands().sketch_pick_cue, None);
    let action = GuiShellAction::Measure(GuiMeasureChoice::ClearSelections);
    rt.handle_shell_action(&action);
    assert_eq!(rows(&rt), Some(Vec::new()));
    rt.handle_shell_action(&GuiShellAction::Measure(GuiMeasureChoice::Done));
    assert_eq!(rows(&rt), None);
}

#[test]
fn escape_or_a_tool_ends_measure() {
    let _lease = crate::test_context::acquire();
    let mut rt = measuring();
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert_eq!(rows(&rt), None);
    rt.start_command("Inspect.Measure").expect("measure");
    rt.start_command("Sketch.Line").expect("line");
    assert_eq!(rows(&rt), None);
    rt.start_command("Inspect.Measure").expect("measure");
    assert!(rt.workspace.repl().active_tool().is_none());
    assert_eq!(rows(&rt), Some(Vec::new()));
}

#[test]
fn an_undo_of_the_measured_item_empties_the_report() {
    let _lease = crate::test_context::acquire();
    let mut rt = measuring();
    click(&mut rt, [4.0, 1.0]);
    while !entities(&mut rt, "line").is_empty() {
        rt.start_command("Edit.Undo").expect("undo");
    }
    frame(&mut rt);
    assert_eq!(rows(&rt), Some(Vec::new()));
}
