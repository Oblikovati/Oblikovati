// SPDX-License-Identifier: GPL-2.0-only

//! The steps and the questions of Stretch and Scale (#4430).

use super::{
    call_wire,
    sketch_rotate_tests::{angle as factor, ends, is_near, panel},
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, press},
    sketch_transform_tests::{shows_precise_input, started, switch},
};
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_ADD_ENTITY,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiPrecisePoint, GuiShellAction, PropertyPanelEvent};
use oblikovati_viewport::ViewportPhysicalKey as Key;
use serde_json::json;

const STRETCH: &str = "Sketch.Stretch";
const SCALE: &str = "Sketch.Scale";

/// Two lines with the common corner (3, 1), and the first one is selected in `command`.
fn at_corner(command: &str) -> Runtime {
    let mut rt = open_sketch();
    let corner = json!({"sketchIndex": 0, "kind": "polyline",
        "points": [[1.0, 1.0], [3.0, 1.0], [3.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, corner);
    rt.start_command(command).expect("a sketch command");
    frame(&mut rt);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.7, 1.0]);
    assert_eq!(rt.status_message(), "Specify the base point");
    click(&mut rt, [1.0, 1.0]);
    rt
}

fn choose(rt: &mut Runtime, field: &str, value: &str) {
    rt.apply_panel_field_change(field, PanelValue::Choice(value.into()));
}

/// Stretch-01, stretch-17: No keeps the corner, and the second line becomes longer.
#[test]
fn no_stretches_the_connected_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_corner(STRETCH);
    assert_eq!(panel(&rt).title, "Remove Constraints");
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    assert_eq!(rt.status_message(), "Specify the endpoint");
    click(&mut rt, [1.0, 0.0]);
    let [first, second] = [0, 1].map(|line| ends(&mut rt, line));
    assert!(
        is_near(first[0], [1.0, 0.0]) && is_near(first[1], [3.0, 0.0]),
        "{first:?}"
    );
    assert!(
        is_near(second[0], [3.0, 0.0]) && is_near(second[1], [3.0, 2.0]),
        "{second:?}"
    );
    assert_eq!(rt.status_message(), "Select sketch geometry to stretch");
}

/// Stretch-47: Yes leaves the second line where it is.
#[test]
fn yes_detaches_the_stretched_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_corner(STRETCH);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    click(&mut rt, [1.0, 0.0]);
    let [first, second] = [0, 1].map(|line| ends(&mut rt, line));
    assert!(is_near(first[1], [3.0, 0.0]), "{first:?}");
    assert!(is_near(second[0], [3.0, 1.0]), "{second:?}");
}

/// Stretch-14: the origin holds the lower line. The tool stays at the end point, also after another
/// policy, which is for the next stretch.
#[test]
fn a_held_stretch_waits_for_another_end_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(STRETCH);
    switch(&mut rt, "optimize", true);
    choose(&mut rt, "relations", "Never");
    click(&mut rt, [1.5, 0.0]);
    click(&mut rt, [3.0, 0.0]);
    for policy in ["Never", "Always"] {
        choose(&mut rt, "relations", policy);
        click(&mut rt, [3.0, -1.0]);
        let status = rt.status_message();
        assert!(
            status.contains("holds") && status.contains("endpoint"),
            "{status}"
        );
        assert!(is_near(ends(&mut rt, 0)[1], [3.0, 0.0]));
    }
    press(&mut rt, &[Key::Escape]);
    rt.start_command(STRETCH).expect("Stretch");
    frame(&mut rt);
    for place in [[1.5, 0.0], [3.0, 0.0], [3.0, -1.0]] {
        click(&mut rt, place);
    }
    assert!(
        is_near(ends(&mut rt, 0)[1], [3.0, -1.0]),
        "{}",
        rt.status_message()
    );
}

/// Stretch-08, stretch-09: a click on empty space selects nothing, and the end of a line moves
/// alone, without a question.
#[test]
fn the_common_end_of_two_lines_moves_alone() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let corner = json!({"sketchIndex": 0, "kind": "polyline",
        "points": [[1.0, 1.0], [3.0, 1.0], [3.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, corner);
    rt.start_command(STRETCH).expect("Stretch");
    frame(&mut rt);
    for place in [[-2.0, -1.0], [-1.0, -2.0]] {
        click(&mut rt, place);
        assert_eq!(rt.status_message(), "Select sketch geometry to stretch");
    }
    switch(&mut rt, "optimize", true);
    for place in [[3.0, 1.0], [3.0, 1.0], [4.0, 1.0]] {
        click(&mut rt, place);
    }
    let [first, second] = [0, 1].map(|line| ends(&mut rt, line));
    assert!(is_near(first[0], [1.0, 1.0]) && is_near(first[1], [4.0, 1.0]));
    assert!(is_near(second[0], [4.0, 1.0]) && is_near(second[1], [3.0, 2.0]));
}

/// Stretch-07: a typed end point starts at the base point.
#[test]
fn a_typed_end_point_starts_at_the_base_point_of_stretch() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(STRETCH);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    click(&mut rt, [3.0, 1.0]);
    rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(GuiPrecisePoint {
        at: [0.0, 5.0],
        from_triad: true,
    }));
    assert_eq!(ends(&mut rt, 1), [[0.0, 1.5], [3.0, 1.5]]);
    rt.run_command_or_status("Edit.Undo");
    assert_eq!(
        ends(&mut rt, 1),
        [[0.0, 1.0], [3.0, 1.0]],
        "one step of Undo"
    );
}

