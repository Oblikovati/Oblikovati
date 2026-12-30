// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 in-canvas dimension input focus, KeyboardRouter precedence, and strict interactive tool validation.

use crate::{SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice};
use oblikovati_api::types::SKETCH_ENVIRONMENT;
use oblikovati_command_core::{
    CommandCoord, CommandSlice, CommandToken, InteractiveTool, KeyInputEvent, KeyModifiers,
    KeyboardRouter, PanelControlSpec, PanelValue, PhysicalKey, RouteDecision, RouterContext,
    ToolLaunchMode, ToolPick, ToolStepOutcome,
};

fn key_event(key: PhysicalKey, text: Option<char>) -> KeyInputEvent {
    KeyInputEvent {
        key,
        modifiers: KeyModifiers::default(),
        text,
        pressed: true,
        repeat: false,
    }
}

fn assert_routes_dimension_keys(router: &KeyboardRouter, tool: &dyn InteractiveTool) {
    let ctx = RouterContext {
        active_environment: SKETCH_ENVIRONMENT,
        ..Default::default()
    }
    .with_active_tool(tool);
    for event in [
        key_event(PhysicalKey::Alpha2, Some('2')),
        key_event(PhysicalKey::Alpha5, Some('5')),
        key_event(PhysicalKey::Tab, None),
        key_event(PhysicalKey::Enter, None),
    ] {
        assert_eq!(
            router.route(&event, &ctx),
            RouteDecision::InCanvasDimensionInput,
            "tool {} must route dimension key {:?} before Command Bar",
            tool.command_id(),
            event.key
        );
    }
}

fn start(kind: SketchToolKind) -> Box<dyn InteractiveTool> {
    SketchToolSlice::new(kind)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .expect("interactive tool")
}

fn entity(id: &str) -> ToolPick {
    ToolPick::Entity {
        id: id.into(),
        role: String::new(),
    }
}

#[test]
fn a_tool_finishes_at_its_last_pick_and_focuses_dimension_input_before_it() {
    let mut router = KeyboardRouter::new();
    SketchToolSlice::register_bindings(&mut router).expect("register bindings");
    let point = |x| ToolPick::Point2D([x, 0.0]);
    for (kind, picks) in [
        (SketchToolKind::MidpointLine, [point(0.0), point(1.0)]),
        (SketchToolKind::Rectangle, [point(0.0), point(1.0)]),
        (SketchToolKind::Circle, [point(0.0), point(1.0)]),
        (SketchToolKind::Fillet, [entity("4@0,0"), entity("7@1,1")]),
    ] {
        let mut tool = start(kind);
        assert!(!tool.dimension_input_focused());
        assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));
        let [first, second] = picks;
        let step = tool.on_viewport_pick(first);
        assert!(matches!(step, ToolStepOutcome::Continue { .. }), "{kind:?}");
        assert!(tool.dimension_input_focused());
        assert_routes_dimension_keys(&router, tool.as_ref());
        assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));
        let step = tool.on_viewport_pick(second);
        assert!(
            matches!(step, ToolStepOutcome::Committed { .. }),
            "{kind:?}"
        );
        assert!(!tool.dimension_input_focused());
    }
}

/// Scenario ellipse-12: a digit is a command alias when the active step has no typed size.
#[test]
fn a_step_without_a_size_leaves_the_keys_to_the_command_aliases() {
    let mut tool = start(SketchToolKind::Ellipse);
    let step = tool.on_viewport_pick(ToolPick::Point2D([0.0, 0.0]));
    assert!(matches!(step, ToolStepOutcome::Continue { .. }));
    assert!(!tool.dimension_input_focused());
}

/// Scenario arc-center-point-11: CenterPointArc focuses radius after center pick and sweep after start pick.
#[test]
fn center_point_arc_focuses_radius_then_sweep_hud_fields() {
    let mut router = KeyboardRouter::new();
    SketchToolSlice::register_bindings(&mut router).expect("register bindings");
    let mut tool = start(SketchToolKind::CenterPointArc);
    assert!(!tool.dimension_input_focused());
    let step = tool.on_viewport_pick(ToolPick::Point2D([0.0, 0.0]));
    assert!(matches!(step, ToolStepOutcome::Continue { .. }));
    assert!(tool.dimension_input_focused());
    assert_routes_dimension_keys(&router, tool.as_ref());
    let step = tool.on_viewport_pick(ToolPick::Point2D([0.4, 0.0]));
    assert!(matches!(step, ToolStepOutcome::Continue { .. }));
    assert!(tool.dimension_input_focused());
    assert_routes_dimension_keys(&router, tool.as_ref());
}

#[test]
fn a_line_takes_points_until_enter_and_undo_removes_the_last_one() {
    let mut line = start(SketchToolKind::Line);
    for x in [0.0, 1.0, 2.0] {
        let step = line.on_viewport_pick(ToolPick::Point2D([x, 0.0]));
        assert!(matches!(step, ToolStepOutcome::Continue { .. }));
    }
    line.on_command_token(&CommandToken::Keyword("Undo".into()));
    assert!(matches!(line.on_enter(), ToolStepOutcome::Committed { .. }));
    let points = PanelValue::Selection(vec!["*0 cm,0 cm".into(), "*1 cm,0 cm".into()]);
    assert_eq!(line.commit_values()["points"], points);
}

#[test]
fn a_typed_size_replaces_the_second_point() {
    let mut circle = start(SketchToolKind::Circle);
    circle.on_command_token(&CommandToken::Coord(CommandCoord::default()));
    let step = circle.on_command_token(&CommandToken::Value(5.0));
    assert!(
        matches!(step, ToolStepOutcome::Committed { .. }),
        "{step:?}"
    );
    assert_eq!(
        circle.commit_values()["primary"],
        PanelValue::Text("5".into())
    );
}

