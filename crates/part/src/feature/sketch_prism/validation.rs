// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::collections::BTreeSet;
fn validate_second_taper(definition: &SketchPrismDefinition) -> Result<(), SketchPrismCause> {
    if definition.second_taper.is_some() && !definition.has_second_side() {
        let msg = format!(
            "Extrude Taper B with direction {:?}: expected a distance or an end for each side.",
            definition.direction
        );
        return Err(SketchPrismCause::Definition(msg));
    }
    Ok(())
}

fn validate_tapers(
    definition: &SketchPrismDefinition,
    plane_bounds_only: bool,
    through_all: bool,
) -> Result<(), SketchPrismCause> {
    validate_second_taper(definition)?;
    let non_normal = definition.displacement[..2] != [DatumLength::Constant(0.); 2];
    let bad_mode = (plane_bounds_only && !through_all) || non_normal;
    for source in [definition.taper, definition.second_taper]
        .into_iter()
        .flatten()
    {
        validate_one_taper(source, bad_mode)?;
    }
    Ok(())
}

fn validate_one_taper(source: DatumAngle, bad_mode: bool) -> Result<(), SketchPrismCause> {
    if bad_mode {
        return Err(SketchPrismCause::Definition(
            "Extrude Taper A requires a depth normal to the sketch.".into(),
        ));
    }
    validate_taper_source(source)
}

fn validate_second_depth(definition: &SketchPrismDefinition) -> Result<(), SketchPrismCause> {
    if (definition.direction == SketchPrismDirection::Asymmetric)
        != definition.second_depth.is_some()
    {
        let msg = "asymmetric prism: expected Distance B only for a two-sided sweep".into();
        return Err(SketchPrismCause::Definition(msg));
    }
    if let Some(depth) = definition.second_depth {
        validate_scalar_source(depth, 3)?;
        if let DatumLength::Constant(value) = depth {
            require_second_depth(value)?;
        }
    }
    Ok(())
}

fn validate_distance_sources(definition: &SketchPrismDefinition) -> Result<(), SketchPrismCause> {
    for (axis, source) in definition.displacement.into_iter().enumerate() {
        validate_scalar_source(source, axis)?;
    }
    if let DatumLength::Constant(normal) = definition.displacement[2] {
        definition.validate_normal_source(normal)?;
    }
    validate_second_depth(definition)
}

fn extent_flags(extent: Option<&SketchPrismExtent>) -> (bool, bool, bool, bool) {
    let from_plane = matches!(extent, Some(SketchPrismExtent::DistanceFromPlane { .. }));
    let directional = matches!(extent, Some(SketchPrismExtent::Directional { .. }));
    let through_all = matches!(extent, Some(SketchPrismExtent::ThroughAll { .. }));
    (
        from_plane,
        directional,
        through_all,
        extent.is_some() && !from_plane && !directional,
    )
}

fn validate_sketch_id(sketch: DocumentSketchId) -> Result<(), SketchPrismCause> {
    if sketch.0 == 0 {
        return Err(SketchPrismCause::Definition(format!(
            "sketch {sketch:?}: expected a nonzero source identity"
        )));
    }
    Ok(())
}

pub(super) fn validate_sources(definition: &SketchPrismDefinition) -> Result<(), SketchPrismCause> {
    validate_sketch_id(definition.sketch)?;
    validate_selection(&definition.selection)?;
    let (from_plane, _, through_all, plane_bounds_only) = extent_flags(definition.extent.as_ref());
    if from_plane && definition.displacement[..2] != [DatumLength::Constant(0.); 2] {
        return Err(SketchPrismCause::Definition(
            "prism start plane: expected a sweep normal to the profile".into(),
        ));
    }
    validate_tapers(definition, plane_bounds_only, through_all)?;
    match &definition.extent {
        Some(SketchPrismExtent::Directional { first, second }) => {
            validate_directional_extent(definition, first, second.as_ref())
        }
        _ if plane_bounds_only => validate_plane_extent(definition),
        _ => validate_distance_sources(definition),
    }
}
fn validate_taper_source(source: DatumAngle) -> Result<(), SketchPrismCause> {
    source
        .validate_source()
        .map_err(|cause| SketchPrismCause::Definition(cause.to_string()))?;
    match source.source() {
        DatumLength::Constant(angle) => require_taper_angle(angle),
        DatumLength::Parameter(0) => Err(SketchPrismCause::Definition(
            "Extrude Taper A requires a named angle parameter.".into(),
        )),
        DatumLength::Parameter(_) => Ok(()),
    }
}
pub(super) fn validate_plane_extent(
    definition: &SketchPrismDefinition,
) -> Result<(), SketchPrismCause> {
    if definition.displacement == [DatumLength::Constant(0.); 3]
        && definition.direction == SketchPrismDirection::Positive
        && definition.second_depth.is_none()
    {
        return Ok(());
    }
    Err(SketchPrismCause::Definition(
        "prism plane extent: expected plane bounds without authored distance or direction".into(),
    ))
}
fn validate_directional_mode(definition: &SketchPrismDefinition) -> Result<(), SketchPrismCause> {
    let valid_dir = matches!(
        definition.direction,
        SketchPrismDirection::Positive | SketchPrismDirection::Negative
    );
    if !valid_dir {
        let msg =
            "directional prism extent: expected positive or negative primary direction".into();
        return Err(SketchPrismCause::Definition(msg));
    }
    if definition.displacement != [DatumLength::Constant(0.); 3]
        || definition.second_depth.is_some()
    {
        let msg =
            "directional prism extent: expected bounds inside directional end conditions".into();
        return Err(SketchPrismCause::Definition(msg));
    }
    Ok(())
}

