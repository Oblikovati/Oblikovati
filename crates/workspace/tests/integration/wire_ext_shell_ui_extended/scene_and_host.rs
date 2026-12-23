// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for WorkspaceHost scene gizmos, windows, host services, and ribbons (#4308).

use super::{SeqGuids, call_empty, call_json};
use oblikovati_api::{client::Caller, types::*, wire::*};
use oblikovati_foundation::DocumentKind;
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};

#[test]
fn scene_gizmos_windows_host_services_and_ribbons_round_trip_on_workspace_host() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    let doc1 = ws
        .create_document(DocumentKind::Part, "Part1", "0.1.0", &mut guids)
        .unwrap()
        .raw();
    let doc2 = ws
        .create_document(DocumentKind::Assembly, "Asm1", "0.1.0", &mut guids)
        .unwrap()
        .raw();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");

    assert!(
        host.call(METHOD_ENVIRONMENT_LOAD_IMAGE, br#"{"filePath":""}"#)
            .is_err()
    );
    let presets: EnvironmentPresetListResult = call_empty(&host, METHOD_ENVIRONMENT_LIST_PRESETS);
    let presets = presets.presets.unwrap();
    assert_eq!((presets.len(), presets[0].active), (1, true));
    let refused = host.call(METHOD_ENVIRONMENT_SET, br#"{"preset":"Studio"}"#);
    assert!(refused.unwrap_err().0.contains("not supported yet"));
    let view: EnvironmentView = call_empty(&host, METHOD_ENVIRONMENT_GET);
    assert_eq!(view.preset, presets[0].name);

    let _: OKResult = call_json(
        &host,
        METHOD_TRIAD_SHOW,
        &ShowTriadArgs {
            triad: TriadSpec {
                command: "move".into(),
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_TRIAD_UPDATE,
        &ShowTriadArgs {
            triad: TriadSpec {
                visible: true,
                command: "rotate".into(),
                ..Default::default()
            },
        },
    );
    assert_eq!(
        call_empty::<TriadSpec>(&host, METHOD_TRIAD_GET).command,
        "rotate"
    );
    let _: OKResult = call_empty(&host, METHOD_TRIAD_HIDE);
    assert!(!call_empty::<TriadSpec>(&host, METHOD_TRIAD_GET).visible);

    assert!(host.call(METHOD_MANIPULATORS_SET, br#"{"id":""}"#).is_err());
    assert!(
        host.call(METHOD_MANIPULATORS_REMOVE, br#"{"id":"none"}"#)
            .is_err()
    );
    let _: OKResult = call_json(
        &host,
        METHOD_MANIPULATORS_SET,
        &SetManipulatorsArgs {
            id: "drag.1".into(),
            handles: Some(vec![ManipulatorHandleSpec {
                id: "tip".into(),
                ..Default::default()
            }]),
            command: "extrude".into(),
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_MANIPULATORS_REMOVE,
        &RemoveManipulatorsArgs {
            id: "drag.1".into(),
        },
    );

    assert_eq!(
        call_empty::<ListViewFramesResult>(&host, METHOD_WINDOWS_LIST_FRAMES)
            .frames
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        call_empty::<ListViewTabsResult>(&host, METHOD_WINDOWS_LIST_TABS)
            .tabs
            .unwrap()
            .len(),
        2
    );
    assert!(
        host.call(METHOD_WINDOWS_ACTIVATE_TAB, br#"{"document":999}"#)
            .is_err()
    );
    assert!(
        host.call(
            METHOD_WINDOWS_CLOSE_TAB,
            br#"{"document":999,"force":true}"#
        )
        .is_err()
    );
    let _: OKResult = call_json(
        &host,
        METHOD_WINDOWS_ACTIVATE_TAB,
        &ActivateViewTabArgs { document: doc1 },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_WINDOWS_CLOSE_TAB,
        &CloseViewTabArgs {
            document: doc2,
            force: true,
        },
    );
    assert_eq!(
        call_empty::<ListViewTabsResult>(&host, METHOD_WINDOWS_LIST_TABS)
            .tabs
            .unwrap()
            .len(),
        1
    );

    assert!(
        call_empty::<ListAddInsResult>(&host, METHOD_ADD_INS_LIST)
            .add_ins
            .unwrap()
            .is_empty()
    );
    assert!(
        host.call(METHOD_ADD_INS_GET, br#"{"id":"missing"}"#)
            .is_err()
    );
    assert!(
        host.call(METHOD_ADD_INS_ACTIVATE, br#"{"id":"missing"}"#)
            .is_err()
    );
    assert!(
        host.call(METHOD_ADD_INS_DEACTIVATE, br#"{"id":"missing"}"#)
            .is_err()
    );
    assert!(
        host.call(
            METHOD_ADD_INS_SET_LOAD_BEHAVIOR,
            br#"{"id":"missing","loadBehavior":99}"#
        )
        .is_err()
    );
    assert!(
        host.call(
            METHOD_ADD_INS_SET_LOAD_BEHAVIOR,
            br#"{"id":"missing","loadBehavior":1}"#
        )
        .is_err()
    );
    assert!(
        host.call(
            METHOD_ADD_INS_CALL_AUTOMATION,
            br#"{"id":"missing","method":"ping"}"#
        )
        .is_err()
    );
    assert!(
        host.call(METHOD_HELP_REGISTER_CONTEXT, br#"{"source":"","base":""}"#)
            .is_err()
    );
    let _: OKResult = call_json(
        &host,
        METHOD_HELP_REGISTER_CONTEXT,
        &RegisterHelpContextArgs {
            source: "cam".into(),
            base: "https://example.invalid/cam".into(),
        },
    );
    let path: HelpPathResult = call_json(
        &host,
        METHOD_HELP_PATH,
        &DisplayHelpArgs {
            source: "cam".into(),
            topic: String::new(),
        },
    );
    assert_eq!(path.base, "https://example.invalid/cam");
    let _: OKResult = call_json(
        &host,
        METHOD_HELP_DISPLAY,
        &DisplayHelpArgs {
            source: "cam".into(),
            topic: "setup".into(),
        },
    );
    assert!(
        !call_empty::<LanguageInfoResult>(&host, METHOD_LANGUAGE_INFO)
            .locale
            .is_empty()
    );
    assert!(host.call(METHOD_SCRIPT_RUN, br#"{"source":""}"#).is_err());
    let refusal = host
        .call(METHOD_SCRIPT_RUN, br#"{"source":"print(1)"}"#)
        .unwrap_err();
    assert!(refusal.0.contains("script engine"), "{refusal}");
    let logs: LogsResult = call_json(
        &host,
        METHOD_LOGS_TAIL,
        &LogsTailArgs {
            since_seq: 0,
            level: "info".into(),
            max: 10,
        },
    );
    assert!(!logs.records.unwrap().is_empty());

    let part_ribbon: ListRibbonResult = call_empty(&host, METHOD_RIBBON_LIST);
    assert_eq!(part_ribbon.key, PART_RIBBON);
    assert!(!part_ribbon.tabs.unwrap().is_empty());
}
