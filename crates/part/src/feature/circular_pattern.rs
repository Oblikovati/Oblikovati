// SPDX-License-Identifier: GPL-2.0-only
//! Authored axis, angular driver, options, and source identities for Circular Pattern (v1/v2, #3918).
#[path = "circular_pattern_options.rs"]
mod options;

#[cfg(test)]
pub use options::CircularPatternOriginAxis;
pub use options::{
    CircularPatternAxisRef, CircularPatternComputeMethod, CircularPatternExtents,
    CircularPatternInclusion, CircularPatternIrregularMember, CircularPatternOrientation,
    CircularPatternPointRef, CircularPatternSpacing, ResolvedCircularAxis,
    ResolvedCircularPatternFeature, ResolvedCircularPatternFeatureKind,
};

use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    extrusion_pattern::{ExtrusionPatternOccurrence, validate_sources},
    fillet::reference_identity,
    move_body::ResolvedBodyMotion,
    work_geometry::DatumAngle,
};
use crate::parameter::ParameterCollection;
use std::collections::{BTreeMap, BTreeSet};

fn default_circular_version() -> u32 {
    1
}
fn is_version_one(version: &u32) -> bool {
    *version == 1
}
fn is_default_orientation(orientation: &CircularPatternOrientation) -> bool {
    *orientation == CircularPatternOrientation::Rotational
}
fn is_default_compute(method: &CircularPatternComputeMethod) -> bool {
    *method == CircularPatternComputeMethod::Identical
}

/// Authored source IDs, axis placement, and v2 options in model units (v1: Program v26/Source v21; v2: Program v81/Source v71).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CircularPatternRecipe {
    #[serde(
        default = "default_circular_version",
        skip_serializing_if = "is_version_one"
    )]
    pub version: u32,
    pub sources: Vec<FeatureId>,
    pub count: u32,
    pub angle: DatumAngle,
    pub origin: [f64; 3],
    pub direction: [f64; 3],
    pub mid_plane: bool,
    pub spacing: CircularPatternSpacing,
    pub suppressed: BTreeSet<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis_ref: Option<CircularPatternAxisRef>,
    #[serde(default, skip_serializing_if = "is_default_orientation")]
    pub orientation: CircularPatternOrientation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_point: Option<CircularPatternPointRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub irregular_members: Vec<CircularPatternIrregularMember>,
    #[serde(default, skip_serializing_if = "is_default_compute")]
    pub compute_method: CircularPatternComputeMethod,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extents: Option<CircularPatternExtents>,
}

impl CircularPatternRecipe {
    /// Construct a backward-compatible v1 circular pattern recipe.
    #[allow(clippy::too_many_arguments)]
    pub fn v1(
        sources: Vec<FeatureId>,
        count: u32,
        angle: DatumAngle,
        origin: [f64; 3],
        direction: [f64; 3],
        mid_plane: bool,
        spacing: CircularPatternSpacing,
        suppressed: BTreeSet<u64>,
    ) -> Self {
        Self::v1_from_parts(V1Parts(
            sources, count, angle, origin, direction, mid_plane, spacing, suppressed,
        ))
    }

    fn v1_from_parts(p: V1Parts) -> Self {
        Self {
            version: 1,
            sources: p.0,
            count: p.1,
            angle: p.2,
            origin: p.3,
            direction: p.4,
            mid_plane: p.5,
            spacing: p.6,
            suppressed: p.7,
            axis_ref: None,
            orientation: CircularPatternOrientation::Rotational,
            base_point: None,
            irregular_members: Vec::new(),
            compute_method: CircularPatternComputeMethod::Identical,
            extents: None,
        }
    }

    /// True when any v2-only field is populated.
    pub fn uses_v2_fields(&self) -> bool {
        self.axis_ref.is_some()
            || self.orientation != CircularPatternOrientation::Rotational
            || self.base_point.is_some()
            || !self.irregular_members.is_empty()
            || self.compute_method != CircularPatternComputeMethod::Identical
            || self.extents.is_some()
    }
}

/// Validated recipe for a circular feature pattern (v1 or v2).
#[derive(Clone, Debug, PartialEq)]
pub struct CircularPatternDefinition {
    recipe: CircularPatternRecipe,
    boundary_body_source: Option<FeatureId>,
}

impl CircularPatternDefinition {
    /// Validate a stored axis, occurrence, and v2 options recipe. Example: `CircularPatternDefinition::new(recipe)?`.
    pub fn new(mut recipe: CircularPatternRecipe) -> Result<Self, String> {
        if recipe.version != 1 && recipe.version != 2 {
            return Err(format!(
                "circular pattern version {}: expected 1 or 2",
                recipe.version
            ));
        }
        if recipe.version == 1 && recipe.uses_v2_fields() {
            recipe.version = 2;
        }
        validate_circular_core(&recipe)?;
        validate_axis(recipe.origin, recipe.direction, recipe.axis_ref)?;
        validate_optional_point(recipe.base_point, "base_point")?;
        validate_irregular_members(&recipe.irregular_members)?;
        let boundary_body_source = validate_extents(recipe.extents.as_ref())?;
        Ok(Self {
            recipe,
            boundary_body_source,
        })
    }

