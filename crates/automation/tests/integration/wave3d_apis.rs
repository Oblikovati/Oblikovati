// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for Wave 3D wired UI/host/shell APIs (#4217).

use oblikovati_api::{client::Caller, types::*, wire::*};
use oblikovati_automation::{FileHost, file_host_methods};
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;

#[path = "wave3d_apis/host_and_scene.rs"]
mod host_and_scene;

#[derive(Default)]
struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

fn part_workspace(
    path: &str,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
    u64,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part1");
    let doc_id = files
        .create(Path::new(path), package, SilentObserver, "test", &mut guids)
        .expect("create part")
        .session_id;
    (files, guids, doc_id)
}

fn call_json<Req: Serialize, Res: DeserializeOwned>(
    host: &impl Caller,
    method: &str,
    req: &Req,
) -> Res {
    let payload = serde_json::to_vec(req).expect("serialize request");
    let reply = host
        .call(method, &payload)
        .unwrap_or_else(|err| panic!("{method} failed: {err}"));
    serde_json::from_slice(&reply).unwrap_or_else(|err| panic!("{method} decode failed: {err}"))
}

fn call_empty<Res: DeserializeOwned>(host: &impl Caller, method: &str) -> Res {
    let reply = host
        .call(method, b"{}")
        .unwrap_or_else(|err| panic!("{method} failed: {err}"));
    serde_json::from_slice(&reply).unwrap_or_else(|err| panic!("{method} decode failed: {err}"))
}

#[test]
fn inventory_contains_all_wave3d_methods() {
    let methods = file_host_methods();
    let expected = [
        METHOD_ERRORS_ADD_MESSAGE,
        METHOD_ERRORS_BEGIN_SECTION,
        METHOD_ERRORS_END_SECTION,
        METHOD_ERRORS_LIST,
        METHOD_ERRORS_CLEAR,
        METHOD_ERRORS_SHOW,
        METHOD_DOCKABLE_WINDOWS_SET,
        METHOD_DOCKABLE_WINDOWS_SET_VISIBLE,
        METHOD_DOCKABLE_WINDOWS_SET_VALUE,
        METHOD_DOCKABLE_WINDOWS_SET_REFERENCES,
        METHOD_DOCKABLE_WINDOWS_DELETE,
        METHOD_DOCKABLE_WINDOWS_LIST,
        METHOD_UI_SEARCH,
        METHOD_UI_SET_CONTEXT_MENU,
        METHOD_UI_GET_OBJECT_VISIBILITY,
        METHOD_UI_SET_OBJECT_VISIBILITY,
        METHOD_UI_LIST_ENVIRONMENTS,
        METHOD_UI_REGISTER_ENVIRONMENT,
        METHOD_UI_ACTIVATE_ENVIRONMENT,
        METHOD_DIALOGS_SHOW_FILE_DIALOG,
        METHOD_DIALOGS_SHOW_WEB_DIALOG,
        METHOD_DIALOGS_CLOSE_WEB_DIALOG,
        METHOD_DIALOGS_LIST_WEB_VIEWS,
        METHOD_ENVIRONMENT_GET,
        METHOD_ENVIRONMENT_SET,
        METHOD_ENVIRONMENT_LIST_PRESETS,
        METHOD_ENVIRONMENT_LOAD_IMAGE,
        METHOD_MINI_TOOLBAR_SET,
        METHOD_MINI_TOOLBAR_UPDATE,
        METHOD_MINI_TOOLBAR_REMOVE,
        METHOD_MINI_TOOLBAR_LIST,
        METHOD_TRIAD_SHOW,
        METHOD_TRIAD_UPDATE,
        METHOD_TRIAD_HIDE,
        METHOD_TRIAD_GET,
        METHOD_WINDOWS_LIST_FRAMES,
        METHOD_WINDOWS_LIST_TABS,
        METHOD_WINDOWS_ACTIVATE_TAB,
        METHOD_WINDOWS_CLOSE_TAB,
        METHOD_HELP_REGISTER_CONTEXT,
        METHOD_HELP_DISPLAY,
        METHOD_HELP_PATH,
        METHOD_PROGRESS_BEGIN,
        METHOD_PROGRESS_UPDATE,
        METHOD_PROGRESS_END,
        METHOD_BALLOON_TIP_REGISTER,
        METHOD_BALLOON_TIP_SHOW,
        METHOD_COMMANDS_CREATE,
        METHOD_COMMANDS_EXECUTE,
        METHOD_COMMANDS_SET_STATE,
        METHOD_INTERACTION_STATE,
        METHOD_INTERACTION_SET_NOTICE,
        METHOD_MANIPULATORS_SET,
        METHOD_MANIPULATORS_REMOVE,
        METHOD_STATUS_GET_TEXT,
        METHOD_STATUS_SET_TEXT,
        METHOD_TASK_PANEL_SHOW,
        METHOD_TASK_PANEL_CLOSE,
        METHOD_ADD_INS_LIST,
        METHOD_ADD_INS_GET,
        METHOD_ADD_INS_ACTIVATE,
        METHOD_ADD_INS_DEACTIVATE,
        METHOD_ADD_INS_SET_LOAD_BEHAVIOR,
        METHOD_ADD_INS_CALL_AUTOMATION,
        METHOD_OPTIONS_LIST_GROUPS,
        METHOD_OPTIONS_GET_GROUP,
        METHOD_OPTIONS_SET_GROUP,
        METHOD_COMMAND_LINE_SUBMIT,
        METHOD_LANGUAGE_INFO,
        METHOD_LOGS_TAIL,
        METHOD_PROMPTS_SHOW,
        METHOD_RIBBON_LIST,
        METHOD_SCRIPT_RUN,
        METHOD_WIRE_OFFSET_PLANAR,
    ];
    for method in expected {
        assert!(
            methods.iter().any(|entry| entry == method),
            "missing Wave 3D method {method:?} in file_host_methods()"
        );
    }
}
