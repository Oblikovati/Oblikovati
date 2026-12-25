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
            "Show Degrees of Freedom",
            "Snap to Grid",
            "Sketch Options...",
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
    choose(&mut rt, "Show Degrees of Freedom");
    assert!(rt.build_frame_commands().degrees_of_freedom_shown);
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
    rt.edit_shell_panel_field("x_snap_spacing", PanelValue::Text("0,25".into()));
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
    rt.edit_shell_panel_field("x_snap_spacing", PanelValue::Text("-1".into()));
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
