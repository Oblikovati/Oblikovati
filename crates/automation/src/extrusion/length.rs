// SPDX-License-Identifier: GPL-2.0-only
//! Length inputs for Extrude and shared scalar feature validation.
use super::*;
use oblikovati_model::expression::Expression;

pub(super) fn distance(snapshot: &DocumentSnapshot, source: &str) -> Result<DatumLength, Error> {
    extrusion_length(snapshot, source, "extrude distance")
}

pub(super) fn parse_taper(
    snapshot: &DocumentSnapshot,
    raw: &str,
) -> Result<(Option<DatumAngle>, Option<String>), Error> {
    let taper = (!raw.trim().is_empty())
        .then(|| crate::move_body::angle(snapshot, raw, "Extrude Taper A"))
        .transpose()?;
    let owned = taper
        .filter(|angle| angle.parameter_id().is_none())
        .map(|_| raw.trim().to_owned());
    Ok((taper, owned))
}
/// Validate an authored extrusion expression. Creation stores compound expressions
/// on a feature-owned scalar so they keep their reads on upstream parameters.
pub(crate) fn extrusion_length(
    snapshot: &DocumentSnapshot,
    source: &str,
    label: &str,
) -> Result<DatumLength, Error> {
    let parameters = &snapshot.parameters;
    if parameters.find(source.trim()).is_some() {
        return positive_length(snapshot, source, label);
    }
    let quantity = parameters
        .evaluate_scalar_expression(source, Dimension::Length)
        .map_err(api_error)?;
    require_positive(quantity.value, quantity.dimension, source, label)?;
    Ok(DatumLength::Constant(quantity.value))
}

pub(crate) fn positive_length(
    snapshot: &DocumentSnapshot,
    source: &str,
    label: &str,
) -> Result<DatumLength, Error> {
    let length = finite_length(snapshot, source, label)?;
    let quantity = length.resolve(&snapshot.parameters).map_err(api_error)?;
    require_positive(quantity, Dimension::Length, source, label)?;
    Ok(length)
}
pub(crate) fn finite_length(
    snapshot: &DocumentSnapshot,
    source: &str,
    label: &str,
) -> Result<DatumLength, Error> {
    let parameters = &snapshot.parameters;
    let text = source.trim();
    if let Some(id) = parameters.find(text) {
        let quantity = parameters.model_value(id).map_err(api_error)?;
        require_finite_length(quantity.value, quantity.dimension, source, label)?;
        return Ok(DatumLength::Parameter(id));
    }
    let expression = Expression::parse(text, parameters.units()).map_err(api_error)?;
    if !expression.references().is_empty() {
        return Err(Error(format!(
            "{label} {source:?}: expected a parameter name or a reference-free length expression"
        )));
    }
    let mut quantity = expression.evaluate().map_err(api_error)?;
    if quantity.dimension == Dimension::Unitless {
        quantity = parameters
            .units()
            .from_preferred(quantity.value, Dimension::Length);
    }
    require_finite_length(quantity.value, quantity.dimension, source, label)?;
    Ok(DatumLength::Constant(quantity.value))
}
/// Check an extrusion expression with the same rules as feature creation.
/// Example: `validate_extrude_distance(&snapshot, "10 mm")?`.
pub fn validate_extrude_distance(snapshot: &DocumentSnapshot, source: &str) -> Result<(), Error> {
    distance(snapshot, source).map(|_| ())
}
/// Evaluate the current distance in database units using the feature's expression rules.
pub fn evaluated_extrude_distance(snapshot: &DocumentSnapshot, source: &str) -> Result<f64, Error> {
    distance(snapshot, source)?
        .resolve(&snapshot.parameters)
        .map_err(api_error)
}
fn require_positive(
    value: f64,
    dimension: Dimension,
    source: &str,
    label: &str,
) -> Result<(), Error> {
    require_finite_length(value, dimension, source, label)?;
    if value <= 0. {
        return Err(Error(format!(
            "{label} {source:?} resolved to {value:?} {dimension:?}: expected a finite positive length"
        )));
    }
    Ok(())
}
fn require_finite_length(
    value: f64,
    dimension: Dimension,
    source: &str,
    label: &str,
) -> Result<(), Error> {
    if dimension != Dimension::Length || !value.is_finite() {
        return Err(Error(format!(
            "{label} {source:?} resolved to {value:?} {dimension:?}: expected a finite length"
        )));
    }
    Ok(())
}