    /// Capture authored placement and sources. Example: `definition.recipe()`.
    pub fn recipe(&self) -> &CircularPatternRecipe {
        &self.recipe
    }

    /// Compare authored IDs, v2 options, and coordinate bits. Example: `before.same_recipe(after)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self == other
            && self.recipe.angle.same_recipe(other.recipe.angle)
            && self.recipe.origin.map(f64::to_bits) == other.recipe.origin.map(f64::to_bits)
            && self.recipe.direction.map(f64::to_bits) == other.recipe.direction.map(f64::to_bits)
            && same_irregular(
                &self.recipe.irregular_members,
                &other.recipe.irregular_members,
            )
            && same_extents(self.recipe.extents.as_ref(), other.recipe.extents.as_ref())
    }

    /// Attribute reads to source features, angle parameter, work axis, work points, and boundary body.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys: BTreeSet<_> = self
            .recipe
            .sources
            .iter()
            .copied()
            .map(FeatureReadKey::Feature)
            .collect();
        keys.extend(
            self.recipe
                .angle
                .parameter_id()
                .map(FeatureReadKey::Parameter),
        );
        keys.extend(self.boundary_body_source.map(FeatureReadKey::Feature));
        self.collect_v2_read_keys(&mut keys);
        FeatureReadFootprint::new(keys, false)
    }

    fn collect_v2_read_keys(&self, keys: &mut BTreeSet<FeatureReadKey>) {
        if let Some(CircularPatternAxisRef::WorkAxis(id)) = self.recipe.axis_ref {
            keys.insert(FeatureReadKey::Feature(id));
        }
        if let Some(CircularPatternPointRef::WorkPoint(id)) = self.recipe.base_point {
            keys.insert(FeatureReadKey::Feature(id));
        }
        if let Some(CircularPatternPointRef::WorkPoint(id)) =
            self.recipe.extents.as_ref().and_then(|e| e.occurrence_base)
        {
            keys.insert(FeatureReadKey::Feature(id));
        }
    }

    /// Compute the effective rotation angles (1-based member index, offset, radians) for all non-seed occurrences.
    pub fn occurrence_angles(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<Vec<(u32, i64, f64)>, String> {
        let recipe = &self.recipe;
        let angle = recipe
            .angle
            .resolve(parameters)
            .map_err(|e| e.to_string())?;
        if recipe.count == 1 {
            return Ok(Vec::new());
        }
        let increment = angle / spacing_divisor(recipe.spacing, recipe.count);
        let seed = u32::from(recipe.mid_plane) * ((recipe.count - 1) / 2);
        let overrides = irregular_angle_map(&recipe.irregular_members);
        collect_occurrence_angles(recipe, seed, increment, &overrides)
    }

    /// Resolve rotations in element order, skipping the seed. Example: `definition.occurrences(parameters)?`.
    pub fn occurrences(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<Vec<ExtrusionPatternOccurrence>, String> {
        self.occurrences_on_axis(
            parameters,
            ResolvedCircularAxis {
                origin: self.recipe.origin,
                direction: self.recipe.direction,
            },
        )
    }

    /// Resolve rotations using an explicitly resolved axis.
    pub fn occurrences_on_axis(
        &self,
        parameters: &ParameterCollection<u64>,
        axis: ResolvedCircularAxis,
    ) -> Result<Vec<ExtrusionPatternOccurrence>, String> {
        let angles = self.occurrence_angles(parameters)?;
        Ok(angles
            .into_iter()
            .map(|(_, offset, radians)| ExtrusionPatternOccurrence {
                offset: [offset, 0],
                motion: ResolvedBodyMotion::Rotation {
                    origin: axis.origin,
                    direction: axis.direction,
                    radians,
                },
            })
            .collect())
    }
}

fn validate_axis(
    origin: [f64; 3],
    direction: [f64; 3],
    axis_ref: Option<CircularPatternAxisRef>,
) -> Result<(), String> {
    if direction == [0.; 3]
        || origin
            .into_iter()
            .chain(direction)
            .any(|value| !value.is_finite())
    {
        return Err("circular pattern: expected a finite axis with nonzero direction".into());
    }
    if let Some(CircularPatternAxisRef::WorkAxis(id)) = axis_ref
        && id == FeatureId(0)
    {
        return Err("circular pattern work axis FeatureId(0): expected a nonzero work axis".into());
    }
    Ok(())
}

fn validate_optional_point(
    point: Option<CircularPatternPointRef>,
    label: &str,
) -> Result<(), String> {
    match point {
        Some(CircularPatternPointRef::WorkPoint(FeatureId(0))) => Err(format!(
            "circular pattern {label} FeatureId(0): expected a nonzero work point"
        )),
        Some(CircularPatternPointRef::Custom(coords))
            if coords.into_iter().any(|v| !v.is_finite()) =>
        {
            Err(format!(
                "circular pattern {label} {coords:?}: expected finite coordinates"
            ))
        }
        _ => Ok(()),
    }
}

fn validate_irregular_members(members: &[CircularPatternIrregularMember]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for entry in members {
        if entry.member_index == 0 || !entry.angle_radians.is_finite() {
            return Err(format!(
                "circular pattern irregular member {:?}: expected nonzero member index and finite angle",
                entry
            ));
        }
        if !seen.insert(entry.member_index) {
            return Err(format!(
                "circular pattern irregular member {}: duplicate member index",
                entry.member_index
            ));
        }
    }
    Ok(())
}

fn validate_extents(extents: Option<&CircularPatternExtents>) -> Result<Option<FeatureId>, String> {
    let Some(ext) = extents else {
        return Ok(None);
    };
    if !ext.offset_cm.is_finite() {
        return Err(format!(
            "circular pattern extents offset {}: expected finite",
            ext.offset_cm
        ));
    }
    validate_optional_point(ext.occurrence_base, "occurrence_base")?;
    validate_extents_boundary(ext)
}

fn validate_extents_boundary(ext: &CircularPatternExtents) -> Result<Option<FeatureId>, String> {
    let Some(face_key) = &ext.boundary_face else {
        return Ok(None);
    };
    let (_, source) = reference_identity(face_key, 1, "circular pattern boundary face")?;
    if ext.inclusion == CircularPatternInclusion::BasePoint && ext.occurrence_base.is_none() {
        return Err(
            "circular pattern extents: Base Point inclusion requires occurrence base point".into(),
        );
    }
    Ok(Some(source))
}

fn same_irregular(
    a: &[CircularPatternIrregularMember],
    b: &[CircularPatternIrregularMember],
) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.member_index == y.member_index
                && x.angle_radians.to_bits() == y.angle_radians.to_bits()
        })
}

