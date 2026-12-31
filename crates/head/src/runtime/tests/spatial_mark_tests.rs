// SPDX-License-Identifier: GPL-2.0-only
//! The relation marks of the open 3D sketch (#4431).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box},
};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiConstraintFilters, GuiPickCueChoice, GuiShellAction};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Two parallel lines beside the box; the second one is also fixed.
fn runtime_with_relations() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    for x in [3.0, 4.0] {
        let points = json!([[x, -1.0, 0.0], [x, 2.0, 0.0]]);
        let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
        call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
    }
    let reply = call_wire(
        &mut rt,
        METHOD_SKETCH3_D_ENTITIES,
        json!({"sketchIndex": 0}),
    );
    let entities = reply["entities"].as_array().expect("entities");
    let lines = entities.iter().filter(|it| it["kind"] == "line");
    let lines: Vec<_> = lines.map(|it| it["id"].clone()).collect();
    for (kind, items) in [("parallel", json!(lines)), ("ground", json!([lines[1]]))] {
        let relation = json!({"sketchIndex": 0, "kind": kind, "entities": items});
        call_wire(&mut rt, METHOD_SKETCH3_D_ADD_CONSTRAINT, relation);
    }
    frame(&mut rt);
    rt
}

fn marks(rt: &mut Runtime) -> Vec<String> {
    frame(rt);
    let glyphs = rt.build_frame_commands().constraint_glyphs;
    glyphs.into_iter().map(|glyph| glyph.text).collect()
}

fn act(rt: &mut Runtime, action: GuiShellAction) {
    assert!(rt.try_prompt_modal_shell_action(&action), "{action:?}");
}

#[test]
fn show_constraints_shows_the_marks_of_the_item_that_the_user_clicks() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    assert!(marks(&mut rt).is_empty());
    rt.start_command("Sketch3D.ShowConstraints").expect("start");
    let prompt = "Select curve or point to show constraints";
    assert_eq!(rt.status_message(), prompt);
    click_at(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.status_message(), "1 constraints");
    assert_eq!(marks(&mut rt), ["//", "//"], "one mark on each line");
    assert!(rt.end_spatial_marks());
    assert_eq!(rt.status_message(), "Ready");
    click_at(&mut rt, [4.0, 1.0]);
    assert_eq!(marks(&mut rt).len(), 2, "the command does not run now");
}

#[test]
fn one_mark_hides_and_all_marks_come_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(true));
    assert_eq!(marks(&mut rt), ["Fix", "//", "//"]);
    let fix = rt.build_frame_commands().constraint_glyphs[0].constraint;
    act(&mut rt, GuiShellAction::HideSketchConstraint(fix.0));
    assert_eq!(marks(&mut rt), ["//", "//"]);
    rt.start_command("Sketch3D.ShowAllConstraints").expect("F8");
    assert_eq!(marks(&mut rt).len(), 3);
    rt.start_command("Sketch3D.HideAllConstraints").expect("F9");
    assert!(marks(&mut rt).is_empty());
}

#[test]
fn the_filters_hide_types_of_marks_and_stay_for_the_next_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(true));
    rt.start_command("Sketch3D.ConstraintVisibility")
        .expect("dialog");
    let shown = rt.build_frame_commands().constraint_filters;
    assert_eq!(shown, Some(GuiConstraintFilters::default()));
    let none = GuiConstraintFilters::none();
    act(&mut rt, GuiShellAction::SetConstraintFilters(none));
    assert!(marks(&mut rt).is_empty());
    act(&mut rt, GuiShellAction::CloseConstraintFilters);
    assert_eq!(rt.build_frame_commands().constraint_filters, None);
    rt.start_command("Sketch3D.Finish").expect("finish");
    rt.start_command("Sketch3D.Start").expect("next sketch");
    rt.start_command("Sketch3D.ConstraintVisibility")
        .expect("dialog");
    assert_eq!(rt.build_frame_commands().constraint_filters, Some(none));
}

