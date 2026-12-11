// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI command and state types for Part Author Export Objects (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Sort order offered in the Export Objects dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiExportObjectsSort {
    #[default]
    Default,
    AlphabeticalAscending,
    AlphabeticalDescending,
}

impl GuiExportObjectsSort {
    pub const ALL: [Self; 3] = [
        Self::Default,
        Self::AlphabeticalAscending,
        Self::AlphabeticalDescending,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::AlphabeticalAscending => "Alphabetical Ascending",
            Self::AlphabeticalDescending => "Alphabetical Descending",
        }
    }
}

/// Top-level object categories displayed in the Export Objects tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GuiExportObjectCategory {
    SolidBodies,
    SurfaceBodies,
    Blocks,
    Sketches,
    Sketches3D,
    CompositeFeatures,
    WorkGeometry,
    IMates,
    Finishes,
    Parameters,
}

impl GuiExportObjectCategory {
    pub const ALL: [Self; 10] = [
        Self::SolidBodies,
        Self::SurfaceBodies,
        Self::Blocks,
        Self::Sketches,
        Self::Sketches3D,
        Self::CompositeFeatures,
        Self::WorkGeometry,
        Self::IMates,
        Self::Finishes,
        Self::Parameters,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::SolidBodies => "Solid Bodies",
            Self::SurfaceBodies => "Surface Bodies",
            Self::Blocks => "Blocks",
            Self::Sketches => "Sketches",
            Self::Sketches3D => "3D Sketches",
            Self::CompositeFeatures => "Composite Features",
            Self::WorkGeometry => "Work Geometry",
            Self::IMates => "iMates",
            Self::Finishes => "Finishes",
            Self::Parameters => "Parameters",
        }
    }

    pub const fn default_exported(self) -> bool {
        matches!(self, Self::SolidBodies)
    }
}

/// One object entry in the Export Objects tree with its effective export status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExportObjectItem {
    pub key: String,
    pub name: String,
    pub category: GuiExportObjectCategory,
    pub exported: bool,
}

/// Live Export Objects state mirrored from `DesktopOwner` into `GuiCommandState`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExportObjectsState {
    pub document: u64,
    pub generation: u64,
    pub active: bool,
    pub items: Vec<GuiExportObjectItem>,
    pub selected_key: Option<String>,
    pub highlighted_body: Option<String>,
    pub highlighted_imate: Option<FeatureId>,
}

/// Actions emitted by the Export Objects ribbon command and dockable dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiExportObjectsAction {
    Open,
    Select(Option<String>),
    SetStatus { key: String, exported: bool },
    Commit { document: u64, generation: u64 },
    Cancel,
}

impl GuiExportObjectsAction {
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Open => {
                state.document.is_some()
                    && !state.transaction_open
                    && state.authoring == GuiAuthoringContext::Part
            }
            Self::Select(_) | Self::SetStatus { .. } | Self::Cancel => state.document.is_some(),
            Self::Commit {
                document,
                generation,
            } => {
                state.document == Some(*document)
                    && state.document_generation == Some(*generation)
                    && !state.transaction_open
                    && state.authoring == GuiAuthoringContext::Part
            }
        }
    }
}
