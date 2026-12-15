// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, pick, and request types for Assembly Mirror Components.
use crate::GuiCommandState;
use crate::declarative::view_models::assembly_dialogs::{
    GuiAssemblyMirrorPlane as AssemblyMirrorPlane, GuiAssemblyMirrorStatus as AssemblyMirrorStatus,
};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;

/// Active wizard stage inside the Mirror Components dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiAssemblyMirrorStage {
    #[default]
    Status,
    FileNames,
}

/// One occurrence pick forwarded from the assembly browser into Mirror Components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAssemblyMirrorPick {
    pub document: u64,
    pub generation: u64,
    pub seq: u64,
    pub occurrence_path: Vec<(u64, u64, usize)>,
    pub occurrence_name: String,
    pub component: String,
}

/// One component entry submitted when accepting Assembly Mirror Components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAssemblyMirrorCommitRow {
    pub occurrence_path: Vec<(u64, u64, usize)>,
    pub occurrence_name: String,
    pub component: String,
    pub status: AssemblyMirrorStatus,
    pub output_file_name: Option<String>,
}

/// Committed Assembly Mirror Components request sent from the GUI to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAssemblyMirrorRequest {
    pub document: u64,
    pub generation: u64,
    pub plane: AssemblyMirrorPlane,
    pub mirror_relationships: bool,
    pub ground_new_components: bool,
    pub reuse_standard_content: bool,
    pub create_new_assembly: bool,
    pub assembly_output_name: Option<String>,
    pub rows: Vec<GuiAssemblyMirrorCommitRow>,
}

/// Typed GUI actions for Assembly Mirror Components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiAssemblyMirrorAction {
    Open,
    Clear,
    SelectPlane(Option<AssemblyMirrorPlane>),
    Commit(Box<GuiAssemblyMirrorRequest>),
}

impl GuiAssemblyMirrorAction {
    /// Whether this Assembly Mirror action is enabled in the current document context.
    /// Example: `GuiAssemblyMirrorAction::Open.enabled(state)`.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        let assembly_ready = state.document.is_some()
            && state.document_type == Some(DOCUMENT_ASSEMBLY)
            && !state.transaction_open
            && !state.active_express();
        match self {
            Self::Open | Self::SelectPlane(_) => assembly_ready,
            Self::Clear => true,
            Self::Commit(request) => {
                assembly_ready
                    && state.document == Some(request.document)
                    && request
                        .rows
                        .iter()
                        .any(|row| row.status != AssemblyMirrorStatus::Exclude)
            }
        }
    }
}
