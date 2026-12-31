// SPDX-License-Identifier: GPL-2.0-only

//! The steps of Copy and Rotate with the pointer (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, entities, frame, hover, open_sketch, press},
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiAccessibleRole, GuiPrecisePoint, GuiShellAction};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use serde_json::json;

/// Two lines, one above the other, and `command`.
pub(super) fn started(command: &str) -> Runtime {
    let mut rt = open_sketch();
    for height in [0.0, 1.0] {
        let line = json!({"sketchIndex": 0, "kind": "line",
            "points": [[0.0, height], [3.0, height]]});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    rt.start_command(command).expect("a sketch command");
    frame(&mut rt);
    rt
}

pub(super) fn switch(rt: &mut Runtime, field: &str, on: bool) {
    rt.apply_panel_field_change(field, PanelValue::Toggle(on));
}

/// The checked switches of the panel, by label.
fn checked(rt: &Runtime) -> Vec<String> {
    let spec = rt.active_tool_panel_spec().expect("an open tool");
    let controls = crate::runtime::sketch_tool_input::panel_controls(spec);
    let on = controls.filter_map(|control| match control {
        oblikovati_command_core::PanelControlSpec::Toggle {
            label,
            checked: true,
            ..
        } => Some(label),
        _ => None,
    });
    on.collect()
}

fn lines(rt: &mut Runtime) -> usize {
    entities(rt, "line").len()
}

fn press_paste(rt: &mut Runtime) {
    for pressed in [true, false] {
        rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::V,
            layout_key: ViewportPhysicalKey::V,
            command: None,
            pressed,
            modifiers: ViewportModifiers {
                control: true,
                ..ViewportModifiers::default()
            },
        }));
    }
    frame(rt);
}

pub(super) fn shows_precise_input(rt: &mut Runtime) -> bool {
    // The request, the window, and then the tool that sees the window: one frame for each.
    (0..3).for_each(|_| frame(rt));
    let mut widgets = rt.frame.accessible_widgets.iter();
    widgets.any(|it| it.role == GuiAccessibleRole::Dialog && it.label == "Precise Input")
}

/// Copy-27: the switch of the tool also closes the window that it opened.
#[test]
fn precise_input_closes_with_its_switch() {
    let _lease = crate::test_context::acquire();
    for command in ["Sketch.Copy", "Sketch.Rotate"] {
        let mut rt = started(command);
        assert!(!shows_precise_input(&mut rt), "{command}");
        switch(&mut rt, "precise", true);
        assert!(shows_precise_input(&mut rt), "{command}: open");
        switch(&mut rt, "precise", false);
        assert!(!shows_precise_input(&mut rt), "{command}: closed");
        switch(&mut rt, "precise", true);
        assert!(shows_precise_input(&mut rt), "{command}: open again");
    }
}

/// Copy-01, copy-23: each click at an end point makes a copy of all sources.
#[test]
fn copy_takes_more_curves_and_continues_after_each_copy() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Copy");
    click(&mut rt, [1.0, 0.0]);
    click(&mut rt, [1.0, 1.0]);
    assert_eq!(rt.workspace.selected_sketch_entities().len(), 2);
    assert!(rt.status_message().contains("geometry"));
    switch(&mut rt, "base_point", true);
    assert_eq!(rt.status_message(), "Specify the base point");
    click(&mut rt, [0.0, 0.0]);
    for (place, count) in [([0.0, 2.0], 4), ([0.0, 3.0], 6)] {
        assert_eq!(rt.status_message(), "Specify the destination");
        click(&mut rt, place);
        assert_eq!(lines(&mut rt), count);
    }
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert_eq!(rt.status_message(), "Ready");
    assert!(rt.workspace.selected_sketch_entities().is_empty());
    rt.run_command_or_status("Edit.Undo");
    assert_eq!(lines(&mut rt), 4, "each placement is one undo step");
}

