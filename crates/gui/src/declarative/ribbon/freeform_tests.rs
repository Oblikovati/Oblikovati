// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Freeform ribbon panels (#4432).

use super::*;
use crate::GuiCommandState;
use crate::ribbon_command_layout::RibbonAppearance;

#[test]
fn freeform_cell_uses_three_row_compact_grid_in_normal_appearance() {
    assert_eq!(
        freeform_cell(RibbonAppearance::Normal, 0),
        ([0., 0.], [86., 20.])
    );
    assert_eq!(
        freeform_cell(RibbonAppearance::Normal, 2),
        ([0., 44.], [86., 20.])
    );
    assert_eq!(
        freeform_cell(RibbonAppearance::Normal, 3),
        ([90., 0.], [86., 20.])
    );
    assert_eq!(
        freeform_cell(RibbonAppearance::Compact, 2),
        RibbonAppearance::Compact.cell(2)
    );
}

#[test]
fn freeform_toggles_reflect_command_state_display_flags() {
    let mut state = GuiCommandState::default();
    state.freeform_display.select_through = true;
    state.freeform_display.smooth = false;
    state.freeform_display.translucent = true;
    let toggles = freeform_toggles(&state);
    assert_eq!(
        toggles,
        [
            ("Select Through", "Freeform.SelectThrough", true),
            ("Toggle Smooth", "Freeform.ToggleSmooth", false),
            ("Toggle Translucent", "Freeform.ToggleTranslucent", true),
        ]
    );
}
