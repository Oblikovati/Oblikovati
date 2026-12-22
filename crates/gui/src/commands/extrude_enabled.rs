// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::DocumentSketchId;

pub(super) fn open(state: &GuiCommandState) -> bool {
    let available_context = state.authoring == GuiAuthoringContext::Part
        || (state.authoring == GuiAuthoringContext::Sketch && state.active_sketch.is_some());
    available_context
        && state.extrude_available
        && !state.transaction_open
        && state.document.is_some()
        && state.browser.is_some()
}

pub(super) fn numeric(
    state: &GuiCommandState,
    document: u64,
    sketch: DocumentSketchId,
    profile: i64,
    distance: &str,
) -> bool {
    state.extrude_available
        && state.document == Some(document)
        && state.authoring == GuiAuthoringContext::Part
        && !state.transaction_open
        && profile >= 0
        && state
            .browser
            .as_ref()
            .is_some_and(|browser| browser.sketches.iter().any(|row| row.id == sketch))
        && !distance.trim().is_empty()
        && !distance.contains('\0')
}

pub(super) fn open_edit(
    state: &GuiCommandState,
    feature: oblikovati_foundation::DatumFeatureId,
) -> bool {
    state.extrude_available
        && state.document.is_some()
        && state.authoring == GuiAuthoringContext::Part
        && !state.transaction_open
        && state
            .browser
            .as_ref()
            .is_some_and(|browser| browser.extrusion_edits.contains_key(&feature))
}
