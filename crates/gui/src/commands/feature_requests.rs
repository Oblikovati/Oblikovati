// SPDX-License-Identifier: GPL-2.0-only
/// A viewport selection scoped to the current sketch and document generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiExtrudeProfilePick {
    pub request: u64,
    pub document: u64,
    pub generation: u64,
    pub sketch: oblikovati_foundation::DocumentSketchId,
}
