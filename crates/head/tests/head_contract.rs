// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for thin `oblikovati-head` (`DesktopHost`, `DisplayHost`, AccessKit) (T10 #4273).

use oblikovati_api::client::Caller;
use oblikovati_command_core::{KeyCode, KeyEvent, Modifiers, PanelMode};
use oblikovati_foundation::FeatureId;
use oblikovati_gui::{DockableWindowId, GLOBAL_SEARCH_WIDGET_ID, GuiIntent};
use oblikovati_head::{DesktopHost, HeadCommand, parse_arguments};
use oblikovati_viewport::{ViewportEvent, ViewportWheelEvent};
use serde_json::{Value, json};
use std::{ffi::OsString, process::Command};

#[test]
fn desktop_host_routes_events_edits_all_feature_kinds_captures_png_and_exposes_accesskit() {
    let host = DesktopHost::default();
    let call_ok = |method: &str, args: Value| -> Value {
        let req = serde_json::to_vec(&args).unwrap();
        let rep = host.call(method, &req).unwrap();
        serde_json::from_slice(&rep).unwrap()
    };

    call_ok(
        "documents.new",
        json!({ "kind": "part", "name": "DesktopBracket" }),
    );
    let mut created_ids = Vec::new();
    for (method, args) in [
        (
            "features.add",
            json!({ "kind": "extrude", "distance_cm": 2.0 }),
        ),
        (
            "features.add",
            json!({ "kind": "revolve", "radius_cm": 0.6, "height_cm": 2.0 }),
        ),
        (
            "features.add",
            json!({ "kind": "sweep", "length_cm": 2.5, "section_radius_cm": 0.3 }),
        ),
        (
            "features.add",
            json!({ "kind": "KIND_LOFT", "width_cm": 1.5, "depth_cm": 1.5, "height_cm": 1.5 }),
        ),
        (
            "features.add",
            json!({ "kind": "fillet", "radius_cm": 0.1 }),
        ),
        (
            "features.add",
            json!({ "kind": "chamfer", "distance_cm": 0.1 }),
        ),
        (
            "features.add",
            json!({ "kind": "hole", "diameter_cm": 0.4, "depth_cm": 2.0 }),
        ),
        (
            "features.add",
            json!({ "kind": "shell", "thickness_cm": 0.2 }),
        ),
        (
            "features.add",
            json!({ "kind": "move_body", "translation": [1.0, 0.0, 0.0] }),
        ),
        (
            "features.add",
            json!({ "kind": "rectangular_pattern", "count_primary": 2 }),
        ),
        (
            "features.add",
            json!({ "kind": "circular_pattern", "count_primary": 2 }),
        ),
        ("features.add", json!({ "kind": "mirror" })),
        (
            "workPlanes.create",
            json!({ "kind": "offset", "offset_cm": 1.0 }),
        ),
        (
            "workAxes.create",
            json!({ "start": [0.0, 0.0, 0.0], "end": [0.0, 0.0, 5.0] }),
        ),
        ("workPoints.create", json!({ "position": [1.0, 2.0, 3.0] })),
    ] {
        let res = call_ok(method, args);
        created_ids.push(FeatureId::try_new(res["id"].as_u64().unwrap()).unwrap());
    }

    // Step frame populates Model Browser rows + ViewportScene.
    let frame0 = host.step_frame(None);
    assert_eq!(host.gui().browser.rows.len(), created_ids.len());
    assert!(!host.scene().triangles.is_empty());
    assert!(!frame0.ribbon.tabs.is_empty());

    // T10 Acceptance Criterion: Double-clicking OR right-clicking Edit Feature in Model Browser
    // opens the exact Feature Properties panel in Edit mode for EVERY feature kind!
    for &fid in &created_ids {
        let dbl = host.gui().browser.on_double_click(fid).unwrap();
        let ctx = host.gui().browser.on_context_edit(fid).unwrap();
        assert_eq!(dbl, ctx);
        host.execute_intent(dbl).unwrap();
        let frame = host.step_frame(None);
        let panel = frame
            .property_panel
            .expect("expected active Edit property panel");
        assert_eq!(panel.mode, PanelMode::Edit(fid));
        assert!(!panel.sections.is_empty());
        host.execute_intent(GuiIntent::PanelFieldEdit {
            field: "param".into(),
            value: "1.5".into(),
        })
        .unwrap();
        host.execute_intent(GuiIntent::ToolConfirm).unwrap();
    }

    // Raw ViewportEvent::Key -> KeyboardRouter -> GuiIntent -> Create tool + Wheel zoom!
    let ev = ViewportEvent::Key(KeyEvent::new(
        KeyCode::Char('e'),
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    ));
    let routed = host.dispatch_viewport_event(ev).unwrap();
    assert_eq!(
        routed,
        Some(GuiIntent::ExecuteCommand("Create.Extrude".into()))
    );
    let create_frame = host.step_frame(None);
    assert_eq!(create_frame.property_panel.unwrap().mode, PanelMode::Create);
    host.execute_intent(GuiIntent::ToolCancel).unwrap();

    // CommandLine submit + ToggleSuppress + Delete + RestoreViewportFocus.
    host.execute_intent(GuiIntent::SubmitCommandLine("E".into()))
        .unwrap();
    host.execute_intent(GuiIntent::ToggleSuppressFeature {
        id: created_ids[0],
        suppressed: true,
    })
    .unwrap();
    host.execute_intent(GuiIntent::DeleteFeature(*created_ids.last().unwrap()))
        .unwrap();
    host.execute_intent(GuiIntent::RestoreViewportFocus)
        .unwrap();

    let cam_before = host.camera();
    host.dispatch_viewport_event(ViewportEvent::Wheel(ViewportWheelEvent {
        delta_y: 1.0,
        x: 10.0,
        y: 10.0,
        modifiers: Modifiers::default(),
    }))
    .unwrap();
    assert_ne!(host.camera(), cam_before);

    // DisplayHost `viewport.capture` returns valid PNG bytes!
    let png_bytes = host.capture_viewport_png(64, 48).unwrap();
    assert_eq!(&png_bytes[0..8], b"\x89PNG\r\n\x1a\n");
    let wire_cap = call_ok("viewport.capture", json!({ "width": 64, "height": 48 }));
    assert!(wire_cap["png_bytes"].as_u64().unwrap() > 100);

    // AccessKit tree exposes Global Search Bar (##command-search), Command Window, and Model Browser.
    let tree = host.accessibility_tree();
    let labels: Vec<&str> = tree.nodes.iter().filter_map(|(_, n)| n.label()).collect();
    assert!(labels.contains(&GLOBAL_SEARCH_WIDGET_ID));
    assert!(labels.contains(&"Command"));
    assert!(labels.contains(&"Model Browser"));

    // Closing a dock window through step_frame restores previous active tab cleanly.
    host.gui_mut()
        .dock
        .open_and_focus(DockableWindowId::Parameters);
    let after_close = host.step_frame(Some(DockableWindowId::Parameters));
    assert!(
        !after_close
            .open_windows
            .contains(&DockableWindowId::Parameters)
    );
}

