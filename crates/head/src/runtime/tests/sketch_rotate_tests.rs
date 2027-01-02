// SPDX-License-Identifier: GPL-2.0-only

//! The steps, the angle, and the question of Rotate (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, press},
    sketch_transform_tests::{started, switch},
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_gui::{GuiPrecisePoint, GuiShellAction, PropertyPanelEvent};
use oblikovati_viewport::ViewportPhysicalKey as Key;
use serde_json::json;

const ROTATE: &str = "Sketch.Rotate";

pub(super) fn panel(rt: &Runtime) -> PropertyPanelSpec {
    rt.active_tool_panel_spec().expect("an open tool")
}

/// The angle in the panel; it is empty before the center.
pub(super) fn angle(rt: &Runtime) -> Option<String> {
    let mut controls = crate::runtime::sketch_tool_input::panel_controls(panel(rt));
    controls.find_map(|control| match control {
        PanelControlSpec::QuantityInput { expression, .. } => Some(expression),
        _ => None,
    })
}

pub(super) fn ends(rt: &mut Runtime, line: usize) -> [[f64; 2]; 2] {
    let row = entities(rt, "line")[line]["points"].clone();
    serde_json::from_value(row).expect("two ends")
}

pub(super) fn is_near(found: [f64; 2], wanted: [f64; 2]) -> bool {
    (found[0] - wanted[0]).hypot(found[1] - wanted[1]) < 0.02
}

/// The upper line of `started` is selected, and the center is its start. The lower line begins at
/// the origin of the sketch, thus it has a relation.
fn at_angle() -> Runtime {
    let mut rt = started(ROTATE);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    assert!(rt.status_message().contains("center"));
    assert_eq!(angle(&rt).as_deref(), Some(""));
    click(&mut rt, [0.0, 1.0]);
    assert_eq!(angle(&rt).as_deref(), Some("0"));
    rt
}

/// Two lines with a common corner; the center is the free end of the first one.
fn at_question() -> Runtime {
    let mut rt = open_sketch();
    let corner = json!({"sketchIndex": 0, "kind": "polyline",
        "points": [[0.0, 0.0], [3.0, 0.0], [3.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, corner);
    rt.start_command(ROTATE).expect("Rotate");
    frame(&mut rt);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 0.0]);
    click(&mut rt, [0.0, 0.0]);
    rt
}

#[test]
fn the_keys_give_the_angle_and_apply_starts_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_angle();
    press(&mut rt, &[Key::Alpha9, Key::Alpha0]);
    assert_eq!(angle(&rt).as_deref(), Some("90"));
    assert!(panel(&rt).actions.can_apply);
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    let [start, end] = ends(&mut rt, 1);
    assert!(
        is_near(start, [0.0, 1.0]) && is_near(end, [0.0, 4.0]),
        "{end:?}"
    );
    assert!(
        rt.status_message().contains("geometry"),
        "{}",
        rt.status_message()
    );
    assert_eq!(angle(&rt).as_deref(), Some(""));
    assert!(!panel(&rt).actions.can_apply);
    press(&mut rt, &[Key::Escape]);
    assert_eq!(rt.status_message(), "Ready");
}

/// Rotate-15: a click some pixels beside the end of a line gives this end as the center.
#[test]
fn the_center_snaps_to_the_end_of_a_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(ROTATE);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    click(&mut rt, [0.02, 1.0]);
    assert_eq!(rt.workspace.sketch_tool_places(), [[0.0, 1.0]]);
}

#[test]
fn a_full_turn_and_an_open_expression_are_red() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_angle();
    press(&mut rt, &[Key::Alpha3, Key::Alpha6, Key::Alpha0]);
    assert!(panel(&rt).refused_fields.contains("primary"));
    assert!(!panel(&rt).actions.can_apply);
    rt.apply_panel_field_change("primary", PanelValue::Expression("90/".into()));
    assert!(!panel(&rt).actions.can_apply);
    rt.apply_panel_field_change("primary", PanelValue::Expression("90/2".into()));
    assert!(panel(&rt).refused_fields.is_empty() && panel(&rt).actions.can_apply);
}

#[test]
fn home_and_minus_change_the_direction() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_angle();
    press(&mut rt, &[Key::Minus, Key::Alpha4, Key::Alpha5]);
    assert_eq!(angle(&rt).as_deref(), Some("45"), "the zero was selected");
    press(
        &mut rt,
        &[Key::Home, Key::Minus, Key::Alpha1, Key::Backspace],
    );
    assert_eq!(angle(&rt).as_deref(), Some("-45"));
    press(&mut rt, &[Key::End, Key::Backspace]);
    assert_eq!(angle(&rt).as_deref(), Some("-4"));
}

