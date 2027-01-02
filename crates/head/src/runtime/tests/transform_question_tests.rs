// SPDX-License-Identifier: GPL-2.0-only
//! How often the questions of Stretch and Scale come back (#4430).

use super::super::{
    call_wire,
    sketch_rotate_tests::panel,
    sketch_tool_input_tests::{Runtime, click, frame, open_sketch},
    sketch_transform_tests::switch,
};
use oblikovati_api::wire::{METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_ADD_ENTITY};
use oblikovati_command_core::{ApplicationPrompt, PanelControlSpec, PanelValue, PromptFrequency};
use oblikovati_gui::{GuiShellAction, PropertyPanelEvent, QUESTION_FREQUENCY};
use oblikovati_viewport::ViewportPhysicalKey;
use serde_json::json;

const TOOLS: [&str; 2] = ["Sketch.Scale", "Sketch.Stretch"];
const RELAX: ApplicationPrompt = ApplicationPrompt::RelaxSketchDimensions;

/// Two lines, 1 cm from each other because of a dimension.
fn spaced_pair() -> Runtime {
    let mut rt = open_sketch();
    let mut starts = Vec::new();
    for height in [0.5, 1.5] {
        let line = json!({"sketchIndex": 0, "kind": "line",
            "points": [[1.0, height], [4.0, height]]});
        let added = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
        starts.push(added["pointIds"][0].clone());
    }
    let spacing = json!({"sketchIndex": 0, "kind": "distance", "orientation": "vertical",
        "entities": starts, "expression": "10 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, spacing);
    rt
}

/// Start `command`, and give it the upper line and its left end.
fn pick_upper_line(rt: &mut Runtime, command: &str) {
    rt.start_command(command).expect("a sketch command");
    frame(rt);
    switch(rt, "optimize", true);
    rt.apply_panel_field_change("dimensions", PanelValue::Choice("Prompt".into()));
    click(rt, [2.0, 1.5]);
    click(rt, [1.0, 1.5]);
}

fn asks(rt: &Runtime) -> bool {
    panel(rt).title == "Relax Dimensions"
}

fn choose_frequency(rt: &mut Runtime, frequency: PromptFrequency) {
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: QUESTION_FREQUENCY.into(),
        value: PanelValue::Choice(frequency.label().into()),
    });
}

/// The frequency that the list of the open page shows.
fn shown(rt: &Runtime) -> String {
    let sections = panel(rt).sections;
    let mut controls = sections.iter().flat_map(|section| &section.controls);
    let view = controls.find_map(|control| match control {
        PanelControlSpec::CustomView { view_id, .. } => Some(view_id.0.clone()),
        _ => None,
    });
    let view = view.expect("the list on the page");
    view.rsplit(':').next().expect("the frequency").to_owned()
}

fn leave(rt: &mut Runtime) {
    rt.escape_active_interaction();
    frame(rt);
    assert!(rt.active_sketch_tool().is_none());
}

/// Stretch-30: the default asks in each operation.
#[test]
fn the_question_comes_back_in_the_next_operation() {
    let _lease = crate::test_context::acquire();
    for tool in TOOLS {
        let mut rt = spaced_pair();
        for _ in 0..2 {
            pick_upper_line(&mut rt, tool);
            assert!(asks(&rt), "{tool}");
            assert_eq!(shown(&rt), "Always show this message", "{tool}");
            rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
            assert!(!asks(&rt), "{tool}");
            leave(&mut rt);
        }
    }
}

