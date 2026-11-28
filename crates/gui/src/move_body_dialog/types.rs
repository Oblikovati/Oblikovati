// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types for the dockable Move Bodies dialog (#3918).
use oblikovati_model::feature::FeatureId;

/// One of the three Move Bodies entry types in the move list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMoveBodyEntryKind {
    #[default]
    FreeDrag,
    AlongRay,
    RotateAboutLine,
}

impl GuiMoveBodyEntryKind {
    /// Human-readable label for the move list and type selector.
    pub fn label(self) -> &'static str {
        match self {
            Self::FreeDrag => "Free drag",
            Self::AlongRay => "Move along ray",
            Self::RotateAboutLine => "Rotate about line",
        }
    }
}

/// Direction or rotation axis reference chosen by the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiMoveBodyAxisRef {
    OriginX,
    OriginY,
    OriginZ,
    WorkAxis { id: FeatureId, label: String },
}

impl GuiMoveBodyAxisRef {
    /// Display label for the selected axis.
    pub fn label(&self) -> &str {
        match self {
            Self::OriginX => "X Axis",
            Self::OriginY => "Y Axis",
            Self::OriginZ => "Z Axis",
            Self::WorkAxis { label, .. } => label.as_str(),
        }
    }

    /// Canonical unit direction for built-in origin axes.
    pub fn origin_direction(&self) -> Option<[f64; 3]> {
        match self {
            Self::OriginX => Some([1.0, 0.0, 0.0]),
            Self::OriginY => Some([0.0, 1.0, 0.0]),
            Self::OriginZ => Some([0.0, 0.0, 1.0]),
            Self::WorkAxis { .. } => None,
        }
    }

    /// Convert a browser Origin axis pick into a Move Bodies axis reference.
    pub fn from_work_axis_ref(
        reference: oblikovati_model::feature::work_axis::WorkAxisReference,
    ) -> Option<Self> {
        use oblikovati_model::feature::work_axis::WorkAxisReference;
        match reference {
            WorkAxisReference::OriginX => Some(Self::OriginX),
            WorkAxisReference::OriginY => Some(Self::OriginY),
            WorkAxisReference::OriginZ => Some(Self::OriginZ),
            WorkAxisReference::Feature(id) => Some(Self::WorkAxis {
                id,
                label: format!("Work Axis {}", id.0),
            }),
        }
    }
}

/// One authored entry in the Move Bodies move list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiMoveBodyEntry {
    pub kind: GuiMoveBodyEntryKind,
    pub x: String,
    pub y: String,
    pub z: String,
    pub offset: String,
    pub angle: String,
    pub axis: Option<GuiMoveBodyAxisRef>,
    pub reversed: bool,
}

impl GuiMoveBodyEntry {
    /// Create a default Free drag entry with zero offsets.
    pub fn default_free_drag() -> Self {
        Self {
            kind: GuiMoveBodyEntryKind::FreeDrag,
            x: "0 mm".into(),
            y: "0 mm".into(),
            z: "0 mm".into(),
            offset: "0 mm".into(),
            angle: "0 deg".into(),
            axis: None,
            reversed: false,
        }
    }

    /// True when this entry has all required geometric references to evaluate.
    pub fn is_complete(&self) -> bool {
        match self.kind {
            GuiMoveBodyEntryKind::FreeDrag => true,
            GuiMoveBodyEntryKind::AlongRay | GuiMoveBodyEntryKind::RotateAboutLine => {
                self.axis.is_some()
            }
        }
    }
}

/// Per-entry axis metadata sent alongside `GuiMoveBodyRequest` for v2 persistence and 3D overlays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiMoveBodyEntryOverlay {
    pub kind: GuiMoveBodyEntryKind,
    pub axis: Option<GuiMoveBodyAxisRef>,
    pub reversed: bool,
}

/// Hydrated Move Bodies edit state populated from an existing feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiMoveBodyEditSeed {
    pub generation: u64,
    pub body_key: String,
    pub body_index: i64,
    pub entries: Vec<GuiMoveBodyEntry>,
}

/// Which geometric input the Move Bodies dialog is currently picking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMoveBodyPickTarget {
    #[default]
    Bodies,
    Axis,
}

/// One viewport or browser pick routed to the active Move Bodies dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiMoveBodyPickKind {
    Body { key: String },
    Axis(GuiMoveBodyAxisRef),
}

/// Generation-scoped pick envelope delivered from `DesktopOwner` to `MoveBodyDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiMoveBodyPick {
    pub seq: u64,
    pub document: u64,
    pub generation: u64,
    pub kind: GuiMoveBodyPickKind,
}

/// Outcome of the latest Move Bodies live preview evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiMoveBodyPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Preview status paired with the exact request it evaluated.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMoveBodyPreviewState {
    pub request: crate::GuiMoveBodyRequest,
    pub result: GuiMoveBodyPreview,
}
