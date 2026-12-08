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
