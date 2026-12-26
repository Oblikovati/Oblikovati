// SPDX-License-Identifier: GPL-2.0-only
//! Tells the tab, the menu, and the sheet of a drawing window to a screen reader (#4421).

use crate::{accessibility::frame::FrameSemantics, runtime::accessibility_ui};
use oblikovati_gui::GuiAccessibleWidget;

/// The desktop draws the title bar of a drawing window, thus the tree has no buttons for it.
pub(in crate::runtime) fn window_semantics(
    title: &str,
    widgets: &[GuiAccessibleWidget],
) -> FrameSemantics {
    FrameSemantics {
        title: title.to_owned(),
        maximized: false,
        enabled: true,
        bounds: None,
        focused: None,
        prompt: None,
        ui_nodes: accessibility_ui::collect_gui_widgets_ui_nodes(widgets),
    }
}
