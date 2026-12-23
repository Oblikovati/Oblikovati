// SPDX-License-Identifier: GPL-2.0-only
/// A viewport selection scoped to the current sketch and document generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiExtrudeProfilePick {
    pub request: u64,
    pub document: u64,
    pub generation: u64,
    pub sketch: oblikovati_foundation::DocumentSketchId,
}

/// A component selection retains the open document ID until its text is changed.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiLayoutComponent {
    Open(u64),
    Named(String),
}

/// Owner actions for choosing and confirming a populated drawing layout.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingLayoutAction {
    CaptureSources,
    Confirm {
        template: Box<crate::GuiProjectTemplate>,
        component: GuiLayoutComponent,
    },
    Acknowledge {
        suppress: bool,
    },
    Cancel,
}