#[test]
fn a_click_on_a_mark_selects_it_and_outlines_its_curves() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(true));
    frame(&mut rt);
    let mark = rt.frame.marks.shown[0];
    let [left, top, right, bottom] = mark.bounds;
    let middle = [(left + right) / 2.0, (top + bottom) / 2.0].map(|side| side as i32);
    let selects = |rt: &mut Runtime, at| rt.select_in_spatial_sketch(at, ClickMode::Replace);
    assert_eq!(selects(&mut rt, middle), Ok(true));
    let glyphs = rt.build_frame_commands().constraint_glyphs;
    assert!(glyphs[0].selected && !glyphs[1].selected);
    assert_eq!(rt.items_of_spatial_mark().map(|items| items.len()), Some(1));
    let rows = rt.spatial_mark_rows();
    assert_eq!(rows.last().expect("row").label, "Hide All Constraints");
    assert_eq!(selects(&mut rt, [1, 1]), Ok(false));
    assert_eq!(rt.selected_spatial_mark(), None);
}

/// The first line of the 3D sketch with a length of 30 mm.
fn runtime_with_a_length() -> (Runtime, u64) {
    let mut rt = runtime_with_relations();
    let sketch = json!({"sketchIndex": 0});
    let entities = call_wire(&mut rt, METHOD_SKETCH3_D_ENTITIES, sketch);
    let entities = entities["entities"].as_array().expect("entities").clone();
    let line = entities.iter().find(|it| it["kind"] == "line");
    let length = json!({"sketchIndex": 0, "kind": "lineLength",
        "entities": [line.expect("line")["id"]], "expression": "30 mm"});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_DIMENSION, length);
    frame(&mut rt);
    let labels = rt.build_frame_commands().dimension_labels;
    let [label] = labels.as_slice() else {
        panic!("expected one label, got {labels:?}");
    };
    assert_eq!(label.text, "30");
    (rt, label.edit.as_ref().expect("click target").constraint)
}

#[test]
fn a_click_on_the_text_of_a_3d_dimension_selects_its_label() {
    let _lease = crate::test_context::acquire();
    let (mut rt, length) = runtime_with_a_length();
    let marks = rt.frame.marks.shown.iter();
    let text = marks.copied().find(|mark| mark.dimension).expect("text");
    let [left, top, right, bottom] = text.bounds;
    let middle = [(left + right) / 2.0, (top + bottom) / 2.0].map(|side| side as i32);
    let picked = rt.select_in_spatial_sketch(middle, ClickMode::Replace);
    assert_eq!(picked, Ok(true));
    assert_eq!(
        rt.selected_model_items(),
        [format!("occurrence:dim:{length}")]
    );
    let commands = rt.build_frame_commands();
    let selected: Vec<_> = commands.selected_sketch_dimensions.iter().collect();
    assert_eq!((selected.len(), selected[0].1), (1, length));
    let cue = commands.sketch_pick_cue.expect("cue");
    assert_eq!(cue.candidates[0], "1. Constraint");
}

#[test]
fn an_extension_line_comes_after_the_point_and_the_curve_where_it_starts() {
    let _lease = crate::test_context::acquire();
    let (mut rt, length) = runtime_with_a_length();
    let at = rt.view_pixel([3.0, -1.0, 0.0]).expect("pixel");
    let picked = rt.select_in_spatial_sketch(at, ClickMode::Replace);
    assert_eq!(picked, Ok(true));
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("cue");
    let expected = [
        "1. Point (3D Sketch1)",
        "2. Curve (3D Sketch1)",
        "3. Constraint",
    ];
    assert_eq!(cue.candidates, expected);
    let choose = GuiShellAction::SketchPickCue(GuiPickCueChoice::Choose(2));
    rt.run_action(&choose).expect("choose");
    assert_eq!(
        rt.selected_model_items(),
        [format!("occurrence:dim:{length}")]
    );
}

