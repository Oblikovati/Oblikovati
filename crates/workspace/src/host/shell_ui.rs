// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon, status-bar, UI environments, marking menu, object visibility, workspace layout,
//! and context-menu wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{
    Error,
    types::{
        ASSEMBLY_RIBBON, DRAWING_RIBBON, LAYOUT_SINGLE, PART_RIBBON, PRESENTATION_RIBBON,
        RibbonKey, ZERO_DOC_RIBBON,
    },
    wire::*,
};
use oblikovati_foundation::DocumentKind;
use std::{collections::BTreeMap, sync::Arc};

pub(super) const METHODS: &[&str] = &[
    METHOD_RIBBON_LIST,
    METHOD_STATUS_GET_TEXT,
    METHOD_STATUS_SET_TEXT,
    METHOD_INTERACTION_STATE,
    METHOD_INTERACTION_SET_NOTICE,
    METHOD_UI_LIST_ENVIRONMENTS,
    METHOD_UI_ACTIVATE_ENVIRONMENT,
    METHOD_UI_REGISTER_ENVIRONMENT,
    METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
    METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
    METHOD_UI_EXIT_PARALLEL_ENVIRONMENT,
    METHOD_UI_GET_MARKING_MENU,
    METHOD_UI_SET_MARKING_MENU,
    METHOD_UI_GET_OBJECT_VISIBILITY,
    METHOD_UI_SET_OBJECT_VISIBILITY,
    METHOD_UI_GET_WORKSPACE_LAYOUT,
    METHOD_UI_SET_WORKSPACE_LAYOUT,
    METHOD_UI_SET_CONTEXT_MENU,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_RIBBON_LIST => Some(ribbon_list(ws)),
        METHOD_STATUS_GET_TEXT => Some(encode_wire_reply(&StatusTextResult {
            text: ws.shell.status_text.clone(),
        })),
        METHOD_STATUS_SET_TEXT => Some(status_set_text(ws, request)),
        METHOD_INTERACTION_SET_NOTICE => Some(set_notice(ws, request)),
        METHOD_INTERACTION_STATE => Some(encode_wire_reply(&interaction_state(ws))),
        _ if method.starts_with("ui.") => try_ui(ws, method, request),
        _ => None,
    }
}

fn try_ui(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_UI_LIST_ENVIRONMENTS => list_environments(ws),
        METHOD_UI_ACTIVATE_ENVIRONMENT => activate_environment(ws, request),
        METHOD_UI_REGISTER_ENVIRONMENT => register_environment(ws, request),
        METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT => register_parallel_env(ws, request),
        METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT => activate_parallel_env(ws, request),
        METHOD_UI_EXIT_PARALLEL_ENVIRONMENT => exit_parallel_env(ws),
        METHOD_UI_GET_MARKING_MENU => get_marking_menu(ws, request),
        METHOD_UI_SET_MARKING_MENU => set_marking_menu(ws, request),
        METHOD_UI_GET_OBJECT_VISIBILITY => encode_wire_reply(&ws.shell.object_visibility),
        METHOD_UI_SET_OBJECT_VISIBILITY => set_object_visibility(ws, request),
        METHOD_UI_GET_WORKSPACE_LAYOUT => encode_wire_reply(&ws.shell.stores.workspace_layout),
        METHOD_UI_SET_WORKSPACE_LAYOUT => set_workspace_layout(ws, request),
        METHOD_UI_SET_CONTEXT_MENU => set_context_menu(ws, request),
        _ => return None,
    })
}

/// Report if the user is mid-action, so an add-in can hold back remote edits.
fn interaction_state(ws: &WorkspaceState) -> InteractionState {
    let active_tool = ws
        .repl
        .active_tool()
        .map(|tool| tool.command_id().to_owned())
        .unwrap_or_default();
    let in_transaction = ws.active_document().is_some_and(|doc| doc.in_transaction());
    InteractionState {
        busy: !active_tool.is_empty() || in_transaction,
        active_command: active_tool.clone(),
        active_tool,
        in_transaction,
    }
}

fn ribbon_list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let key = active_ribbon_key(ws);
    let mut tabs: BTreeMap<String, BTreeMap<String, Vec<RibbonControlInfo>>> = BTreeMap::new();
    for cmd in ws.catalog().list().commands.unwrap_or_default() {
        insert_command_into_ribbon(&mut tabs, &cmd);
    }
    encode_wire_reply(&ListRibbonResult {
        key,
        tabs: Some(collect_ribbon_tabs(tabs)),
    })
}

fn insert_command_into_ribbon(
    tabs: &mut BTreeMap<String, BTreeMap<String, Vec<RibbonControlInfo>>>,
    cmd: &CommandInfo,
) {
    let (tab, panel) = ribbon_location_for_cmd(cmd);
    tabs.entry(tab)
        .or_default()
        .entry(panel)
        .or_default()
        .push(ribbon_control_from_cmd(cmd));
}

