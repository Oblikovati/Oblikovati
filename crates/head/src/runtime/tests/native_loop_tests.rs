// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for native loop accessibility request classification.

use super::super::native_loop::{AccessibilityAction, classify_accessibility_request};
use crate::accessibility::{actions::FrameRequest, frame::FrameControl};
use oblikovati_gui::GuiClosePromptChoice;
use oblikovati_viewport::ViewportWindowAction;

#[test]
fn accessibility_requests_classify_to_window_exit_and_focus_actions() {
    use AccessibilityAction as A;
    use FrameControl as C;
    use FrameRequest as R;
    use GuiClosePromptChoice::Cancel;
    use ViewportWindowAction as W;
    let cases = [
        (R::Click(C::Minimize), A::Window(W::Minimize)),
        (R::Click(C::Maximize), A::Window(W::ToggleMaximize)),
        (R::Click(C::Close), A::Exit),
        (R::Click(C::Answer(Cancel)), A::Answer(Cancel)),
        (R::Focus(C::Maximize), A::Focus),
    ];
    for (request, expected) in cases {
        assert_eq!(classify_accessibility_request(request), expected);
    }
}
