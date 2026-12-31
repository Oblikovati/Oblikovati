// SPDX-License-Identifier: GPL-2.0-only

//! The questions, the selection, and the typed places of Move (#4430).

use super::{
    call_wire,
    sketch_annotation_tests::dimensioned_line,
    sketch_tool_input_tests::{Runtime, entities, hover, press},
};
use oblikovati_api::wire::{METHOD_COMMANDS_EXECUTE, METHOD_SKETCH_ADD_CONSTRAINT};
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};
use oblikovati_gui::{
    GuiPrecisePoint, GuiShellAction, GuiSketchMoveAction as Action,
    GuiSketchMoveGeomPolicy as Relations, GuiSketchMoveStage as Stage, GuiTriadStep,
};
use oblikovati_viewport::ViewportPhysicalKey;
use serde_json::json;

const NEAR: f64 = 0.05;
const MIDDLE: [f64; 2] = [2.0, 1.0];
const END: [f64; 2] = [4.0, 1.0];

fn act(rt: &mut Runtime, action: Action) {
    rt.handle_shell_action(&GuiShellAction::SketchMove(action));
}

/// Move with `places` as its first clicks.
fn moving(places: &[[f64; 2]]) -> Runtime {
    let mut rt = dimensioned_line();
    act(&mut rt, Action::Start);
    for place in places {
        rt.give_sketch_point(*place, NEAR);
    }
    rt
}

/// Without a fixed start, the full line follows its end.
fn fix_start(rt: &mut Runtime) {
    let near = rt.workspace.sketch_entities_near([0.0, 1.0], NEAR);
    let (start, _) = near.first().expect("the start of the line");
    let fix = json!({"sketchIndex": 0, "kind": "fix", "entities": [start]});
    call_wire(rt, METHOD_SKETCH_ADD_CONSTRAINT, fix);
}

fn stage(rt: &Runtime) -> Option<Stage> {
    let shown = rt.build_frame_commands().sketch_move;
    shown.map(|status| status.stage)
}

fn line_is_at(rt: &mut Runtime, ends: [[f64; 2]; 2]) {
    let line = entities(rt, "line")[0]["points"].clone();
    for (end, place) in ends.iter().enumerate() {
        for axis in [0, 1] {
            let at = line[end][axis].as_f64().expect("a coordinate");
            assert!((at - place[axis]).abs() < 1.0e-6, "{line}: {ends:?}");
        }
    }
}

/// `sketch/fix-05`: No holds for this move, also when the user stops the question for later.
#[test]
fn no_refuses_the_move_although_the_question_is_suppressed() {
    let mut rt = dimensioned_line();
    fix_start(&mut rt);
    act(&mut rt, Action::Start);
    for place in [MIDDLE, MIDDLE] {
        rt.give_sketch_point(place, NEAR);
    }
    let before = entities(&mut rt, "line");
    assert_eq!(stage(&rt), Some(Stage::ConfirmConstraintRemoval));
    rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
        prompt: ApplicationPrompt::RemoveSketchConstraintsOnMove,
        frequency: PromptFrequency::SuppressForSession,
    });
    act(&mut rt, Action::RespondConstraintRemoval(false));
    assert_eq!(stage(&rt), Some(Stage::Target));
    rt.give_sketch_point([2.0, 3.0], NEAR);
    assert_eq!(stage(&rt), Some(Stage::ConstrainedRejection));
    assert_eq!(entities(&mut rt, "line"), before);
}

/// Fix-09: the lock goes away with Yes, and not only after the end point. No keeps it.
#[test]
fn the_mark_of_a_removed_relation_goes_away_with_the_answer() {
    let _lease = crate::test_context::acquire();
    for confirm in [true, false] {
        let mut rt = dimensioned_line();
        fix_start(&mut rt);
        call_wire(
            &mut rt,
            METHOD_COMMANDS_EXECUTE,
            json!({"id": "Sketch.ShowAllConstraints"}),
        );
        act(&mut rt, Action::Start);
        rt.give_sketch_point(MIDDLE, NEAR);
        rt.give_sketch_point(MIDDLE, NEAR);
        rt.refresh_sketch_annotations();
        let marks = rt.sketch_relation_glyphs().len();
        assert!(marks > 0, "the lock is visible");
        act(&mut rt, Action::RespondConstraintRemoval(confirm));
        let left = rt.sketch_relation_glyphs().len();
        assert_eq!(left < marks, confirm, "{left} of {marks} marks");
        act(&mut rt, Action::Done);
        assert_eq!(rt.sketch_relation_glyphs().len(), marks, "nothing moved");
    }
}

#[test]
fn a_whole_line_moves_without_a_question_although_it_has_relations() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[MIDDLE, END]);
    assert_eq!(stage(&rt), Some(Stage::Target));
    rt.give_sketch_point([5.0, 3.0], NEAR);
    assert_eq!(stage(&rt), Some(Stage::Geometry));
    line_is_at(&mut rt, [[1.0, 3.0], [5.0, 3.0]]);
}

