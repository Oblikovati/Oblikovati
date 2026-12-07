// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3D round-trip tests for UI, commands, interaction, environment, gizmos,
//! windows, add-ins, help, language, options, commandLine, ribbon, scripts, wire, and logs.

use super::*;
use std::boxed::Box as StdBox;

#[test]
fn ui_commands_interaction_environment_gizmos_and_windows_round_trip() {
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

    let _: OKResult = call_json(
        &host,
        METHOD_UI_SET_OBJECT_VISIBILITY,
        &SetObjectVisibilityArgs {
            visibility: ObjectVisibilityView {
                work_planes: false,
                work_axes: true,
                work_points: false,
                sketches: true,
            },
        },
    );
    let vis: ObjectVisibilityView = call_empty(&host, METHOD_UI_GET_OBJECT_VISIBILITY);
    assert!(!vis.work_planes && vis.sketches);

    let custom_env = Environment(42);
    let _: OKResult = call_json(
        &host,
        METHOD_UI_REGISTER_ENVIRONMENT,
        &RegisterEnvironmentArgs {
            environment: custom_env,
            name: "CAM".into(),
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_UI_ACTIVATE_ENVIRONMENT,
        &ActivateEnvironmentArgs {
            environment: custom_env,
        },
    );
    let envs: ListEnvironmentsResult = call_empty(&host, METHOD_UI_LIST_ENVIRONMENTS);
    assert!(
        envs.environments
            .expect("envs")
            .iter()
            .any(|e| e.environment == custom_env && e.active)
    );

    let _: OKResult = call_json(
        &host,
        METHOD_UI_SET_CONTEXT_MENU,
        &SetContextMenuArgs {
            add_in: "cam".into(),
            kind: "face".into(),
            items: Some(vec![ContextMenuItemSpec {
                label: "Mill".into(),
                command_id: "cam.mill".into(),
            }]),
        },
    );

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
        METHOD_COMMANDS_SET_STATE,
        &SetCommandStateArgs {
            id: "cam.mill".into(),
            active: true,
            enabled: Some(StdBox::new(true)),
            display_name: "Mill Pocket".into(),
        },
    );
    let search: SearchCommandsResult = call_json(
        &host,
        METHOD_UI_SEARCH,
        &SearchCommandsArgs {
            query: "pocket".into(),
        },
    );
    assert_eq!(search.commands.expect("hits").len(), 1);
    let _: OKResult = call_json(
        &host,
        METHOD_COMMANDS_EXECUTE,
        &ExecuteCommandArgs {
            id: "cam.mill".into(),
        },
    );

    let _: OKResult = call_json(
        &host,
        METHOD_INTERACTION_SET_NOTICE,
        &SetNoticeArgs {
            message: "Connected".into(),
        },
    );
    let istate: InteractionState = call_empty(&host, METHOD_INTERACTION_STATE);
    assert!(!istate.busy && !istate.in_transaction);

    let presets: EnvironmentPresetListResult = call_empty(&host, METHOD_ENVIRONMENT_LIST_PRESETS);
    assert_eq!(presets.presets.expect("presets").len(), 6);
    let env_view: EnvironmentView = call_json(
        &host,
        METHOD_ENVIRONMENT_SET,
        &SetEnvironmentArgs {
            preset: "Studio".into(),
            rotation: 0.5,
            intensity: 1.2,
            show_image: false,
        },
    );
    assert_eq!(env_view.preset, "Studio");
    let loaded: EnvironmentView = call_json(
        &host,
        METHOD_ENVIRONMENT_LOAD_IMAGE,
        &LoadEnvironmentImageArgs {
            file_path: "/tmp/sky.hdr".into(),
        },
    );
    assert_eq!(loaded.file_path, "/tmp/sky.hdr");
    let got_env: EnvironmentView = call_empty(&host, METHOD_ENVIRONMENT_GET);
    assert_eq!(got_env.file_path, "/tmp/sky.hdr");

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
    let triad: TriadSpec = call_empty(&host, METHOD_TRIAD_GET);
    assert!(triad.visible && triad.command == "rotate");
    let _: OKResult = call_empty(&host, METHOD_TRIAD_HIDE);
    let hidden: TriadSpec = call_empty(&host, METHOD_TRIAD_GET);
    assert!(!hidden.visible);

    let _: OKResult = call_json(
        &host,
        METHOD_MANIPULATORS_SET,
        &SetManipulatorsArgs {
            id: "drag.1".into(),
            handles: Some(vec![ManipulatorHandleSpec {
                id: "h0".into(),
                position: Point {
                    x: 1.0,
                    y: 2.0,
                    z: 3.0,
                },
                radius_px: 8.0,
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

    let frames: ListViewFramesResult = call_empty(&host, METHOD_WINDOWS_LIST_FRAMES);
    assert_eq!(frames.frames.expect("frames").len(), 1);
    let tabs: ListViewTabsResult = call_empty(&host, METHOD_WINDOWS_LIST_TABS);
    assert_eq!(tabs.tabs.expect("tabs").len(), 2);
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
    let tabs_after: ListViewTabsResult = call_empty(&host, METHOD_WINDOWS_LIST_TABS);
    assert_eq!(tabs_after.tabs.expect("tabs").len(), 1);
}

#[test]
fn host_services_options_ribbon_scripts_and_wire_round_trip() {
    let (mut files, mut guids, _) = part_workspace("/tmp/wave3d-host.ipt");
    let host = FileHost::new(&mut files, &mut guids, "test");

    let addins: ListAddInsResult = call_empty(&host, METHOD_ADD_INS_LIST);
    assert!(addins.add_ins.expect("addins").is_empty());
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
            br#"{"id":"missing","loadBehavior":1}"#,
        )
        .is_err()
    );
    assert!(
        host.call(
            METHOD_ADD_INS_CALL_AUTOMATION,
            br#"{"id":"missing","method":"ping"}"#,
        )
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

    let lang: LanguageInfoResult = call_empty(&host, METHOD_LANGUAGE_INFO);
    assert!(!lang.locale.is_empty());

    let groups: ListOptionGroupsResult = call_empty(&host, METHOD_OPTIONS_LIST_GROUPS);
    assert_eq!(groups.groups.expect("groups").len(), 5);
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
    let save_group: OptionGroupView = call_json(
        &host,
        METHOD_OPTIONS_GET_GROUP,
        &GetOptionGroupArgs {
            group: OPTION_GROUP_SAVE.into(),
        },
    );
    assert_eq!(save_group.save.expect("save").old_versions_to_keep, 3);

    let cmd_res: CommandLineResult = call_json(
        &host,
        METHOD_COMMAND_LINE_SUBMIT,
        &SubmitCommandLineArgs {
            line: "help".into(),
        },
    );
    assert!(cmd_res.error.is_empty());
    assert!(!cmd_res.output.expect("output").is_empty());

    let ribbon: ListRibbonResult = call_empty(&host, METHOD_RIBBON_LIST);
    assert!(!ribbon.tabs.expect("tabs").is_empty());

    let script_res: ScriptRunResult = call_json(
        &host,
        METHOD_SCRIPT_RUN,
        &ScriptRunArgs {
            source: "print(\"hello\")".into(),
            wall_ms: 1000,
        },
    );
    assert_eq!(script_res.output, "hello\n");
    assert!(script_res.error.is_empty());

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
