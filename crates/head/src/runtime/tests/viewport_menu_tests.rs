// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button, the Sketch Options panel, and the driven dimension (#4308).

use super::{
    call_wire,
    sketch_marks_tests::{center, mark, marked_line, push_button},
    sketch_tool_input_tests::{Runtime, entities, frame, open_sketch, pixel, press},
};
use oblikovati_api::{types::OVER_CONSTRAINED_PROMPT, wire::*};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_gui::{
    GuiConstraintDialogKind, GuiDimensionAction, GuiNoticedDimension, GuiShellAction,
    GuiViewportMenuRow, ShellPanelKind,
};
use oblikovati_viewport::{ViewportButton, ViewportPhysicalKey};
use serde_json::json;

pub(super) fn right_click(rt: &mut Runtime, position: [i32; 2]) {
    push_button(rt, ViewportButton::Right, position, true);
    // The press closes an open menu, but the window reports that menu for two frames more.
    frame(rt);
    frame(rt);
    push_button(rt, ViewportButton::Right, position, false);
}

pub(super) fn rows(rt: &Runtime) -> Vec<GuiViewportMenuRow> {
    let menu = rt.build_frame_commands().viewport_menu;
    menu.map(|menu| menu.rows).unwrap_or_default()
}

pub(super) fn choose(rt: &mut Runtime, label: &str) {
    let mut rows = rows(rt).into_iter();
    let row = rows.find(|row| row.label == label);
    let action = row.unwrap_or_else(|| panic!("no row {label:?}")).action;
    rt.handle_shell_action(&action);
    frame(rt);
}

fn glyphs(rt: &Runtime) -> usize {
    rt.build_frame_commands().constraint_glyphs.len()
}

#[test]
fn the_menu_of_a_relation_hides_it_and_shows_all_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let level = center(mark(&rt, "H"));
    right_click(&mut rt, level);
    let labels = rows(&rt).into_iter().map(|row| row.label);
    assert_eq!(
        labels.collect::<Vec<_>>(),
        [
            "Delete",
            "Dimension Display",
            "Hide",
            "Show All Constraints",
            "Hide All Constraints",
            "Show All Degrees of Freedom",
            "Hide Others",
            "Show All",
            "Sketch Doctor",
            "Snap to Grid",
            "Sketch Options...",
            "Constraint Settings...",
            "Finish 2D Sketch"
        ]
    );
    choose(&mut rt, "Hide");
    assert_eq!(glyphs(&rt), 1);
    choose(&mut rt, "Show All Constraints");
    assert_eq!(glyphs(&rt), 2, "{}", rt.status_message());
    choose(&mut rt, "Hide All Constraints");
    assert_eq!(glyphs(&rt), 0);
}

#[test]
fn the_menu_of_an_entity_deletes_it_and_a_free_position_has_no_delete_row() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let free = pixel(&rt, [-2.0, -2.0]);
    right_click(&mut rt, free);
    assert!(rows(&rt).iter().all(|row| row.label != "Delete"));
    let line = pixel(&rt, [3.0, 1.0]);
    right_click(&mut rt, line);
    choose(&mut rt, "Delete");
    assert!(entities(&mut rt, "line").is_empty());
}

#[test]
fn the_menu_changes_the_view_options_and_a_circle_has_no_menu() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let free = pixel(&rt, [-2.0, -2.0]);
    right_click(&mut rt, free);
    let snap = rt.workspace().sketch_options().snap_to_grid;
    choose(&mut rt, "Snap to Grid");
    assert_eq!(rt.workspace().sketch_options().snap_to_grid, !snap);
    let status = rt.status_message().to_owned();
    choose(&mut rt, "Show All Degrees of Freedom");
    assert!(rt.build_frame_commands().degrees_of_freedom_shown);
    assert_eq!(rt.status_message(), status, "the sketch stays Ready");
    right_click(&mut rt, free);
    choose(&mut rt, "Hide All Degrees of Freedom");
    assert!(!rt.build_frame_commands().degrees_of_freedom_shown);
    choose(&mut rt, "Sketch Options...");
    assert_eq!(rt.active_shell_panel(), Some(ShellPanelKind::SketchOptions));
    rt.cancel_shell_panel();

    rt.start_command("Sketch.Circle").expect("circle tool");
    frame(&mut rt);
    right_click(&mut rt, free);
    assert!(rows(&rt).is_empty());
}