#[test]
fn a_coincident_relation_outlines_its_point_and_not_its_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    let sketch = json!({"sketchIndex": 0});
    let rows = call_wire(&mut rt, METHOD_SKETCH3_D_ENTITIES, sketch);
    let rows = rows["entities"].as_array().expect("entities").clone();
    let of_kind = |kind: &str| -> Vec<_> {
        let rows = rows.iter().filter(|row| row["kind"] == kind);
        rows.map(|row| row["id"].clone()).collect()
    };
    let (ends, lines) = (of_kind("point"), of_kind("line"));
    let point = json!({"sketchIndex": 0, "kind": "coincident", "entities": [ends[0], lines[1]]});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_CONSTRAINT, point);
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(true));
    frame(&mut rt);
    let glyphs = rt.build_frame_commands().constraint_glyphs;
    let mark = glyphs.iter().find(|glyph| glyph.text == "C").expect("mark");
    rt.choose_spatial_mark(mark.constraint.0);
    let outlined = rt.items_of_spatial_mark();
    assert_eq!(outlined, Some(vec![format!("point:{}", ends[0])]));
}

/// The pointer moves to `at`, and the view gets the strokes for the item there.
fn hover(rt: &mut Runtime, at: [i32; 2]) -> usize {
    let motion = ViewportInput::Motion {
        position: at,
        modifiers: ViewportModifiers::default(),
    };
    rt.push_viewport_event(ViewportEvent::Input(motion));
    frame(rt);
    rt.take_sketch_overlay();
    rt.frame.sketches.hover.strokes().len()
}

#[test]
fn the_curve_below_the_pointer_has_hover_strokes_until_the_pointer_leaves() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    let at = rt.view_pixel([3.0, 1.2, 0.0]).expect("pixel");
    assert_eq!(hover(&mut rt, at), 1);
    assert!(
        rt.take_sketch_overlay().is_none(),
        "the pointer did not move"
    );
    assert_eq!(hover(&mut rt, [at[0], at[1] + 1]), 1);
    assert!(rt.take_sketch_overlay().is_none(), "the same curve");
    rt.frame.popup_open = true;
    rt.note_cursor([1, 1]);
    assert!(!rt.refresh_spatial_hover(), "a menu keeps the item");
    rt.frame.popup_open = false;
    assert!(rt.refresh_spatial_hover());
    assert!(rt.frame.sketches.hover.strokes().is_empty());
}

#[test]
fn a_mark_below_the_pointer_shows_its_curves_that_are_not_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(true));
    frame(&mut rt);
    let [left, top, right, bottom] = rt.frame.marks.shown[0].bounds;
    let middle = [(left + right) / 2.0, (top + bottom) / 2.0].map(|side| side as i32);
    assert_eq!(hover(&mut rt, middle), 1);
    let mark = rt.hovered_spatial_mark().expect("mark");
    let glyphs = rt.build_frame_commands().constraint_glyphs;
    let hovered = glyphs.iter().filter(|glyph| glyph.hovered);
    assert!(hovered.map(|glyph| glyph.constraint.0).eq([mark]));
    rt.choose_spatial_mark(mark);
    assert_eq!(hover(&mut rt, middle), 0, "the selection color stays");
}

#[test]
fn a_curve_of_a_closed_3d_sketch_has_hover_strokes_and_the_box_has_none() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    rt.start_command("Sketch3D.Finish").expect("finish");
    frame(&mut rt);
    let line = rt.view_pixel([3.0, 1.2, 0.0]).expect("pixel");
    assert_eq!(hover(&mut rt, line), 1);
    assert!(rt.frame.last_model_pick.is_none(), "the search is no pick");
    let face = rt.view_pixel([1.0, 0.5, 0.5]).expect("pixel");
    assert_eq!(hover(&mut rt, face), 0);
}

