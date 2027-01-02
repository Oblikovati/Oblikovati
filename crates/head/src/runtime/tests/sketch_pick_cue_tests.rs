// SPDX-License-Identifier: GPL-2.0-only

//! The cue beside a click names the selected item, and its list selects the others (#4430).

use super::{
    call_wire,
    sketch_annotation_tests::dimensioned_line,
    sketch_marks_tests::{center, mark, marked_line},
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, pixel, press},
    viewport_menu_tests::right_click,
};
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_ADD_ENTITY,
};
use oblikovati_gui::{GuiPickCueChoice, GuiShellAction, GuiSketchMoveStage, GuiSketchPickCue};
use oblikovati_viewport::ViewportPhysicalKey;
use serde_json::json;

fn cue(rt: &Runtime) -> Option<GuiSketchPickCue> {
    rt.build_frame_commands().sketch_pick_cue
}

fn give(rt: &mut Runtime, choice: GuiPickCueChoice) {
    rt.handle_shell_action(&GuiShellAction::SketchPickCue(choice));
    frame(rt);
}

/// A click on the end of the line, where a point covers the line.
fn picked_end() -> Runtime {
    let mut rt = dimensioned_line();
    click(&mut rt, [4.0, 1.0]);
    rt
}

#[test]
fn a_click_on_an_end_names_the_point_and_offers_the_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_end();
    let shown = cue(&rt).expect("a cue beside the click");
    assert_eq!(
        shown.candidates,
        ["1. Point (Sketch1)", "2. Curve (Sketch1)"]
    );
    assert_eq!((shown.active, shown.list_open), (0, false));
    let point = rt.workspace.selected_sketch_entities();
    give(&mut rt, GuiPickCueChoice::ShowList(true));
    assert!(cue(&rt).expect("cue").list_open);
    give(&mut rt, GuiPickCueChoice::Choose(1));
    let shown = cue(&rt).expect("cue");
    assert_eq!((shown.active, shown.list_open), (1, false));
    let line = rt.workspace.selected_sketch_entities();
    assert_eq!((point.len(), line.len()), (1, 1));
    assert_ne!(point, line);
}

/// Scenario "Switch selection from an arc radius dimension to its curve".
#[test]
fn a_click_on_the_line_of_a_dimension_selects_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    click(&mut rt, [0.4, 2.0]);
    assert_eq!(rt.workspace.selected_sketch_constraints().len(), 1);
    let shown = cue(&rt).expect("a cue beside the click");
    assert_eq!(shown.candidates, ["1. Dimension"]);
}

/// Scenario "Right-click an arc radius dimension while a separate ellipse relation is selected"
/// (#4430): the right click is on the line, not on the text.
#[test]
fn a_right_click_on_the_line_of_a_dimension_selects_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    click(&mut rt, [1.0, 1.0]);
    let line = pixel(&rt, [0.4, 2.0]);
    right_click(&mut rt, line);
    assert_eq!(rt.workspace.selected_sketch_constraints().len(), 1);
    assert!(rt.workspace.selected_sketch_entities().is_empty());
}

/// Scenario "Pick a planar length dimension by its graphic components": the left extension line goes
/// from the line at y = 1 to the dimension line at y = 2.
#[test]
fn a_click_on_an_extension_line_selects_the_dimension_and_its_start_the_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    click(&mut rt, [0.0, 1.6]);
    assert_eq!(rt.workspace.selected_sketch_constraints().len(), 1);
    click(&mut rt, [0.0, 1.0]);
    assert!(rt.workspace.selected_sketch_constraints().is_empty());
    assert_eq!(rt.workspace.selected_sketch_entities().len(), 1);
}

/// The menu of a point offers the line below it, and a free place has nothing else to offer.
#[test]
fn a_right_click_on_an_end_offers_the_line_in_select_other() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    let end = pixel(&rt, [4.0, 1.0]);
    right_click(&mut rt, end);
    let point = rt.workspace.selected_sketch_entities();
    let other = rt.select_other_group().expect("another item at the click");
    assert_eq!(other.rows.len(), 1);
    assert_eq!(other.rows[0].label, "Curve (Sketch1)");
    rt.handle_shell_action(&other.rows[0].action);
    frame(&mut rt);
    let line = rt.workspace.selected_sketch_entities();
    assert_eq!((point.len(), line.len()), (1, 1));
    assert_ne!(point, line);
    rt.close_viewport_menu();
    let middle = pixel(&rt, [1.0, 1.0]);
    right_click(&mut rt, middle);
    assert_eq!(rt.select_other_group(), None);
}

