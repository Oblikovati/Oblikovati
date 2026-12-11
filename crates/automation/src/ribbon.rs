// SPDX-License-Identifier: GPL-2.0-only
//! Delegation shim to `WorkspaceWireExtensions` ribbon catalog (#4308).

use oblikovati_api::{
    types::{DocumentType, RibbonKey},
    wire::{ListRibbonResult, RibbonTabInfo},
};
use oblikovati_workspace::WorkspaceWireExtensions;

pub(crate) fn list(key: RibbonKey) -> ListRibbonResult {
    WorkspaceWireExtensions::list_ribbon(key)
}

pub(crate) fn key_for_document(document: Option<DocumentType>) -> RibbonKey {
    WorkspaceWireExtensions::ribbon_key_for_document(document)
}

/// Return the Part-document `Surface` ribbon tab for parity tests and add-ins (#4248).
pub fn advanced_surfaces_tab() -> RibbonTabInfo {
    WorkspaceWireExtensions::ribbon_advanced_surfaces_tab()
}

/// Return the contextual tab shown only while a 2D sketch is edited.
pub fn contextual_sketch_tab() -> RibbonTabInfo {
    WorkspaceWireExtensions::ribbon_contextual_sketch_tab()
}
