// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Simplify feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_plane::{WorkPlaneDefinition, WorkPlaneError},
};
use std::collections::BTreeSet;

/// Preset profiles exposed by the Part Simplify Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SimplifyPreset {
    LeastDetail,
    #[default]
    ModerateDetail,
    MostDetail,
    NoSimplification,
    Custom,
}

impl SimplifyPreset {
    /// All selectable Simplify presets in dropdown order.
    pub const ALL: [Self; 5] = [
        Self::LeastDetail,
        Self::ModerateDetail,
        Self::MostDetail,
        Self::NoSimplification,
        Self::Custom,
    ];

    /// Return the user-facing preset label; example: `SimplifyPreset::NoSimplification.label()`.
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SimplifyBodyMode {
    #[default]
    Exclude,
    Include,
}

impl SimplifyBodyMode {
    /// Return the selector label; example: `SimplifyBodyMode::Exclude.label() == "Exclude"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Exclude => "Exclude",
            Self::Include => "Include",
        }
    }
}

/// Envelope replacement scope (the four Replace with Envelopes controls).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SimplifyEnvelopeMode {
    #[default]
    None,
    AllInOne,
    EachTopLevel,
    SelectedBodies,
}

impl SimplifyEnvelopeMode {
    /// All four envelope replacement modes in UI control order.
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::AllInOne,
        Self::EachTopLevel,
        Self::SelectedBodies,
    ];

    /// Return the user-facing label; example: `SimplifyEnvelopeMode::SelectedBodies.label()`.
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SimplifyEnvelopeType {
    #[default]
    OrthogonalBoundingBox,
    OrientedMinimumBoundingBox,
    OrientedMinimumBoundingCylinder,
}

impl SimplifyEnvelopeType {
    /// The words of the wire for each type.
    pub(crate) const WORDS: [(&'static str, Self); 3] = [
        ("orthogonalBox", Self::OrthogonalBoundingBox),
        ("orientedBox", Self::OrientedMinimumBoundingBox),
        ("orientedCylinder", Self::OrientedMinimumBoundingCylinder),
    ];

    /// The type for a word of the wire; example: `SimplifyEnvelopeType::from_word("orientedBox")?`.
    pub(crate) fn from_word(word: &str) -> Result<Self, String> {
        let mut words = Self::WORDS.iter();
        let found = words.find(|(name, _)| *name == word).map(|(_, kind)| *kind);
        found.ok_or_else(|| {
            let names = Self::WORDS.map(|(name, _)| name);
            format!("envelope type {word:?}: expected one of {names:?}")
        })
    }

    /// All envelope geometry types in selector order.
    pub const ALL: [Self; 3] = [
        Self::OrthogonalBoundingBox,
        Self::OrientedMinimumBoundingBox,
        Self::OrientedMinimumBoundingCylinder,
    ];

    /// Return the user-facing type label; example: `SimplifyEnvelopeType::OrthogonalBoundingBox.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::OrthogonalBoundingBox => "Orthogonal Bounding Box",
            Self::OrientedMinimumBoundingBox => "Oriented Minimum Bounding Box",
            Self::OrientedMinimumBoundingCylinder => "Oriented Minimum Bounding Cylinder",
        }
    }
}

/// Removal selector state for a Simplify feature category.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SimplifyRemovalMode {
    #[default]
    None,
    All,
    Range,
}

impl SimplifyRemovalMode {
    /// All three removal modes (`None`, `All`, `Range`).
    pub const ALL: [Self; 3] = [Self::None, Self::All, Self::Range];
    /// Two-state removal modes (`None`, `All`) used by Tunnel.
    pub const BINARY: [Self; 2] = [Self::None, Self::All];

    /// Return the user-facing label; example: `SimplifyRemovalMode::Range.label() == "Range"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::All => "All",
            Self::Range => "Range",
        }
    }
}

