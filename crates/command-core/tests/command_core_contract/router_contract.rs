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

    let plain = KeyModifiers::default();
    let ctrl = KeyModifiers {
        ctrl: true,
        ..plain
    };
    let shift = KeyModifiers {
        shift: true,
        ..plain
    };

    // Level 1: Modal text widget captures everything.
    let modal_ctx = RouterContext {
        modal_text_focus: true,
        in_canvas_dimension_focus: true,
        ribbon_keytips_active: true,
        active_tool: Some("Sketch.Line".into()),
        active_environment: SKETCH_ENVIRONMENT,
    };
    assert_eq!(
        router.route(&press(PhysicalKey::Z, Some('z'), ctrl), &modal_ctx),
        RouteDecision::ModalTextWidget
    );
    assert_eq!(
        router.route(&press(PhysicalKey::Alpha5, Some('5'), plain), &modal_ctx),
        RouteDecision::ModalTextWidget
    );

    // Level 2: Active Sketch.Line in-canvas dimension box captures digits & Tab ahead of Command Bar.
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
    assert!(matches!(
        router.route(&press(PhysicalKey::Z, None, ctrl), &dim_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Global,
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

    // Level 4: Scope precedence ActiveTool -> Environment -> Global.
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
            ..
        } if command_id == "Sketch.Line"
    ));
    assert!(matches!(
        router.route(&press(PhysicalKey::F2, None, plain), &sketch_ctx),
        RouteDecision::InvokeOperation {
            ref command_id,
            scope: BindingScope::Global,
            trigger: TriggerMode::HoldContinuous,
            ..
        } if command_id == "View.Pan"
    ));

    // Level 5: Unmodified printable key when idle ALWAYS focuses and seeds the Command Bar.
    let idle = RouterContext::default();
    assert_eq!(
        router.route(&press(PhysicalKey::E, Some('e'), plain), &idle),
        RouteDecision::BeginCommandTyping { seed: Some('e') }
    );
    assert_eq!(
        router.route(&press(PhysicalKey::LeftCtrl, None, ctrl), &idle),
        RouteDecision::Unhandled
    );
}
