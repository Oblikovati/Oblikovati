// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end `DesktopRuntime` workflow tests covering transactional PropertyPanel/CommandRepl
//! commits (`B1`), single-owner bidirectional tool sync (`B2`), live `CatalogState` & QAT/Customize
//! wiring (`B3`), and Assembly tessellation + browser editability (`B4`).

use super::{DesktopRuntime, author_extruded_part, call_wire};
use oblikovati_api::types::{BASE_ENVIRONMENT, SKETCH_ENVIRONMENT};
use oblikovati_api::wire::{METHOD_ASSEMBLY_PLACE, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_GET};
use oblikovati_command_core::{PanelValue, ShortcutChord};
use oblikovati_gui::{DeclarativeCustomize, DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_viewport::ViewportScene;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

const VOLUME_TOL_CM3: f64 = 1.0e-2; // tol:mesh tessellated closed-prism volume comparison
const EXTENT_TOL_CM: f64 = 1.0e-3; // tol:mesh vertex Z-extent comparison

fn mesh_volume_cm3(scene: &ViewportScene) -> f64 {
    let mut sum = 0.0f64;
    for tri in &scene.triangles {
        let [a, b, c] = tri
            .positions
            .map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]);
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        sum += a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2];
    }
    (sum / 6.0).abs()
}

fn mesh_max_z_cm(scene: &ViewportScene) -> f64 {
    scene
        .triangles
        .iter()
        .flat_map(|t| t.positions.iter().map(|p| f64::from(p[2])))
        .fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn b1_property_panel_apply_ok_mutates_part_viewport_volume_and_reverses_with_undo() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();
    let frame0 = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(!frame0.draws.batches.is_empty());

    // 20 mm x 10 mm x 12 mm prism = 2.0 x 1.0 x 1.2 cm = 2.4 cm^3.
    author_extruded_part(&mut rt, "Housing", "12 mm");
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.window_title(), "Housing - Oblikovati");
    assert!(rt.browser_rows()[0].editable);
    assert!((mesh_max_z_cm(rt.current_scene()) - 1.2).abs() < EXTENT_TOL_CM);
    assert!((mesh_volume_cm3(rt.current_scene()) - 2.4).abs() < VOLUME_TOL_CM3);

    // Browser Edit opens GenericPropertyPanel backed by the single CommandRepl tool.
    let feat_id = rt.browser_rows()[0].id;
    rt.handle_gui_event(&DeclarativeGuiEvent::EditFeature(feat_id));
    assert!(rt.shell().property_panel().is_open());
    assert!(rt.active_tool().is_some());
    assert!(rt.workspace().repl().active_tool().is_some());

    // Apply mutates PartDocument & ViewportScene to 18 mm (3.6 cm^3) and KEEPS panel open.
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "distance".into(),
            value: PanelValue::Expression("18 mm".into()),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert!(
        rt.shell().property_panel().is_open(),
        "Apply must keep PropertyPanel open"
    );
    assert!(rt.active_tool().is_some());
    assert!((mesh_max_z_cm(rt.current_scene()) - 1.8).abs() < EXTENT_TOL_CM);
    assert!((mesh_volume_cm3(rt.current_scene()) - 3.6).abs() < VOLUME_TOL_CM3);
    let got = call_wire(&mut rt, METHOD_FEATURES_GET, json!({"id": feat_id.raw()}));
    let scalar0 = got["feature"]["scalars"][0]["value"].as_f64().unwrap();
    assert!((scalar0 - 1.8).abs() < EXTENT_TOL_CM);

    // Invalid expression is rejected with an error diagnostic while keeping panel open & geometry intact.
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "distance".into(),
            value: PanelValue::Expression("bad_expr".into()),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert!(
        rt.shell().property_panel().is_open(),
        "rejected commit must keep PropertyPanel open"
    );
    assert!(
        !rt.shell()
            .property_panel()
            .active_spec()
            .unwrap()
            .diagnostics
            .is_empty(),
        "rejected commit must surface a diagnostic banner in PropertyPanel"
    );
    assert!((mesh_max_z_cm(rt.current_scene()) - 1.8).abs() < EXTENT_TOL_CM);

    // Valid OK mutates to 24 mm (4.8 cm^3) and CLOSES the panel.
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "distance".into(),
            value: PanelValue::Expression("24 mm".into()),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert!(
        !rt.shell().property_panel().is_open(),
        "OK must close PropertyPanel after commit"
    );
    assert!(rt.active_tool().is_none());
    assert!((mesh_max_z_cm(rt.current_scene()) - 2.4).abs() < EXTENT_TOL_CM);
    assert!((mesh_volume_cm3(rt.current_scene()) - 4.8).abs() < VOLUME_TOL_CM3);

    // Two Edit.Undo calls reverse 24 mm -> 18 mm -> 12 mm cleanly.
    rt.start_command("Edit.Undo").unwrap();
    assert!((mesh_volume_cm3(rt.current_scene()) - 3.6).abs() < VOLUME_TOL_CM3);
    rt.start_command("Edit.Undo").unwrap();
    assert!((mesh_volume_cm3(rt.current_scene()) - 2.4).abs() < VOLUME_TOL_CM3);
}

