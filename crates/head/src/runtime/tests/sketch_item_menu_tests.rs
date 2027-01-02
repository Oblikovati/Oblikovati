// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the 2D sketch menu for the selected items (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, pixel, press},
    viewport_menu_tests::{choose, right_click, rows},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::CurvatureCombLook;
use oblikovati_gui::{GuiCurvatureChange, GuiShellAction, GuiViewportMenuRow};
use oblikovati_viewport::ViewportPhysicalKey as Key;
use serde_json::json;

const CENTER: [f64; 2] = [2.0, 1.0];
/// Not on an end of an axis, where the curve has a named point.
const ON_CURVE: [f64; 2] = [3.5297, 1.6442];
const FREE: [f64; 2] = [-2.0, -2.0];

/// A level ellipse with its Horizontal relation.
fn level_ellipse() -> Runtime {
    let mut rt = open_sketch();
    let shape = json!({"sketchIndex": 0, "kind": "ellipse", "points": [CENTER],
        "axis": [1, 0], "majorRadius": "20 mm", "minorRadius": "10 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, shape);
    let ellipse = entities(&mut rt, "ellipse")[0]["id"].clone();
    let level = json!({"sketchIndex": 0, "kind": "horizontal", "entities": [ellipse]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, level);
    frame(&mut rt);
    rt
}

fn menu_of(rt: &mut Runtime, selected: [f64; 2]) -> Vec<GuiViewportMenuRow> {
    click(rt, selected);
    let free = pixel(rt, FREE);
    right_click(rt, free);
    rows(rt)
}

fn has(rows: &[GuiViewportMenuRow], label: &str) -> bool {
    rows.iter().any(|row| row.label == label && row.enabled)
}

#[test]
fn a_curve_offers_construction_and_the_delete_of_its_constraints() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_ellipse();
    let menu = menu_of(&mut rt, ON_CURVE);
    assert!(has(&menu, "Delete") && has(&menu, "Construction"));
    assert!(!has(&menu, "Center Point"));
    choose(&mut rt, "Delete Constraints");
    assert_eq!(rt.status_message(), "Deleted 1 constraint");
    assert_eq!(entities(&mut rt, "ellipse").len(), 1);
    let menu = menu_of(&mut rt, ON_CURVE);
    assert!(!has(&menu, "Delete Constraints"), "no constraint is left");
}

#[test]
fn a_center_offers_center_point_and_cannot_go_away_alone() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_ellipse();
    let menu = menu_of(&mut rt, CENTER);
    assert!(has(&menu, "Center Point") && !has(&menu, "Construction"));
    let delete = menu.iter().find(|row| row.label == "Delete");
    assert!(!delete.expect("the row stays").enabled);
    let commands = rt.build_frame_commands();
    assert!(!GuiShellAction::DeleteSketchSelection.enabled(&commands));
}

#[test]
fn an_empty_place_has_no_row_for_items() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_ellipse();
    let menu = menu_of(&mut rt, FREE);
    for label in [
        "Delete",
        "Construction",
        "Center Point",
        "Delete Constraints",
    ] {
        assert!(menu.iter().all(|row| row.label != label), "{label}");
    }
}

/// Ellipse-09: the same row shows and hides the comb, and it tells the state.
#[test]
fn the_curvature_row_shows_and_hides_the_comb() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_ellipse();
    let checked = |rt: &mut Runtime| {
        let menu = menu_of(rt, ON_CURVE);
        let mut found = menu
            .into_iter()
            .filter(|row| row.label == "Display Curvature");
        found.next().expect("the row of a curve").checked
    };
    assert!(!checked(&mut rt));
    rt.take_sketch_overlay();
    choose(&mut rt, "Display Curvature");
    assert!(
        rt.take_sketch_overlay().is_some(),
        "the window draws the comb"
    );
    assert!(checked(&mut rt), "{}", rt.status_message());
    choose(&mut rt, "Display Curvature");
    assert!(!checked(&mut rt));
    let menu = menu_of(&mut rt, CENTER);
    assert!(!has(&menu, "Display Curvature"), "a point has no curvature");
}