fn ribbon_location_for_cmd(cmd: &CommandInfo) -> (String, String) {
    let tab = if cmd.category.is_empty() {
        "Tools".to_owned()
    } else {
        cmd.category.clone()
    };
    let panel = cmd
        .id
        .split('.')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("General")
        .to_owned();
    (tab, panel)
}

fn active_ribbon_key(ws: &WorkspaceState) -> RibbonKey {
    match ws.active_document().map(|doc| doc.kind()) {
        Some(DocumentKind::Part) => PART_RIBBON,
        Some(DocumentKind::Assembly) => ASSEMBLY_RIBBON,
        Some(DocumentKind::Drawing) => DRAWING_RIBBON,
        Some(DocumentKind::Presentation) => PRESENTATION_RIBBON,
        None => ZERO_DOC_RIBBON,
    }
}

fn ribbon_control_from_cmd(cmd: &CommandInfo) -> RibbonControlInfo {
    RibbonControlInfo {
        command_id: cmd.id.clone(),
        display_name: cmd.display_name.clone(),
        tooltip: cmd.tooltip.clone(),
        enabled: cmd.enabled,
        ..Default::default()
    }
}

fn collect_ribbon_tabs(
    tabs: BTreeMap<String, BTreeMap<String, Vec<RibbonControlInfo>>>,
) -> Vec<RibbonTabInfo> {
    tabs.into_iter()
        .map(|(name, panels)| RibbonTabInfo {
            name,
            panels: Some(collect_ribbon_panels(panels)),
        })
        .collect()
}

fn collect_ribbon_panels(panels: BTreeMap<String, Vec<RibbonControlInfo>>) -> Vec<RibbonPanelInfo> {
    panels
        .into_iter()
        .map(|(name, controls)| RibbonPanelInfo {
            name,
            controls: Some(controls),
            selector: None,
        })
        .collect()
}

fn status_set_text(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetStatusTextArgs = decode_wire_arguments(METHOD_STATUS_SET_TEXT, request)?;
    ws.shell.status_text = args.text;
    ok_reply()
}

/// A notice tells the user what an add-in does now, and the status bar is its only surface.
fn set_notice(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetNoticeArgs = decode_wire_arguments(METHOD_INTERACTION_SET_NOTICE, request)?;
    ws.shell.status_text = args.message;
    ok_reply()
}

fn list_environments(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let environments = ws.shell.environment_infos(ws.active_environment());
    encode_wire_reply(&ListEnvironmentsResult {
        environments: Some(environments),
    })
}

fn activate_environment(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateEnvironmentArgs =
        decode_wire_arguments(METHOD_UI_ACTIVATE_ENVIRONMENT, request)?;
    let known = ws.shell.environment_infos(ws.active_environment());
    if known
        .iter()
        .all(|info| info.environment != args.environment)
    {
        return Err(Error(format!(
            "ui.activateEnvironment: environment {}: expected a built-in or registered environment",
            args.environment.0
        )));
    }
    exit_parallel_env(ws)?;
    ws.set_active_environment(args.environment);
    ok_reply()
}

fn register_environment(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegisterEnvironmentArgs =
        decode_wire_arguments(METHOD_UI_REGISTER_ENVIRONMENT, request)?;
    if args.name.trim().is_empty() {
        return Err(Error(format!(
            "ui.registerEnvironment: name {:?}: expected non-empty environment name",
            args.name
        )));
    }
    let list = &mut ws.shell.registered_environments;
    if let Some((_, existing)) = list.iter_mut().find(|(env, _)| *env == args.environment) {
        *existing = args.name;
    } else {
        list.push((args.environment, args.name));
    }
    ok_reply()
}

fn register_parallel_env(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegisterParallelEnvironmentArgs =
        decode_wire_arguments(METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT, request)?;
    let spec = args.environment;
    if spec.id.trim().is_empty() || spec.display_name.trim().is_empty() {
        return Err(Error(format!(
            "ui.registerParallelEnvironment: id={:?}, displayName={:?}: expected both non-empty",
            spec.id, spec.display_name
        )));
    }
    upsert_parallel_env(&mut ws.shell.stores.parallel_environments, spec);
    ok_reply()
}

fn upsert_parallel_env(envs: &mut Vec<EnvironmentSpec>, spec: EnvironmentSpec) {
    if let Some(existing) = envs.iter_mut().find(|e| e.id == spec.id) {
        *existing = spec;
    } else {
        envs.push(spec);
    }
}

fn activate_parallel_env(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateParallelEnvironmentArgs =
        decode_wire_arguments(METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT, request)?;
    let id = args.id.trim();
    if id.is_empty() {
        return exit_parallel_env(ws);
    }
    let spec = find_parallel_env(ws, id)?;
    if ws.shell.stores.active_parallel_env.is_none() {
        ws.shell.stores.saved_layout_before_env = Some(ws.shell.stores.workspace_layout.clone());
    }
    ws.shell.stores.active_parallel_env = Some(spec.id);
    if let Some(layout) = spec.layout {
        ws.shell.stores.workspace_layout = *layout;
    }
    ws.announce_environment();
    ok_reply()
}

