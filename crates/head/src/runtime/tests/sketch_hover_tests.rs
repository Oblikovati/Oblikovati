// SPDX-License-Identifier: GPL-2.0-only
//! The point below the pointer in an open sketch (#4430).

use super::{
    sketch_annotation_tests::dimensioned_line,
    sketch_tool_input_tests::{Runtime, click, hover},
};

fn names(rt: &Runtime) -> Vec<String> {
    let cue = rt.build_frame_commands().sketch_pick_cue;
    cue.map(|cue| cue.candidates).unwrap_or_default()
}

/// Scenario "Identify a sketch point under the pointer in Ready".
#[test]
fn a_cue_names_the_point_below_the_pointer_until_the_pointer_leaves() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    hover(&mut rt, [4.0, 1.0]);
    assert_eq!(names(&rt), ["1. Point (Sketch1)"]);
    assert!(rt.workspace.selected_sketch_entities().is_empty());
    hover(&mut rt, [1.0, 1.0]);
    assert!(names(&rt).is_empty(), "a curve has only its color");
}

#[test]
fn a_command_or_a_selection_has_no_cue_for_the_point_below_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    click(&mut rt, [1.0, 1.0]);
    let selected = names(&rt);
    hover(&mut rt, [4.0, 1.0]);
    assert_eq!(names(&rt), selected, "the cue of the selection stays");
    rt.start_command("Sketch.Line").expect("tool");
    hover(&mut rt, [4.0, 1.0]);
    assert!(names(&rt).is_empty());
}
