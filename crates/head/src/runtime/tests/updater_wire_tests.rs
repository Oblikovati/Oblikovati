// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` `Oblikovati.API v0.170.0` `application.*Update*` wire endpoints.

use super::author_extruded_part;
use crate::runtime::DesktopRuntime;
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
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_dispatches_all_five_v0170_updater_wire_endpoints() {
    let _lease = crate::test_context::acquire();
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.0016900.1.0").unwrap();
    rt.set_updater(crate::runtime::test_updater_fakes::build_test_updater(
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
    rt_pkg.set_updater(crate::runtime::test_updater_fakes::build_test_updater(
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

#[test]
fn resolve_runtime_paths_handles_macos_app_bundle_and_sibling_cli() {
    use super::updater_bridge::resolve_runtime_paths;
    use std::path::{Path, PathBuf};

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

#[test]
fn a_refused_command_tells_the_wire_client_the_real_cause() {
    let _gui = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let mut execute = |id: &str| {
        let args = serde_json::to_vec(&serde_json::json!({ "id": id })).unwrap();
        let mut capture = super::dummy_capture;
        rt.dispatch_wire("commands.execute", &args, &mut capture)
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        execute("Sketch.InsertAcad"),
        "Sketch.InsertAcad is not available in this version"
    );
    assert!(execute("View.Nothing").contains("unknown command"));
}

#[test]
fn refused_or_unimplemented_wire_commands_do_not_emit_false_command_ended_events() {
    let _gui = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.172.0").unwrap();
    super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part"}),
    );
    rt.workspace_mut().take_addin_events();

    for id in [
        "Create.Decal",
        "Surface.CenterPivot",
        "Tools.MaterialBrowser",
        "Sketch.Line",
    ] {
        let args = serde_json::to_vec(&serde_json::json!({ "id": id })).unwrap();
        let mut capture = super::dummy_capture;
        let err = rt
            .dispatch_wire("commands.execute", &args, &mut capture)
            .expect_err(&format!("expected {id:?} to fail"));
        assert!(!err.to_string().is_empty());
        let events = rt.workspace_mut().take_addin_events();
        assert!(
            events.is_empty(),
            "refused command {id:?} must not emit CommandStarted/CommandEnded events: {events:?}"
        );
    }
}
