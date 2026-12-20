// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for native loop accessibility request classification.

use super::super::native_loop::{AccessibilityAction, classify_accessibility_request};
use crate::accessibility::{actions::FrameRequest, frame::FrameControl};
use oblikovati_gui::GuiClosePromptChoice;
use oblikovati_viewport::ViewportWindowAction;

#[test]
fn accessibility_requests_classify_to_window_exit_and_focus_actions() {
    assert_eq!(
        classify_accessibility_request(FrameRequest::Click(FrameControl::Minimize)),
        AccessibilityAction::Window(ViewportWindowAction::Minimize)
    );
    assert_eq!(
        classify_accessibility_request(FrameRequest::Click(FrameControl::Maximize)),
        AccessibilityAction::Window(ViewportWindowAction::ToggleMaximize)
    );
    assert_eq!(
        classify_accessibility_request(FrameRequest::Click(FrameControl::Close)),
        AccessibilityAction::Exit
    );
    assert_eq!(
        classify_accessibility_request(FrameRequest::Click(FrameControl::Answer(
            GuiClosePromptChoice::Cancel
        ))),
        AccessibilityAction::Answer(GuiClosePromptChoice::Cancel)
    );
    assert_eq!(
        classify_accessibility_request(FrameRequest::Focus(FrameControl::Maximize)),
        AccessibilityAction::Focus
    );
}
