// SPDX-License-Identifier: GPL-2.0-only
//! The place of the window, and the end of the sketch (#4429).

use super::*;
use crate::declarative::operation_dialogs::{OperationDialogs, OperationWindow};
use oblikovati_foundation::DocumentSketchId;

fn in_sketch() -> GuiCommandState {
    GuiCommandState {
        document: Some(12),
        active_sketch: Some(DocumentSketchId(1)),
        ..Default::default()
    }
}

#[test]
fn the_window_opens_at_a_free_place_of_a_panel_that_would_cover_it() {
    assert_eq!(place_beside(None, [1440., 900.]), POSITION);
    let away = [900., 100., 1200., 500.];
    assert_eq!(place_beside(Some(away), [1440., 900.]), POSITION);
    let panel = [308., 157., 618., 577.];
    assert_eq!(place_beside(Some(panel), [1440., 900.]), [308., 585.]);
    // A low window has no space below the panel.
    assert_eq!(
        place_beside(Some(panel), [1440., 720.]),
        [626., POSITION[1]]
    );
    let wide = [400., 157., 900., 700.];
    assert_eq!(place_beside(Some(wide), [1000., 720.]), [62., POSITION[1]]);
}

/// The window closed with the sketch, but the check box of Move stayed on (move-07).
#[test]
fn the_end_of_the_sketch_clears_the_window_and_its_check_box() {
    let dialogs = OperationDialogs::default();
    dialogs.open(OperationWindow::PreciseInput);
    dialogs.sync_before_docking(&in_sketch());
    assert!(dialogs.precise_input.is_open() && dialogs.sketch_move.precise_input_checked());
    dialogs.sync_before_docking(&GuiCommandState::default());
    assert!(!dialogs.precise_input.is_open() && !dialogs.sketch_move.precise_input_checked());
}