/// Stretch-31, stretch-32, scale-27, scale-28: the choice keeps the page open, the next operation
/// does not ask, and the options bring the question back.
#[test]
fn a_suppressed_question_has_the_answer_no() {
    let _lease = crate::test_context::acquire();
    for tool in TOOLS {
        let mut rt = spaced_pair();
        pick_upper_line(&mut rt, tool);
        choose_frequency(&mut rt, PromptFrequency::SuppressForSession);
        assert!(asks(&rt), "{tool}: the choice is not an answer");
        assert_eq!(shown(&rt), "Suppress for this session", "{tool}");
        rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
        leave(&mut rt);
        pick_upper_line(&mut rt, tool);
        assert!(!asks(&rt), "{tool}");
        let values = rt
            .workspace
            .repl()
            .active_tool()
            .map(|it| it.commit_values());
        let held = values.expect("an open tool").get("hold").cloned();
        assert!(format!("{held:?}").contains("on"), "{tool}: {held:?}");
        leave(&mut rt);
        let frequency = PromptFrequency::AlwaysShow;
        let prompt = RELAX;
        rt.handle_shell_action(&GuiShellAction::SetPromptFrequency { prompt, frequency });
        pick_upper_line(&mut rt, tool);
        assert!(asks(&rt), "{tool}: restored");
    }
}

/// The options can set a frequency that the page does not offer.
#[test]
fn once_per_operation_asks_in_the_next_operation() {
    let _lease = crate::test_context::acquire();
    let mut rt = spaced_pair();
    let frequency = PromptFrequency::OncePerOperation;
    let prompt = RELAX;
    rt.handle_shell_action(&GuiShellAction::SetPromptFrequency { prompt, frequency });
    for _ in 0..2 {
        pick_upper_line(&mut rt, TOOLS[1]);
        assert!(asks(&rt));
        rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
        leave(&mut rt);
    }
}

/// Stretch-46: No has the keyboard when the question opens, and Return gives that answer.
#[test]
fn return_gives_the_answer_that_has_the_keyboard() {
    let _lease = crate::test_context::acquire();
    let mut rt = spaced_pair();
    pick_upper_line(&mut rt, "Sketch.Stretch");
    frame(&mut rt);
    frame(&mut rt);
    let buttons = |label: &str| ["Yes", "No"].contains(&label);
    let widgets = rt.frame.accessible_widgets.iter();
    let widgets = widgets.filter(|it| buttons(&it.label));
    let focused: Vec<_> = widgets
        .filter(|it| it.focused)
        .map(|it| &it.label)
        .collect();
    assert_eq!(focused, ["No"]);
    super::super::sketch_tool_input_tests::press(&mut rt, &[ViewportPhysicalKey::Enter]);
    assert!(!asks(&rt));
    let tool = rt.workspace().repl().active_tool().expect("Stretch");
    let held = tool.commit_values().remove("hold");
    assert_eq!(held, Some(PanelValue::Text("on".into())));
}

/// Scale-17: a length is no factor, and the panel tells it before the picks.
#[test]
fn a_length_in_the_factor_shows_the_two_units() {
    let _lease = crate::test_context::acquire();
    let mut rt = spaced_pair();
    rt.start_command("Sketch.Scale").expect("scale");
    frame(&mut rt);
    let factor = |text: &str| PanelValue::Expression(text.into());
    rt.apply_panel_field_change("primary", factor("30.000 mm"));
    let spec = panel(&rt);
    assert!(spec.refused_fields.contains("primary") && !spec.is_valid());
    assert_eq!(spec.diagnostics[0].message, "Expected [ul] but found [mm]");
    rt.apply_panel_field_change("primary", factor("2"));
    assert!(panel(&rt).diagnostics.is_empty());
}

/// Scale-15: the user sees the result of an expression, and no result of an incomplete one.
#[test]
fn an_expression_in_the_factor_has_its_result_below_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = spaced_pair();
    rt.start_command("Sketch.Scale").expect("scale");
    frame(&mut rt);
    for (text, result) in [("2/2", Some("1.000 ul")), ("2/", None), ("3 mm", None)] {
        rt.apply_panel_field_change("primary", PanelValue::Expression(text.into()));
        let shown = panel(&rt).expression_values;
        assert_eq!(shown.get("primary").map(String::as_str), result, "{text:?}");
    }
}
