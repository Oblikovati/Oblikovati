// SPDX-License-Identifier: GPL-2.0-only
//! Unit & headless integration tests for `DesktopRuntime`, `DisplayHost`, scene upload,
//! keyboard routing, Model Browser unified edit, `AccessKit`, and zero-Martensite isolation.

mod accessibility_tests;
mod assembly_constraint_request_tests;
mod assembly_panel_helper_tests;
mod assembly_panel_picks_tests;
mod assembly_panels_tests;
mod camera_tests;
mod close_prompt_tests;
mod color_scheme_tests;
mod command_words_tests;
mod document_projection_tests;
mod drawing_canvas_tests;
mod express_producer_tests;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod live_clipping_tests;
mod model_selection_tests;
mod native_loop_tests;
mod navigation_tests;
mod parameter_editor_tests;
mod part_panel_picks_tests;
mod part_panels_tests;
mod prompt_modals_tests;
mod ribbon_command_guard_tests;
mod shell_actions_tests;
mod shell_panels_failure_tests;
mod shell_panels_tests;
mod sketch3d_equation_tests;
mod sketch3d_panels_tests;
mod sketch3d_picks_tests;
mod sketch3d_selector_tests;
mod sketch3d_sync_tests;
mod sketch_annotation_tests;
mod sketch_grid_tests;
mod sketch_overlay_tests;
mod sketch_tool_input_tests;
mod surfacing_panel_tests;
mod updater_wire_tests;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod viewport_pick_tests;
mod wire_server_tests;
mod workflow_tests;

use oblikovati_viewport::ViewportEvent;

#[test]
fn resolve_runtime_paths_handles_macos_app_bundle_and_sibling_cli() {
    use super::updater_bridge::resolve_runtime_paths;
    use std::path::PathBuf;

    let (act, bak, cli) = resolve_runtime_paths(Path::new(
        "/Applications/Oblikovati.app/Contents/MacOS/oblikovati",
    ));
    assert_eq!(act, PathBuf::from("/Applications/Oblikovati.app"));
    assert_eq!(bak, PathBuf::from("/Applications/Oblikovati.Backup.app"));
    assert_eq!(
        cli,
        PathBuf::from("/Applications/Oblikovati.app/Contents/MacOS/oblikovati-cli")
    );

    let (l_act, l_bak, l_cli) = resolve_runtime_paths(Path::new("/opt/oblikovati/bin/oblikovati"));
    assert_eq!(l_act, PathBuf::from("/opt/oblikovati/bin/oblikovati"));
    assert_eq!(l_bak, PathBuf::from("/opt/oblikovati/bin/oblikovati.bak"));
    assert_eq!(l_cli, PathBuf::from("/opt/oblikovati/bin/oblikovati-cli"));

    let (w_act, _w_bak, w_cli) =
        resolve_runtime_paths(Path::new(r"C:\Program Files\Oblikovati\bin\oblikovati.exe"));
    assert_eq!(
        w_act,
        PathBuf::from(r"C:\Program Files\Oblikovati\bin\oblikovati.exe")
    );
    assert!(w_cli.to_string_lossy().ends_with("oblikovati-cli.exe"));
}

use super::*;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_LIST, METHOD_FEATURES_ADD, METHOD_SKETCH_ADD_ENTITY,
    METHOD_SKETCH_CREATE, METHOD_UI_SEARCH, METHOD_VIEWPORT_CAPTURE,
    METHOD_VIEWPORT_CAPTURE_WINDOW, METHOD_VIEWPORT_CLICK, METHOD_VIEWPORT_KEY,
    METHOD_VIEWPORT_SCROLL, METHOD_VIEWPORT_SET_MESH_COLORS, METHOD_VIEWPORT_SET_NORMAL_DEBUG,
};
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_viewport::{ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

static GUI_CONTEXT_LOCK: Mutex<()> = Mutex::new(());

pub(super) fn lock_gui_runtime() -> MutexGuard<'static, ()> {
    GUI_CONTEXT_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn dummy_capture() -> Result<ViewportCapture, String> {
    Ok(ViewportCapture {
        view_id: 1,
        scene_generation: 1,
        camera_generation: 1,
        surface_generation: 1,
        overlay_generation: 1,
        extent: [4, 4],
        rgba: vec![200u8; 4 * 4 * 4],
    })
}

pub(super) fn call_wire(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    method: &str,
    args: Value,
) -> Value {
    let mut cap = dummy_capture;
    let raw = rt
        .dispatch_wire(
            method,
            serde_json::to_string(&args).unwrap().as_bytes(),
            &mut cap,
        )
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_slice(&raw).unwrap()
}

pub(super) fn author_extruded_part(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    name: &str,
    distance: &str,
) {
    let _ = call_wire(
        rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": name}),
    );
    let sk = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let sid = sk["sketchIndex"].as_i64().unwrap();
    for [a, b] in [
        [[0.0, 0.0], [20.0, 0.0]],
        [[20.0, 0.0], [20.0, 10.0]],
        [[20.0, 10.0], [0.0, 10.0]],
        [[0.0, 10.0], [0.0, 0.0]],
    ] {
        call_wire(
            rt,
            METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
    call_wire(
        rt,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sid, "distance": distance}}),
    );
}

