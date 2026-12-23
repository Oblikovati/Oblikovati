// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for workspace-owned shell UI wire extensions:
//! `errors.*`, `progress.*`, `balloonTip.*`, `status.*`, `prompts.*`,
//! `dockableWindows.*`, `taskPanel.*`, `miniToolbar.*`, `dialogs.*`, and `options.*`.

use super::wire_ext_views_styles::part_workspace;
use oblikovati_api::{client::Caller, types::*, wire::*};
use oblikovati_workspace::WorkspaceHost;
use serde::{Serialize, de::DeserializeOwned};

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
fn messaging_progress_balloon_status_and_prompts_round_trip() {
    let (mut ws, mut guids, _) = part_workspace("wave3d-msg");
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    let ok: OKResult = call_json(
        &host,
        METHOD_STATUS_SET_TEXT,
        &SetStatusTextArgs {
            text: "Ready".into(),
        },
    );
    assert!(ok.ok);
    let status: StatusTextResult = call_empty(&host, METHOD_STATUS_GET_TEXT);
    assert_eq!(status.text, "Ready");

    let sec: BeginMessageSectionResult = call_json(
        &host,
        METHOD_ERRORS_BEGIN_SECTION,
        &BeginMessageSectionArgs {
            title: "Rebuild".into(),
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_ERRORS_ADD_MESSAGE,
        &AddErrorMessageArgs {
            text: "Missing reference".into(),
            severity: SEVERITY_ERROR,
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_ERRORS_END_SECTION,
        &EndMessageSectionArgs {
            section: sec.section,
        },
    );
    let listed: ListErrorsResult = call_empty(&host, METHOD_ERRORS_LIST);
    assert!(listed.has_errors);
    assert!(!listed.has_warnings);
    assert_eq!(listed.last_message, "Missing reference");
    let _: OKResult = call_empty(&host, METHOD_ERRORS_SHOW);
    let _: OKResult = call_empty(&host, METHOD_ERRORS_CLEAR);
    let cleared: ListErrorsResult = call_empty(&host, METHOD_ERRORS_LIST);
    assert!(!cleared.has_errors);

    let prog: BeginProgressResult = call_json(
        &host,
        METHOD_PROGRESS_BEGIN,
        &BeginProgressArgs {
            steps: 10,
            message: "Meshing".into(),
        },
    );
    let upd: UpdateProgressResult = call_json(
        &host,
        METHOD_PROGRESS_UPDATE,
        &UpdateProgressArgs {
            id: prog.id,
            step: 5,
            message: "Halfway".into(),
        },
    );
    assert!(upd.ok && !upd.cancelled);
    let _: OKResult = call_json(&host, METHOD_PROGRESS_END, &EndProgressArgs { id: prog.id });

    let _: OKResult = call_json(
        &host,
        METHOD_BALLOON_TIP_REGISTER,
        &RegisterBalloonTipArgs {
            id: "tip.save".into(),
            title: "Saved".into(),
            text: "Document saved.".into(),
            icon: String::new(),
        },
    );
    let shown: ShowBalloonTipResult = call_json(
        &host,
        METHOD_BALLOON_TIP_SHOW,
        &ShowBalloonTipArgs {
            id: "tip.save".into(),
        },
    );
    // No surface draws balloon tips yet, thus the host says that it did not show one.
    assert!(!shown.shown);

    let prompt: ShowPromptResult = call_json(
        &host,
        METHOD_PROMPTS_SHOW,
        &ShowPromptArgs {
            id: "prompt.confirm".into(),
            message: "Overwrite?".into(),
            buttons: Some(vec!["Yes".into(), "No".into()]),
            default: 0,
            restriction: PROMPT_ALWAYS_ASK,
        },
    );
    assert!(!prompt.resolved);
}

#[test]
fn surfaces_dialogs_mini_toolbar_task_panel_and_options_round_trip() {
    let (mut ws, mut guids, _) = part_workspace("wave3d-surf");
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    let _: OKResult = call_json(
        &host,
        METHOD_DOCKABLE_WINDOWS_SET,
        &SetDockableWindowArgs {
            window: DockableWindowSpec {
                id: "cam.panel".into(),
                title: "CAM".into(),
                visible: true,
                controls: Some(vec![PanelControlSpec {
                    id: "view".into(),
                    value: "Toolpath".into(),
                    ..Default::default()
                }]),
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_DOCKABLE_WINDOWS_SET_VALUE,
        &SetDockableWindowValueArgs {
            window_id: "cam.panel".into(),
            control_id: "view".into(),
            value: "Stock".into(),
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_DOCKABLE_WINDOWS_SET_REFERENCES,
        &SetDockableWindowReferencesArgs {
            window_id: "cam.panel".into(),
            control_id: "view".into(),
            refs: Some(vec!["face:1".into()]),
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_DOCKABLE_WINDOWS_SET_VISIBLE,
        &SetDockableWindowVisibleArgs {
            id: "cam.panel".into(),
            visible: false,
        },
    );
    let wins: ListDockableWindowsResult = call_empty(&host, METHOD_DOCKABLE_WINDOWS_LIST);
    let list = wins.windows.expect("windows");
    assert_eq!(list.len(), 1);
    assert!(!list[0].visible);
    let _: OKResult = call_json(
        &host,
        METHOD_DOCKABLE_WINDOWS_DELETE,
        &DeleteDockableWindowArgs {
            id: "cam.panel".into(),
        },
    );

    let _: OKResult = call_json(
        &host,
        METHOD_TASK_PANEL_SHOW,
        &ShowTaskPanelArgs {
            panel: TaskPanelSpec {
                id: "task.fillet".into(),
                title: "Fillet".into(),
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_TASK_PANEL_CLOSE,
        &CloseTaskPanelArgs {
            id: "task.fillet".into(),
        },
    );

    let _: OKResult = call_json(
        &host,
        METHOD_MINI_TOOLBAR_SET,
        &SetMiniToolbarArgs {
            toolbar: MiniToolbarSpec {
                id: "mt.extrude".into(),
                visible: true,
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_MINI_TOOLBAR_UPDATE,
        &UpdateMiniToolbarArgs {
            id: "mt.extrude".into(),
            controls: Some(vec![MiniToolbarControlSpec {
                id: "dist".into(),
                value: "10 mm".into(),
                ..Default::default()
            }]),
        },
    );
    let mt_list: ListMiniToolbarsResult = call_empty(&host, METHOD_MINI_TOOLBAR_LIST);
    assert_eq!(mt_list.toolbars.expect("toolbars").len(), 1);
    let _: OKResult = call_json(
        &host,
        METHOD_MINI_TOOLBAR_REMOVE,
        &RemoveMiniToolbarArgs {
            id: "mt.extrude".into(),
        },
    );

    let _: OKResult = call_json(
        &host,
        METHOD_DIALOGS_SHOW_FILE_DIALOG,
        &ShowFileDialogArgs {
            id: "dlg.open".into(),
            title: "Open".into(),
            ..Default::default()
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_DIALOGS_SHOW_WEB_DIALOG,
        &ShowWebDialogArgs {
            dialog: WebDialogSpec {
                id: "web.docs".into(),
                title: "Docs".into(),
                url: "https://oblikovati.org".into(),
                visible: true,
                ..Default::default()
            },
        },
    );
    let web_views: ListWebViewsResult = call_empty(&host, METHOD_DIALOGS_LIST_WEB_VIEWS);
    assert_eq!(web_views.views.expect("views").len(), 1);
    let _: OKResult = call_json(
        &host,
        METHOD_DIALOGS_CLOSE_WEB_DIALOG,
        &CloseWebDialogArgs {
            id: "web.docs".into(),
        },
    );

    let groups: ListOptionGroupsResult = call_empty(&host, METHOD_OPTIONS_LIST_GROUPS);
    assert_eq!(groups.groups.expect("option groups").len(), 5);
    for group in [
        OPTION_GROUP_GENERAL,
        OPTION_GROUP_DISPLAY,
        OPTION_GROUP_SKETCH,
        OPTION_GROUP_PART,
        OPTION_GROUP_SAVE,
    ] {
        let fetched: OptionGroupView = call_json(
            &host,
            METHOD_OPTIONS_GET_GROUP,
            &GetOptionGroupArgs {
                group: group.into(),
            },
        );
        assert_eq!(fetched.group, group);
        let saved: OKResult = call_json(&host, METHOD_OPTIONS_SET_GROUP, &fetched);
        assert!(saved.ok);
    }
}

#[test]
fn threads_imperial_and_error_paths() {
    let (mut ws, mut guids, _) = part_workspace("threads");
    let client =
        oblikovati_api::client::Client::new(WorkspaceHost::new(&mut ws, &mut guids, "test"));

    let ansi_q = client
        .threads()
        .table_query(&ThreadTableQueryArgs {
            internal: false,
            thread_type: "ANSI".into(),
            nominal_size: "1/4".into(),
            designation: "1/4-20".into(),
        })
        .expect("ansi query");
    assert!(!ansi_q.designations.unwrap_or_default().is_empty());
    let jis_q = client
        .threads()
        .table_query(&ThreadTableQueryArgs {
            internal: true,
            thread_type: "JIS".into(),
            nominal_size: String::new(),
            designation: String::new(),
        })
        .expect("jis query");
    assert!(!jis_q.nominal_sizes.unwrap_or_default().is_empty());

    let resolved = client
        .threads()
        .resolve(&ResolveThreadArgs {
            designation: "1/4-20".into(),
            class: "2A".into(),
            internal: false,
            left_handed: true,
            tapered: false,
        })
        .expect("resolve 1/4-20");
    assert!(!resolved.metric && resolved.major_diameter > 0.0);

    let numbered = client
        .threads()
        .resolve(&ResolveThreadArgs {
            designation: "#8-32".into(),
            class: "2B".into(),
            internal: true,
            left_handed: false,
            tapered: false,
        })
        .expect("resolve #8-32");
    assert!(!numbered.metric && numbered.major_diameter > 0.0);

    assert!(
        client
            .threads()
            .resolve(&ResolveThreadArgs {
                designation: "not-a-thread".into(),
                class: "6g".into(),
                internal: false,
                left_handed: false,
                tapered: false,
            })
            .is_err()
    );
}