/// Removal configuration for one feature category with an optional range limit in cm.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimplifyFeatureRemoval {
    pub mode: SimplifyRemovalMode,
    pub max_value_cm: f64,
}

impl SimplifyFeatureRemoval {
    /// Construct a removal setting with a default range threshold in cm.
    pub const fn new(mode: SimplifyRemovalMode, max_value_cm: f64) -> Self {
        Self { mode, max_value_cm }
    }
}

impl Default for SimplifyFeatureRemoval {
    fn default() -> Self {
        Self::new(SimplifyRemovalMode::None, 1.0)
    }
}

/// Persisted Part Simplify recipe (Part program version 86, source version 76).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimplifyRecipe {
    pub version: u32,
    pub preset: SimplifyPreset,
    pub body_mode: SimplifyBodyMode,
    #[serde(default)]
    pub selected_bodies: Vec<Vec<u8>>,
    pub exclude_by_size: bool,
    pub max_diagonal_cm: f64,
    pub envelope_mode: SimplifyEnvelopeMode,
    pub envelope_type: SimplifyEnvelopeType,
    #[serde(default)]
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

fn preset_parameters(
    preset: SimplifyPreset,
) -> (bool, f64, SimplifyEnvelopeMode, SimplifyRemovalMode) {
    use SimplifyEnvelopeMode as E;
    use SimplifyRemovalMode as R;
    match preset {
        SimplifyPreset::LeastDetail => (true, 25.0, E::AllInOne, R::All),
        SimplifyPreset::ModerateDetail => (true, 10.0, E::None, R::All),
        SimplifyPreset::MostDetail => (true, 1.0, E::None, R::None),
        SimplifyPreset::NoSimplification | SimplifyPreset::Custom => {
            (false, 10.0, E::None, R::None)
        }
    }
}

impl SimplifyRecipe {
    /// Construct canonical defaults for a Simplify preset.
    /// Example: `SimplifyRecipe::for_preset(SimplifyPreset::NoSimplification)`.
    pub fn for_preset(preset: SimplifyPreset) -> Self {
        let (exclude_by_size, max_diagonal_cm, envelope_mode, removal_mode) =
            preset_parameters(preset);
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

/// Validated authored Simplify definition.
#[derive(Clone, Debug, PartialEq)]
pub struct SimplifyDefinition {
    recipe: SimplifyRecipe,
    body_sources: Vec<FeatureId>,
}

/// Resolved Simplify inputs ready for Part replay and Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSimplify {
    pub body_mode: SimplifyBodyMode,
    pub selected_bodies: Vec<Vec<u8>>,
    pub exclude_by_size: bool,
    pub max_diagonal_cm: f64,
    pub envelope_mode: SimplifyEnvelopeMode,
    pub envelope_type: SimplifyEnvelopeType,
    pub envelope_bodies: Vec<Vec<u8>>,
    /// Remove the bodies that are inside other bodies.
    pub remove_internal_bodies: bool,
}

fn validate_simplify_scalars(recipe: &SimplifyRecipe) -> Result<(), String> {
    if !recipe.max_diagonal_cm.is_finite() || recipe.max_diagonal_cm < 0.0 {
        let d = recipe.max_diagonal_cm;
        return Err(format!(
            "simplify max_diagonal_cm {d}: expected a finite non-negative length"
        ));
    }
    if recipe.exclude_by_size && recipe.max_diagonal_cm <= 0.0 {
        let d = recipe.max_diagonal_cm;
        return Err(format!(
            "simplify max_diagonal_cm {d}: expected a positive length when size exclusion is enabled"
        ));
    }
    validate_removal("hole", recipe.remove_holes)?;
    validate_removal("fillet", recipe.remove_fillets)?;
    validate_removal("chamfer", recipe.remove_chamfers)?;
    validate_removal("pocket", recipe.remove_pockets)?;
    validate_removal("emboss", recipe.remove_embosses)
}

fn validate_simplify_bodies(recipe: &SimplifyRecipe) -> Result<Vec<FeatureId>, String> {
    let (mut sources, mut doc) = (Vec::new(), None);
    validate_body_keys(
        &recipe.selected_bodies,
        "simplify selected bodies",
        &mut doc,
        &mut sources,
    )?;
    validate_body_keys(
        &recipe.envelope_bodies,
        "simplify envelope bodies",
        &mut doc,
        &mut sources,
    )?;
    Ok(sources)
}

impl SimplifyDefinition {
    /// Validate and construct a Simplify definition from its serialized recipe.
    /// Example: `SimplifyDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: SimplifyRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "simplify recipe version {}: expected 1",
                recipe.version
            ));
        }
        validate_simplify_scalars(&recipe)?;
        let body_sources = validate_simplify_bodies(&recipe)?;
        Ok(Self {
            recipe,
            body_sources,
        })
    }

    /// Return a copy of the serialized Simplify recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> SimplifyRecipe {
        self.recipe.clone()
    }

    /// Return upstream body producer features referenced explicitly by this Simplify definition.
    pub fn body_sources(&self) -> &[FeatureId] {
        &self.body_sources
    }

    /// Report every upstream feature explicitly read by this Simplify definition.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        for &source in &self.body_sources {
            keys.insert(FeatureReadKey::Feature(source));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve validated Simplify inputs for evaluation; example: `definition.resolve()`.
    pub fn resolve(&self) -> ResolvedSimplify {
        ResolvedSimplify {
            body_mode: self.recipe.body_mode,
            selected_bodies: self.recipe.selected_bodies.clone(),
            exclude_by_size: self.recipe.exclude_by_size,
            max_diagonal_cm: self.recipe.max_diagonal_cm,
            envelope_mode: self.recipe.envelope_mode,
            envelope_type: self.recipe.envelope_type,
            envelope_bodies: self.recipe.envelope_bodies.clone(),
            remove_internal_bodies: self.recipe.remove_internal_bodies,
        }
    }
}