fn find_parallel_env(ws: &WorkspaceState, id: &str) -> Result<EnvironmentSpec, Error> {
    ws.shell
        .stores.parallel_environments
        .iter()
        .find(|e| e.id == id)
        .cloned()
        .ok_or_else(|| {
            Error(format!(
                "ui.activateParallelEnvironment: id {id:?}: expected a registered parallel environment"
            ))
        })
}

fn exit_parallel_env(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    if ws.shell.stores.active_parallel_env.take().is_none() {
        return ok_reply();
    }
    if let Some(prior) = ws.shell.stores.saved_layout_before_env.take() {
        ws.shell.stores.workspace_layout = prior;
    }
    ws.announce_environment();
    ok_reply()
}

fn get_marking_menu(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetMarkingMenuArgs = decode_wire_arguments(METHOD_UI_GET_MARKING_MENU, request)?;
    encode_wire_reply(&ws.preferences().marking_menus.get(args.environment))
}

fn set_marking_menu(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetMarkingMenuArgs = decode_wire_arguments(METHOD_UI_SET_MARKING_MENU, request)?;
    let menus = Arc::make_mut(&mut ws.preferences_mut().marking_menus);
    menus.set(args.menu).map_err(Error)?;
    ok_reply()
}

fn set_object_visibility(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetObjectVisibilityArgs =
        decode_wire_arguments(METHOD_UI_SET_OBJECT_VISIBILITY, request)?;
    ws.shell.object_visibility = args.visibility;
    ok_reply()
}

fn set_workspace_layout(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetWorkspaceLayoutArgs =
        decode_wire_arguments(METHOD_UI_SET_WORKSPACE_LAYOUT, request)?;
    check_layout(ws, &args.layout)?;
    ws.shell.stores.workspace_layout = args.layout;
    ok_reply()
}

/// A layout that names an absent panel would change nothing.
fn check_layout(ws: &WorkspaceState, layout: &WorkspaceLayoutSpec) -> Result<(), Error> {
    let method = METHOD_UI_SET_WORKSPACE_LAYOUT;
    if layout.view_layout != LAYOUT_SINGLE {
        return Err(Error(format!(
            "{method}: viewLayout {:?}: expected the single view; the window does not divide into \
             more views yet",
            layout.view_layout
        )));
    }
    check_layout_sizes(method, layout)?;
    ws.wire_extensions.panels.require_shown(layout)
}

fn check_layout_sizes(method: &str, layout: &WorkspaceLayoutSpec) -> Result<(), Error> {
    let sizes = [
        layout.left_width_px,
        layout.right_width_px,
        layout.bottom_height_px,
    ];
    let ratio = layout.viewport_split_ratio;
    if sizes.iter().any(|size| *size < 0) || !(0.0..1.0).contains(&ratio) {
        return Err(Error(format!(
            "{method}: sizes {sizes:?}, viewportSplitRatio {ratio}: expected sizes of zero or more \
             and a ratio from 0 to below 1"
        )));
    }
    Ok(())
}

/// The nodes of the Model browser that have a context menu. The empty kind means all of them.
const CONTEXT_MENU_NODES: [&str; 8] = [
    "",
    "document",
    "feature",
    "sketch",
    "body",
    "workplane",
    "workaxis",
    "workpoint",
];

fn set_context_menu(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetContextMenuArgs = decode_wire_arguments(METHOD_UI_SET_CONTEXT_MENU, request)?;
    let items = args.items.unwrap_or_default();
    validate_context_menu(&args.add_in, &args.kind, &items)?;
    let menus = &mut ws.shell.stores.context_menus;
    let key = (args.add_in, args.kind);
    match items.is_empty() {
        true => drop(menus.remove(&key)),
        false => drop(menus.insert(key, items)),
    }
    ok_reply()
}

fn validate_context_menu(
    add_in: &str,
    kind: &str,
    items: &[ContextMenuItemSpec],
) -> Result<(), Error> {
    let named = |text: &str| !text.trim().is_empty();
    let complete = |item: &ContextMenuItemSpec| named(&item.label) && named(&item.command_id);
    if !named(add_in) || !items.iter().all(complete) {
        return Err(Error(format!(
            "ui.setContextMenu: addin={add_in:?}, items={items:?}: expected the add-in, and a \
             label and a commandId for each item"
        )));
    }
    if !CONTEXT_MENU_NODES.contains(&kind) {
        return Err(Error(format!(
            "ui.setContextMenu: kind={kind:?}: expected one of {CONTEXT_MENU_NODES:?}"
        )));
    }
    Ok(())
}