/// Scenario "Dismiss the crossing curve chooser in two stages" (#4430): the item stays selected when
/// its cue goes away.
#[test]
fn escape_closes_the_list_then_the_cue_and_then_clears_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_end();
    give(&mut rt, GuiPickCueChoice::ShowList(true));
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(!cue(&rt).expect("the selection stays").list_open);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert_eq!(cue(&rt), None);
    assert_eq!(rt.workspace.selected_sketch_entities().len(), 1);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(rt.workspace.selected_sketch_entities().is_empty());
}

/// Scenario "Choose an arc or its radius dimension at their overlap" (#4430): the leader goes from
/// the text to the circle.
#[test]
fn a_click_where_a_leader_meets_its_curve_selects_the_dimension() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let circle =
        json!({"sketchIndex": 0, "kind": "circle", "points": [[0.0, 0.0]], "radius": "10 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    let id = entities(&mut rt, "circle")[0]["id"].clone();
    let size = json!({"sketchIndex": 0, "kind": "radius", "entities": [id],
        "expression": "10 mm", "textPoint": [2.0, 0.0]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, size);
    frame(&mut rt);
    click(&mut rt, [1.0, 0.0]);
    let shown = cue(&rt).expect("a cue beside the click");
    assert_eq!(shown.candidates[shown.active], "1. Dimension");
    click(&mut rt, [-1.0, 0.0]);
    assert_eq!(rt.workspace.selected_sketch_entities().len(), 1);
}

#[test]
fn a_tool_removes_the_cue() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_end();
    rt.start_command("Sketch.Trim").expect("tool");
    assert_eq!(cue(&rt), None);
}

#[test]
fn a_click_on_nothing_removes_the_cue_and_its_candidates() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_end();
    click(&mut rt, [4.0, 3.0]);
    assert_eq!(cue(&rt), None);
    give(&mut rt, GuiPickCueChoice::Choose(0));
    let refused = "sketch candidate 0: expected a number below 0";
    assert!(
        rt.status_message().contains(refused),
        "{}",
        rt.status_message()
    );
}

#[test]
fn a_relation_mark_is_a_constraint_and_does_not_cover_the_sketch_for_a_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let place = center(mark(&rt, "H"));
    assert!(!rt.pixel_is_over_ui(place), "a tool gets this click");
    assert!(rt.try_route_sketch_click(place, false));
    let shown = cue(&rt).expect("cue");
    assert_eq!(shown.candidates[shown.active], "1. Constraint");
}

/// Two lines that a Coincident relation joins at (2.1, 0), and no selection.
fn joined_lines() -> Runtime {
    let mut rt = open_sketch();
    for points in [[[0.0, 0.0], [2.0, 0.0]], [[2.2, 0.0], [2.2, 2.0]]] {
        let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    frame(&mut rt);
    let ends = [[2.0, 0.0], [2.2, 0.0]].map(|place| {
        click(&mut rt, place);
        rt.workspace.selected_sketch_entities()[0]
    });
    let joint = json!({"sketchIndex": 0, "kind": "coincident", "entities": ends});
    call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, joint);
    rt.workspace.clear_selection();
    frame(&mut rt);
    rt
}

/// Scenario "Open context actions for a hidden planar junction coincidence" (#4430).
#[test]
fn a_hidden_coincident_relation_is_one_candidate_at_its_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = joined_lines();
    for command in ["Sketch.ShowAllConstraints", "Sketch.HideAllConstraints"] {
        rt.start_command(command).expect(command);
        frame(&mut rt);
        click(&mut rt, [2.1, 0.0]);
        let names = cue(&rt).expect("cue").candidates;
        let relations = names.iter().filter(|name| name.ends_with(". Constraint"));
        assert_eq!(relations.count(), 1, "{command}: {names:?}");
    }
}

/// A drawn rectangle from (1, 1) to (4, 3) cm without visible marks.
fn with_hidden_marks() -> Runtime {
    let mut rt = open_sketch();
    rt.start_command("Sketch.Rectangle").expect("tool");
    frame(&mut rt);
    click(&mut rt, [1.0, 1.0]);
    click(&mut rt, [4.0, 3.0]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    rt.start_command("Sketch.HideAllConstraints").expect("hide");
    frame(&mut rt);
    rt
}

/// Scenario "Choose a constraint at a planar rectangle corner with glyphs hidden" (#4405): the sides
/// have one common point, thus the corner has no Coincident relation.
#[test]
fn a_corner_of_a_drawn_rectangle_offers_one_relation_of_its_sides() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_hidden_marks();
    click(&mut rt, [1.0, 3.0]);
    let names = cue(&rt).expect("cue").candidates;
    let wanted = [
        "1. Point (Sketch1)",
        "2. Constraint",
        "3. Curve (Sketch1)",
        "4. Curve (Sketch1)",
    ];
    assert_eq!(names, wanted);
    give(&mut rt, GuiPickCueChoice::Choose(1));
    assert_eq!(rt.workspace.selected_sketch_constraints().len(), 1);
}