fn same_extents(a: Option<&CircularPatternExtents>, b: Option<&CircularPatternExtents>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => {
            x.boundary_face == y.boundary_face
                && x.offset_cm.to_bits() == y.offset_cm.to_bits()
                && x.inclusion == y.inclusion
                && x.occurrence_base == y.occurrence_base
        }
        _ => false,
    }
}

fn validate_circular_core(recipe: &CircularPatternRecipe) -> Result<(), String> {
    validate_sources(&recipe.sources)?;
    recipe.angle.validate_source().map_err(|c| c.to_string())?;
    if recipe.count == 0 || recipe.suppressed.contains(&0) {
        return Err(
            "circular pattern: expected a positive count and suppression outside the seed".into(),
        );
    }
    Ok(())
}

fn spacing_divisor(spacing: CircularPatternSpacing, count: u32) -> f64 {
    match spacing {
        CircularPatternSpacing::Sweep => f64::from(count),
        CircularPatternSpacing::Between => 1.,
        CircularPatternSpacing::Fitted => f64::from(count - 1),
    }
}

fn irregular_angle_map(members: &[CircularPatternIrregularMember]) -> BTreeMap<u32, f64> {
    members
        .iter()
        .map(|entry| (entry.member_index, entry.angle_radians))
        .collect()
}

fn collect_occurrence_angles(
    recipe: &CircularPatternRecipe,
    seed: u32,
    increment: f64,
    overrides: &BTreeMap<u32, f64>,
) -> Result<Vec<(u32, i64, f64)>, String> {
    let mut results = Vec::new();
    for index in 0..recipe.count {
        if let Some(entry) = occurrence_angle_at(recipe, seed, increment, overrides, index)? {
            results.push(entry);
        }
    }
    Ok(results)
}

struct V1Parts(
    Vec<FeatureId>,
    u32,
    DatumAngle,
    [f64; 3],
    [f64; 3],
    bool,
    CircularPatternSpacing,
    BTreeSet<u64>,
);

fn occurrence_angle_at(
    recipe: &CircularPatternRecipe,
    seed: u32,
    increment: f64,
    overrides: &BTreeMap<u32, f64>,
    index: u32,
) -> Result<Option<(u32, i64, f64)>, String> {
    let member = index + u32::from(index < seed);
    if index == seed || recipe.suppressed.contains(&u64::from(member)) {
        return Ok(None);
    }
    let offset = i64::from(index) - i64::from(seed);
    let rad = overrides
        .get(&member)
        .copied()
        .unwrap_or(increment * offset as f64);
    require_finite_angle(rad, index)?;
    Ok(Some((member, offset, rad)))
}

fn require_finite_angle(rad: f64, index: u32) -> Result<(), String> {
    if !rad.is_finite() {
        return Err(format!(
            "circular pattern element {index}: expected a finite rotation"
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "circular_pattern_tests.rs"]
mod tests;
