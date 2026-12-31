// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `ShortcutChord` validation and 5-level `KeyboardRouter` precedence.

use oblikovati_api::types::{SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingError, BindingScope, KeyInputEvent, KeyModifiers, KeyboardRouter,
    PhysicalKey, RouteDecision, RouterContext, ShortcutChord, TriggerMode,
};

fn press(key: PhysicalKey, text: Option<char>, mods: KeyModifiers) -> KeyInputEvent {
    KeyInputEvent {
        key,
        modifiers: mods,
        text,
        pressed: true,
        repeat: false,
    }
}

#[test]
fn keyboard_router_enforces_mandatory_printable_modifier_and_scope_conflict_rules() {
    for bad in ["E", "R", "L", "C", "5", "Space"] {
        assert!(
            matches!(
                ShortcutChord::parse(bad),
                Err(BindingError::BarePrintableShortcut { .. })
            ),
            "expected bare printable shortcut {bad:?} to fail"
        );
    }
    assert!(matches!(
        ShortcutChord::try_new(PhysicalKey::E, false, false, false),
        Err(BindingError::BarePrintableShortcut {
            key: PhysicalKey::E
        })
    ));
    assert!(matches!(
        ShortcutChord::try_new(PhysicalKey::LeftCtrl, true, false, false),
        Err(BindingError::ModifierOnlyKey {
            key: PhysicalKey::LeftCtrl
        })
    ));
    assert!(ShortcutChord::parse("").is_err());
    assert!(ShortcutChord::parse("Ctrl+NotAKey").is_err());

    let shift_m = ShortcutChord::parse("Shift+M").unwrap();
    assert_eq!(shift_m.key(), PhysicalKey::M);
    assert!(shift_m.shift() && !shift_m.ctrl() && !shift_m.alt());
    assert_eq!(shift_m.to_string(), "Shift+M");
    assert_eq!(
        ShortcutChord::parse("Esc").unwrap().key(),
        PhysicalKey::Escape
    );
    assert_eq!(
        ShortcutChord::parse("Del").unwrap().key(),
        PhysicalKey::Delete
    );

    let mut router = KeyboardRouter::with_canonical_defaults();

    // Disjoint environments may bind the same modified chord without conflict.
    router
        .register_operation(BindableOperation {
            operation_id: "Sketch2D.Mirror".into(),
            command_id: "Sketch.Mirror".into(),
            display_name: "Mirror 2D".into(),
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(shift_m),
        })
        .unwrap();
    router
        .register_operation(BindableOperation {
            operation_id: "Sketch3D.Mirror".into(),
            command_id: "Sketch3D.Mirror".into(),
            display_name: "Mirror 3D".into(),
            scope: BindingScope::Environment(SKETCH3_D_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(shift_m),
        })
        .unwrap();

    // Disjoint active tools may also bind the same modified chord without conflict.
    let shift_t = ShortcutChord::parse("Shift+T").unwrap();
    router
        .register_operation(BindableOperation {
            operation_id: "Line.Tangent".into(),
            command_id: "Sketch.Line.Tangent".into(),
            display_name: "Toggle Tangent".into(),
            scope: BindingScope::ActiveTool("Sketch.Line".into()),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(shift_t),
        })
        .unwrap();
    router
        .register_operation(BindableOperation {
            operation_id: "Extrude.Taper".into(),
            command_id: "Create.Extrude.Taper".into(),
            display_name: "Toggle Taper".into(),
            scope: BindingScope::ActiveTool("Create.Extrude".into()),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(shift_t),
        })
        .unwrap();

    // Duplicate within the same scope fails registration.
    assert!(matches!(
        router.register_operation(BindableOperation {
            operation_id: "Sketch2D.Duplicate".into(),
            command_id: "Sketch.Other".into(),
            display_name: "Other".into(),
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(shift_m),
        }),
        Err(BindingError::ScopeConflict { .. })
    ));

    // Colliding with Global (Ctrl+Z) fails registration and rebind.
    let ctrl_z = ShortcutChord::parse("Ctrl+Z").unwrap();
    assert!(matches!(
        router.register_operation(BindableOperation {
            operation_id: "Sketch2D.StealUndo".into(),
            command_id: "Sketch.Steal".into(),
            display_name: "Steal".into(),
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ctrl_z),
        }),
        Err(BindingError::ScopeConflict { .. })
    ));
    assert!(matches!(
        router.rebind("Sketch2D.Mirror", Some(ctrl_z)),
        Err(BindingError::ScopeConflict { .. })
    ));
    assert!(matches!(
        router.rebind("Missing.Op", None),
        Err(BindingError::UnknownOperation { .. })
    ));

    let alt_m = ShortcutChord::parse("Alt+M").unwrap();
    router.rebind("Sketch2D.Mirror", Some(alt_m)).unwrap();
    assert_eq!(router.effective_chord("Sketch2D.Mirror"), Some(alt_m));
    assert!(!router.search_operations("mirror").is_empty());
}

