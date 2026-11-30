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
            &mut self.modifiers_held,
            self.popup_was_open,
            self.ribbon.tips.active(),
            self.ribbon.display.retain_appearance_on_escape
                && request.commands.authoring == crate::GuiAuthoringContext::Sketch,
            &mut self.widget_keys,
        )
    }
}
pub(super) fn sketch_activation(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    popup_was_open: &mut bool,
) -> (bool, bool) {
    let now_open = crate::widget_abi::any_popup_open(ui);
    let popup = std::mem::replace(popup_was_open, now_open) || now_open;
    let activation = (request.commands.sketch_at_ready
        || request
            .commands
            .freeform_crease
            .as_ref()
            .is_some_and(|c| c.mode.is_some())
        || request
            .commands
            .spatial_line
            .as_ref()
            .is_some_and(|l| l.curve_on_face.active))
        && !request.commands.transaction_open
        && !popup
        && !ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
    (popup, activation)
}

pub(super) fn has_arrow_press(request: &GuiFrameRequest) -> bool {
    request.events.iter().any(|event| {
        matches!(
            event,
            GuiInputEvent::Key {
                key: crate::GuiKey::LeftArrow
                    | crate::GuiKey::RightArrow
                    | crate::GuiKey::UpArrow
                    | crate::GuiKey::DownArrow,
                pressed: true
            }
        )
    })
}

/// Select a frame-control focus request; example: `frame_focus(Some(GuiAccessibleFocus::Frame(1)))`.
pub(super) fn frame_focus(focus: Option<crate::GuiAccessibleFocus>) -> Option<usize> {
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
        flags: [bool; 3],
    ) {
        let [tool_kb, popup, pending_nav] = flags;
        let browser_arrow = self.workspace.browser_consumed_arrow();
        capture.keyboard =
            (capture.keyboard & !tool_kb & (capture.text || self.context.io().nav_visible))
                || popup
                || self.ribbon.tips.consumed
                || browser_arrow
                || self.ribbon.customization.navigation_consumed;
        if has_arrow_press(request) {
            capture.keyboard |=
                (pending_nav && !tool_kb) || self.workspace.feature_keyboard_focus();
            if self.ribbon.tips.active() && !capture.text && !popup && !browser_arrow {
                capture.keyboard = false;
            }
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