/// Scenario "Choose an adjoining planar curve at a rectangle corner" (#4405): the click is a part of
/// a pixel nearer to one of the sides, and this must not change their order.
#[test]
fn the_newest_side_of_a_corner_comes_first() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_hidden_marks();
    for beside in [[1.04, 3.0], [1.0, 2.96]] {
        click(&mut rt, beside);
        let [third, fourth] = [2, 3].map(|row| {
            give(&mut rt, GuiPickCueChoice::Choose(row));
            rt.workspace.selected_sketch_entities()
        });
        assert!(
            third.len() == 1 && third > fourth,
            "{beside:?}: {third:?}, {fourth:?}"
        );
    }
}

/// Scenario "Pick and clear a rectangle edge in an editable sketch" (#4405).
#[test]
fn a_mark_on_the_middle_of_a_side_is_offered_after_the_side() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_hidden_marks();
    click(&mut rt, [2.5, 1.0]);
    let names = cue(&rt).expect("cue").candidates;
    assert_eq!(
        names.last().map(String::as_str),
        Some("2. Constraint"),
        "{names:?}"
    );
    assert!(rt.workspace.selected_sketch_constraints().is_empty());
}

#[test]
fn a_hidden_coincident_relation_offers_hide_and_a_gray_delete() {
    let _lease = crate::test_context::acquire();
    let mut rt = joined_lines();
    rt.start_command("Sketch.HideAllConstraints").expect("hide");
    frame(&mut rt);
    click(&mut rt, [2.1, 0.0]);
    let names = cue(&rt).expect("cue").candidates;
    let relation = names.iter().position(|name| name.ends_with(". Constraint"));
    give(
        &mut rt,
        GuiPickCueChoice::Choose(relation.expect("relation")),
    );
    let free = pixel(&rt, [0.5, 1.5]);
    right_click(&mut rt, free);
    let rows = rt.viewport_menu().expect("menu").rows;
    let enabled = |label: &str| {
        rows.iter()
            .find(|row| row.label == label)
            .map(|row| row.enabled)
    };
    assert_eq!(
        (enabled("Hide"), enabled("Delete")),
        (Some(true), Some(false))
    );
}

#[test]
fn the_dimension_tool_names_its_pick_and_takes_the_other_candidate() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    rt.start_command("Sketch.Dimension").expect("tool");
    frame(&mut rt);
    click(&mut rt, [4.0, 1.0]);
    let shown = cue(&rt).expect("a cue for the pick of the tool");
    assert_eq!(shown.candidates[shown.active], "1. Point (Sketch1)");
    let point = rt.sketch_picks("entities");
    give(&mut rt, GuiPickCueChoice::Choose(1));
    let shown = cue(&rt).expect("cue");
    assert_eq!(shown.candidates[shown.active], "2. Curve (Sketch1)");
    let line = rt.sketch_picks("entities");
    assert_eq!((point.len(), line.len()), (1, 1));
    assert_ne!(point, line);
}

