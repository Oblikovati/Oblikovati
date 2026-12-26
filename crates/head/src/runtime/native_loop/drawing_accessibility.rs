// SPDX-License-Identifier: GPL-2.0-only
//! Tells the tab, the menu, and the sheet of a drawing window to a screen reader (#4421).

use oblikovati_gui::GuiAccessibleWidget;
use oblikovati_viewport::Viewport;

/// The adapter of one drawing window. The adapters of Windows and macOS need the window before it
/// opens, thus a drawing window tells its controls only on Linux.
pub(super) struct DrawingAccessibility {
    #[cfg(target_os = "linux")]
    adapter: crate::accessibility::unix::UnixFrameAccessibility,
}

impl DrawingAccessibility {
    pub(super) fn new() -> Self {
        Self {
            // The controls of a drawing have no action for a screen reader, thus nothing must wake.
            #[cfg(target_os = "linux")]
            adapter: crate::accessibility::unix::UnixFrameAccessibility::new(|| {}),
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn update(
        &mut self,
        (view, title): (&Viewport, &str),
        widgets: &[GuiAccessibleWidget],
        active: bool,
    ) -> Result<(), String> {
        let [left, top, width, height] = view.window_screen_bounds()?.map(f64::from);
        let place = accesskit::Rect::new(left, top, left + width, top + height);
        let semantics = window_semantics(title, widgets);
        self.adapter.update(semantics, place, active);
        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn update(
        &mut self,
        _window: (&Viewport, &str),
        _widgets: &[GuiAccessibleWidget],
        _active: bool,
    ) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
pub(in crate::runtime) fn window_semantics(
    title: &str,
    widgets: &[GuiAccessibleWidget],
) -> crate::accessibility::frame::FrameSemantics {
    crate::accessibility::frame::FrameSemantics {
        title: title.to_owned(),
        maximized: false,
        enabled: true,
        bounds: None,
        focused: None,
        prompt: None,
        ui_nodes: crate::runtime::accessibility_ui::collect_gui_widgets_ui_nodes(widgets),
    }
}
