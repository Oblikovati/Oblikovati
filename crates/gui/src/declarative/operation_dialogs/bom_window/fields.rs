// SPDX-License-Identifier: GPL-2.0-only
//! A caption with its control, for the dialogs of the Bill of Materials.

use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const FIELD: f32 = 130.;

/// A caption and its closed list; true when the user chose a different row.
pub(super) fn pick(ui: &Ui, caption: &str, chosen: &mut usize, rows: &[impl AsRef<str>]) -> bool {
    ui.align_text_to_frame_padding();
    ui.plain_text(caption);
    ui.same_line_with_pos(FIELD);
    ui.set_next_item_width(-1.);
    let shown = rows.get(*chosen).map_or("", AsRef::as_ref);
    let list = ui.drop_list(format!("##bom-{caption}"), shown);
    list.name(caption).choose(chosen, rows)
}

/// A radio button that can be off.
pub(super) fn radio(ui: &Ui, label: &str, active: bool, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    ui.radio_row(label, active)
}

pub(super) fn check(ui: &Ui, label: &str, value: &mut bool, enabled: bool) {
    let _disabled = ui.begin_disabled(!enabled);
    ui.check_row(label, value);
}
