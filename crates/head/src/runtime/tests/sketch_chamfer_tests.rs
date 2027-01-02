// SPDX-License-Identifier: GPL-2.0-only
//! Chamfer in the window (#4430): its kept settings, the message about a wrong value, and OK.

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, active_tool, click, entities, frame, open_sketch},
};
use crate::runtime::sketch_chamfer::{CHAMFER, CHAMFER_METHOD};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::GuiPickCueChoice;
use serde_json::json;

/// Chamfer is active on a rectangle from (-3, -2) to (3, 2).
fn on_rectangle() -> Runtime {
    let mut rt = open_sketch();
    let sides = json!({"sketchIndex": 0, "kind": "rectangle", "points": [[-3, -2], [3, 2]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, sides);
    start(&mut rt);
    rt
}

fn start(rt: &mut Runtime) {
    rt.start_command(CHAMFER).expect("a sketch command");
    frame(rt);
}

fn set(rt: &mut Runtime, field: &str, value: &str) {
    rt.apply_panel_field_change(field, PanelValue::Expression(value.into()));
}

fn choose(rt: &mut Runtime, method: &str) {
    rt.apply_panel_field_change(CHAMFER_METHOD, PanelValue::Choice(method.into()));
}

fn kept(rt: &Runtime, field: &str) -> Option<PanelValue> {
    let mut values = rt.kept_sizes().into_iter();
    values.find(|(id, _)| id == field).map(|(_, value)| value)
}

fn cut_top_right(rt: &mut Runtime) {
    click(rt, [0.5, 2.0]);
    click(rt, [3.0, 0.5]);
}

#[test]
fn escape_keeps_the_method_and_its_values_for_the_next_chamfer() {
    let _lease = crate::test_context::acquire();
    let mut rt = on_rectangle();
    choose(&mut rt, "Distance and Angle");
    set(&mut rt, "angle", "30 deg");
    choose(&mut rt, "Two Distances");
    set(&mut rt, "primary", "1 mm");
    drop(rt.workspace.escape_command_line());
    start(&mut rt);
    let expression = |text: &str| Some(PanelValue::Expression(text.into()));
    assert_eq!(kept(&rt, "primary"), expression("1 mm"));
    assert_eq!(kept(&rt, "secondary"), expression("2 mm"));
    choose(&mut rt, "Distance and Angle");
    assert_eq!(kept(&rt, "angle"), expression("30 deg"));
}

#[test]
fn a_zero_distance_tells_the_range_and_the_next_value_makes_the_chamfer() {
    let _lease = crate::test_context::acquire();
    let mut rt = on_rectangle();
    set(&mut rt, "primary", "0");
    let refused = rt.active_tool_panel_spec().expect("a panel").refused_fields;
    assert!(refused.contains("primary"));
    cut_top_right(&mut rt);
    let notice = rt.build_frame_commands().sheet_notice.expect("a message");
    assert!(notice.text.contains("expected range"), "{}", notice.text);
    assert_eq!(entities(&mut rt, "line").len(), 4);
    assert!(rt.close_sheet_notice());
    set(&mut rt, "primary", "1 mm");
    // The window takes the message away, and then it tells that nothing covers the sketch.
    for _ in 0..3 {
        frame(&mut rt);
    }
    cut_top_right(&mut rt);
    let lines = entities(&mut rt, "line").len();
    assert_eq!(lines, 5, "{}", rt.status_message());
}

#[test]
fn a_chamfer_that_is_longer_than_the_sides_extends_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = on_rectangle();
    set(&mut rt, "primary", "80 mm");
    cut_top_right(&mut rt);
    let lines = entities(&mut rt, "line").len();
    assert_eq!(lines, 5, "{}", rt.status_message());
}

#[test]
fn ok_closes_chamfer_after_its_last_corner() {
    let _lease = crate::test_context::acquire();
    let mut rt = on_rectangle();
    cut_top_right(&mut rt);
    assert_eq!(active_tool(&rt).as_deref(), Some(CHAMFER));
    rt.finish_sketch_tool(false);
    assert_eq!(active_tool(&rt), None);
    assert_eq!(entities(&mut rt, "line").len(), 5, "the chamfer stays");
}

/// The click on the last edge has a cue, and Escape closes its list but not Chamfer (chamfer-08).
#[test]
fn escape_closes_the_list_of_the_last_edge_before_chamfer() {
    let _lease = crate::test_context::acquire();
    let mut rt = on_rectangle();
    cut_top_right(&mut rt);
    let cue = |rt: &mut Runtime| rt.build_frame_commands().sketch_pick_cue;
    assert!(cue(&mut rt).is_some(), "the cue of the last edge");
    let mut choose = |choice| rt.use_sketch_pick_cue(choice).expect("choice");
    choose(GuiPickCueChoice::ShowList(true));
    choose(GuiPickCueChoice::Choose(0));
    assert!(rt.sketch_picks("").is_empty(), "the edge is no new pick");
    rt.use_sketch_pick_cue(GuiPickCueChoice::ShowList(true))
        .expect("list");
    assert!(cue(&mut rt).expect("cue").list_open);

    rt.escape_active_interaction();
    assert!(cue(&mut rt).is_none_or(|it| !it.list_open));
    assert_eq!(active_tool(&rt).as_deref(), Some(CHAMFER));
    rt.escape_active_interaction();
    assert_eq!(active_tool(&rt), None);
}