/// Scale-05, scale-07, scale-11: the factor starts at zero, and it is empty after Apply.
#[test]
fn the_factor_starts_at_zero_and_is_empty_after_apply() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(SCALE);
    switch(&mut rt, "optimize", true);
    assert_eq!(factor(&rt).as_deref(), Some(""));
    click(&mut rt, [1.5, 1.0]);
    assert!(!panel(&rt).actions.can_apply || !panel(&rt).is_valid());
    click(&mut rt, [0.0, 1.0]);
    assert_eq!(factor(&rt).as_deref(), Some("0"));
    assert!(panel(&rt).actions.can_apply);
    press(&mut rt, &[Key::Minus, Key::Alpha1]);
    assert_eq!(factor(&rt).as_deref(), Some("-1"));
    assert!(panel(&rt).refused_fields.contains("primary") && !panel(&rt).actions.can_apply);
    press(&mut rt, &[Key::Backspace, Key::Backspace, Key::Alpha2]);
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    let end = ends(&mut rt, 1)[1];
    assert!(is_near(end, [6.0, 1.0]), "{end:?} {}", rt.status_message());
    assert_eq!(factor(&rt).as_deref(), Some(""));
    assert_eq!(rt.status_message(), "Select sketch geometry to scale");
}

/// Scale-08: zero removes the curve, and Undo brings it back.
#[test]
fn the_factor_zero_removes_the_curve_until_undo() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(SCALE);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    click(&mut rt, [0.0, 1.0]);
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    assert_eq!(
        entities(&mut rt, "line").len(),
        1,
        "{}",
        rt.status_message()
    );
    rt.run_command_or_status("Edit.Undo");
    assert_eq!(entities(&mut rt, "line").len(), 2);
}

/// Stretch-06, stretch-07, scale-09: the window is there only while the tool takes a position, and
/// the switch stays on.
#[test]
fn precise_input_is_open_only_for_a_position() {
    let _lease = crate::test_context::acquire();
    for command in [STRETCH, SCALE] {
        let mut rt = started(command);
        switch(&mut rt, "precise", true);
        switch(&mut rt, "optimize", true);
        assert!(!shows_precise_input(&mut rt), "{command}: geometry");
        click(&mut rt, [1.5, 1.0]);
        assert!(shows_precise_input(&mut rt), "{command}: base point");
        type_place(&mut rt, [0.0, 10.0]);
        assert_eq!(shows_precise_input(&mut rt), command == STRETCH);
        assert!(precise_is_on(&rt), "{command}: the switch is a setting");
    }
}

/// Stretch-21: the user closes the window, and that also changes the switch.
#[test]
fn the_window_that_the_user_closes_stays_closed() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(STRETCH);
    switch(&mut rt, "precise", true);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    assert!(shows_precise_input(&mut rt));
    type_place(&mut rt, [0.0, 10.0]);
    type_place(&mut rt, [0.0, 20.0]);
    assert!(!shows_precise_input(&mut rt), "the next selection");
    assert!(precise_is_on(&rt));
    click(&mut rt, [1.5, 2.0]);
    assert!(shows_precise_input(&mut rt), "the next base point");
    rt.shell.request_action(GuiShellAction::ClosePreciseInput);
    assert!(!shows_precise_input(&mut rt) && !precise_is_on(&rt));
}

fn type_place(rt: &mut Runtime, at: [f64; 2]) {
    rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(GuiPrecisePoint {
        at,
        from_triad: false,
    }));
}

fn precise_is_on(rt: &Runtime) -> bool {
    let tool = rt.workspace.repl().active_tool().expect("an open tool");
    format!("{:?}", tool.commit_values().get("precise")).contains("on\"")
}

