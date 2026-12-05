// SPDX-License-Identifier: GPL-2.0-only

use super::*;

fn op(id: &str, cmd: &str, scope: BindingScope, chord: &str) -> BindableOperation {
    BindableOperation {
        id: id.into(),
        command_id: cmd.into(),
        label: id.into(),
        scope,
        trigger: TriggerMode::PressOnce,
        default_chord: Some(ShortcutChord::parse(chord).unwrap()),
    }
}

#[test]
fn bare_printable_shortcut_is_rejected_and_disjoint_scopes_coexist() {
    assert!(ShortcutChord::parse("E").is_err());
    assert!(ShortcutChord::parse("r").is_err());
    assert!(ShortcutChord::parse("Shift+E").is_ok());
    assert!(ShortcutChord::parse("F6").is_ok());
    assert!(ShortcutChord::parse("F13").is_err());
    assert!(ShortcutChord::parse("Bogus+A").is_err());
    assert!(ShortcutChord::parse("").is_err());
    assert_eq!(
        ShortcutChord::parse("Ctrl+Alt+Shift+E")
            .unwrap()
            .to_string(),
        "Ctrl+Alt+Shift+E"
    );

    let mut router = KeyboardRouter::new();
    router
        .register_operation(op(
            "global.undo",
            "Edit.Undo",
            BindingScope::Global,
            "Ctrl+Z",
        ))
        .unwrap();
    assert!(
        router
            .register_operation(op(
                "part.undo",
                "Part.Undo",
                BindingScope::Environment(1),
                "Ctrl+Z"
            ))
            .is_err()
    );
    router
        .register_operation(op(
            "part.extrude",
            "Create.Extrude",
            BindingScope::Environment(1),
            "Shift+E",
        ))
        .unwrap();
    router
        .register_operation(op(
            "sketch.extend",
            "Sketch.Extend",
            BindingScope::Environment(2),
            "Shift+E",
        ))
        .unwrap();
    assert!(
        router
            .register_operation(op(
                "part.other",
                "Create.Other",
                BindingScope::Environment(1),
                "Shift+E"
            ))
            .is_err()
    );
    router
        .customize_chord("part.extrude", ShortcutChord::parse("Alt+E").unwrap())
        .unwrap();
    assert!(
        router
            .customize_chord("missing.op", ShortcutChord::parse("Alt+X").unwrap())
            .is_err()
    );
    assert_eq!(router.operations().count(), 3);
}

#[test]
fn five_level_precedence_chain_routes_deterministically() {
    let mut router = KeyboardRouter::new();
    router
        .register_operation(op(
            "global.undo",
            "Edit.Undo",
            BindingScope::Global,
            "Ctrl+Z",
        ))
        .unwrap();
    router
        .register_operation(op(
            "sketch.tangent",
            "Sketch.Line.TangentArc",
            BindingScope::ActiveTool("Sketch.Line".into()),
            "Alt+A",
        ))
        .unwrap();
    router
        .register_operation(op(
            "env.align",
            "Part.Align",
            BindingScope::Environment(1),
            "Alt+A",
        ))
        .unwrap();

    let digit = KeyEvent::new(KeyCode::Char('5'), Modifiers::NONE);
    let tab = KeyEvent::new(KeyCode::Tab, Modifiers::NONE);
    let bare_e = KeyEvent::new(KeyCode::Char('e'), Modifiers::NONE);
    let alt_a = KeyEvent::new(KeyCode::Char('a'), Modifiers::alt());
    let ctrl_z = KeyEvent::new(KeyCode::Char('z'), Modifiers::ctrl());

    // 1. Modal text beats everything.
    let mut focus = FocusState {
        modal_text_widget_focused: true,
        tool_dimension_box_focused: true,
        keytips_active: true,
        active_environment: Environment(1),
        active_tool: Some("Sketch.Line".into()),
    };
    assert_eq!(
        router.route(digit, &focus),
        KeyRouteDecision::RouteToModalText
    );

    // 2. Active tool dimension box captures digits & Tab over Command Bar.
    focus.modal_text_widget_focused = false;
    assert_eq!(
        router.route(digit, &focus),
        KeyRouteDecision::RouteToToolDimensionBox
    );
    assert_eq!(
        router.route(tab, &focus),
        KeyRouteDecision::RouteToToolDimensionBox
    );

    // 3. KeyTips outranks shortcuts when dimension box is unfocused.
    focus.tool_dimension_box_focused = false;
    assert_eq!(
        router.route(alt_a, &focus),
        KeyRouteDecision::RouteToKeyTips
    );

    // 4. Scoped shortcuts: ActiveTool > Environment > Global.
    focus.keytips_active = false;
    assert_eq!(
        router.route(alt_a, &focus),
        KeyRouteDecision::InvokeOperation {
            operation_id: "sketch.tangent".into(),
            command_id: "Sketch.Line.TangentArc".into(),
            scope: BindingScope::ActiveTool("Sketch.Line".into()),
            trigger: TriggerMode::PressOnce,
        }
    );
    focus.active_tool = None;
    assert_eq!(
        router.route(alt_a, &focus),
        KeyRouteDecision::InvokeOperation {
            operation_id: "env.align".into(),
            command_id: "Part.Align".into(),
            scope: BindingScope::Environment(1),
            trigger: TriggerMode::PressOnce,
        }
    );
    assert_eq!(
        router.route(ctrl_z, &focus),
        KeyRouteDecision::InvokeOperation {
            operation_id: "global.undo".into(),
            command_id: "Edit.Undo".into(),
            scope: BindingScope::Global,
            trigger: TriggerMode::PressOnce,
        }
    );

    // 5. Bare printable letter always seeds the Command Bar when idle.
    assert_eq!(
        router.route(bare_e, &focus),
        KeyRouteDecision::BeginCommandTyping('e')
    );
    assert_eq!(
        router.route(KeyEvent::new(KeyCode::F(12), Modifiers::NONE), &focus),
        KeyRouteDecision::Unhandled
    );
}