fn set_warning(rt: &mut Runtime) {
    let mut settings = rt.active_sketch_settings().expect("part settings");
    settings.over_constrained_behavior = OVER_CONSTRAINED_PROMPT;
    let document = rt.workspace().active_document_id().expect("part").raw();
    let request = json!({"document": document, "settings": settings});
    call_wire(rt, METHOD_DOCUMENT_SET_SKETCH_SETTINGS, request);
    frame(rt);
}

#[test]
fn the_options_panel_shows_and_applies_the_current_values() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let mut options = rt.workspace().sketch_options().clone();
    options.snap_to_grid = true;
    options.relax_mode = true;
    rt.handle_shell_action(&GuiShellAction::SetSketchOptions(options));
    set_warning(&mut rt);
    rt.open_shell_panel(ShellPanelKind::SketchOptions);
    let spec = rt.shell.property_panel().spec().expect("panel").clone();
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    assert!(controls.any(|control| matches!(control,
        PanelControlSpec::EnumChoice { selected, .. } if selected == "Warn")));

    rt.edit_shell_panel_field("grid_visible", PanelValue::Toggle(false));
    rt.edit_shell_panel_field("x_snap_spacing", PanelValue::Expression("2,5".into()));
    rt.apply_shell_panel();
    frame(&mut rt);
    let options = rt.workspace().sketch_options().clone();
    assert!(!options.grid_visible && options.snap_to_grid && options.relax_mode);
    let settings = rt.active_sketch_settings().expect("part settings");
    assert_eq!(settings.x_snap_spacing, 0.25);
    assert_eq!(settings.over_constrained_behavior, OVER_CONSTRAINED_PROMPT);
}

#[test]
fn a_bad_number_in_the_options_panel_changes_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let before = rt.active_sketch_settings();
    rt.open_shell_panel(ShellPanelKind::SketchOptions);
    rt.edit_shell_panel_field("x_snap_spacing", PanelValue::Expression("-1".into()));
    rt.apply_shell_panel();
    let status = rt.status_message().to_owned();
    assert!(
        status.contains("-1") && status.contains("positive"),
        "{status}"
    );
    frame(&mut rt);
    assert_eq!(rt.active_sketch_settings(), before);
}

/// A second dimension on the line of 40 mm, with the document setting "Warn".
fn refused_dimension(measure: &str) -> Runtime {
    let mut rt = marked_line();
    set_warning(&mut rt);
    rt.start_command("Sketch.Dimension").expect("dimension");
    frame(&mut rt);
    super::sketch_tool_input_tests::click(&mut rt, [3.0, 1.0]);
    let measure = GuiDimensionAction::SetMeasure(measure.into());
    rt.handle_shell_action(&GuiShellAction::Dimension(measure));
    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    rt
}

fn dimension_count(rt: &mut Runtime) -> usize {
    let listed = call_wire(rt, METHOD_SKETCH_DIMENSIONS, json!({"sketchIndex": 0}));
    listed["dimensions"].as_array().map_or(0, Vec::len)
}

#[test]
fn an_equal_dimension_exists_already_and_is_not_made_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = refused_dimension("Aligned");
    let dialog = rt.build_frame_commands().constraint_dialog;
    let linear = GuiNoticedDimension::Linear;
    assert_eq!(
        dialog.map(|dialog| dialog.kind),
        Some(GuiConstraintDialogKind::DimensionExists(linear)),
        "{}",
        rt.status_message()
    );
    assert_eq!(dimension_count(&mut rt), 1);
}

#[test]
fn the_user_makes_a_refused_dimension_driven_or_makes_none() {
    let _lease = crate::test_context::acquire();
    let mut rt = refused_dimension("Horizontal");
    let dialog = rt.build_frame_commands().constraint_dialog.expect("dialog");
    let linear = GuiNoticedDimension::Linear;
    assert_eq!(
        dialog.kind,
        GuiConstraintDialogKind::OverConstrainedDimension(linear)
    );
    assert_eq!(dimension_count(&mut rt), 1);
    rt.handle_shell_action(&GuiShellAction::MakeRefusedDimensionDriven);
    assert_eq!(dimension_count(&mut rt), 2, "{}", rt.status_message());
    assert!(rt.build_frame_commands().constraint_dialog.is_none());
    // One GUI context can be live at a time.
    drop(rt);

    let mut rt = refused_dimension("Horizontal");
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    assert_eq!(dimension_count(&mut rt), 1);
}