#[test]
fn keyboard_router_proves_all_five_precedence_levels() {
    let mut router = KeyboardRouter::with_canonical_defaults();
    let shift_l = ShortcutChord::parse("Shift+L").unwrap();
    router
        .register_operation(BindableOperation {
            operation_id: "Line.ConstructionToggle".into(),
            command_id: "Sketch.Line.Construction".into(),
            display_name: "Construction Mode".into(),
            scope: BindingScope::ActiveTool("Sketch.Line".into()),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(shift_l),
        })
        .unwrap();

    // The sketch owns its Line command, so the shell has no operation for it.
    router
        .register_operation(BindableOperation {
            operation_id: "Sketch.Line".into(),
            command_id: "Sketch.Line".into(),
            display_name: "Line".into(),
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(shift_l),
        })
        .unwrap();

    // Register a Shift+C sketch shortcut to prove Shift+Letter survives in-canvas dimension focus
    // even when the letter ('c') is also a dimension unit character.
    router
        .register_operation(BindableOperation {
            operation_id: "Sketch.Circle".into(),
            command_id: "Sketch.Circle".into(),
            display_name: "Circle".into(),
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+C").unwrap()),
        })
        .unwrap();

    let plain = KeyModifiers::default();
    let ctrl = KeyModifiers {
        ctrl: true,
        ..plain
    };
    let shift = KeyModifiers {
        shift: true,
        ..plain
    };

    // Level 1: Modal text widget captures typing & unbound Ctrl chords, while Escape and global
    // Ctrl shortcuts (Ctrl+Z, Ctrl+S) survive unless a popup is open.
    let modal_ctx = RouterContext {
        modal_text_focus: true,
        popup_open: false,
        in_canvas_dimension_focus: true,
        ribbon_keytips_active: true,
        active_tool: Some("Sketch.Line".into()),
        active_environment: SKETCH_ENVIRONMENT,
        dialog: None,
    };
    assert_eq!(
        router.route(&press(PhysicalKey::Alpha5, Some('5'), plain), &modal_ctx),
        RouteDecision::ModalTextWidget
    );
    assert_eq!(
        router.route(&press(PhysicalKey::A, Some('a'), ctrl), &modal_ctx),
        RouteDecision::ModalTextWidget
    );
    assert!(matches!(
        router.route(&press(PhysicalKey::Z, Some('z'), ctrl), &modal_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Global,
            pressed: true,
            ..
        } if command_id == "Edit.Undo"
    ));
    assert!(matches!(
        router.route(&press(PhysicalKey::Escape, None, plain), &modal_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Global,
            pressed: true,
            ..
        } if command_id == "Tool.Cancel"
    ));
    let popup_ctx = RouterContext {
        popup_open: true,
        ..modal_ctx.clone()
    };
    assert_eq!(
        router.route(&press(PhysicalKey::Escape, None, plain), &popup_ctx),
        RouteDecision::ModalTextWidget
    );

    // Level 2: Active Sketch.Line in-canvas dimension box captures digits, expressions, & Tab,
    // while Shift+Letter tool shortcuts and Ctrl shortcuts still resolve at Level 4.
    let dim_ctx = RouterContext {
        in_canvas_dimension_focus: true,
        active_tool: Some("Sketch.Line".into()),
        active_environment: SKETCH_ENVIRONMENT,
        ..RouterContext::default()
    };
    assert_eq!(
        router.route(&press(PhysicalKey::Alpha5, Some('5'), plain), &dim_ctx),
        RouteDecision::InCanvasDimensionInput
    );
    assert_eq!(
        router.route(&press(PhysicalKey::Tab, None, plain), &dim_ctx),
        RouteDecision::InCanvasDimensionInput
    );
    assert_eq!(
        router.route(&press(PhysicalKey::Equal, Some('+'), shift), &dim_ctx),
        RouteDecision::InCanvasDimensionInput
    );
    assert!(matches!(
        router.route(&press(PhysicalKey::C, Some('C'), shift), &dim_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            pressed: true,
            ..
        } if command_id == "Sketch.Circle"
    ));
    assert!(matches!(
        router.route(&press(PhysicalKey::Z, None, ctrl), &dim_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Global,
            pressed: true,
            ..
        } if command_id == "Edit.Undo"
    ));

    // Level 3: Ribbon KeyTips intercepts keys when active.
    let keytip_ctx = RouterContext {
        ribbon_keytips_active: true,
        ..RouterContext::default()
    };
    assert_eq!(
        router.route(&press(PhysicalKey::E, Some('e'), plain), &keytip_ctx),
        RouteDecision::RibbonKeyTip
    );

    // Level 4: Scope precedence ActiveTool -> Environment -> Global, with pressed state on HoldContinuous.
    let tool_ctx = RouterContext {
        active_tool: Some("Sketch.Line".into()),
        active_environment: SKETCH_ENVIRONMENT,
        ..RouterContext::default()
    };
    assert!(matches!(
        router.route(&press(PhysicalKey::L, None, shift), &tool_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::ActiveTool(_),
            pressed: true,
            ..
        } if command_id == "Sketch.Line.Construction"
    ));
    let sketch_ctx = RouterContext {
        active_environment: SKETCH_ENVIRONMENT,
        ..RouterContext::default()
    };
    assert!(matches!(
        router.route(&press(PhysicalKey::L, None, shift), &sketch_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            pressed: true,
            ..
        } if command_id == "Sketch.Line"
    ));
    assert!(matches!(
        router.route(&press(PhysicalKey::F2, None, plain), &sketch_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Global,
            trigger: TriggerMode::HoldContinuous,
            pressed: true,
            ..
        } if command_id == "View.Pan"
    ));
    let f2_release = KeyInputEvent {
        pressed: false,
        ..press(PhysicalKey::F2, None, plain)
    };
    assert!(matches!(
        router.route(&f2_release, &sketch_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Global,
            trigger: TriggerMode::HoldContinuous,
            pressed: false,
            ..
        } if command_id == "View.Pan"
    ));

    // Level 5: Unmodified non-repeat printable key with text focuses and seeds the Command Bar.
    let idle = RouterContext::default();
    assert_eq!(
        router.route(&press(PhysicalKey::E, Some('e'), plain), &idle),
        RouteDecision::BeginCommandTyping { seed: Some('e') }
    );
    let repeat_e = KeyInputEvent {
        repeat: true,
        ..press(PhysicalKey::E, Some('e'), plain)
    };
    assert_eq!(router.route(&repeat_e, &idle), RouteDecision::Unhandled);
    assert_eq!(
        router.route(&press(PhysicalKey::E, None, plain), &idle),
        RouteDecision::Unhandled
    );
    assert_eq!(
        router.route(&press(PhysicalKey::LeftCtrl, None, ctrl), &idle),
        RouteDecision::Unhandled
    );
}