/// Stretch the upper line of a pair upward by 1 cm; a dimension of 1 cm holds the pair. The heights
/// of the two lines after that.
fn stretched_pair(policy: &str, answer: Option<PropertyPanelEvent>) -> [f64; 2] {
    let mut rt = open_sketch();
    let mut starts = Vec::new();
    for height in [0.5, 1.5] {
        let line = json!({"sketchIndex": 0, "kind": "line",
            "points": [[1.0, height], [4.0, height]]});
        let added = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
        starts.push(added["pointIds"][0].clone());
    }
    let spacing = json!({"sketchIndex": 0, "kind": "distance", "orientation": "vertical", "entities": starts,
        "expression": "10 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, spacing);
    rt.start_command(STRETCH).expect("Stretch");
    frame(&mut rt);
    switch(&mut rt, "optimize", true);
    choose(&mut rt, "dimensions", policy);
    click(&mut rt, [2.0, 1.5]);
    click(&mut rt, [1.0, 1.5]);
    if let Some(answer) = answer {
        assert_eq!(panel(&rt).title, "Relax Dimensions");
        rt.handle_property_panel_event(&answer);
    }
    click(&mut rt, [1.0, 2.5]);
    [0, 1].map(|line| (ends(&mut rt, line)[0][1] * 20.0).round() / 20.0)
}

/// Stretch-28, -29, -42, -58: the policy tells which of the two lines moves.
#[test]
fn a_dimension_to_other_geometry_follows_its_policy() {
    let _lease = crate::test_context::acquire();
    let (yes, no) = (PropertyPanelEvent::Ok, PropertyPanelEvent::Cancel);
    assert_eq!(stretched_pair("Prompt", Some(yes)), [0.5, 2.5]);
    assert_eq!(stretched_pair("Prompt", Some(no)), [1.5, 2.5]);
    assert_eq!(stretched_pair("Always", None), [0.5, 2.5]);
    assert_eq!(stretched_pair("If No Equation", None), [0.5, 2.5]);
    assert_eq!(stretched_pair("Never", None), [0.5, 1.5]);
}

/// Stretch-15: the sides of a rectangle stay perpendicular while its height gets a new value.
#[test]
fn a_rectangle_with_a_height_becomes_higher() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let shape = json!({"sketchIndex": 0, "kind": "polyline", "closed": true,
        "points": [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]]});
    let corners = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, shape)["pointIds"].clone();
    let sides = entities(&mut rt, "line");
    for pair in sides.windows(2) {
        let relation = json!({"sketchIndex": 0, "kind": "perpendicular",
            "entities": [pair[0]["id"], pair[1]["id"]]});
        call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, relation);
    }
    let height = json!({"sketchIndex": 0, "kind": "distance", "orientation": "vertical",
        "entities": [corners[1], corners[2]], "expression": "10 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, height);
    rt.start_command(STRETCH).expect("Stretch");
    frame(&mut rt);
    switch(&mut rt, "optimize", true);
    choose(&mut rt, "dimensions", "Always");
    choose(&mut rt, "relations", "Never");
    click(&mut rt, [1.3, 1.0]);
    click(&mut rt, [0.0, 1.0]);
    type_place(&mut rt, [0.0, 15.0]);
    assert_eq!(rt.status_message(), "Select sketch geometry to stretch");
    assert!(is_near(ends(&mut rt, 2)[0], [2.0, 1.5]));
}

/// Stretch-33: the view shows the line at the typed position while the pointer is somewhere else.
#[test]
fn a_typed_position_moves_the_preview() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_corner(STRETCH);
    rt.answer_transform_page(false);
    let mut show = |point| {
        rt.handle_shell_action(&GuiShellAction::PreviewPrecisePoint(point));
        rt.refresh_sketch_preview();
        let strokes = rt.take_sketch_preview().flatten().expect("new strokes");
        let color = oblikovati_api::types::Rgba::default();
        format!(
            "{:?}",
            strokes.sample_preview(0.01, &color).expect("strokes")
        )
    };
    let typed = |x| GuiPrecisePoint {
        at: [x, 0.0],
        from_triad: true,
    };
    let first = show(Some(typed(5.0)));
    assert_ne!(first, show(Some(typed(9.0))));
    assert_eq!(first, show(Some(typed(5.0))));
}

/// Stretch-53: a triad at a different place ends the base point, and the triad stays there.
#[test]
fn a_moved_triad_makes_stretch_ask_for_its_base_point_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_corner(STRETCH);
    rt.answer_transform_page(false);
    assert!(rt.transform_has_base());
    let step = GuiShellAction::PreciseTriad(oblikovati_gui::GuiTriadStep::Reposition);
    rt.handle_shell_action(&step);
    click(&mut rt, [1.0, 1.0]);
    click(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.status_message(), "Specify the base point");
    assert!(!rt.transform_has_base() && is_near(rt.triad_place(), [3.0, 1.0]));
    assert!(is_near(ends(&mut rt, 0)[0], [1.0, 1.0]), "nothing moved");
    click(&mut rt, [1.0, 1.0]);
    assert!(rt.transform_has_base());
}