/// Ellipse-10 and 11: Cancel gives the applied look back, and not the look before Apply.
#[test]
fn cancel_gives_the_applied_curvature_look_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_ellipse();
    let menu = menu_of(&mut rt, ON_CURVE);
    assert!(!has(&menu, "Setup Curvature Display"), "no comb is visible");
    choose(&mut rt, "Display Curvature");
    let look = |rt: &Runtime| rt.workspace().curvature_comb_look().expect("a part");
    let use_window = |rt: &mut Runtime, change| {
        rt.handle_shell_action(&GuiShellAction::CurvatureSettings(change));
    };
    let first = look(&rt);
    let dense = CurvatureCombLook {
        density: 90,
        ..first
    };
    menu_of(&mut rt, ON_CURVE);
    choose(&mut rt, "Setup Curvature Display");
    assert_eq!(rt.build_frame_commands().curvature_settings, Some(first));
    rt.take_sketch_overlay();
    use_window(&mut rt, GuiCurvatureChange::Preview(dense));
    assert_eq!(look(&rt), dense);
    assert!(rt.take_sketch_overlay().is_some(), "a new picture");
    use_window(&mut rt, GuiCurvatureChange::Cancel);
    assert_eq!(look(&rt), first);
    assert_eq!(rt.build_frame_commands().curvature_settings, None);

    use_window(&mut rt, GuiCurvatureChange::Open);
    use_window(&mut rt, GuiCurvatureChange::Apply(dense));
    assert_eq!(rt.build_frame_commands().curvature_settings, Some(dense));
    use_window(&mut rt, GuiCurvatureChange::Cancel);
    assert_eq!(look(&rt), dense);
}

#[test]
fn the_menu_repeats_the_last_sketch_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_ellipse();
    rt.start_command("Sketch.Arc").expect("3-point arc");
    press(&mut rt, &[Key::Escape]);
    assert!(rt.workspace().repl().active_tool().is_none());
    menu_of(&mut rt, ON_CURVE);
    choose(&mut rt, "Repeat Three Point Arc");
    let tool = rt.workspace().repl().active_tool();
    assert_eq!(tool.expect("the arc tool").command_id(), "Sketch.Arc");
}

#[test]
fn projected_curve_offers_break_link_and_replace_reference() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [4.0, 0.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    let src_id = entities(&mut rt, "line")[0]["id"]
        .as_u64()
        .expect("source line id");
    rt.start_command("Sketch.Finish").expect("finish sketch");
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    call_wire(
        &mut rt,
        METHOD_SKETCH_PROJECT,
        json!({"sketchIndex": 1, "refs": [format!("entity:{src_id}")]}),
    );
    frame(&mut rt);

    // Selecting the projected line offers both Break Link and Replace Reference.
    let menu = menu_of(&mut rt, [2.0, 0.0]);
    assert!(has(&menu, "Break Link"), "expected Break Link row");
    assert!(
        has(&menu, "Replace Reference"),
        "expected Replace Reference row"
    );

    // Replacing the source updates the projection record via Workspace -> DocumentSketches.
    let replaced = rt
        .replace_selected_projection_reference("Y Axis")
        .expect("replace reference");
    assert!(replaced);
    assert_eq!(rt.status_message(), "Replaced projection reference");

    // Break Link removes the associative projection link and releases DOF.
    let menu = menu_of(&mut rt, [2.0, 0.0]);
    assert!(has(&menu, "Break Link"));
    choose(&mut rt, "Break Link");
    assert_eq!(rt.status_message(), "Broke 1 projection link");
    let after_menu = menu_of(&mut rt, [2.0, 0.0]);
    assert!(!has(&after_menu, "Break Link"), "link should be broken");
    assert!(
        !has(&after_menu, "Replace Reference"),
        "replace reference should disappear after break link"
    );

    // Undo restores the projection link; Replace Reference activates Project Geometry.
    rt.start_command("Edit.Undo").expect("undo break link");
    frame(&mut rt);
    let restored = menu_of(&mut rt, [2.0, 0.0]);
    assert!(has(&restored, "Replace Reference"));
    choose(&mut rt, "Replace Reference");
    assert_eq!(
        rt.status_message(),
        "Select an edge or curve to replace the reference with"
    );
    assert_eq!(
        rt.workspace().repl().active_tool().map(|t| t.command_id()),
        Some("Sketch.ProjectGeometry")
    );

    // Interactive browser click on Origin Y Axis completes Replace Reference and returns to Ready.
    let doc_id = rt.workspace().active_document_id().expect("doc id").raw();
    rt.click_row(
        doc_id,
        "origin/axis/y".into(),
        crate::runtime::model_selection::ClickMode::Replace,
    )
    .expect("complete replace reference from browser row");
    assert_eq!(rt.status_message(), "Ready");
    assert_eq!(
        rt.workspace().repl().active_tool().map(|t| t.command_id()),
        None
    );
}

#[test]
fn an_arc_offers_close_loop_but_its_endpoints_and_center_do_not() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let arc = json!({
        "sketchIndex": 0,
        "kind": "arc",
        "variant": "threePoint",
        "points": [[0.0, 0.0], [2.0, 2.0], [4.0, 0.0]],
    });
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, arc);
    frame(&mut rt);

    let curve_menu = menu_of(&mut rt, [2.0, 2.0]);
    assert!(
        has(&curve_menu, "Close Loop"),
        "expected Close Loop on selected arc"
    );
    assert!(
        has(&curve_menu, "Display Curvature"),
        "expected Display Curvature on selected arc"
    );

    let endpoint_menu = menu_of(&mut rt, [0.0, 0.0]);
    assert!(
        !has(&endpoint_menu, "Close Loop"),
        "endpoint must not offer Close Loop"
    );
    assert!(
        !has(&endpoint_menu, "Display Curvature"),
        "endpoint must not offer Display Curvature"
    );

    let center_menu = menu_of(&mut rt, [2.0, 0.0]);
    assert!(
        !has(&center_menu, "Close Loop"),
        "center point must not offer Close Loop"
    );
}