#[test]
fn clicking_line_midpoint_names_middle_point_and_escape_clears_endpoint_pick_first() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    rt.start_command("Sketch.Dimension").expect("tool");
    frame(&mut rt);
    // Line runs from (0, 1) to (4, 1), so its midpoint is (2, 1).
    click(&mut rt, [2.0, 1.0]);
    let shown = cue(&rt).expect("midpoint pick cue");
    assert_eq!(shown.candidates[shown.active], "1. Middle Point (Sketch1)");

    // Restart and click an endpoint: first Escape closes label and keeps Dimension active.
    rt.escape_active_interaction();
    rt.start_command("Sketch.Dimension").expect("tool");
    frame(&mut rt);
    click(&mut rt, [4.0, 1.0]);
    assert_eq!(
        cue(&rt).expect("endpoint pick cue").candidates[0],
        "1. Point (Sketch1)"
    );
    rt.escape_active_interaction();
    assert_eq!(cue(&rt), None);
    assert!(
        rt.status_message().contains("Select an entity"),
        "{}",
        rt.status_message()
    );
    rt.escape_active_interaction();
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn a_click_on_the_middle_of_an_arc_names_middle_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let quarter = json!({"sketchIndex": 0, "kind": "arc", "ccw": true,
        "points": [[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, quarter);
    frame(&mut rt);
    rt.start_command("Sketch.Dimension").expect("tool");
    frame(&mut rt);
    let middle = 2.0_f64.sqrt();
    click(&mut rt, [middle, middle]);
    let shown = cue(&rt).expect("midpoint pick cue");
    assert_eq!(shown.candidates[shown.active], "1. Middle Point (Sketch1)");
}

#[test]
fn escape_after_placing_sketch_point_emits_point_pick_cue_and_cancel_without_point_does_not() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Point").expect("point tool");
    frame(&mut rt);
    rt.escape_active_interaction();
    assert_eq!(cue(&rt), None, "cancel without placement emits no cue");

    rt.start_command("Sketch.Point").expect("point tool");
    frame(&mut rt);
    let point = json!({"sketchIndex": 0, "kind": "point", "points": [[1.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, point);
    rt.escape_active_interaction();
    let shown = cue(&rt).expect("point pick cue after escape");
    assert_eq!(shown.candidates[shown.active], "1. Point (Sketch1)");
    rt.escape_active_interaction();
    assert_eq!(cue(&rt), None, "second escape clears selection and cue");
}

/// Spline-control-vertex-31: Move names what the click took, and the list changes it.
#[test]
fn move_offers_the_items_at_the_last_click_until_the_base_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    rt.begin_sketch_move();
    click(&mut rt, [4.0, 1.0]);
    let shown = cue(&rt).expect("a cue beside the click");
    assert_eq!(
        shown.candidates,
        ["1. Point (Sketch1)", "2. Curve (Sketch1)"]
    );
    let mut taken = Vec::new();
    for index in [0, 1] {
        give(&mut rt, GuiPickCueChoice::Choose(index));
        assert_eq!(cue(&rt).expect("cue").active, index);
        taken.extend(rt.last_move_pick());
    }
    assert_ne!(taken[0], taken[1]);
    let moved = rt.build_frame_commands().sketch_move.expect("Move");
    assert_eq!(moved.selection_count, 1);
    rt.apply_sketch_move_shell_action(oblikovati_gui::GuiSketchMoveAction::ChooseBase);
    click(&mut rt, [6.0, 3.0]);
    assert_eq!(cue(&rt), None);
}

/// Spline-interpolation-38: a base point does not answer which item of the open list to move.
#[test]
fn move_asks_for_the_geometry_again_when_its_list_got_no_answer() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    // The panel of Move covers the other end of the line.
    let end = [0.0, 1.0];
    rt.begin_sketch_move();
    let choose_base = |rt: &mut Runtime| {
        rt.apply_sketch_move_shell_action(oblikovati_gui::GuiSketchMoveAction::ChooseBase);
        click(rt, [6.0, 3.0]);
        rt.build_frame_commands().sketch_move.expect("Move").stage
    };
    click(&mut rt, end);
    give(&mut rt, GuiPickCueChoice::ShowList(true));
    assert_eq!(choose_base(&mut rt), GuiSketchMoveStage::Geometry);
    assert_eq!(rt.last_move_pick(), None);
    click(&mut rt, end);
    give(&mut rt, GuiPickCueChoice::ShowList(true));
    give(&mut rt, GuiPickCueChoice::Choose(0));
    assert_eq!(choose_base(&mut rt), GuiSketchMoveStage::Target);
}

/// Scenario "Pick and clear a rectangle edge in an editable sketch" (#4405): the edge is selected, and
/// the cue beside the click names the mark that is there also. A choice from the list names the edge.
#[test]
fn the_cue_names_the_mark_beside_a_selected_side() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_hidden_marks();
    rt.start_command("Sketch.ShowAllConstraints").expect("show");
    frame(&mut rt);
    let places = (11..40).map(|step| [f64::from(step) / 10.0, 1.0]);
    let shown = places.into_iter().find_map(|place| {
        click(&mut rt, place);
        let is_side = rt.workspace.selected_sketch_entities().len() == 1;
        cue(&rt).filter(|cue| is_side && cue.candidates[0] == "1. Constraint")
    });
    let shown = shown.expect("a mark beside the side");
    assert_eq!(shown.active, 0, "{shown:?}");
    give(&mut rt, GuiPickCueChoice::ShowList(true));
    let side = cue(&rt).expect("cue").active;
    assert!(side > 0, "the open list marks the selected side");
    give(&mut rt, GuiPickCueChoice::Choose(side));
    assert_eq!(cue(&rt).expect("cue").active, side);
}