#[test]
fn interpolation_spline_curve_and_fit_point_context_menus_expose_and_apply_spline_controls() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let spline = json!({
        "sketchIndex": 0,
        "kind": "spline",
        "points": [[0.0, 0.0], [2.0, 1.0], [4.0, 0.0]]
    });
    let spline_id = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, spline)["entityId"]
        .as_u64()
        .expect("spline id");
    frame(&mut rt);

    rt.workspace_mut().select_sketch_entity(spline_id, false);
    let curve_rows = rt.sketch_item_rows();
    let labels: Vec<&str> = curve_rows.iter().map(|r| r.label.as_str()).collect();
    for expected in [
        "Convert to CV Spline",
        "Fit Method",
        "Insert Point",
        "Close Spline",
        "Spline Tension",
        "Region Properties",
    ] {
        assert!(
            labels.contains(&expected),
            "missing {expected} in {labels:?}"
        );
    }
    let fit_group = curve_rows
        .iter()
        .find(|r| r.label == "Fit Method")
        .expect("Fit Method group");
    let fit_labels: Vec<&str> = fit_group.rows.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(fit_labels, ["Standard", "AutoCAD", "Minimum Energy"]);

    rt.start_command("Sketch.SplineToggleClose")
        .expect("toggle close");
    let closed_row = rt
        .sketch_item_rows()
        .into_iter()
        .find(|r| r.label == "Close Spline")
        .expect("Close Spline");
    assert!(closed_row.checked, "Close Spline should be checked");

    rt.start_command("Sketch.SplineFitMinimumEnergy")
        .expect("minimum energy");
    assert_eq!(rt.status_message(), "Ready");
    let fit_after = rt
        .sketch_item_rows()
        .into_iter()
        .find(|r| r.label == "Fit Method")
        .expect("Fit Method");
    let min_energy = fit_after
        .rows
        .iter()
        .find(|r| r.label == "Minimum Energy")
        .expect("Minimum Energy");
    assert!(min_energy.checked, "Minimum Energy should be checked");

    // Select the middle fit point of the spline: Activate Handle, Curvature, Flat shown; curve-only items absent.
    let pt_id = rt
        .workspace()
        .sketch_entities_near([2.0, 1.0], 0.5)
        .into_iter()
        .find(|(_, kind)| kind.0 == "point")
        .map(|(id, _)| id)
        .expect("middle fit point id");
    rt.workspace_mut().select_sketch_entity(pt_id, false);
    let pt_rows = rt.sketch_item_rows();
    let pt_labels: Vec<&str> = pt_rows.iter().map(|r| r.label.as_str()).collect();
    for expected in ["Activate Handle", "Curvature", "Flat"] {
        assert!(
            pt_labels.contains(&expected),
            "missing {expected} in {pt_labels:?}"
        );
    }
    assert!(
        !pt_labels.contains(&"Reset Handle"),
        "absent before activation"
    );
    assert!(!pt_labels.contains(&"Convert to CV Spline"));
    assert!(!pt_labels.contains(&"Spline Tension"));

    rt.start_command("Sketch.SplineToggleHandle")
        .expect("activate handle");
    let pt_rows_active = rt.sketch_item_rows();
    assert!(
        pt_rows_active
            .iter()
            .any(|r| r.label == "Activate Handle" && r.checked)
    );
    assert!(pt_rows_active.iter().any(|r| r.label == "Reset Handle"));

    // Converting to CV replaces interpolation-only rows with CV spline rows. A closed spline has
    // no ends for Close Loop, thus it opens again before that.
    rt.workspace_mut().select_sketch_entity(spline_id, false);
    let closed_rows = rt.sketch_item_rows();
    assert!(!closed_rows.iter().any(|row| row.label == "Close Loop"));
    rt.start_command("Sketch.SplineToggleClose")
        .expect("open again");
    rt.start_command("Sketch.SplineConvertToCV")
        .expect("convert to CV");
    let cv_rows = rt.sketch_item_rows();
    let cv_labels: Vec<&str> = cv_rows.iter().map(|r| r.label.as_str()).collect();
    assert!(!cv_labels.contains(&"Close Spline"));
    for expected in [
        "Insert Vertex",
        "Convert to Interpolation",
        "Close Loop",
        "Polygon Visibility",
        "Region Properties",
    ] {
        assert!(
            cv_labels.contains(&expected),
            "missing {expected} in {cv_labels:?}"
        );
    }
    assert!(
        cv_rows
            .iter()
            .any(|r| r.label == "Polygon Visibility" && r.checked)
    );

    // Toggling Polygon Visibility unchecks the menu item and is undoable.
    rt.start_command("Sketch.SplinePolygonVisibility")
        .expect("toggle polygon visibility");
    assert_eq!(rt.status_message(), "Ready");
    let cv_rows_hidden = rt.sketch_item_rows();
    assert!(
        cv_rows_hidden
            .iter()
            .any(|r| r.label == "Polygon Visibility" && !r.checked)
    );

    // Converting back to interpolation restores Close Spline.
    rt.start_command("Sketch.SplineConvertToInterpolation")
        .expect("convert back to interpolation");
    let interp_labels: Vec<String> = rt.sketch_item_rows().into_iter().map(|r| r.label).collect();
    assert!(interp_labels.contains(&"Close Spline".to_owned()));

    // Control Vertex Spline tool opens with the "Select first point" status prompt
    // and right-click opens the creation menu with Point Snaps and checked Autoproject.
    rt.start_command("Sketch.Spline.ControlVertex")
        .expect("start CV spline");
    assert_eq!(rt.status_message(), "Select first point");
    let create_rows = rt.snap_control_rows();
    assert!(create_rows.iter().any(|r| r.label == "Point Snaps"));
    assert!(
        create_rows
            .iter()
            .any(|r| r.label == "Autoproject" && r.checked)
    );
}

