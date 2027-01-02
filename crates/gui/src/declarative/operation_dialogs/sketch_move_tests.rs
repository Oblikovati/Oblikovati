// SPDX-License-Identifier: GPL-2.0-only
//! Coverage for Sketch Move Precise Input availability and checkbox state sync.

use super::*;

#[test]
fn precise_input_is_available_during_sketch_move_and_checkbox_syncs_window() {
    let move_state = GuiCommandState {
        active_sketch: Some(DocumentSketchId(1)),
        sketch_at_ready: true,
        sketch_move: Some(GuiSketchMoveStatus {
            stage: GuiSketchMoveStage::Geometry,
            selection_count: 1,
            optimize_single: true,
            copy: false,
            dim_policy: GuiSketchMoveDimPolicy::Prompt,
            geom_policy: GuiSketchMoveGeomPolicy::Prompt,
        }),
        ..Default::default()
    };
    assert!(GuiShellAction::OpenPreciseInput.enabled(&move_state));

    let dialogs = OperationDialogs::default();
    dialogs.open(OperationWindow::PreciseInput);
    dialogs.sync_before_docking(&move_state);
    assert!(dialogs.precise_input.is_open());
    assert!(dialogs.sketch_move.precise_input_checked());

    dialogs.precise_input.close();
    dialogs.sync_before_docking(&move_state);
    assert!(!dialogs.precise_input.is_open());
    assert!(dialogs.sketch_move.precise_input_checked());
}