#[test]
fn desktop_runtime_routes_keyboard_commands_display_host_wire_and_accesskit() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();

    // Unmodified printable key 'e' routes via KeyboardRouter -> BeginCommandTyping into Command Window.
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::E,
        layout_key: ViewportPhysicalKey::E,
        command: None,
        pressed: true,
        modifiers: ViewportModifiers::default(),
    }));
    let _ = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.shell().command_window().input(), "e");

    // Start interactive commands across Part, Datum, Sketch, Assembly, and Drawing slices.
    for cmd_id in [
        "Create.Revolve",
        "Modify.Fillet",
        "Modify.Chamfer",
        "Modify.Hole",
        "Modify.Shell",
        "WorkPlane.Offset",
        "Sketch.Line",
        "Assembly.Place",
        "Drawing.BaseView",
    ] {
        rt.start_command(cmd_id).unwrap();
        assert!(rt.shell().property_panel().is_open());
        assert_eq!(
            rt.shell()
                .property_panel()
                .active_spec()
                .unwrap()
                .command_id,
            cmd_id
        );
    }
    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    assert!(!rt.shell().property_panel().is_open());

    // DisplayHost covers full WorkspaceHost + all 7 viewport capture/input wire methods.
    let methods = DisplayHost::<MemoryDocumentFiles, DummySurface>::supported_methods();
    for m in DISPLAY_WIRE_METHODS {
        assert!(methods.iter().any(|known| known == m), "missing {m}");
    }
    assert!(methods.iter().any(|known| known == METHOD_DOCUMENTS_LIST));
    assert!(methods.iter().any(|known| known == METHOD_UI_SEARCH));

    let tmp = tempfile::tempdir().unwrap();
    let vp_png = tmp.path().join("vp.png");
    let win_png = tmp.path().join("win.png");
    let vp_res = call_wire(
        &mut rt,
        METHOD_VIEWPORT_CAPTURE,
        json!({"path": vp_png.to_string_lossy()}),
    );
    assert_eq!(vp_res["width"], 4);
    assert!(vp_png.exists());
    let win_res = call_wire(
        &mut rt,
        METHOD_VIEWPORT_CAPTURE_WINDOW,
        json!({"path": win_png.to_string_lossy()}),
    );
    assert_eq!(win_res["height"], 4);
    assert!(win_png.exists());

    call_wire(
        &mut rt,
        METHOD_VIEWPORT_CLICK,
        json!({"x": 50.0, "y": 60.0, "button": "left"}),
    );
    call_wire(&mut rt, METHOD_VIEWPORT_KEY, json!({"key": "Escape"}));
    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SCROLL,
        json!({"x": 50.0, "y": 60.0, "dy": 2.0}),
    );
    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SET_NORMAL_DEBUG,
        json!({"on": true}),
    );
    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SET_MESH_COLORS,
        json!({"on": true, "perTriangle": true}),
    );
    assert!(rt.normal_debug());
    assert_eq!(rt.mesh_colors(), (true, true));

    let tree = rt.accessibility_tree([1024, 640]);
    assert!(
        tree.nodes.len() >= 4,
        "expected frame controls plus UI nodes, got {}",
        tree.nodes.len()
    );

    let project_path = Path::new("/mem/demo.opj");
    rt.workspace_mut()
        .files_mut()
        .insert(project_path, b"name: \"DemoProject\"\n".to_vec())
        .unwrap();
    rt.open_initial_paths(&[project_path.to_path_buf()])
        .unwrap();
    assert_eq!(rt.workspace().project().name(), "DemoProject");

    rt.push_viewport_event(ViewportEvent::CloseRequested);
    let _ = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.exit_requested());
}

#[test]
fn desktop_runtime_module_has_zero_martensite_or_legacy_desktop_owner_references() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/runtime");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        assert!(
            !source.contains("oblikovati_martensite"),
            "{} must not import oblikovati_martensite",
            path.display()
        );
        assert!(
            !source.contains("DesktopOwner"),
            "{} must not reference legacy DesktopOwner",
            path.display()
        );
    }
}

struct DummySurface;
impl DisplaySurface for DummySurface {
    fn capture_framebuffer(&mut self) -> Result<ViewportCapture, String> {
        dummy_capture()
    }
    fn push_event(&mut self, _: ViewportEvent) {}
    fn set_normal_debug(&mut self, _: bool) {}
    fn set_mesh_colors(&mut self, _: bool, _: bool) {}
}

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
        PropertyPanelEvent::PresetSelected("Default".into()),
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