#[test]
fn an_empty_sketch_has_no_item_to_choose() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let refused = rt.start_command("Sketch3D.ShowConstraints").unwrap_err();
    assert!(refused.contains("expected an open 3D sketch"), "{refused}");
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    rt.start_command("Sketch3D.ShowConstraints").expect("start");
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn the_cue_offers_the_mark_the_point_and_the_curve_at_the_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(true));
    frame(&mut rt);
    let at = rt.view_pixel([4.0, 2.0, 0.0]).expect("pixel");
    assert_eq!(
        rt.select_in_spatial_sketch(at, ClickMode::Replace),
        Ok(true)
    );
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("cue");
    assert_eq!(
        cue.candidates,
        ["1. Point (3D Sketch1)", "2. Curve (3D Sketch1)"]
    );
    assert!(rt.selected_model_items()[0].starts_with("point:"));
    let choose = GuiShellAction::SketchPickCue(GuiPickCueChoice::Choose(1));
    rt.run_action(&choose).expect("choose");
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("cue");
    assert_eq!(cue.active, 1);
    assert!(rt.selected_model_items()[0].starts_with("entity:"));
    rt.run_action(&GuiShellAction::SketchPickCue(GuiPickCueChoice::ShowList(
        true,
    )))
    .expect("list");
    assert!(rt.close_spatial_pick_list() && !rt.close_spatial_pick_list());
}

#[test]
fn the_menu_of_a_fixed_line_removes_only_its_fix() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(true));
    frame(&mut rt);
    let at = rt.view_pixel([4.0, 1.2, 0.0]).expect("pixel");
    assert_eq!(rt.select_in_spatial_sketch(at, ClickMode::Keep), Ok(true));
    let rows = rt.spatial_mark_rows();
    let labels: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(
        labels[..3],
        [
            "Show Constraints",
            "Remove Fix Constraints",
            "Delete Constraints"
        ]
    );
    rt.run_action(&rows[1].action).expect("remove Fix");
    assert_eq!(rt.status_message(), "Deleted 1 constraint");
    assert_eq!(marks(&mut rt), ["//", "//"]);
    let refused = rt.remove_relations(&[999]).expect_err("no such relation");
    assert!(refused.contains("999"), "{refused}");
}

#[test]
fn the_menu_on_empty_space_is_for_the_selected_mark() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    let relation = rt.spatial_relation_rows().next().expect("a relation").0;
    rt.choose_spatial_mark(relation);
    let empty = rt.select_in_spatial_sketch([1, 1], ClickMode::Keep);
    assert_eq!(empty, Ok(false));
    let labels: Vec<_> = rt
        .spatial_mark_rows()
        .into_iter()
        .map(|row| row.label)
        .collect();
    assert_eq!(labels[..2], ["Hide", "Delete"]);
    act(&mut rt, GuiShellAction::SetSketchConstraintMarks(false));
    assert_eq!(rt.selected_spatial_mark(), None);
}

#[test]
fn show_constraints_outlines_the_two_related_lines() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_relations();
    rt.start_command("Sketch3D.ShowConstraints").expect("start");
    click_at(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.items_of_spatial_mark().expect("lines").len(), 2);
    assert!(rt.end_spatial_marks());
    assert_eq!(rt.items_of_spatial_mark(), None);
}

/// The rows started the tools that draw a new spline (#4430).
#[test]
fn the_menu_of_a_spline_changes_its_kind() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let points = json!([[4.0, 0.0, 0.0], [5.0, 1.0, 0.0], [6.0, 0.0, 0.0]]);
    let spline = json!({"sketchIndex": 0, "kind": "spline", "points": points});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, spline);
    frame(&mut rt);
    let at = rt.view_pixel([5.0, 1.0, 0.0]).expect("pixel");
    assert_eq!(
        rt.select_in_spatial_sketch(at, ClickMode::Replace),
        Ok(true)
    );
    if rt.selected_model_items()[0].starts_with("point:") {
        let curve = GuiShellAction::SketchPickCue(GuiPickCueChoice::Choose(1));
        rt.run_action(&curve).expect("the curve");
    }
    for (label, next) in [
        ("Convert to CV Spline", "Convert to Interpolation"),
        ("Convert to Interpolation", "Convert to CV Spline"),
    ] {
        let rows = rt.spatial_mark_rows();
        let row = rows.iter().find(|row| row.label == label).expect(label);
        rt.run_action(&row.action.clone()).expect(label);
        assert!(rt.active_sketch3d_panel().is_none(), "{label}: no tool");
        let rows = rt.spatial_mark_rows();
        assert!(rows.iter().any(|row| row.label == next), "{label}");
    }
}
