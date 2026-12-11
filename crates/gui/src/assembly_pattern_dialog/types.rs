// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, pick, preview, and request types for Assembly Component Pattern.
use crate::GuiCommandState;
use crate::declarative::view_models::assembly_dialogs::{
    GuiAssemblyCircularOrientation as AssemblyCircularOrientation,
    GuiAssemblyCircularPositioning as AssemblyCircularPositioning,
    GuiAssemblyPatternAxis as AssemblyPatternAxis, GuiAssemblyPatternMode as AssemblyPatternMode,
};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;

/// One occurrence pick forwarded from the assembly browser into Pattern Component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAssemblyPatternPick {
    pub document: u64,
    pub generation: u64,
    pub seq: u64,
    pub occurrence_path: Vec<(u64, u64, usize)>,
    pub occurrence_name: String,
    pub component: String,
}

/// One origin axis or Center Point pick forwarded from the assembly browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAssemblyPatternOriginPick {
    Axis(AssemblyPatternAxis),
    CenterPoint,
}

/// Circular pattern viewport direction arrow state and projected anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAssemblyPatternArrow {
    pub axis: AssemblyPatternAxis,
    pub reversed: bool,
    pub center_pixel: Option<[i32; 2]>,
}

/// Active preview state published while Pattern Component or Edit Component Pattern is open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiAssemblyPatternPreview {
    pub highlighted_origin_rows: Vec<usize>,
    pub circular_arrow: Option<GuiAssemblyPatternArrow>,
}

/// Committed create or edit request for Assembly Component Pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAssemblyPatternRequest {
    pub document: u64,
    pub edit_pattern_id: Option<u64>,
    pub mode: AssemblyPatternMode,
    pub seed_occurrence: String,
    pub component: String,
    pub column_axis: Option<AssemblyPatternAxis>,
    pub column_count: u32,
    pub column_spacing_mm: f64,
    pub column_reversed: bool,
    pub row_axis: Option<AssemblyPatternAxis>,
    pub row_count: u32,
    pub row_spacing_mm: f64,
    pub row_reversed: bool,
    pub circular_axis: Option<AssemblyPatternAxis>,
    pub circular_count: u32,
    pub circular_angle_deg: f64,
    pub circular_reversed: bool,
    pub circular_positioning: AssemblyCircularPositioning,
    pub circular_orientation: AssemblyCircularOrientation,
    pub circular_radius_point: Option<String>,
}

/// One element row inside an assembly component pattern browser node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserComponentPatternElement {
    pub index: usize,
    pub name: String,
    pub occurrence: Option<crate::GuiBrowserOccurrence>,
    pub suppressed: bool,
    pub independent: bool,
}

/// One assembly component pattern node in the model browser.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserComponentPattern {
    pub id: u64,
    pub name: String,
    pub mode: AssemblyPatternMode,
    pub seed_occurrence: String,
    pub component: String,
    pub column_axis: Option<AssemblyPatternAxis>,
    pub column_count: u32,
    pub column_spacing_mm: f64,
    pub column_reversed: bool,
    pub row_axis: Option<AssemblyPatternAxis>,
    pub row_count: u32,
    pub row_spacing_mm: f64,
    pub row_reversed: bool,
    pub circular_axis: Option<AssemblyPatternAxis>,
    pub circular_count: u32,
    pub circular_angle_deg: f64,
    pub circular_reversed: bool,
    pub circular_positioning: AssemblyCircularPositioning,
    pub circular_orientation: AssemblyCircularOrientation,
    pub circular_radius_point: Option<String>,
    pub elements: Vec<GuiBrowserComponentPatternElement>,
}

/// Typed GUI actions for Assembly Component Pattern.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiAssemblyPatternAction {
    Open,
    OpenEdit(u64),
    Clear,
    PickOriginAxis(AssemblyPatternAxis),
    PickOriginCenter,
    UpdatePreview(Option<GuiAssemblyPatternPreview>),
    Commit(Box<GuiAssemblyPatternRequest>),
    SetElementSuppressed {
        pattern_id: u64,
        element_index: usize,
        suppressed: bool,
    },
    SetElementIndependent {
        pattern_id: u64,
        element_index: usize,
    },
}

impl GuiAssemblyPatternAction {
    /// Whether this Assembly Component Pattern action is enabled in the current document context.
    /// Example: `GuiAssemblyPatternAction::Open.enabled(state)`.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        let assembly_ready = state.document.is_some()
            && state.document_type == Some(DOCUMENT_ASSEMBLY)
            && !state.transaction_open
            && !state.active_express();
        match self {
            Self::Open
            | Self::OpenEdit(_)
            | Self::PickOriginAxis(_)
            | Self::PickOriginCenter
            | Self::UpdatePreview(_)
            | Self::SetElementSuppressed { .. }
            | Self::SetElementIndependent { .. } => assembly_ready,
            Self::Clear => true,
            Self::Commit(request) => assembly_ready && state.document == Some(request.document),
        }
    }
}
