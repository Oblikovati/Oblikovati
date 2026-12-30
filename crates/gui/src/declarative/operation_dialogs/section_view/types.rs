// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and actions for Section View (#4207).

/// Sectioning mode selectable from the View ribbon or viewport toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSectionViewMode {
    Quarter,
    Half,
    ThreeQuarter,
}

impl GuiSectionViewMode {
    /// Human-readable menu and toolbar label; example: `GuiSectionViewMode::Half.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Quarter => "Quarter Section View",
            Self::Half => "Half Section View",
            Self::ThreeQuarter => "Three Quarter Section View",
        }
    }

    /// Number of planes used by this mode; example: `GuiSectionViewMode::Quarter.plane_count()`.
    pub const fn plane_count(self) -> usize {
        match self {
            Self::Half => 1,
            Self::Quarter | Self::ThreeQuarter => 2,
        }
    }
}

/// Active numeric/manipulator mode on the section-view viewport toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSectionManipulationMode {
    #[default]
    Move,
    Rotate,
}

/// Interactive stage of the section-view creation or editing workflow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSectionStage {
    PickPlane1,
    EditPlane1,
    PickPlane2,
    EditTwoPlanes,
}

/// Live preview/editing session state published by the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSectionViewSession {
    pub document: u64,
    pub mode: GuiSectionViewMode,
    pub stage: GuiSectionStage,
    pub active_plane: usize,
    pub manipulation: GuiSectionManipulationMode,
    pub offset_mm: f64,
    pub angle_deg: f64,
    pub flipped: bool,
    pub toolbar_anchor: Option<[i32; 2]>,
    pub rotate_ring: Vec<[i32; 2]>,
    /// The corners of the picture of the active plane, in pixels of the view.
    pub plane_outline: Vec<[i32; 2]>,
}

/// Command state exposed to the View ribbon, modal, and viewport toolbar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSectionViewState {
    pub active_section: Option<GuiSectionViewMode>,
    pub existing_prompt_mode: Option<GuiSectionViewMode>,
    pub session: Option<GuiSectionViewSession>,
}

impl GuiSectionViewState {
    /// Whether clicking a face or origin work plane should feed section setup.
    pub fn awaiting_plane(&self) -> bool {
        self.session.as_ref().is_some_and(|session| {
            matches!(
                session.stage,
                GuiSectionStage::PickPlane1 | GuiSectionStage::PickPlane2
            )
        })
    }

    /// Status prompt for the current section setup stage, if any.
    pub fn status_prompt(&self) -> Option<&'static str> {
        let session = self.session.as_ref()?;
        match session.stage {
            GuiSectionStage::PickPlane1 => Some("Select a work plane or face for sectioning"),
            GuiSectionStage::PickPlane2 => Some("Select another work plane or face for sectioning"),
            GuiSectionStage::EditPlane1 | GuiSectionStage::EditTwoPlanes => None,
        }
    }
}

/// Shell actions emitted by the Section View ribbon menu, prompt modal, and toolbar.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSectionViewAction {
    RequestMode(GuiSectionViewMode),
    Delete,
    PromptEditExisting,
    PromptReplaceExisting,
    PromptCancel,
    PickOriginPlane(crate::GuiOriginPlaneKind),
    PickWorkPlane(oblikovati_foundation::DatumFeatureId),
    Flip,
    SetManipulationMode(GuiSectionManipulationMode),
    SetOffsetMm(f64),
    SetAngleDeg(f64),
    NextPlane,
    SelectPlane(usize),
    SwitchTwoPlaneMode(GuiSectionViewMode),
    Accept,
    Cancel,
}
