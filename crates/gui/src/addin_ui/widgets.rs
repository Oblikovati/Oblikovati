// SPDX-License-Identifier: GPL-2.0-only
//! Widget classification, overlay color role resolution, and panel patch helpers for v0.168.0 (#4261).

use oblikovati_api::{
    types::{
        DOCK_BOTTOM, DOCK_FLOATING, DOCK_LEFT, DOCK_RIGHT, DOCK_VIEWPORT_SPLIT, DockingState,
        OVERLAY_ROLE_DOMAIN, OVERLAY_ROLE_LOAD, OVERLAY_ROLE_STOCK, OVERLAY_ROLE_SUPPORT,
        OVERLAY_ROLE_TOOLPATH_FEED, OVERLAY_ROLE_TOOLPATH_LEAD, OVERLAY_ROLE_TOOLPATH_RAPID,
        OVERLAY_ROLE_TOOLPATH_RETRACT, OverlayColorRole, PANEL_ACCORDION, PANEL_CALLOUT,
        PANEL_CANVAS2_D, PANEL_LOG_VIEW, PANEL_PLOT, PANEL_PROGRESS_BAR, PANEL_READOUT,
        PANEL_SEGMENTED, PanelControlKind, THEME_LIGHT, ThemeKind,
    },
    wire::{DockableWindowSpec, LogLineSpec, PanelControlSpec},
};

/// Return whether `kind` is one of the v0.168.0 analytical/structural panel widgets.
/// Example: `assert!(is_v0_168_panel_widget(PANEL_PLOT));`.
pub fn is_v0_168_panel_widget(kind: PanelControlKind) -> bool {
    matches!(
        kind,
        PANEL_ACCORDION
            | PANEL_SEGMENTED
            | PANEL_CALLOUT
            | PANEL_READOUT
            | PANEL_PLOT
            | PANEL_CANVAS2_D
            | PANEL_LOG_VIEW
            | PANEL_PROGRESS_BAR
    )
}

/// Return whether `state` is a valid dock slot (including `DockViewportSplit`).
/// Example: `assert!(is_valid_docking_state(DOCK_VIEWPORT_SPLIT));`.
pub fn is_valid_docking_state(state: DockingState) -> bool {
    matches!(
        state,
        DOCK_FLOATING | DOCK_LEFT | DOCK_RIGHT | DOCK_BOTTOM | DOCK_VIEWPORT_SPLIT
    )
}

/// Resolve the calibrated Dark or Light RGBA color for a semantic 3D `OverlayColorRole`.
/// Example: `let rgba = overlay_role_rgba(&OVERLAY_ROLE_SUPPORT, THEME_DARK)?;`.
pub fn overlay_role_rgba(role: &OverlayColorRole, theme_kind: ThemeKind) -> Option<[f32; 4]> {
    let light = theme_kind == THEME_LIGHT;
    let rgb = if *role == OVERLAY_ROLE_SUPPORT {
        if light {
            [0x0d, 0x94, 0x88]
        } else {
            [0x14, 0xb8, 0xa6]
        }
    } else if *role == OVERLAY_ROLE_LOAD {
        if light {
            [0xe1, 0x1d, 0x48]
        } else {
            [0xf4, 0x3f, 0x5e]
        }
    } else if *role == OVERLAY_ROLE_DOMAIN || *role == OVERLAY_ROLE_TOOLPATH_RETRACT {
        if light {
            [0xd9, 0x77, 0x06]
        } else {
            [0xf5, 0x9e, 0x0b]
        }
    } else if *role == OVERLAY_ROLE_TOOLPATH_FEED {
        if light {
            [0x16, 0xa3, 0x4a]
        } else {
            [0x22, 0xc5, 0x5e]
        }
    } else if *role == OVERLAY_ROLE_TOOLPATH_LEAD {
        if light {
            [0x02, 0x84, 0xc7]
        } else {
            [0x38, 0xbd, 0xf8]
        }
    } else if *role == OVERLAY_ROLE_TOOLPATH_RAPID {
        if light {
            [0x63, 0x6b, 0x7e]
        } else {
            [0x7c, 0x84, 0x96]
        }
    } else if *role == OVERLAY_ROLE_STOCK {
        if light {
            [0xc8, 0xd0, 0xdc]
        } else {
            [0xb4, 0xbc, 0xc8]
        }
    } else {
        return None;
    };
    Some([
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
        1.0,
    ])
}

/// Apply incremental `PanelControlSpec` patches by control `id` inside `window`.
pub(super) fn patch_window_controls(window: &mut DockableWindowSpec, patches: &[PanelControlSpec]) {
    let Some(controls) = window.controls.as_mut() else {
        return;
    };
    for patch in patches {
        patch_control_recursive(controls, patch);
    }
}

/// Append log lines (with optional clear and `max_log_lines` cap) to a `PanelLogView` control.
pub(super) fn append_window_log(
    window: &mut DockableWindowSpec,
    control_id: &str,
    lines: &[LogLineSpec],
    clear: bool,
) -> bool {
    let Some(controls) = window.controls.as_mut() else {
        return false;
    };
    append_log_recursive(controls, control_id, lines, clear)
}

fn patch_control_recursive(controls: &mut [PanelControlSpec], patch: &PanelControlSpec) -> bool {
    for target in controls.iter_mut() {
        if target.id == patch.id {
            if patch.kind != PanelControlKind(0) {
                target.kind = patch.kind;
            }
            if !patch.title.is_empty() {
                target.title = patch.title.clone();
            }
            if !patch.text.is_empty() {
                target.text = patch.text.clone();
            }
            if !patch.value.is_empty() {
                target.value = patch.value.clone();
            }
            if !patch.unit.is_empty() {
                target.unit = patch.unit.clone();
            }
            if !patch.validation_text.is_empty() {
                target.validation_text = patch.validation_text.clone();
            }
            if patch.enabled.is_some() {
                target.enabled = patch.enabled.clone();
            }
            if patch.visible.is_some() {
                target.visible = patch.visible.clone();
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
            return true;
        }
        if let Some(children) = target.children.as_mut()
            && patch_control_recursive(children, patch)
        {
            return true;
        }
    }
    false
}

fn append_log_recursive(
    controls: &mut [PanelControlSpec],
    control_id: &str,
    lines: &[LogLineSpec],
    clear: bool,
) -> bool {
    for target in controls.iter_mut() {
        if target.id == control_id {
            let buf = target.log_lines.get_or_insert_with(Vec::new);
            if clear {
                buf.clear();
            }
            buf.extend_from_slice(lines);
            if target.max_log_lines > 0 {
                let cap = usize::try_from(target.max_log_lines).unwrap_or(usize::MAX);
                if buf.len() > cap {
                    let drop_count = buf.len() - cap;
                    buf.drain(0..drop_count);
                }
            }
            return true;
        }
        if let Some(children) = target.children.as_mut()
            && append_log_recursive(children, control_id, lines, clear)
        {
            return true;
        }
    }
    false
}