#[test]
fn macos_command_super_modifier_routes_primary_shortcut_chords() {
    let router = KeyboardRouter::with_canonical_defaults();
    let idle = RouterContext::default();
    let cmd = KeyModifiers {
        super_key: true,
        ..KeyModifiers::default()
    };
    let cmd_shift = KeyModifiers {
        super_key: true,
        shift: true,
        ..KeyModifiers::default()
    };
    assert!(matches!(
        router.route(&press(PhysicalKey::S, None, cmd), &idle),
        RouteDecision::InvokeOperation {
            ref command_id,
            pressed: true,
            ..
        } if command_id == "File.Save"
    ));
    assert!(matches!(
        router.route(&press(PhysicalKey::Z, None, cmd), &idle),
        RouteDecision::InvokeOperation {
            ref command_id,
            pressed: true,
            ..
        } if command_id == "Edit.Undo"
    ));
    assert!(matches!(
        router.route(&press(PhysicalKey::Z, None, cmd_shift), &idle),
        RouteDecision::InvokeOperation {
            ref command_id,
            pressed: true,
            ..
        } if command_id == "Edit.Redo"
    ));
}

/// The keys of a dialog operate also in its text fields, and only while it is open (stretch-32).
#[test]
fn an_open_dialog_has_its_own_chords() {
    let router = KeyboardRouter::with_canonical_defaults();
    let alt = KeyModifiers {
        alt: true,
        ..KeyModifiers::default()
    };
    let in_field = RouterContext {
        modal_text_focus: true,
        dialog: Some("Application Options".into()),
        ..RouterContext::default()
    };
    let apply = press(PhysicalKey::A, Some('a'), alt);
    assert!(matches!(
        router.route(&apply, &in_field),
        RouteDecision::InvokeOperation { ref command_id, .. }
            if command_id == "Tools.ApplyApplicationOptions"
    ));
    let letter = press(PhysicalKey::A, Some('a'), KeyModifiers::default());
    assert_eq!(
        router.route(&letter, &in_field),
        RouteDecision::ModalTextWidget
    );
    let without = RouterContext::default();
    assert_eq!(router.route(&apply, &without), RouteDecision::Unhandled);
    let listed = router.search_operations("ApplyApplicationOptions");
    assert!(listed.is_empty(), "no work without the dialog: {listed:?}");
}

/// An open menu had no Escape: the key cancelled a command and the menu stayed (#4308).
#[test]
fn an_open_popup_owns_its_keys_but_not_the_control_shortcuts() {
    let router = KeyboardRouter::with_canonical_defaults();
    let menu = RouterContext {
        popup_open: true,
        ..RouterContext::default()
    };
    let plain = KeyModifiers::default();
    let ctrl = KeyModifiers {
        ctrl: true,
        ..plain
    };
    let owned = RouteDecision::ModalTextWidget;
    let escape = press(PhysicalKey::Escape, None, plain);
    let letter = press(PhysicalKey::L, Some('l'), plain);
    assert_eq!(router.route(&escape, &menu), owned);
    assert_eq!(router.route(&letter, &menu), owned);
    assert_ne!(router.route(&escape, &RouterContext::default()), owned);
    let undo = press(PhysicalKey::Z, Some('z'), ctrl);
    assert_ne!(router.route(&undo, &menu), owned);
}
