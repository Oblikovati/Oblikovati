// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for WorkspaceHost shell UI, keymap, marking menu, browser panes,
//! scene gizmos, parallel environments, UI commands, host services, ribbon, and themes (#4308).

use oblikovati_api::{
    client::{Caller, Client},
    types::*,
    wire::*,
};
use oblikovati_foundation::{DocumentGuid, DocumentKind, GuidSource, IdentityTransitionError};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde::{Serialize, de::DeserializeOwned};
use std::boxed::Box as StdBox;

mod scene_and_host;

struct SeqGuids(u64);
impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

fn call_json<Req: Serialize, Res: DeserializeOwned>(
    host: &impl Caller,
    method: &str,
    req: &Req,
) -> Res {
    let payload = serde_json::to_vec(req).expect("serialize");
    let reply = host
        .call(method, &payload)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).unwrap_or_else(|e| panic!("{method} decode failed: {e}"))
}

fn call_empty<Res: DeserializeOwned>(host: &impl Caller, method: &str) -> Res {
    let reply = host
        .call(method, b"{}")
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).unwrap_or_else(|e| panic!("{method} decode failed: {e}"))
}

#[test]
fn keymap_marking_menu_browser_panes_and_themes_round_trip_on_workspace_host() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let client = Client::new(&host);

    // Keymap: list, set_chord, set_alias, export, reset, reset_all, import.
    let initial = client.keymap().list().unwrap().bindings.unwrap();
    let target_id = initial[0].action_id.clone();
    let orig_chord = initial[0].chord.clone();
    client
        .keymap()
        .set_chord(&SetChordArgs {
            action_id: target_id.clone(),
            chord: "Ctrl+Shift+F9".into(),
        })
        .unwrap();
    client
        .keymap()
        .set_alias(&SetAliasArgs {
            action_id: target_id.clone(),
            alias: "ZZQ".into(),
        })
        .unwrap();
    let exported = client.keymap().export().unwrap();
    client
        .keymap()
        .reset(&ResetBindingArgs {
            action_id: target_id.clone(),
        })
        .unwrap();
    let after_reset = client.keymap().list().unwrap().bindings.unwrap();
    assert_eq!(after_reset[0].chord, orig_chord);
    client.keymap().import(&exported).unwrap();
    assert_eq!(
        client.keymap().list().unwrap().bindings.unwrap()[0].chord,
        "Ctrl+Shift+F9"
    );
    client.keymap().reset_all().unwrap();

    // Marking menu get & set.
    let sketch_args = GetMarkingMenuArgs {
        environment: SKETCH_ENVIRONMENT,
    };
    let mut menu = client.ui().marking_menu(&sketch_args).unwrap();
    menu.quadrants = None;
    client
        .ui()
        .set_marking_menu(&SetMarkingMenuArgs { menu: menu.clone() })
        .unwrap();
    assert_eq!(client.ui().marking_menu(&sketch_args).unwrap(), menu);
    assert!(
        !client
            .ui()
            .marking_menu(&GetMarkingMenuArgs {
                environment: BASE_ENVIRONMENT,
            })
            .unwrap()
            .quadrants
            .unwrap()
            .is_empty()
    );

    // Browser panes: set, update, list, delete + validation errors.
    assert!(
        host.call(
            METHOD_BROWSER_SET_PANE,
            br#"{"pane":{"id":"","title":"X"}}"#
        )
        .is_err()
    );
    assert!(
        host.call(
            METHOD_BROWSER_SET_PANE,
            br#"{"pane":{"id":"p1","title":""}}"#
        )
        .is_err()
    );
    assert!(
        host.call(METHOD_BROWSER_DELETE_PANE, br#"{"id":"none"}"#)
            .is_err()
    );
    let _: OKResult = call_json(
        &host,
        METHOD_BROWSER_SET_PANE,
        &SetBrowserPaneArgs {
            pane: BrowserPaneSpec {
                id: "cam.tree".into(),
                title: "CAM".into(),
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_BROWSER_SET_PANE,
        &SetBrowserPaneArgs {
            pane: BrowserPaneSpec {
                id: "cam.tree".into(),
                title: "CAM Operations".into(),
                ..Default::default()
            },
        },
    );
    let panes: ListBrowserPanesResult = call_empty(&host, METHOD_BROWSER_LIST_PANES);
    assert_eq!(panes.panes.unwrap()[0].title, "CAM Operations");
    let _: OKResult = call_json(
        &host,
        METHOD_BROWSER_DELETE_PANE,
        &DeleteBrowserPaneArgs {
            id: "cam.tree".into(),
        },
    );
    let empty_panes: ListBrowserPanesResult = call_empty(&host, METHOD_BROWSER_LIST_PANES);
    assert!(empty_panes.panes.unwrap().is_empty());

    // Themes: active + list.
    let active_theme: ThemeView = call_empty(&host, METHOD_THEME_ACTIVE);
    assert_eq!(active_theme.name, "Dark");
    let all_themes: ListThemesResult = call_empty(&host, METHOD_THEME_LIST);
    assert!(all_themes.themes.unwrap().iter().any(|t| t.active));
}

#[test]
fn ui_commands_parallel_envs_and_interaction_round_trip_on_workspace_host() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    ws.create_document(DocumentKind::Part, "Part1", "0.1.0", &mut guids)
        .unwrap();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");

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

    // Classic environments + validation errors.
    let custom_env = Environment(42);
    assert!(
        host.call(
            METHOD_UI_REGISTER_ENVIRONMENT,
            br#"{"environment":42,"name":""}"#
        )
        .is_err()
    );
    assert!(
        host.call(
            METHOD_UI_REGISTER_ENVIRONMENT,
            br#"{"environment":0,"name":"DupBase"}"#
        )
        .is_err()
    );
    assert!(
        host.call(METHOD_UI_ACTIVATE_ENVIRONMENT, br#"{"environment":999}"#)
            .is_err()
    );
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
        METHOD_UI_REGISTER_ENVIRONMENT,
        &RegisterEnvironmentArgs {
            environment: custom_env,
            name: "CAM Updated".into(),
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_UI_ACTIVATE_ENVIRONMENT,
        &ActivateEnvironmentArgs {
            environment: custom_env,
        },
    );

    // Parallel environments + layout clamping.
    assert!(
        host.call(
            METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
            br#"{"environment":{"id":"","displayName":"Bad"}}"#
        )
        .is_err()
    );
    assert!(
        host.call(
            METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
            br#"{"id":"missing"}"#
        )
        .is_err()
    );
    let _: OKResult = call_json(
        &host,
        METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
        &RegisterParallelEnvironmentArgs {
            environment: EnvironmentSpec {
                id: "cam.parallel".into(),
                display_name: "CAM Workspace".into(),
                exit_label: "Finish CAM".into(),
                ribbons: Some(vec![PART_RIBBON]),
                layout: Some(StdBox::new(WorkspaceLayoutSpec {
                    left_width_px: 900,
                    right_width_px: 900,
                    bottom_height_px: 500,
                    viewport_split_ratio: 0.95,
                    ..Default::default()
                })),
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
        &ActivateParallelEnvironmentArgs {
            id: "cam.parallel".into(),
        },
    );
    let layout: WorkspaceLayoutSpec = call_empty(&host, METHOD_UI_GET_WORKSPACE_LAYOUT);
    assert_eq!(layout.environment_id, "cam.parallel");
    assert!(layout.left_width_px + layout.right_width_px <= 896);
    assert!(layout.viewport_split_ratio <= 0.8);
    let envs: ListEnvironmentsResult = call_empty(&host, METHOD_UI_LIST_ENVIRONMENTS);
    assert!(
        envs.environments
            .unwrap()
            .iter()
            .any(|e| e.id == "cam.parallel" && e.active)
    );
    let _: OKResult = call_json(
        &host,
        METHOD_UI_SET_WORKSPACE_LAYOUT,
        &SetWorkspaceLayoutArgs {
            layout: WorkspaceLayoutSpec {
                left_width_px: 260,
                bottom_height_px: 140,
                viewport_split_ratio: 0.5,
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_empty(&host, METHOD_UI_EXIT_PARALLEL_ENVIRONMENT);

    // Context menu + custom commands + setState + search + execute + interaction.
    assert!(
        host.call(METHOD_UI_SET_CONTEXT_MENU, br#"{"addIn":"","kind":"face"}"#)
            .is_err()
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
        METHOD_UI_SET_CONTEXT_MENU,
        &SetContextMenuArgs {
            add_in: "cam".into(),
            kind: "face".into(),
            items: None,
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
    assert!(
        host.call(
            METHOD_COMMANDS_CREATE,
            br#"{"id":"cam.mill","displayName":"Dup"}"#
        )
        .is_err()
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
    assert_eq!(search.commands.unwrap().len(), 1);
    let _: OKResult = call_json(
        &host,
        METHOD_COMMANDS_EXECUTE,
        &ExecuteCommandArgs {
            id: "cam.mill".into(),
        },
    );
    let _: OKResult = call_json(
        &host,
        METHOD_COMMANDS_SET_STATE,
        &SetCommandStateArgs {
            id: "cam.mill".into(),
            active: false,
            enabled: Some(StdBox::new(false)),
            display_name: String::new(),
        },
    );
    assert!(
        host.call(METHOD_COMMANDS_EXECUTE, br#"{"id":"cam.mill"}"#)
            .is_err()
    );
    let _: OKResult = call_json(
        &host,
        METHOD_INTERACTION_SET_NOTICE,
        &SetNoticeArgs {
            message: "Ready".into(),
        },
    );
    let istate: InteractionState = call_empty(&host, METHOD_INTERACTION_STATE);
    assert!(!istate.busy && !istate.in_transaction);
}