#[test]
fn b2_bidirectional_tool_sync_between_property_panel_and_command_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();
    author_extruded_part(&mut rt, "Bracket", "10 mm");
    let _ = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let feat_id = rt.browser_rows()[0].id;

    // Direction 1: Browser Edit opens tool -> Command Window updates value & commits the SAME tool!
    rt.open_feature_edit(feat_id).unwrap();
    assert!(rt.workspace().repl().active_tool().is_some());
    assert!(rt.shell().property_panel().is_open());
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("18".into()));
    assert!(rt.shell().property_panel().is_open());
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("OK".into()));
    assert!(
        rt.active_tool().is_none(),
        "Command Window commit must finish the single shared tool"
    );
    assert!(
        !rt.shell().property_panel().is_open(),
        "PropertyPanel must close when Command Window commits the shared tool"
    );
    assert!((mesh_max_z_cm(rt.current_scene()) - 1.8).abs() < EXTENT_TOL_CM);

    // Direction 2: Command Window starts Create.Extrude via alias "E" -> PropertyPanel edits & commits!
    let initial_features = rt.browser_rows().len();
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("E".into()));
    assert!(
        rt.shell().property_panel().is_open(),
        "starting a tool via Command Window must open GenericPropertyPanel"
    );
    assert_eq!(
        rt.shell()
            .property_panel()
            .active_spec()
            .unwrap()
            .command_id,
        "Create.Extrude"
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "profiles".into(),
            value: PanelValue::Selection(vec!["sketch:0".into()]),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "distance".into(),
            value: PanelValue::Expression("22 mm".into()),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert!(!rt.shell().property_panel().is_open());
    assert!(
        rt.browser_rows().len() > initial_features,
        "committing via PropertyPanel must create a real Extrusion feature in PartDocument"
    );
}

#[test]
fn b3_catalog_state_qat_defaults_environment_and_customize_rebind() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();

    // Default QAT carries three valid catalog commands including Modify.Fillet & Modify.Chamfer.
    let qat_entries = rt.shell().quick_access().entries(rt.workspace().catalog());
    assert_eq!(qat_entries.len(), 3);
    assert_eq!(qat_entries[0].command_id, "Create.Extrude");
    assert_eq!(qat_entries[1].command_id, "Modify.Fillet");
    assert_eq!(qat_entries[2].command_id, "Modify.Chamfer");
    assert!(
        !qat_entries[0].enabled,
        "Extrude must be disabled in Zero-Doc state"
    );

    // Opening a Part enables document commands and environment updates propagate to CatalogState.
    author_extruded_part(&mut rt, "PartA", "10 mm");
    let qat_active = rt.shell().quick_access().entries(rt.workspace().catalog());
    assert!(qat_active[0].enabled);

    rt.workspace_mut()
        .set_active_environment(SKETCH_ENVIRONMENT);
    assert_eq!(
        rt.workspace().catalog().catalog_state().active_environment,
        SKETCH_ENVIRONMENT
    );
    rt.workspace_mut().set_active_environment(BASE_ENVIRONMENT);

    // Customize shortcut rebind updates live KeyboardRouter.
    let mut customize = DeclarativeCustomize::default();
    let mut events = Vec::new();
    let op_id = rt.workspace().bindable_operations()[0].operation_id.clone();
    assert!(customize.submit_rebind(&op_id, "Ctrl+Shift+K", &mut events));
    for ev in &events {
        rt.handle_gui_event(ev);
    }
    assert_eq!(
        rt.workspace().router().effective_chord(&op_id),
        Some(ShortcutChord::parse("Ctrl+Shift+K").unwrap())
    );
}

#[test]
fn b4_assembly_renders_world_triangles_and_marks_non_part_browser_rows_non_editable() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();
    author_extruded_part(&mut rt, "LeafPart", "14 mm");
    let leaf_doc_id = rt.workspace().active_document_id().unwrap().raw();

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "assembly", "name": "TopAsm"}),
    );
    call_wire(
        &mut rt,
        METHOD_ASSEMBLY_PLACE,
        json!({
            "document": leaf_doc_id,
            "name": "LeafPart:1",
            "transform": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        }),
    );
    let _ = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(
        !rt.current_scene().triangles.is_empty(),
        "Assembly viewport must render world-space triangles from evaluated occurrences"
    );
    assert!(!rt.browser_rows().is_empty());
    assert!(
        rt.browser_rows().iter().all(|row| !row.editable),
        "Assembly occurrence browser rows must not emit Part EditFeature"
    );

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "drawing", "name": "TopDrw"}),
    );
    let _ = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(!rt.browser_rows().is_empty());
    assert!(
        rt.browser_rows().iter().all(|row| !row.editable),
        "Drawing sheet browser rows must not emit Part EditFeature"
    );
}