/// Insert-block-06: the menu of the placement has the snap controls, and the placement goes on.
#[test]
fn place_block_has_the_menu_with_the_snap_controls() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.PlaceBlock").expect("place block");
    let at = pixel(&rt, [1.0, 1.0]);
    right_click(&mut rt, at);
    let shown = rows(&rt);
    let row = |label: &str| shown.iter().find(|row| row.label == label);
    assert!(
        row("Point Snaps").is_some_and(|row| row.enabled),
        "{shown:?}"
    );
    assert!(
        row("Autoproject").is_some_and(|row| row.checked),
        "{shown:?}"
    );
    choose(&mut rt, "Autoproject");
    right_click(&mut rt, at);
    let after = rows(&rt);
    let autoproject = after.iter().find(|row| row.label == "Autoproject");
    assert!(autoproject.is_some_and(|row| !row.checked), "{after:?}");
    assert_eq!(
        rt.active_sketch_tool().as_deref(),
        Some("Sketch.PlaceBlock")
    );
}

/// Centerline-11: the menu of the selection came back when Measure ended, and took the next keys.
#[test]
fn a_command_from_the_ribbon_closes_the_open_menu() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let at = pixel(&rt, [1.0, 1.0]);
    right_click(&mut rt, at);
    assert!(!rows(&rt).is_empty());
    rt.start_command("Sketch.Circle").expect("circle tool");
    // Escape would close the menu too, thus the tool ends here without a key.
    let _ = rt.workspace_mut().escape_command_line();
    assert_eq!(rt.active_sketch_tool(), None);
    assert!(rows(&rt).is_empty(), "{:?}", rows(&rt));

    right_click(&mut rt, at);
    assert!(!rows(&rt).is_empty());
    rt.start_command("Inspect.Measure").expect("measure");
    assert!(rt.workspace_mut().end_sketch_measure());
    assert!(rows(&rt).is_empty(), "{:?}", rows(&rt));
}

fn shown_x_step(rt: &Runtime) -> String {
    let spec = rt.shell.property_panel().spec().expect("panel");
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    let step = controls.find_map(|control| match control {
        PanelControlSpec::QuantityInput { id, expression, .. } if id == "x_snap_spacing" => {
            Some(expression.clone())
        }
        _ => None,
    });
    step.expect("the grid step of X")
}

#[test]
fn the_options_panel_has_the_unit_of_the_document_and_stays_current_after_apply() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let units = json!({"lengthUnit": "in", "lengthDisplayPrecision": 2});
    let method = oblikovati_api::wire::METHOD_DOCUMENTS_SET_UNITS;
    call_wire(&mut rt, method, units);
    frame(&mut rt);
    rt.open_shell_panel(ShellPanelKind::SketchOptions);
    assert_eq!(shown_x_step(&rt), "0.04 in");
    let label = |rt: &Runtime| rt.shell.property_panel().spec().unwrap().actions.ok_label;
    assert_eq!(label(&rt), "Close");
    let half = PanelValue::Expression("0.5".into());
    rt.edit_shell_panel_field("x_snap_spacing", half);
    assert_eq!(label(&rt), "OK");
    rt.commit_shell_panel(true);
    assert_eq!((shown_x_step(&rt), label(&rt)), ("0.50 in".into(), "Close"));
    // Close keeps the applied step, also when no frame came between the two buttons.
    rt.commit_shell_panel(false);
    frame(&mut rt);
    let settings = rt.active_sketch_settings().expect("part settings");
    assert_eq!(settings.x_snap_spacing, 1.27);
}
