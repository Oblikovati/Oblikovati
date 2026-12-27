// SPDX-License-Identifier: GPL-2.0-only
//! Extrude starts from a part and from an open sketch.

use crate::{GuiAuthoringContext, GuiCommandState};

pub(super) fn open(state: &GuiCommandState) -> bool {
    let available_context = state.authoring == GuiAuthoringContext::Part
        || (state.authoring == GuiAuthoringContext::Sketch && state.active_sketch.is_some());
    available_context
        && state.extrude_available
        && !state.transaction_open
        && state.document.is_some()
        && state.browser.is_some()
}