#[test]
fn reopening_sketch_text_reloads_saved_start_angle_font_and_stretch() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let add = json!({
        "sketchIndex": 0,
        "anchor": [1.0, 1.0],
        "text": "a",
        "height": "3.05 mm",
        "font": "Arial",
        "rotation": "30 deg",
    });
    call_wire(&mut rt, METHOD_SKETCH_ADD_TEXT, add);
    frame(&mut rt);

    rt.start_command("Sketch.Text").expect("reopen Sketch.Text");
    let values = rt
        .workspace()
        .repl()
        .active_tool()
        .expect("active Sketch.Text tool")
        .commit_values();
    assert_eq!(
        values.get("start_angle"),
        Some(&oblikovati_command_core::PanelValue::Text(
            "30.00 deg".into()
        ))
    );
    assert_eq!(
        values.get("font"),
        Some(&oblikovati_command_core::PanelValue::Text("Arial".into()))
    );
    assert_eq!(
        values.get("stretch"),
        Some(&oblikovati_command_core::PanelValue::Text("100".into()))
    );
}

#[test]
fn coincident_joint_and_line_offer_delete_coincident_and_repeat_coincident() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let first = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [2.0, 0.0]]});
    let second = json!({"sketchIndex": 0, "kind": "line", "points": [[2.2, 0.0], [2.2, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, first);
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, second);
    frame(&mut rt);
    click(&mut rt, [2.0, 0.0]);
    let end_a = *rt
        .workspace()
        .selected_sketch_entities()
        .first()
        .expect("line 0 end point");
    click(&mut rt, [2.2, 0.0]);
    let start_b = *rt
        .workspace()
        .selected_sketch_entities()
        .first()
        .expect("line 1 start point");
    call_wire(
        &mut rt,
        METHOD_SKETCH_ADD_CONSTRAINT,
        json!({"sketchIndex": 0, "kind": "coincident", "entities": [end_a, start_b]}),
    );
    rt.start_command("Sketch.Coincident").expect("coincident");
    press(&mut rt, &[Key::Escape]);
    frame(&mut rt);

    // Selecting the first segment interior offers both Repeat Coincident and Delete Coincident Constraint.
    let line_menu = menu_of(&mut rt, [1.0, 0.0]);
    assert!(
        has(&line_menu, "Repeat Coincident"),
        "expected Repeat Coincident, got: {:?}",
        line_menu.iter().map(|r| &r.label).collect::<Vec<_>>()
    );
    assert!(
        has(&line_menu, "Delete Coincident Constraint"),
        "expected Delete Coincident Constraint on segment"
    );

    // Selecting the joint point also offers Delete Coincident Constraint and removing it deletes the relation.
    let point_menu = menu_of(&mut rt, [2.1, 0.0]);
    assert!(has(&point_menu, "Repeat Coincident"));
    assert!(has(&point_menu, "Delete Coincident Constraint"));
    choose(&mut rt, "Delete Coincident Constraint");
    assert_eq!(rt.status_message(), "Deleted 1 constraint");
    let after = menu_of(&mut rt, [1.0, 0.0]);
    assert!(
        !has(&after, "Delete Coincident Constraint"),
        "coincident constraint should be gone"
    );
    choose(&mut rt, "Repeat Coincident");
    assert_eq!(
        rt.workspace().repl().active_tool().map(|t| t.command_id()),
        Some("Sketch.Coincident")
    );
}

/// Scenario "Choose a center or axis relation after offsetting an ellipse": the mark of the relation
/// is on the axis, and a click on the center offers the relation.
#[test]
fn the_center_of_an_ellipse_offers_its_axis_relation() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_ellipse();
    rt.start_command("Sketch.ShowAllConstraints")
        .expect("marks");
    frame(&mut rt);
    let candidates = |rt: &mut Runtime, place| {
        click(rt, place);
        let cue = rt.build_frame_commands().sketch_pick_cue;
        cue.map_or_else(Vec::new, |cue| cue.candidates)
    };
    let shown = candidates(&mut rt, CENTER);
    assert_eq!(shown, ["1. Point (Sketch1)", "2. Constraint"]);
    let shown = candidates(&mut rt, ON_CURVE);
    assert!(
        !shown.iter().any(|name| name.contains("Constraint")),
        "{shown:?}"
    );
}
