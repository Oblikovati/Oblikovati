// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types for Assembly Simplify presets, requests, and live summaries.
use crate::declarative::view_models::feature::{
    SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyFeatureRemoval, SimplifyRemovalMode,
};

/// Canonical preset profiles offered in the Assembly Simplify Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssemblySimplifyPreset {
    NoPreset,
    LeastDetail,
    #[default]
    ModerateDetail,
    MostDetail,
    NoSimplification,
}

impl AssemblySimplifyPreset {
    /// All selectable Assembly Simplify presets in dropdown order.
    pub const ALL: [Self; 5] = [
        Self::NoPreset,
        Self::LeastDetail,
        Self::ModerateDetail,
        Self::MostDetail,
        Self::NoSimplification,
    ];

    /// User-facing preset label; example: `AssemblySimplifyPreset::NoPreset.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::NoPreset => "No Preset",
            Self::LeastDetail => "Remove the least detail (small parts and features)",
            Self::ModerateDetail => {
                "Remove moderate detail (medium sized parts and all listed features)"
            }
            Self::MostDetail => "Remove the most detail (replace all parts with envelopes)",
            Self::NoSimplification => "No Simplification",
        }
    }
}

/// Live occurrence inventory and envelope bounds computed by `DesktopOwner`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiAssemblySimplifySummary {
    /// `(occurrence_index, occurrence_name, bounding_diagonal_cm)`.
    pub occurrences: Vec<(usize, String, f64)>,
    /// Overall bounding box edge lengths `[Edge A, Edge B, Edge C]` in cm when All-in-One envelope is active.
    pub envelope_edges_cm: Option<[f64; 3]>,
    /// Overall bounding envelope volume in cm^3 when All-in-One envelope is active.
    pub envelope_volume_cm3: Option<f64>,
}

impl GuiAssemblySimplifySummary {
    /// Total component occurrence count in the active assembly.
    pub fn total(&self) -> usize {
        self.occurrences.len()
    }

    /// Count excluded occurrences under size threshold and manual picks.
    pub fn excluded_count(
        &self,
        excluded_occurrences: &[usize],
        exclude_by_size: bool,
        max_diagonal_cm: Option<f64>,
    ) -> usize {
        let threshold = exclude_by_size.then_some(max_diagonal_cm).flatten();
        self.occurrences
            .iter()
            .filter(|(idx, _, diag)| {
                let by_size = threshold.is_some_and(|limit| *diag <= limit + 1e-9);
                by_size || excluded_occurrences.contains(idx)
            })
            .count()
    }
}

/// Live preview or commit request for Assembly Simplify.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAssemblySimplifyRequest {
    pub document: u64,
    pub generation: u64,
    pub preset: AssemblySimplifyPreset,
    pub model_state: String,
    pub design_view: String,
    pub position_view: String,
    pub envelope_mode: SimplifyEnvelopeMode,
    pub envelope_type: SimplifyEnvelopeType,
    pub exclude_by_size: bool,
    pub max_diagonal_cm: f64,
    pub excluded_occurrences: Vec<usize>,
    pub manual_pick_active: bool,
    pub remove_holes: SimplifyFeatureRemoval,
    pub remove_fillets: SimplifyFeatureRemoval,
    pub remove_chamfers: SimplifyFeatureRemoval,
    pub remove_pockets: SimplifyFeatureRemoval,
    pub remove_embosses: SimplifyFeatureRemoval,
    pub remove_tunnels: SimplifyRemovalMode,
    pub output_type: String,
    pub output_template: String,
    pub output_name: String,
    pub output_location: String,
    pub bom_structure: String,
    pub output_style: String,
    pub break_link: bool,
    pub suppress_link: bool,
    pub rename: bool,
    pub fill_internal_voids: bool,
    pub remove_internal_parts: bool,
    pub use_color_override: bool,
    pub preview_hidden: bool,
}