#[test]
fn a_pick_of_the_wrong_type_is_refused() {
    let step = start(SketchToolKind::Line).on_viewport_pick(ToolPick::Point3D([0.0; 3]));
    assert!(matches!(step, ToolStepOutcome::Rejected { .. }), "{step:?}");
}

#[test]
fn general_dimension_tool_focuses_dimension_input_after_a_pick() {
    let mut router = KeyboardRouter::new();
    SketchToolSlice::register_bindings(&mut router).expect("register bindings");
    let mut tool = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .expect("dimension tool");
    assert!(!tool.dimension_input_focused());
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));
    tool.on_viewport_pick(ToolPick::Entity {
        id: "1".into(),
        role: "point".into(),
    });
    assert!(tool.dimension_input_focused());
    tool.on_viewport_pick(ToolPick::Entity {
        id: "2".into(),
        role: "point".into(),
    });
    assert!(tool.dimension_input_focused());
    assert_routes_dimension_keys(&router, tool.as_ref());
    assert!(matches!(
        tool.on_command_token(&CommandToken::Value(42.5)),
        ToolStepOutcome::Continue { .. }
    ));
    let spec = tool.panel_spec();
    let has_expr = spec.sections[0]
        .controls
        .iter()
        .any(|c| matches!(c, PanelControlSpec::TextInput { value, .. } if value == "42.5"));
    assert!(has_expr, "panel_spec must reflect live value edits");
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
    assert!(!tool.dimension_input_focused());
}

#[test]
fn interactive_tools_reject_undeclared_panel_fields_and_unknown_keywords() {
    let mut text = SketchToolSlice::new(SketchToolKind::Text)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    // Undeclared field ID must be rejected.
    assert!(matches!(
        text.on_panel_edit("sides", PanelValue::Text("6".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        text.on_panel_edit("nonexistent", PanelValue::Toggle(true)),
        ToolStepOutcome::Rejected { .. }
    ));
    // Unknown keyword must be rejected (never silently copied into panel text).
    assert!(matches!(
        text.on_command_token(&CommandToken::Keyword("TotallyUnknown".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    // Empty text + no pick rejected; valid text + pick commits.
    text.on_panel_edit("text", PanelValue::Text("".into()));
    text.on_viewport_pick(ToolPick::Point2D([1.0, 2.0]));
    assert!(matches!(text.on_enter(), ToolStepOutcome::Rejected { .. }));
    text.on_panel_edit("text", PanelValue::Text("Part A".into()));
    assert!(matches!(text.on_enter(), ToolStepOutcome::Committed { .. }));

    let mut poly = SketchToolSlice::new(SketchToolKind::Polygon)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert!(matches!(
        poly.on_panel_edit("text", PanelValue::Text("bad".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    // The field keeps a wrong number, because the user must see it in red and correct it (#4430).
    // The refusal tells that no polygon can have it.
    assert!(matches!(
        poly.on_panel_edit("sides", PanelValue::Text("2".into())),
        ToolStepOutcome::Continue { .. }
    ));
    let refusal =
        SketchToolSlice::new(SketchToolKind::Polygon).polygon_refusal(&poly.commit_values());
    assert_eq!(refusal, Some(std::cmp::Ordering::Less));
    assert!(matches!(
        poly.on_panel_edit("sides", PanelValue::Text("8".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        poly.on_panel_edit("construction", PanelValue::Toggle(true)),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        poly.on_command_token(&CommandToken::Coord(CommandCoord {
            x: 10.0,
            y: 5.0,
            ..Default::default()
        })),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        poly.on_command_token(&CommandToken::Value(-3.0)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        poly.on_escape(),
        ToolStepOutcome::Cancelled { .. }
    ));

    let mut line = SketchToolSlice::new(SketchToolKind::Line)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert!(matches!(
        line.on_panel_edit("sides", PanelValue::Text("6".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        line.on_command_token(&CommandToken::Keyword("UnknownOpt".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    // "Done" before 2 picks must still enforce min_picks!
    assert!(matches!(
        line.on_command_token(&CommandToken::Keyword("Done".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    line.on_viewport_pick(ToolPick::Point2D([0.0, 0.0]));
    line.on_viewport_pick(ToolPick::Point2D([5.0, 0.0]));
    assert!(matches!(
        line.on_command_token(&CommandToken::Keyword("Done".into())),
        ToolStepOutcome::Committed { .. }
    ));
}

/// Scenario create-block-12: a click beside the lines keeps the prompt of the tangent circle.
#[test]
fn a_click_on_empty_space_keeps_the_prompt_of_a_tool_that_needs_lines() {
    let mut tool = start(SketchToolKind::TangentCircle);
    let wanted = ToolStepOutcome::Continue {
        prompt: tool.prompt().into(),
        message: None,
    };
    let before = tool.commit_values();
    assert_eq!(tool.on_viewport_pick(ToolPick::Point2D([0.6, 0.4])), wanted);
    assert_eq!(tool.commit_values(), before);
    let position = oblikovati_command_core::CommandCoord {
        x: 0.6,
        y: 0.4,
        z: 0.0,
        relative: false,
        has_z: false,
    };
    let typed = tool.on_command_token(&CommandToken::Coord(position));
    assert!(
        matches!(typed, ToolStepOutcome::Rejected { .. }),
        "{typed:?}"
    );
}