/// Stretch-44: the origin has a sketch point, and the view shows the line there too.
#[test]
fn a_typed_position_at_the_origin_has_a_preview() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.5, 1.5], [2.5, 2.5]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    rt.start_command(STRETCH).expect("Stretch");
    frame(&mut rt);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.3, 1.9]);
    click(&mut rt, [0.5, 1.5]);
    assert_eq!(rt.status_message(), "Specify the endpoint");
    let mut show = |at| {
        let typed = GuiPrecisePoint {
            at,
            from_triad: false,
        };
        rt.handle_shell_action(&GuiShellAction::PreviewPrecisePoint(Some(typed)));
        rt.refresh_sketch_preview();
        let strokes = rt.take_sketch_preview().flatten().expect("new strokes");
        let color = oblikovati_api::types::Rgba::default();
        strokes.sample_preview(0.01, &color).expect("strokes").len()
    };
    let beside = show([1.0, 0.0]);
    assert!(show([0.0, 0.0]) >= beside);
}

/// Scale-18: a factor that came before the geometry stays in the field until Apply.
#[test]
fn a_factor_from_before_the_geometry_waits_for_apply() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(SCALE);
    rt.apply_panel_field_change("primary", PanelValue::Expression("4/2".into()));
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    click(&mut rt, [0.0, 0.0]);
    assert_eq!(rt.status_message(), "Specify the scale factor");
    assert_eq!(factor(&rt).as_deref(), Some("4/2"));
    assert!(panel(&rt).actions.can_apply);
}

/// Stretch-43: Always gives a dimension with an equation the measured value.
#[test]
fn always_replaces_the_equation_of_a_dimension() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let lines = [
        [[1.0, 0.5], [4.0, 0.5]],
        [[1.0, 1.5], [4.0, 1.5]],
        [[1.0, -2.0], [2.0, -2.0]],
    ];
    let ends_of = lines.map(|points| {
        let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line)["pointIds"].clone()
    });
    let width = json!({"sketchIndex": 0, "kind": "distance", "orientation": "aligned",
        "entities": ends_of[2], "expression": "10 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, width);
    let spacing = json!({"sketchIndex": 0, "kind": "distance", "orientation": "vertical",
        "entities": [ends_of[0][0], ends_of[1][0]], "expression": "d0"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, spacing);
    let fixed = json!({"sketchIndex": 0, "kind": "point", "points": [[1.0, 2.5]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, fixed);
    rt.start_command(STRETCH).expect("Stretch");
    frame(&mut rt);
    switch(&mut rt, "optimize", true);
    choose(&mut rt, "dimensions", "Always");
    for place in [[2.0, 1.5], [1.0, 1.5], [1.0, 2.5]] {
        click(&mut rt, place);
    }
    let status = rt.status_message().to_owned();
    assert!(is_near(ends(&mut rt, 1)[0], [1.0, 2.5]), "{status}");
    assert!(is_near(ends(&mut rt, 0)[0], [1.0, 0.5]));
}

/// Scale-13: the position (0, 0) in the fields is the base point.
#[test]
fn a_typed_base_point_is_the_center_of_scale() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(SCALE);
    switch(&mut rt, "precise", true);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    let zero = GuiPrecisePoint {
        at: [0.0, 0.0],
        from_triad: true,
    };
    rt.handle_shell_action(&GuiShellAction::PreviewPrecisePoint(Some(zero)));
    frame(&mut rt);
    rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(zero));
    frame(&mut rt);
    press(&mut rt, &[Key::Alpha2]);
    frame(&mut rt);
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    let line = ends(&mut rt, 1);
    let status = rt.status_message();
    assert!(
        is_near(line[0], [0.0, 2.0]) && is_near(line[1], [6.0, 2.0]),
        "{line:?} {status}"
    );
}

/// Scale-10, scale-11: the preview stands for the curve, and a refused factor shows the curve again.
#[test]
fn scale_hides_the_curve_that_its_preview_replaces() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(SCALE);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    assert!(rt.workspace.replaced_tool_sources().is_empty(), "no center");
    click(&mut rt, [0.0, 1.0]);
    assert_eq!(rt.workspace.replaced_tool_sources().len(), 1);
    press(&mut rt, &[Key::Minus, Key::Alpha1]);
    assert!(rt.workspace.replaced_tool_sources().is_empty(), "refused");
    rt.finish_sketch_tool(false);
    assert!(rt.workspace.replaced_tool_sources().is_empty(), "no tool");
}
