// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for the Part Simplify Properties panel (#4308).

/// Preset profiles exposed by the Part Simplify Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SimplifyPreset {
    LeastDetail,
    #[default]
    ModerateDetail,
    MostDetail,
    NoSimplification,
    Custom,
}

impl SimplifyPreset {
    pub const ALL: [Self; 5] = [
        Self::LeastDetail,
        Self::ModerateDetail,
        Self::MostDetail,
        Self::NoSimplification,
        Self::Custom,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::LeastDetail => "Least Detail",
            Self::ModerateDetail => "Moderate Detail",
            Self::MostDetail => "Most Detail",
            Self::NoSimplification => "No Simplification",
            Self::Custom => "Custom",
        }
    }
}

/// Body selector mode for Simplify exclusion/inclusion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SimplifyBodyMode {
    #[default]
    Exclude,
    Include,
}

impl SimplifyBodyMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Exclude => "Exclude",
            Self::Include => "Include",
        }
    }
}

/// Envelope replacement scope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SimplifyEnvelopeMode {
    #[default]
    None,
    AllInOne,
    EachTopLevel,
    SelectedBodies,
}

impl SimplifyEnvelopeMode {
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::AllInOne,
        Self::EachTopLevel,
        Self::SelectedBodies,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::AllInOne => "All in One Envelope",
            Self::EachTopLevel => "Each Top-Level Component",
            Self::SelectedBodies => "Selected Bodies",
        }
    }
}

/// Analytic envelope geometry shape for replaced bodies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SimplifyEnvelopeType {
    #[default]
    OrthogonalBoundingBox,
    OrientedMinimumBoundingBox,
    OrientedMinimumBoundingCylinder,
}

impl SimplifyEnvelopeType {
    pub const ALL: [Self; 3] = [
        Self::OrthogonalBoundingBox,
        Self::OrientedMinimumBoundingBox,
        Self::OrientedMinimumBoundingCylinder,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::OrthogonalBoundingBox => "Orthogonal Bounding Box",
            Self::OrientedMinimumBoundingBox => "Oriented Minimum Bounding Box",
            Self::OrientedMinimumBoundingCylinder => "Oriented Minimum Bounding Cylinder",
        }
    }
}

/// Removal selector state for a Simplify feature category.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SimplifyRemovalMode {
    #[default]
    None,
    All,
    Range,
}

impl SimplifyRemovalMode {
    pub const ALL: [Self; 3] = [Self::None, Self::All, Self::Range];
    pub const BINARY: [Self; 2] = [Self::None, Self::All];

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::All => "All",
            Self::Range => "Range",
        }
    }
}

/// Removal configuration for one feature category with an optional range limit in cm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimplifyFeatureRemoval {
    pub mode: SimplifyRemovalMode,
    pub max_value_cm: f64,
}

impl Default for SimplifyFeatureRemoval {
    fn default() -> Self {
        Self::new(SimplifyRemovalMode::None, 1.0)
    }
}

impl SimplifyFeatureRemoval {
    pub const fn new(mode: SimplifyRemovalMode, max_value_cm: f64) -> Self {
        Self { mode, max_value_cm }
    }
}

/// Persisted Part Simplify recipe projected for the Simplify Properties panel.
#[derive(Clone, Debug, PartialEq)]
pub struct SimplifyRecipe {
    pub version: u32,
    pub preset: SimplifyPreset,
    pub body_mode: SimplifyBodyMode,
    pub selected_bodies: Vec<Vec<u8>>,
    pub exclude_by_size: bool,
    pub max_diagonal_cm: f64,
    pub envelope_mode: SimplifyEnvelopeMode,
    pub envelope_type: SimplifyEnvelopeType,
    pub envelope_bodies: Vec<Vec<u8>>,
    pub remove_holes: SimplifyFeatureRemoval,
    pub remove_fillets: SimplifyFeatureRemoval,
    pub remove_chamfers: SimplifyFeatureRemoval,
    pub remove_pockets: SimplifyFeatureRemoval,
    pub remove_embosses: SimplifyFeatureRemoval,
    pub remove_tunnels: SimplifyRemovalMode,
    pub fill_internal_voids: bool,
    pub remove_internal_bodies: bool,
}

impl SimplifyRecipe {
    pub fn for_preset(preset: SimplifyPreset) -> Self {
        let (exclude_by_size, max_diagonal_cm, envelope_mode, removal_mode) = match preset {
            SimplifyPreset::LeastDetail => (
                true,
                25.0,
                SimplifyEnvelopeMode::AllInOne,
                SimplifyRemovalMode::All,
            ),
            SimplifyPreset::ModerateDetail => (
                true,
                10.0,
                SimplifyEnvelopeMode::None,
                SimplifyRemovalMode::All,
            ),
            SimplifyPreset::MostDetail => (
                true,
                1.0,
                SimplifyEnvelopeMode::None,
                SimplifyRemovalMode::None,
            ),
            SimplifyPreset::NoSimplification | SimplifyPreset::Custom => (
                false,
                10.0,
                SimplifyEnvelopeMode::None,
                SimplifyRemovalMode::None,
            ),
        };
        Self {
            version: 1,
            preset,
            body_mode: SimplifyBodyMode::Exclude,
            selected_bodies: Vec::new(),
            exclude_by_size,
            max_diagonal_cm,
            envelope_mode,
            envelope_type: SimplifyEnvelopeType::OrthogonalBoundingBox,
            envelope_bodies: Vec::new(),
            remove_holes: SimplifyFeatureRemoval::new(removal_mode, 1.0),
            remove_fillets: SimplifyFeatureRemoval::new(removal_mode, 0.5),
            remove_chamfers: SimplifyFeatureRemoval::new(removal_mode, 0.5),
            remove_pockets: SimplifyFeatureRemoval::new(removal_mode, 1.0),
            remove_embosses: SimplifyFeatureRemoval::new(removal_mode, 1.0),
            remove_tunnels: removal_mode,
            fill_internal_voids: false,
            remove_internal_bodies: false,
        }
    }
}