/// Restore a Simplify definition from its serialized recipe for `WorkPlaneDefinition::from_recipe`.
pub(crate) fn restore_definition(
    recipe: SimplifyRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    SimplifyDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::Simplify(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

fn validate_removal(label: &str, removal: SimplifyFeatureRemoval) -> Result<(), String> {
    if !removal.max_value_cm.is_finite() || removal.max_value_cm < 0.0 {
        return Err(format!(
            "simplify {label} max_value_cm {}: expected a finite non-negative length",
            removal.max_value_cm
        ));
    }
    if removal.mode == SimplifyRemovalMode::Range && removal.max_value_cm <= 0.0 {
        return Err(format!(
            "simplify {label} max_value_cm {}: expected a positive length when Range is active",
            removal.max_value_cm
        ));
    }
    Ok(())
}

fn validate_one_body_key<'a>(
    key: &'a Vec<u8>,
    label: &str,
    unique: &mut BTreeSet<&'a Vec<u8>>,
    document: &mut Option<crate::identity::DocumentGuid>,
) -> Result<FeatureId, String> {
    if !unique.insert(key) {
        return Err(format!("{label}: expected unique body references"));
    }
    let (doc, source) = reference_identity(key, 4, label)?;
    if let Some(expected) = *document
        && doc != expected
    {
        return Err(format!(
            "{label} document {doc:?}: expected document {expected:?}"
        ));
    }
    *document = Some(doc);
    Ok(source)
}

fn validate_body_keys(
    keys: &[Vec<u8>],
    label: &str,
    document: &mut Option<crate::identity::DocumentGuid>,
    sources: &mut Vec<FeatureId>,
) -> Result<(), String> {
    let mut unique = BTreeSet::new();
    for key in keys {
        let source = validate_one_body_key(key, label, &mut unique, document)?;
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "simplify_tests.rs"]
mod tests;
