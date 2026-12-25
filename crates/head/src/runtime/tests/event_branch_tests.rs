// SPDX-License-Identifier: GPL-2.0-only
//! Every window event, key, and refused call that the runtime must accept without a stop.

use super::*;

#[test]
fn runtime_events_input_routing_and_display_host_errors_achieve_full_branch_coverage() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();

    for ev in [
        ViewportEvent::Focus(true),
        ViewportEvent::Expose,
        ViewportEvent::Input(ViewportInput::Motion {
            position: [12, 34],
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: oblikovati_viewport::ViewportButton::Left,
            pressed: true,
            position: [10, 20],
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: oblikovati_viewport::ViewportButton::Middle,
            pressed: false,
            position: [10, 20],
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: oblikovati_viewport::ViewportButton::Right,
            pressed: true,
            position: [10, 20],
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Wheel {
            notches: -2,
            position: [10, 20],
        }),
        ViewportEvent::Input(ViewportInput::Text('x')),
        ViewportEvent::Input(ViewportInput::Key {
            key: oblikovati_viewport::ViewportKey::Home,
            pressed: true,
        }),
    ] {
        let _ = input_routing::viewport_event_to_gui(&ev);
    }
    let shift = ViewportModifiers {
        shift: true,
        ..ViewportModifiers::default()
    };
    let ctrl = ViewportModifiers {
        control: true,
        ..ViewportModifiers::default()
    };
    for key in [
        ViewportPhysicalKey::A,
        ViewportPhysicalKey::B,
        ViewportPhysicalKey::C,
        ViewportPhysicalKey::D,
        ViewportPhysicalKey::F,
        ViewportPhysicalKey::G,
        ViewportPhysicalKey::H,
        ViewportPhysicalKey::I,
        ViewportPhysicalKey::J,
        ViewportPhysicalKey::K,
        ViewportPhysicalKey::L,
        ViewportPhysicalKey::M,
        ViewportPhysicalKey::N,
        ViewportPhysicalKey::O,
        ViewportPhysicalKey::P,
        ViewportPhysicalKey::Q,
        ViewportPhysicalKey::R,
        ViewportPhysicalKey::S,
        ViewportPhysicalKey::T,
        ViewportPhysicalKey::U,
        ViewportPhysicalKey::V,
        ViewportPhysicalKey::W,
        ViewportPhysicalKey::X,
        ViewportPhysicalKey::Y,
        ViewportPhysicalKey::Z,
        ViewportPhysicalKey::Alpha0,
        ViewportPhysicalKey::Alpha1,
        ViewportPhysicalKey::Alpha2,
        ViewportPhysicalKey::Alpha3,
        ViewportPhysicalKey::Alpha4,
        ViewportPhysicalKey::Alpha5,
        ViewportPhysicalKey::Alpha6,
        ViewportPhysicalKey::Alpha7,
        ViewportPhysicalKey::Alpha8,
        ViewportPhysicalKey::Alpha9,
        ViewportPhysicalKey::Escape,
    ] {
        let _ = input_routing::key_input_event(key, ViewportModifiers::default(), true);
        let _ = input_routing::key_input_event(key, shift, true);
        let _ = input_routing::key_input_event(key, ctrl, true);
    }

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "CoverPart"}),
    );
    let _ = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    rt.handle_gui_event(&DeclarativeGuiEvent::ExecuteCommand(
        "Create.Extrude".into(),
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::SelectorActivated {
            field_id: "profiles".into(),
            kind: oblikovati_command_core::SelectorKind::Profile,
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Preset(
            oblikovati_gui::declarative::panel_presets::PresetAction::SaveNew,
        ),
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Cancel,
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("E".into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "nonexistent_cmd".into(),
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    rt.handle_gui_event(&DeclarativeGuiEvent::PinToQuickAccess(
        "Modify.Shell".into(),
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::UnpinFromQuickAccess(
        "Modify.Shell".into(),
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::RebindOperation {
        operation_id: "Unknown.Op".into(),
        chord: None,
    });
    rt.handle_gui_event(&DeclarativeGuiEvent::EditFeature(
        oblikovati_foundation::FeatureId::new(999).unwrap(),
    ));
    assert!(rt.start_command("Edit.Undo").is_ok());
    assert!(rt.start_command("Edit.Redo").is_ok());
    assert!(rt.start_command("File.Save").is_ok());
    assert!(rt.start_command("Cancel").is_ok());
    assert!(rt.start_command("Tool.Cancel").is_ok());
    assert_eq!(rt.status_message(), "Ready");
    assert!(rt.start_command("Unknown.Nonexistent").is_err());

    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::Z,
        layout_key: ViewportPhysicalKey::Z,
        command: None,
        pressed: true,
        modifiers: ctrl,
    }));
    let _ = rt.step_frame([800, 600], [1.0, 1.0], 1.0 / 60.0).unwrap();

    let mut cap = dummy_capture;
    assert!(
        rt.dispatch_wire(
            METHOD_VIEWPORT_CLICK,
            br#"{"x":1,"y":2,"button":"bogus"}"#,
            &mut cap
        )
        .is_err()
    );
    assert!(
        rt.dispatch_wire(
            METHOD_VIEWPORT_KEY,
            br#"{"key":"UnsupportedKeyName"}"#,
            &mut cap
        )
        .is_err()
    );
    assert!(
        rt.dispatch_wire(METHOD_VIEWPORT_CAPTURE, br#"{"path":"bad.jpg"}"#, &mut cap)
            .is_err()
    );
    assert!(
        rt.dispatch_wire(METHOD_VIEWPORT_KEY, br#"{"key":"a"}"#, &mut cap)
            .is_ok()
    );
    for k in [
        "Enter",
        "Tab",
        "Space",
        "Backspace",
        "Delete",
        "Home",
        "End",
        "Left",
        "Right",
        "Up",
        "Down",
        "Ctrl+S",
        "Ctrl+Z",
        "Ctrl+Y",
    ] {
        call_wire(&mut rt, METHOD_VIEWPORT_KEY, json!({"key": k}));
    }
    let _ = rt.current_camera();
    let _ = rt.status_message();
    let _ = rt.take_camera_dirty();
    let _ = rt.workspace();
    let _ = rt.shell_mut();
    assert!(rt.active_tool().is_none());
}
