// SPDX-License-Identifier: GPL-2.0-only
//! The Auto-Resize setting of an origin plane or an origin axis (#4432).
use super::{BrowserView, origin_plane_at_row};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// Auto-sized datums follow the visible scene; fixed datums keep the standard display extent.
pub(super) fn auto_resize_row(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    row: usize,
    actions: &mut Vec<GuiShellAction>,
) {
    let document = state.document.unwrap_or(0);
    let shown = is_auto_sized(state, view, row);
    let menu_row = ui.menu_row_config("Auto-Resize").selected(shown);
    if !menu_row.build() {
        return;
    }
    let Some((item, _)) = saved_size(state, row) else {
        return view.toggle_origin_auto_resize(document, row);
    };
    let automatic = !shown;
    let choice = crate::GuiBrowserChoice::OriginAutoResize { item, automatic };
    actions.push(GuiShellAction::BrowserChoice { document, choice });
}

/// The plane of the row with its setting in the document; `None` when only the window has it.
fn saved_size(
    state: &GuiCommandState,
    row: usize,
) -> Option<(oblikovati_command_core::OriginItem, bool)> {
    origin_plane_at_row(row)?;
    let fixed = state.browser.as_ref()?.fixed_origin_planes.as_ref()?;
    let item = *oblikovati_command_core::OriginItem::ALL.get(row)?;
    Some((item, !fixed.contains(&item)))
}

pub(super) fn is_auto_sized(state: &GuiCommandState, view: &BrowserView, row: usize) -> bool {
    let of_window = || view.origin_auto_resize(state.document.unwrap_or(0), row);
    saved_size(state, row).map_or_else(of_window, |(_, automatic)| automatic)
}
