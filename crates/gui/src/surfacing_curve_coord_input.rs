// SPDX-License-Identifier: GPL-2.0-only
//! Typed `X, Y, Z` (`ABS`/`REL`) coordinate entry and `Undo Last Point` controls for
//! `CvCurve` and `EditPointCurve` in the dockable `SurfacingPropertiesPanel` (UI-COMPARE §§1, 4).

use crate::{GuiAdvancedSurfacingAction, GuiCommandState, GuiShellAction, GuiSurfacingToolKind};
use imgui::Ui;

/// Persistent draft coordinates and `ABS`/`REL` toggle for point-placement curve tools.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct CurveCoordinateEntryState {
    pub xyz: [f64; 3],
    pub relative: bool,
}

impl CurveCoordinateEntryState {
    pub(super) fn reset(&mut self) {
        self.xyz = [0.0; 3];
        self.relative = false;
    }
}

/// Returns `true` when `kind` supports typed `X, Y, Z` coordinate entry in Properties.
pub(super) fn supports_typed_curve_coords(kind: GuiSurfacingToolKind) -> bool {
    matches!(
        kind,
        GuiSurfacingToolKind::CvCurve | GuiSurfacingToolKind::EditPointCurve
    )
}

/// Draw `X`, `Y`, `Z` inputs, `ABS`/`REL` mode toggle, `+ Add Point`, and `Undo Last Point`.
pub(super) fn draw_curve_coordinate_entry(
    ui: &Ui,
    state: &GuiCommandState,
    entry: &mut CurveCoordinateEntryState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(kind) = state.advanced_surfacing.active_surfacing_tool else {
        return;
    };
    if !supports_typed_curve_coords(kind) {
        return;
    }
    ui.separator();
    ui.text_disabled("Typed Point Entry (cm):");
    let mode_label = if entry.relative { "REL" } else { "ABS" };
    if ui.small_button(format!("Mode: {mode_label}##surfacing-coord-mode")) {
        entry.relative = !entry.relative;
    }
    ui.same_line();
    ui.text_disabled(if entry.relative {
        "(offset from last point)"
    } else {
        "(world coordinates)"
    });

    let _w = ui.push_item_width(82.0);
    ui.input_scalar("X##surfacing-coord-x", &mut entry.xyz[0])
        .display_format("%.4f")
        .build();
    ui.same_line();
    ui.input_scalar("Y##surfacing-coord-y", &mut entry.xyz[1])
        .display_format("%.4f")
        .build();
    ui.same_line();
    ui.input_scalar("Z##surfacing-coord-z", &mut entry.xyz[2])
        .display_format("%.4f")
        .build();
    drop(_w);

    let can_add = entry.xyz.iter().all(|v| v.is_finite());
    let _add_disabled = ui.begin_disabled(!can_add);
    if ui.small_button("+ Add Point##surfacing-coord-add") && can_add {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::AddCurvePointCoordinate {
                x: entry.xyz[0],
                y: entry.xyz[1],
                z: entry.xyz[2],
                relative: entry.relative,
            },
        ));
    }
    drop(_add_disabled);

    ui.same_line();
    let has_points = !state
        .advanced_surfacing
        .active_tool_picked_labels
        .is_empty();
    let _undo_disabled = ui.begin_disabled(!has_points);
    if ui.small_button("Undo Last Point##surfacing-coord-undo") && has_points {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::UndoLastCurvePoint,
        ));
    }
    drop(_undo_disabled);

    if let Some(snap_label) = state.advanced_surfacing.last_snap_label.as_deref() {
        ui.text_colored([0.24, 0.92, 0.56, 1.0], format!("Snap: {snap_label}"));
    }
}
