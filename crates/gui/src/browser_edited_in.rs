// SPDX-License-Identifier: GPL-2.0-only
//! The assembly around a component that is edited in place, in the Model Browser (#4433).

use crate::{
    GuiEditedLevel, accessibility::record_tree_item, accessible_controls::AccessibleControls,
};
use imgui::{StyleColor, Ui};

/// Draw `component` as an open row between the other components of each assembly.
pub(super) fn inside_assemblies(ui: &Ui, levels: &[GuiEditedLevel], component: impl FnOnce()) {
    let Some((level, below)) = levels.split_first() else {
        return component();
    };
    ui.plain_text(&level.assembly);
    record_tree_item(ui, &level.assembly, true);
    ui.indent();
    let edited = level.edited.min(level.components.len());
    let (before, rest) = level.components.split_at(edited);
    waiting_rows(ui, before);
    if let Some((name, after)) = rest.split_first() {
        ui.plain_text(name);
        record_tree_item(ui, name, true);
        ui.indent();
        inside_assemblies(ui, below, component);
        ui.unindent();
        waiting_rows(ui, after);
    }
    ui.unindent();
}

/// The other components cannot change during the edit, thus they have a faded color.
fn waiting_rows(ui: &Ui, names: &[String]) {
    let _faded = ui.push_style_color(StyleColor::Text, ui.style_color(StyleColor::TextDisabled));
    for name in names {
        ui.plain_text(name);
        record_tree_item(ui, name, false);
    }
}