pub(crate) fn parse_thin_feature_fields(
    snapshot: &DocumentSnapshot,
    thin_thickness: &str,
    wall_thickness: &str,
    thin_direction: &str,
    thin_thickness2: &str,
) -> Result<Option<oblikovati_model::feature::thin_feature::ThinFeatureSpec>, Error> {
    use oblikovati_model::feature::thin_feature::{ThinFeatureDirection, ThinFeatureSpec};
    let primary_raw = if !thin_thickness.trim().is_empty() {
        thin_thickness.trim()
    } else {
        wall_thickness.trim()
    };
    if primary_raw.is_empty() {
        return validate_no_orphan_thin_fields(thin_direction, thin_thickness2);
    }
    let thickness = extrusion_length(snapshot, primary_raw, "thinThickness")?;
    let direction = ThinFeatureDirection::parse(thin_direction).map_err(Error)?;
    let thickness2 = (!thin_thickness2.trim().is_empty())
        .then(|| extrusion_length(snapshot, thin_thickness2.trim(), "thinThickness2"))
        .transpose()?;
    let spec = ThinFeatureSpec {
        thickness,
        direction,
        thickness2,
    };
    spec.validate_sources().map_err(Error)?;
    Ok(Some(spec))
}

fn validate_no_orphan_thin_fields(
    thin_direction: &str,
    thin_thickness2: &str,
) -> Result<Option<oblikovati_model::feature::thin_feature::ThinFeatureSpec>, Error> {
    if !thin_direction.trim().is_empty() || !thin_thickness2.trim().is_empty() {
        return Err(Error(
            "thinDirection/thinThickness2: expected thinThickness to be specified".into(),
        ));
    }
    Ok(None)
}

pub(crate) fn parse_thin_feature_json(
    snapshot: &DocumentSnapshot,
    raw: Option<&serde_json::Value>,
) -> Result<Option<oblikovati_model::feature::thin_feature::ThinFeatureSpec>, Error> {
    let field = |key: &str| {
        raw.and_then(|v| v.get(key))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
    };
    parse_thin_feature_fields(
        snapshot,
        field("thinThickness"),
        field("wallThickness"),
        field("thinDirection"),
        field("thinThickness2"),
    )
}

pub(super) fn apply_thin_feature(
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    definition: SketchPrismDefinition,
) -> Result<SketchPrismDefinition, Error> {
    let Some(thin) = parse_thin_feature_fields(
        snapshot,
        &input.thin_thickness,
        &input.wall_thickness,
        &input.thin_direction,
        &input.thin_thickness2,
    )?
    else {
        return Ok(definition);
    };
    definition.with_thin_feature(Some(thin)).map_err(api_error)
}

pub(super) fn resolve_extrude_selections(
    snapshot: &DocumentSnapshot,
    backend: &dyn ExtrudeRegionAccess,
    sketch: DocumentSketchId,
    indices: &[usize],
    datums: Option<&WorkGeometryEvaluation>,
    has_thin: bool,
) -> Result<Vec<SketchPrismSelection>, Error> {
    match backend.regions(snapshot, sketch, indices, datums) {
        Ok(selections) => Ok(selections),
        Err(err) if !has_thin => Err(Error(err)),
        Err(_) => indices
            .iter()
            .map(|&idx| resolve_open_sketch_profile(snapshot, sketch, idx, None, "extrude"))
            .collect(),
    }
}

pub(crate) fn resolve_open_sketch_profile(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    profile_index: usize,
    exclude: Option<oblikovati_model::sketch::SketchEntityId>,
    label: &str,
) -> Result<SketchPrismSelection, Error> {
    let sk = snapshot.sketches.get(sketch).map_err(api_error)?;
    let chains = oblikovati_martensite::discover_open_sketch_chains(sk.geometry(), exclude);
    chains.into_iter().nth(profile_index).ok_or_else(|| {
        Error(format!(
            "{label} profileIndex {profile_index}: expected a closed region or open sketch chain"
        ))
    })
}