#[test]
fn help_check_for_updates_opens_declarative_software_update_dialog_and_respects_opt_out() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.0016900.1.0").unwrap();
    assert!(rt.auto_update_check());
    rt.set_auto_update_check(false);
    assert!(!rt.auto_update_check());
    assert!(
        !rt.run_startup_update_check_if_enabled(),
        "startup update check must not run when auto_update_check is false"
    );

    rt.apply_update_snapshot(oblikovati_gui::SoftwareUpdateSnapshot {
        current_version: "0.0016900.1.0".into(),
        channel: "stable".into(),
        origin_badge: "Linux AppImage".into(),
        package_manager_command: None,
        privileged_package_command: None,
        available_version: Some("0.0016900.2.0".into()),
        release_notes_summary: "M51 release".into(),
        download_progress: Some(0.5),
        ready_to_apply: false,
        has_unsaved_documents: false,
        status_detail: "Update available".into(),
    });
    assert!(!rt.shell().software_update().is_open());
    rt.start_command("Help.CheckForUpdates").unwrap();
    assert!(rt.shell().software_update().is_open());
    let out = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(!out.draws.batches.is_empty());
}

#[test]
fn runtime_updater_wires_real_service_blocks_dirty_restart_and_runs_pkexec() {
    let _lease = crate::test_context::acquire();
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.0016900.1.0").unwrap();
    rt.set_updater(crate::runtime::updater_test_fakes::build_test_updater(
        false,
        calls.clone(),
    ));

    // Startup auto-check runs real UpdateService when enabled.
    rt.set_auto_update_check(true);
    assert!(rt.run_startup_update_check_if_enabled());
    assert!(!rt.run_startup_update_check_if_enabled());
    assert_eq!(
        rt.shell()
            .software_update()
            .snapshot()
            .available_version
            .as_deref(),
        Some("0.0016900.2.0")
    );

    // DownloadUpdate runs real download + SHA-256 verification.
    rt.handle_gui_event(&DeclarativeGuiEvent::DownloadUpdate);
    assert!(rt.shell().software_update().snapshot().ready_to_apply);
    assert_eq!(
        rt.shell().software_update().snapshot().download_progress,
        Some(1.0)
    );

    // Dirty document MUST block ApplyUpdateAndRestart without setting exit_requested.
    author_extruded_part(&mut rt, "UnsavedPart", "10 mm");
    assert!(rt.has_unsaved_documents());
    rt.handle_gui_event(&DeclarativeGuiEvent::ApplyUpdateAndRestart);
    assert!(
        !rt.exit_requested(),
        "dirty document must refuse upgrade restart"
    );
    assert!(rt.status_message().contains("save all modified documents"));
    assert!(
        rt.shell()
            .software_update()
            .snapshot()
            .has_unsaved_documents
    );

    // Once all open documents are clean, ApplyUpdateAndRestart succeeds and requests exit.
    let doc_id = rt.workspace().active_document_id().unwrap();
    rt.workspace_mut().close_document(doc_id, true).unwrap();
    assert!(!rt.has_unsaved_documents());
    rt.handle_gui_event(&DeclarativeGuiEvent::ApplyUpdateAndRestart);
    assert!(
        rt.exit_requested(),
        "clean workspace must complete apply and request exit"
    );

    // Package-managed APT origin executes pkexec on UpgradeViaPackageManager when clean.
    drop(rt);
    let pkg_calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut rt_pkg = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.0016900.1.0").unwrap();
    rt_pkg.set_updater(crate::runtime::updater_test_fakes::build_test_updater(
        true,
        pkg_calls.clone(),
    ));
    rt_pkg.handle_gui_event(&DeclarativeGuiEvent::UpgradeViaPackageManager);
    assert!(
        pkg_calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c == "pkexec apt-get install -y --only-upgrade oblikovati")
    );
}