#[test]
fn head_arguments_and_binary_capture_work_cleanly() {
    let args = |xs: &[&str]| xs.iter().map(OsString::from).collect::<Vec<_>>();
    assert_eq!(
        parse_arguments(&args(&["--help"])).unwrap(),
        HeadCommand::Help
    );
    assert_eq!(
        parse_arguments(&args(&["--version"])).unwrap(),
        HeadCommand::Version
    );
    assert!(parse_arguments(&args(&["--bogus"])).is_err());
    let parsed = parse_arguments(&args(&[
        "--headless",
        "--width",
        "80",
        "--height",
        "60",
        "--open",
        "a.opd",
        "--capture",
        "out.png",
    ]))
    .unwrap();
    let HeadCommand::Run(opts) = parsed else {
        panic!("expected Run");
    };
    assert!(opts.headless);
    assert_eq!(opts.width, 80);
    assert_eq!(opts.height, 60);

    // Exercise real `oblikovati` binary --version, --help, and --headless --capture!
    let dir = tempfile::tempdir().unwrap();
    let png_out = dir.path().join("frame.png");
    let bin = env!("CARGO_BIN_EXE_oblikovati");
    assert!(
        Command::new(bin)
            .arg("--version")
            .status()
            .unwrap()
            .success()
    );
    assert!(Command::new(bin).arg("--help").status().unwrap().success());
    let cap_status = Command::new(bin)
        .args([
            "--headless",
            "--width",
            "64",
            "--height",
            "48",
            "--capture",
            png_out.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(cap_status.success());
    let data = std::fs::read(&png_out).unwrap();
    assert_eq!(&data[0..8], b"\x89PNG\r\n\x1a\n");
}