/// Copy-13: the clipboard is only for one use, and the other settings stay.
#[test]
fn copy_keeps_its_settings_without_the_clipboard() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Copy");
    switch(&mut rt, "optimize", true);
    switch(&mut rt, "clipboard", true);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    rt.start_command("Sketch.Copy").expect("Copy");
    assert_eq!(checked(&rt), ["Optimize for Single Selection"]);
    click(&mut rt, [1.0, 0.0]);
    assert_eq!(rt.status_message(), "Specify the base point");
}

/// Copy-12: a paste puts the base point at the pointer, without a click.
#[test]
fn the_paste_key_puts_the_copied_geometry_at_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Copy");
    switch(&mut rt, "optimize", true);
    switch(&mut rt, "clipboard", true);
    click(&mut rt, [1.0, 0.0]);
    click(&mut rt, [0.0, 0.0]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    hover(&mut rt, [1.0, -2.0]);
    press_paste(&mut rt);
    let made = entities(&mut rt, "line");
    assert_eq!(made.len(), 3, "{}", rt.status_message());
    let start = [0, 1].map(|axis| made[2]["points"][0][axis].as_f64().expect("a place"));
    assert!((start[0] - 1.0).hypot(start[1] + 2.0) < 0.05, "{start:?}");
    rt.run_command_or_status("Edit.Undo");
    assert_eq!(lines(&mut rt), 2);
}

/// Copy-11: a typed end point starts at the base point.
#[test]
fn a_typed_destination_starts_at_the_base_point_of_copy() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Copy");
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.0, 0.0]);
    click(&mut rt, [3.0, 0.0]);
    rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(GuiPrecisePoint {
        at: [0.0, 20.0],
        from_triad: true,
    }));
    let made = entities(&mut rt, "line");
    assert_eq!(made.len(), 3, "{}", rt.status_message());
    assert_eq!(made[2]["points"], json!([[0.0, 2.0], [3.0, 2.0]]));
    assert_eq!(rt.status_message(), "Specify the destination");
}

/// Copy-16: a second document has a sketch with the same identity, and its triad is at the origin.
#[test]
fn the_triad_of_one_document_is_not_in_another_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Copy");
    let origin = rt.sketch_triad().expect("a triad").center;
    rt.set_triad_place([2.0, 1.0]);
    assert_ne!(rt.sketch_triad().expect("a triad").center, origin);
    let edited = rt.frame.edited_sketch.as_mut().expect("an open sketch");
    edited.document = oblikovati_foundation::DocumentId::MAX;
    assert_eq!(rt.triad_place(), [0.0; 2]);
}

#[test]
fn a_triad_that_waits_for_a_click_does_not_take_the_click_of_the_next_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Copy");
    rt.handle_shell_action(&GuiShellAction::PreciseTriad(
        oblikovati_gui::GuiTriadStep::Reposition,
    ));
    rt.handle_property_panel_event(&oblikovati_gui::PropertyPanelEvent::Cancel);
    frame(&mut rt);
    rt.start_command("Sketch.Copy").expect("Copy");
    frame(&mut rt);
    click(&mut rt, [1.5, 1.0]);
    assert_eq!(rt.sketch_picks("entities").len(), 1);
}

#[test]
fn mirror_can_apply_only_while_its_last_pick_is_a_straight_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Mirror");
    let circle = json!({"sketchIndex": 0, "kind": "circle",
        "points": [[1.5, 3.0]], "radius": "5 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    let can_apply = |rt: &Runtime| rt.active_tool_panel_spec().unwrap().actions.can_apply;
    click(&mut rt, [1.0, 0.0]);
    click(&mut rt, [2.0, 3.0]);
    assert!(!can_apply(&rt), "a circle is not a mirror line");
    click(&mut rt, [1.0, 1.0]);
    assert!(can_apply(&rt));
}

#[path = "transform_menu_tests.rs"]
mod transform_menu_tests;
#[path = "transform_question_tests.rs"]
mod transform_question_tests;