#[test]
fn yes_detaches_the_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_question();
    assert_eq!(panel(&rt).title, "Remove Constraints");
    assert_eq!(panel(&rt).actions.ok_label, "Yes");
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert_eq!(angle(&rt).as_deref(), Some("0"));
    press(&mut rt, &[Key::Alpha9, Key::Alpha0, Key::Enter]);
    let turned = ends(&mut rt, 0);
    assert!(is_near(turned[1], [0.0, 3.0]), "{turned:?}");
    let neighbor = ends(&mut rt, 1);
    assert!(is_near(neighbor[0], [3.0, 0.0]), "{neighbor:?}");
}

#[test]
fn no_keeps_the_relation_and_the_refusal_starts_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_question();
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    press(&mut rt, &[Key::Alpha9, Key::Alpha0]);
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    let sections = panel(&rt).sections;
    let text = format!("{:?}", sections[0].controls);
    assert!(text.contains("could not be rotated"), "{text}");
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    assert!(
        rt.status_message().contains("geometry"),
        "{}",
        rt.status_message()
    );
    assert!(is_near(ends(&mut rt, 0)[1], [3.0, 0.0]));
}

#[test]
fn the_policies_stay_for_the_next_rotation_and_copy_does_not() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(ROTATE);
    switch(&mut rt, "copy", true);
    for (field, value) in [("dimensions", "If No Equation"), ("relations", "Always")] {
        rt.apply_panel_field_change(field, PanelValue::Choice(value.into()));
    }
    click(&mut rt, [1.5, 1.0]);
    switch(&mut rt, "base_point", true);
    click(&mut rt, [0.0, 1.0]);
    press(&mut rt, &[Key::Alpha1, Key::Alpha5]);
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    rt.run_command_or_status("Edit.Undo");
    rt.start_command(ROTATE).expect("Rotate");
    let tool = rt.workspace.repl().active_tool().expect("Rotate");
    let values = tool.commit_values();
    let shown = format!("{:?}", rt.shell.property_panel().spec());
    assert!(shown.contains("selected: \"If No Equation\""), "{shown}");
    let text = |id: &str| format!("{:?}", values.get(id));
    assert!(text("dimensions").contains("If No Equation"));
    assert!(text("relations").contains("Always"));
    assert!(!text("copy").contains("true"), "{}", text("copy"));
}

/// Rotate-12: the menu of Angle opens before the selection, and Parameters waits for a dimension.
#[test]
fn the_menu_of_the_angle_opens_before_the_geometry() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(ROTATE);
    (0..3).for_each(|_| frame(&mut rt));
    super::ribbon_area_tests::click_on(&mut rt, "Angle menu");
    let widgets = rt.frame.accessible_widgets.iter();
    let menus = widgets.filter(|it| it.role == oblikovati_gui::GuiAccessibleRole::Menu);
    assert_eq!(menus.count(), 1);
    let field_id = "primary".into();
    rt.handle_property_panel_event(&PropertyPanelEvent::OpenParameters { field_id });
    frame(&mut rt);
    let status = rt.status_message();
    assert!(status.contains("dimension"), "{status}");
    assert_eq!(angle(&rt).as_deref(), Some(""));
}

/// Rotate-22: the angle waits while the user is in the Precise Input window.
#[test]
fn the_angle_after_a_typed_center_starts_when_the_window_closes() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(ROTATE);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    switch(&mut rt, "precise", true);
    (0..3).for_each(|_| frame(&mut rt));
    rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(GuiPrecisePoint {
        at: [0.0, 0.0],
        from_triad: false,
    }));
    (0..3).for_each(|_| frame(&mut rt));
    assert_eq!(rt.workspace.sketch_tool_places(), [[0.0, 0.0]]);
    assert_eq!(angle(&rt).as_deref(), Some(""));
    let missing = panel(&rt).validate();
    let codes: Vec<_> = missing.iter().map(|it| it.code.to_string()).collect();
    assert_eq!(codes, ["P003"], "Apply waits for an angle");
    assert!(rt.sketch_triad().is_some_and(|triad| triad.is_last));
    rt.shell.request_action(GuiShellAction::ClosePreciseInput);
    (0..3).for_each(|_| frame(&mut rt));
    assert_eq!(angle(&rt).as_deref(), Some("0"));
    let ready = panel(&rt);
    assert!(ready.actions.can_apply, "{:?}", ready.validate());
    assert!(ready.is_valid(), "{:?}", ready.validate());
}

/// Rotate-10: the answer to the question ends the input of the center, thus the angle starts.
#[test]
fn the_angle_starts_after_the_question_about_a_typed_center() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_question();
    rt.hold_transform_value();
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    assert_eq!(angle(&rt).as_deref(), Some("0"));
}