#[test]
fn desktop_runtime_dispatches_all_five_v0170_updater_wire_endpoints() {
    use oblikovati_api::{
        types::{
            UPDATE_CHANNEL_NIGHTLY, UPDATE_CHANNEL_STABLE, UPDATE_PHASE_IDLE,
            UPDATE_PHASE_READY_TO_APPLY, UPDATE_PHASE_UPDATE_AVAILABLE, UpdateChannel as WireChan,
        },
        wire::{
            ApplyUpdateArgs, METHOD_APPLICATION_APPLY_UPDATE, METHOD_APPLICATION_CHECK_UPDATES,
            METHOD_APPLICATION_DOWNLOAD_UPDATE, METHOD_APPLICATION_SET_UPDATE_CHANNEL,
            METHOD_APPLICATION_UPDATE_STATUS, SetUpdateChannelArgs, UpdateStatusResult,
        },
    };

    let _lease = crate::test_context::acquire();
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.0016900.1.0").unwrap();
    rt.set_updater(crate::runtime::updater_test_fakes::build_test_updater(
        false, calls,
    ));

    let mut no_cap = || Err("unused".to_owned());
    let raw = rt
        .dispatch_wire(METHOD_APPLICATION_UPDATE_STATUS, b"{}", &mut no_cap)
        .unwrap();
    let st: UpdateStatusResult = serde_json::from_slice(&raw).unwrap();
    assert_eq!(st.status.phase, UPDATE_PHASE_IDLE);
    assert_eq!(st.status.channel, UPDATE_CHANNEL_STABLE);

    let set_req = serde_json::to_vec(&SetUpdateChannelArgs {
        channel: UPDATE_CHANNEL_NIGHTLY,
    })
    .unwrap();
    let raw = rt
        .dispatch_wire(METHOD_APPLICATION_SET_UPDATE_CHANNEL, &set_req, &mut no_cap)
        .unwrap();
    let st: UpdateStatusResult = serde_json::from_slice(&raw).unwrap();
    assert_eq!(st.status.channel, UPDATE_CHANNEL_NIGHTLY);

    let bad_req = serde_json::to_vec(&SetUpdateChannelArgs {
        channel: WireChan("beta".into()),
    })
    .unwrap();
    assert!(
        rt.dispatch_wire(METHOD_APPLICATION_SET_UPDATE_CHANNEL, &bad_req, &mut no_cap)
            .is_err()
    );

    let back_req = serde_json::to_vec(&SetUpdateChannelArgs {
        channel: UPDATE_CHANNEL_STABLE,
    })
    .unwrap();
    rt.dispatch_wire(
        METHOD_APPLICATION_SET_UPDATE_CHANNEL,
        &back_req,
        &mut no_cap,
    )
    .unwrap();

    let raw = rt
        .dispatch_wire(METHOD_APPLICATION_CHECK_UPDATES, b"{}", &mut no_cap)
        .unwrap();
    let st: UpdateStatusResult = serde_json::from_slice(&raw).unwrap();
    assert_eq!(st.status.phase, UPDATE_PHASE_UPDATE_AVAILABLE);

    let raw = rt
        .dispatch_wire(METHOD_APPLICATION_DOWNLOAD_UPDATE, b"{}", &mut no_cap)
        .unwrap();
    let st: UpdateStatusResult = serde_json::from_slice(&raw).unwrap();
    assert_eq!(st.status.phase, UPDATE_PHASE_READY_TO_APPLY);
    assert!(!st.status.staged_path.is_empty());

    // Dirty open document prevents applyUpdate from setting exit_requested.
    author_extruded_part(&mut rt, "UnsavedWirePart", "10 mm");
    let apply_req = serde_json::to_vec(&ApplyUpdateArgs {
        privileged_pkg: false,
    })
    .unwrap();
    rt.dispatch_wire(METHOD_APPLICATION_APPLY_UPDATE, &apply_req, &mut no_cap)
        .unwrap();
    assert!(!rt.exit_requested());

    let doc_id = rt.workspace().active_document_id().unwrap();
    rt.workspace_mut().close_document(doc_id, true).unwrap();
    rt.dispatch_wire(METHOD_APPLICATION_APPLY_UPDATE, &apply_req, &mut no_cap)
        .unwrap();
    assert!(rt.exit_requested());

    // Package-managed origin invokes pkexec when privileged_pkg = true.
    drop(rt);
    let pkg_calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut rt_pkg = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.0016900.1.0").unwrap();
    rt_pkg.set_updater(crate::runtime::updater_test_fakes::build_test_updater(
        true,
        pkg_calls.clone(),
    ));
    let priv_req = serde_json::to_vec(&ApplyUpdateArgs {
        privileged_pkg: true,
    })
    .unwrap();
    rt_pkg
        .dispatch_wire(METHOD_APPLICATION_APPLY_UPDATE, &priv_req, &mut no_cap)
        .unwrap();
    assert!(
        pkg_calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c == "pkexec apt-get install -y --only-upgrade oblikovati")
    );
}
