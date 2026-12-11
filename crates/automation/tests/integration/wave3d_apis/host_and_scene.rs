// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3D FileHost delegation tests for legacy commandLine, wire.offsetPlanar, and delegated shell routes.

use super::*;
use std::boxed::Box as StdBox;

#[test]
fn file_host_delegates_shell_routes_and_handles_legacy_command_line_and_wire() {
    let (mut files, mut guids, doc1) = part_workspace("/tmp/wave3d-ui1.ipt");
    let doc2 = files
        .create(
            Path::new("/tmp/wave3d-ui2.ipt"),
            DocumentPackage::empty(DOCUMENT_PART, "Part2"),
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create second part")
        .session_id;
    let host = FileHost::new(&mut files, &mut guids, "test");

    // Delegated UI, environment, triad, windows, help, options, ribbon, scripts, logs smoke check.
    let _: OKResult = call_json(
        &host,
        METHOD_COMMANDS_CREATE,
        &CreateCommandArgs {
            id: "cam.mill".into(),
            display_name: "Mill Face".into(),
            ..Default::default()
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_COMMANDS_EXECUTE,
        &ExecuteCommandArgs {
            id: "cam.mill".into(),
        },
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
            .expect("tabs")
            .len(),
        1
    );
    let _: OKResult = call_json(
        &host,
        METHOD_OPTIONS_SET_GROUP,
        &OptionGroupView {
            group: OPTION_GROUP_SAVE.into(),
            save: Some(StdBox::new(SaveOptionsView {
                thumbnail: Default::default(),
                save_dependents: false,
                old_versions_to_keep: 3,
            })),
            ..Default::default()
        },
    );
    let ribbon: ListRibbonResult = call_empty(&host, METHOD_RIBBON_LIST);
    assert!(!ribbon.tabs.expect("tabs").is_empty());

    // Legacy FileHost-only routes: commandLine.submit and wire.offsetPlanar.
    let cmd_res: CommandLineResult = call_json(
        &host,
        METHOD_COMMAND_LINE_SUBMIT,
        &SubmitCommandLineArgs {
            line: "help".into(),
        },
    );
    assert!(cmd_res.error.is_empty());
    assert!(!cmd_res.output.expect("output").is_empty());

    let box_body: BrepHandleResult = call_json(
        &host,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "block".into(),
            min: Some(vec![0.0, 0.0, 0.0]),
            max: Some(vec![10.0, 10.0, 10.0]),
            ..Default::default()
        },
    );
    let offset_res: OffsetPlanarWireResult = call_json(
        &host,
        METHOD_WIRE_OFFSET_PLANAR,
        &OffsetPlanarWireArgs {
            body_index: 0,
            handle: box_body.handle,
            wire_index: 0,
            normal: Some(vec![0.0, 0.0, 1.0]),
            distance: 1.0,
            corner_closure: "arc".into(),
        },
    );
    assert!(offset_res.handle > 0);
    let logs: LogsResult = call_json(
        &host,
        METHOD_LOGS_TAIL,
        &LogsTailArgs {
            since_seq: 0,
            level: "info".into(),
            max: 10,
        },
    );
    assert!(!logs.records.expect("records").is_empty());
}