/// Move-27: the dimension stops the end of the line, thus Move asks for the dimension.
#[test]
fn move_asks_to_relax_a_dimension_and_not_to_remove_a_relation() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[]);
    fix_start(&mut rt);
    rt.give_sketch_point(END, NEAR);
    rt.give_sketch_point(END, NEAR);
    assert_eq!(stage(&rt), Some(Stage::ConfirmDimRelax));
    act(&mut rt, Action::RespondDimRelax(true));
    assert_eq!(stage(&rt), Some(Stage::Target));
    rt.give_sketch_point([5.0, 1.0], NEAR);
    line_is_at(&mut rt, [[0.0, 1.0], [5.0, 1.0]]);
}

#[test]
fn move_does_not_ask_for_a_relation_that_the_policy_keeps() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[]);
    fix_start(&mut rt);
    act(&mut rt, Action::SetGeomPolicy(Relations::Never));
    act(
        &mut rt,
        Action::SetDimPolicy(oblikovati_gui::GuiSketchMoveDimPolicy::Never),
    );
    rt.give_sketch_point(END, NEAR);
    rt.give_sketch_point(END, NEAR);
    assert_eq!(stage(&rt), Some(Stage::Target));
}

/// Move-25: a click near a sketch point takes the exact point.
#[test]
fn the_base_point_and_the_end_point_snap_to_sketch_points() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[MIDDLE, [3.97, 1.02], [0.03, 0.98]]);
    line_is_at(&mut rt, [[-4.0, 1.0], [0.0, 1.0]]);
}

/// Move-30: the user sees which geometry Move has.
#[test]
fn the_geometry_of_move_is_the_selection_until_move_ends() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[MIDDLE]);
    assert_eq!(rt.workspace.selected_sketch_entities().len(), 1);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert_eq!(stage(&rt), None);
    assert!(rt.workspace.selected_sketch_entities().is_empty());
    assert_eq!(rt.status_message(), "Ready");
}

/// Move-06: a typed end point starts at the base point, in the unit of the document.
#[test]
fn a_typed_end_point_is_a_displacement_from_the_base_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[]);
    let typed = |rt: &mut Runtime| {
        rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(GuiPrecisePoint {
            at: [10.0, 0.0],
            from_triad: true,
        }));
    };
    typed(&mut rt);
    assert!(rt.status_message().contains("select the geometry first"));
    rt.give_sketch_point(MIDDLE, NEAR);
    rt.give_sketch_point(END, NEAR);
    typed(&mut rt);
    line_is_at(&mut rt, [[1.0, 1.0], [5.0, 1.0]]);
}

/// Move-26: a new Move has the settings of the last one, but no geometry.
#[test]
fn the_settings_stay_for_the_next_move() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[]);
    act(&mut rt, Action::SetOptimizeSingle(false));
    act(&mut rt, Action::SetGeomPolicy(Relations::Always));
    rt.give_sketch_point(MIDDLE, NEAR);
    act(&mut rt, Action::Done);
    act(&mut rt, Action::Start);
    let status = rt.build_frame_commands().sketch_move.expect("Move");
    assert_eq!((status.stage, status.selection_count), (Stage::Geometry, 0));
    assert_eq!(status.geom_policy, Relations::Always);
    assert!(!status.optimize_single);
}

/// Move-14: the triad is at the geometry, and then at the base point; Absolute needs its reset.
#[test]
fn the_triad_follows_the_steps_of_move() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[]);
    let triad = |rt: &Runtime| rt.build_frame_commands().sketch_triad.expect("a triad");
    let first = triad(&rt);
    rt.give_sketch_point(MIDDLE, NEAR);
    let at_line = triad(&rt);
    assert_ne!(first.center, at_line.center);
    rt.handle_shell_action(&GuiShellAction::PreciseTriad(GuiTriadStep::Reset));
    let reset = triad(&rt);
    assert_eq!((reset.center, reset.step), (first.center, at_line.step));
    rt.give_sketch_point(END, NEAR);
    let at_end = triad(&rt);
    assert!(at_end.step > reset.step && at_end.center[0] > at_line.center[0]);
}

/// The number of strokes of the preview with the pointer at `at`.
fn strokes_at(rt: &mut Runtime, at: [f64; 2]) -> usize {
    hover(rt, at);
    rt.refresh_sketch_preview();
    let shown = rt.take_sketch_preview().flatten().expect("new strokes");
    let color = oblikovati_api::types::Rgba::default();
    shown.sample_preview(0.01, &color).expect("strokes").len()
}

/// Fix-09: after the base point, the view shows the geometry at the pointer.
#[test]
fn the_moved_geometry_follows_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving(&[MIDDLE]);
    assert_eq!(stage(&rt), Some(Stage::Base));
    let before = strokes_at(&mut rt, [1.0, 2.0]);
    rt.give_sketch_point(MIDDLE, NEAR);
    assert_eq!(stage(&rt), Some(Stage::Target));
    assert!(strokes_at(&mut rt, [1.2, 2.2]) > before);
}
