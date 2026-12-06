// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 in-canvas dimension input focus, KeyboardRouter precedence, and strict interactive tool validation.

use oblikovati_api::types::SKETCH_ENVIRONMENT;
use oblikovati_command_core::{
    CommandCoord, CommandSlice, CommandToken, InteractiveTool, KeyInputEvent, KeyModifiers,
    KeyboardRouter, PanelControlSpec, PanelValue, PhysicalKey, RouteDecision, RouterContext,
    ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_sketch::{
    SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice,
    register_sketch_bindings,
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

#[test]
fn placement_tools_enforce_min_picks_and_focus_dimension_input() {
    let mut router = KeyboardRouter::new();
    register_sketch_bindings(&mut router).expect("register bindings");
    for (kind, required_picks) in [
        (SketchToolKind::Line, 2usize),
        (SketchToolKind::MidpointLine, 2),
        (SketchToolKind::Rectangle, 2),
        (SketchToolKind::Circle, 2),
        (SketchToolKind::Fillet, 2),
        (SketchToolKind::Offset, 1),
    ] {
        let mut tool = SketchToolSlice::new(kind)
            .start_tool(ToolLaunchMode::Create)
            .into_option()
            .expect("interactive tool");
        assert!(!tool.dimension_input_focused());
        // Zero picks must be rejected on placement tools.
        assert!(
            matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }),
            "{kind:?} must reject commit with zero picks"
        );
        let first = tool.on_viewport_pick(ToolPick::Point2D([0.0, 0.0]));
        assert!(matches!(first, ToolStepOutcome::Continue { .. }));
        assert!(tool.dimension_input_focused());
        assert_routes_dimension_keys(&router, tool.as_ref());
        if required_picks > 1 {
            assert!(
                matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }),
                "{kind:?} must reject commit before {required_picks} picks"
            );
            let second = tool.on_viewport_pick(ToolPick::Point2D([10.0, 0.0]));
            assert!(matches!(second, ToolStepOutcome::Continue { .. }));
        }
        assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
        assert!(!tool.dimension_input_focused());
    }
}

#[test]
fn general_dimension_tool_focuses_dimension_input_after_two_picks() {
    let mut router = KeyboardRouter::new();
    register_sketch_bindings(&mut router).expect("register bindings");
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
    assert!(!tool.dimension_input_focused());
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
    let has_expr = spec.sections[0].controls.iter().any(|c| {
        matches!(c, PanelControlSpec::QuantityInput { expression, .. } if expression == "42.5 mm")
    });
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
    assert!(matches!(
        poly.on_panel_edit("sides", PanelValue::Text("2".into())),
        ToolStepOutcome::Rejected { .. }
    ));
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
    assert!(matches!(
        line.on_command_token(&CommandToken::Keyword("Arc".into())),
        ToolStepOutcome::Continue { .. }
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
