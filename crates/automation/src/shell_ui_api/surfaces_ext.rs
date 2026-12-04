// SPDX-License-Identifier: GPL-2.0-only
//! v0.168.0 extensions for dockable-window patching/logging, task-panel updates,
//! and declarative centered modal dialogs (#4261).

use oblikovati_api::{
    Error,
    types::{
        MODAL_NAV_SIDEBAR, MODAL_NAV_SINGLE, MODAL_NAV_TABS, MODAL_NAV_WIZARD, ModalNavigationKind,
        PanelControlKind,
    },
    wire::{
        AppendDockableWindowLogArgs, DockableWindowSpec, LogLineSpec, ModalDialogSpec,
        PanelControlSpec, PatchDockableWindowControlsArgs, TaskPanelSpec,
    },
};

/// Clamp task panel width to the host contract `[264, 360]` when specified.
pub(super) fn normalize_task_panel(panel: &mut TaskPanelSpec) {
    if panel.width_px != 0 {
        panel.width_px = panel.width_px.clamp(264, 360);
    }
}

/// Merge updated `PanelControlSpec` entries into a dockable window's control tree by `id`.
pub(super) fn patch_dockable_controls(
    windows: &mut [DockableWindowSpec],
    args: PatchDockableWindowControlsArgs,
) -> Result<(), Error> {
    let window = windows
        .iter_mut()
        .find(|item| item.id == args.window_id)
        .ok_or_else(|| {
            Error(format!(
                "dockableWindows.patchControls: unknown dockable window {:?}",
                args.window_id
            ))
        })?;
    let patches = args.controls.unwrap_or_default();
    if let Some(controls) = window.controls.as_mut() {
        for patch in patches {
            merge_control_patch(controls, &patch);
        }
    }
    Ok(())
}

/// Append (and optionally clear) structured log lines on a `PanelLogView` control.
pub(super) fn append_dockable_log(
    windows: &mut [DockableWindowSpec],
    args: AppendDockableWindowLogArgs,
) -> Result<(), Error> {
    let window = windows
        .iter_mut()
        .find(|item| item.id == args.window_id)
        .ok_or_else(|| {
            Error(format!(
                "dockableWindows.appendLog: unknown dockable window {:?}",
                args.window_id
            ))
        })?;
    let controls = window.controls.as_mut().ok_or_else(|| {
        Error(format!(
            "dockableWindows.appendLog: window {:?} has no controls",
            args.window_id
        ))
    })?;
    let lines = args.lines.unwrap_or_default();
    if !append_log_recursive(controls, &args.control_id, &lines, args.clear) {
        return Err(Error(format!(
            "dockableWindows.appendLog: control {:?} not found in window {:?}",
            args.control_id, args.window_id
        )));
    }
    Ok(())
}

/// Validate and normalize a declarative `ModalDialogSpec` before storing it.
pub(super) fn validate_modal_spec(
    method: &str,
    dialog: &mut ModalDialogSpec,
    require_title: bool,
) -> Result<(), Error> {
    if dialog.id.trim().is_empty() || (require_title && dialog.title.trim().is_empty()) {
        return Err(Error(format!("{method}: id and title are required")));
    }
    if !is_valid_modal_nav(&dialog.navigation) {
        return Err(Error(format!(
            "{method}: unknown modal navigation {:?}",
            dialog.navigation.0
        )));
    }
    if dialog.active_page_id.is_empty()
        && let Some(first) = dialog.pages.as_ref().and_then(|pages| pages.first())
    {
        dialog.active_page_id = first.id.clone();
    }
    Ok(())
}

fn is_valid_modal_nav(nav: &ModalNavigationKind) -> bool {
    *nav == MODAL_NAV_SINGLE
        || *nav == MODAL_NAV_SIDEBAR
        || *nav == MODAL_NAV_TABS
        || *nav == MODAL_NAV_WIZARD
}

fn merge_control_patch(controls: &mut [PanelControlSpec], patch: &PanelControlSpec) -> bool {
    for control in controls.iter_mut() {
        if control.id == patch.id {
            apply_control_patch(control, patch);
            return true;
        }
        if let Some(children) = control.children.as_mut()
            && merge_control_patch(children, patch)
        {
            return true;
        }
    }
    false
}

fn apply_control_patch(target: &mut PanelControlSpec, patch: &PanelControlSpec) {
    if patch.kind != PanelControlKind(0) {
        target.kind = patch.kind;
    }
    if !patch.text.is_empty() {
        target.text = patch.text.clone();
    }
    if !patch.title.is_empty() {
        target.title = patch.title.clone();
    }
    if !patch.value.is_empty() {
        target.value = patch.value.clone();
    }
    if !patch.unit.is_empty() {
        target.unit = patch.unit.clone();
    }
    if !patch.tooltip.is_empty() {
        target.tooltip = patch.tooltip.clone();
    }
    if !patch.placeholder.is_empty() {
        target.placeholder = patch.placeholder.clone();
    }
    if patch.enabled.is_some() {
        target.enabled = patch.enabled.clone();
    }
    if patch.visible.is_some() {
        target.visible = patch.visible.clone();
    }
    if patch.collapsed {
        target.collapsed = true;
    }
    if patch.callout_severity.0 != 0 {
        target.callout_severity = patch.callout_severity;
    }
    if !patch.validation_text.is_empty() {
        target.validation_text = patch.validation_text.clone();
    }
    if patch.progress != 0.0 {
        target.progress = patch.progress;
    }
    if patch.plot.is_some() {
        target.plot = patch.plot.clone();
    }
    if patch.canvas.is_some() {
        target.canvas = patch.canvas.clone();
    }
    if patch.log_lines.is_some() {
        target.log_lines = patch.log_lines.clone();
    }
    if patch.max_log_lines > 0 {
        target.max_log_lines = patch.max_log_lines;
    }
    if patch.options.is_some() {
        target.options = patch.options.clone();
    }
    if patch.rows.is_some() {
        target.rows = patch.rows.clone();
    }
    if patch.nodes.is_some() {
        target.nodes = patch.nodes.clone();
    }
    if patch.table_columns.is_some() {
        target.table_columns = patch.table_columns.clone();
    }
    if patch.table_rows.is_some() {
        target.table_rows = patch.table_rows.clone();
    }
    if !patch.command_id.is_empty() {
        target.command_id = patch.command_id.clone();
    }
    if patch.children.is_some() {
        target.children = patch.children.clone();
    }
}

fn append_log_recursive(
    controls: &mut [PanelControlSpec],
    control_id: &str,
    lines: &[LogLineSpec],
    clear: bool,
) -> bool {
    for control in controls.iter_mut() {
        if control.id == control_id {
            let buf = control.log_lines.get_or_insert_with(Vec::new);
            if clear {
                buf.clear();
            }
            buf.extend_from_slice(lines);
            if control.max_log_lines > 0 {
                let cap = usize::try_from(control.max_log_lines).unwrap_or(usize::MAX);
                if buf.len() > cap {
                    let drop_count = buf.len() - cap;
                    buf.drain(0..drop_count);
                }
            }
            return true;
        }
        if let Some(children) = control.children.as_mut()
            && append_log_recursive(children, control_id, lines, clear)
        {
            return true;
        }
    }
    false
}