pub(super) fn validate_directional_extent(
    definition: &SketchPrismDefinition,
    first: &ExtrudeEndCondition,
    second: Option<&ExtrudeEndCondition>,
) -> Result<(), SketchPrismCause> {
    validate_directional_mode(definition)?;
    first.validate()?;
    second.map_or(Ok(()), ExtrudeEndCondition::validate)
}
pub(super) fn require_taper_angle(angle: f64) -> Result<(), SketchPrismCause> {
    if angle.abs() < std::f64::consts::FRAC_PI_2 {
        return Ok(());
    }
    Err(SketchPrismCause::Definition(format!(
        "Extrude Taper A must be between -90 and 90 degrees (exclusive), got {}.",
        angle.to_degrees()
    )))
}
pub(super) fn require_second_depth(value: f64) -> Result<(), SketchPrismCause> {
    if value <= 0. || !value.is_finite() {
        return Err(SketchPrismCause::Definition(format!(
            "prism Distance B {value:?}: expected a finite positive length"
        )));
    }
    Ok(())
}
/// Validate one shared directed closed-profile selection before a sweep operation.
/// Example: `validate_selection(&selection)?` before an authored revolve is accepted.
pub(crate) fn validate_selection(selection: &SketchPrismSelection) -> Result<(), SketchPrismCause> {
    let mut used = BTreeSet::new();
    for lines in std::iter::once(&selection.outer).chain(&selection.holes) {
        validate_curve_identities(lines, &mut used)?;
    }
    Ok(())
}
fn validate_curve_identities(
    curves: &[SketchDirectedCurve],
    used: &mut BTreeSet<SketchEntityId>,
) -> Result<(), SketchPrismCause> {
    if curves.is_empty() {
        return Err(SketchPrismCause::Definition(format!(
            "sketch prism boundary {curves:?}: expected at least one directed curve"
        )));
    }
    for directed in curves {
        if directed.curve.0 == 0 || !used.insert(directed.curve) {
            return Err(SketchPrismCause::Definition(format!(
                "sketch prism curve {:?}: expected nonzero identity with one occurrence across all boundaries",
                directed.curve
            )));
        }
    }
    Ok(())
}
fn validate_scalar_source(source: DatumLength, axis: usize) -> Result<(), SketchPrismCause> {
    if source.parameter() == Some(0) {
        return Err(SketchPrismCause::Definition(format!(
            "displacement axis {axis} source {source:?}: expected a nonzero parameter identity"
        )));
    }
    source
        .validate_source()
        .map_err(|cause| SketchPrismCause::Length {
            axis,
            source,
            cause,
        })
}
impl SketchPrismDefinition {
    pub(super) fn validate_normal_source(&self, normal: f64) -> Result<(), SketchPrismCause> {
        if self.direction != SketchPrismDirection::Positive && normal <= 0. {
            return Err(SketchPrismCause::Definition(format!(
                "prism {:?} depth {normal:?}: expected a positive authored distance",
                self.direction
            )));
        }
        if self.direction == SketchPrismDirection::Symmetric && normal / 2. == 0. {
            return Err(SketchPrismCause::Definition(format!(
                "symmetric prism depth {normal:?}: expected a representable half-distance"
            )));
        }
        if normal == 0. {
            return Err(SketchPrismCause::Definition(format!(
                "prism normal displacement {normal:?}: expected nonzero profile-normal displacement"
            )));
        }
        Ok(())
    }
}
