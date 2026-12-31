// SPDX-License-Identifier: GPL-2.0-only
//! Inspect frame navigation input without changing keyboard capture.
use super::*;

impl GuiFrameEngine {
    pub(super) fn prepare_control_inputs(
        &mut self,
        request: &GuiFrameRequest,
    ) -> crate::frame_keys::FrameKeys {
        prepare_frame_inputs(
            &mut self.context,
            request,
            &mut self.frame_state.modifiers_held,
            self.ribbon.display.retain_appearance_on_escape()
                && request.commands.authoring == crate::GuiAuthoringContext::Sketch,
        )
    }
}
pub(crate) fn sketch_activation(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    popup_was_open: &mut bool,
) -> (bool, bool) {
    let now_open = crate::widget_abi::any_popup_open(ui);
    let popup = std::mem::replace(popup_was_open, now_open) || now_open;
    let activation = request.commands.sketch_at_ready
        && !request.commands.transaction_open
        && !popup
        && !ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
    (popup, activation)
}

fn has_press(request: &GuiFrameRequest, keys: &[crate::GuiKey]) -> bool {
    request.events.iter().any(
        |event| matches!(event, GuiInputEvent::Key { key, pressed: true } if keys.contains(key)),
    )
}

pub(super) fn has_arrow_press(request: &GuiFrameRequest) -> bool {
    use crate::GuiKey::{DownArrow, LeftArrow, RightArrow, UpArrow};
    has_press(request, &[LeftArrow, RightArrow, UpArrow, DownArrow])
}

/// Escape in an open menu closes one level, and the row below the pointer must not open it again.
pub(crate) fn close_menu_level(ui: &imgui::Ui, request: &GuiFrameRequest, popup_was_open: bool) {
    if popup_was_open && has_press(request, &[crate::GuiKey::Escape]) {
        crate::widget_abi::rest_pointer_hover(ui);
    }
}

/// Select a frame-control focus request; example: `frame_focus(Some(GuiAccessibleFocus::Frame(1)))`.
pub(crate) fn frame_focus(focus: Option<crate::GuiAccessibleFocus>) -> Option<usize> {
    match focus {
        Some(crate::GuiAccessibleFocus::Frame(index)) => Some(index),
        _ => None,
    }
}

impl super::GuiFrameEngine {
    pub(super) fn update_keyboard_capture(
        &self,
        capture: &mut crate::GuiInputCapture,
        request: &crate::GuiFrameRequest,
        [popup, pending_nav]: [bool; 2],
    ) {
        let browser_arrow = self.workspace.browser_consumed_arrow();
        capture.arrows = self.workspace.browser_has_arrows();
        capture.navigation = self.workspace.view_clicks_taken;
        capture.keyboard = (capture.keyboard & (capture.text || self.context.io().nav_visible))
            || popup
            || self.ribbon.tips.consumed
            || browser_arrow
            || self.ribbon.customization.navigation_consumed;
        if has_arrow_press(request) {
            self.apply_arrow_capture(capture, pending_nav, popup, browser_arrow);
        }
    }

    fn apply_arrow_capture(
        &self,
        capture: &mut crate::GuiInputCapture,
        pending_nav: bool,
        popup: bool,
        browser_arrow: bool,
    ) {
        capture.keyboard |= pending_nav || self.workspace.feature_keyboard_focus();
        if self.ribbon.tips.active() && !capture.text && !popup && !browser_arrow {
            capture.keyboard = false;
        }
    }
}

#[cfg(test)]
mod focus_tests {
    #[test]
    fn selects_only_frame_controls() {
        assert_eq!(
            super::frame_focus(Some(crate::GuiAccessibleFocus::Frame(2))),
            Some(2)
        );
        assert_eq!(
            super::frame_focus(Some(crate::GuiAccessibleFocus::ClosePrompt(
                crate::GuiClosePromptChoice::Cancel
            ))),
            None
        );
        assert_eq!(super::frame_focus(None), None);
    }
}
