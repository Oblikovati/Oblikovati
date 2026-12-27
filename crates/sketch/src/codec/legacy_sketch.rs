// SPDX-License-Identifier: GPL-2.0-only
//! Isolated conversion of legacy sketch recipes. This does not migrate or open a package.
mod source;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    sketch::{
        DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
        SketchPlane,
    },
};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::{ParameterCodec, RestoredParameters};
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};
use source::{LegacyConstraint, LegacyDimension, LegacyEntity, LegacyPoint, LegacySketch};
use std::collections::{BTreeMap, BTreeSet};

/// An isolated candidate; feature conversion and atomic package migration are still required.
#[derive(Debug)]
pub struct LegacySketchCandidate {
    pub sketches: DocumentSketches,
    pub parameters: RestoredParameters,
    /// Saved order stamps; zero means the legacy source did not retain an order.
    pub creation_sequences: Vec<(DocumentSketchId, u64)>,
}

/// Convert supported legacy sketches without changing or adopting the source package.
pub(crate) fn prepare_legacy_sketch_candidate(
    package: &RawDocumentPackage,
) -> Result<LegacySketchCandidate, PackageCodecError> {
    let rows = parse_legacy_sketch_rows(package)?;
    let mut candidate = LegacySketchCandidate {
        sketches: DocumentSketches::default(),
        parameters: ParameterCodec::restore_document_parameters(package)?,
        creation_sequences: Vec::new(),
    };
    let claimed = preflight_dimension_owners(&candidate, &rows)?;
    for row in rows {
        append_sketch(&mut candidate, row, &claimed)?;
    }
    Ok(candidate)
}

fn parse_legacy_sketch_rows(
    package: &RawDocumentPackage,
) -> Result<Vec<LegacySketch>, PackageCodecError> {
    let model = package.root().get("model");
    if model.and_then(|m| m.get("planarSketches")).is_some() {
        return Err(failure(
            "model.planarSketches is present; expected an unmigrated legacy model",
        ));
    }
    match model.and_then(|m| m.get("sketches")) {
        None | Some(serde_yaml_ng::Value::Null) => Ok(Vec::new()),
        Some(value) => serde_yaml_ng::from_value(value.clone()).map_err(failure),
    }
}
fn failure(error: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!(
        "legacy model.sketches: expected a supported, lossless sketch recipe: {error}"
    ))
}
fn append_sketch(
    candidate: &mut LegacySketchCandidate,
    row: LegacySketch,
    claimed: &BTreeMap<String, u64>,
) -> Result<(), PackageCodecError> {
    let plane = legacy_plane(&row.plane)?;
    let mut geom = legacy_geometry(row.points, row.entities)?;
    append_constraints(
        candidate,
        &mut geom,
        row.constraints,
        row.dimensions,
        claimed,
    )?;
    register_legacy_sketch(
        candidate,
        DocumentSketchId(row.id),
        &row.name,
        row.seq,
        plane,
        geom,
    )
}

fn register_legacy_sketch(
    candidate: &mut LegacySketchCandidate,
    id: DocumentSketchId,
    name: &str,
    seq: u64,
    plane: SketchPlane,
    geometry: Sketch2D,
) -> Result<(), PackageCodecError> {
    candidate
        .sketches
        .add(id, name, plane, geometry)
        .map_err(failure)?;
    candidate.creation_sequences.push((id, seq));
    Ok(())
}

fn legacy_geometry(
    points: Vec<LegacyPoint>,
    entities: Vec<LegacyEntity>,
) -> Result<Sketch2D, PackageCodecError> {
    let mut geometry = legacy_points(points)?;
    for entity in entities {
        append_entity(&mut geometry, entity)?;
    }
    Ok(geometry)
}

fn legacy_plane(plane: &source::LegacyPlane) -> Result<SketchPlane, PackageCodecError> {
    SketchPlane::new(plane.origin, plane.x_axis, plane.y_axis, Default::default()).map_err(failure)
}
fn legacy_points(points: Vec<LegacyPoint>) -> Result<Sketch2D, PackageCodecError> {
    let mut geometry = Sketch2D::default();
    for point in points {
        let id = SketchEntityId(point.id);
        if point.standalone {
            geometry.add_point(id, [point.x, point.y])
        } else {
            geometry.add_defining_point(id, [point.x, point.y])
        }
        .map_err(failure)?;
        geometry
            .set_center_point(id, point.center_point)
            .map_err(failure)?;
    }
    Ok(geometry)
}
fn append_constraints(
    candidate: &mut LegacySketchCandidate,
    geometry: &mut Sketch2D,
    relations: Vec<LegacyConstraint>,
    dimensions: Vec<LegacyDimension>,
    claimed_parameters: &BTreeMap<String, u64>,
) -> Result<(), PackageCodecError> {
    let mut number = 0_u64;
    for relation in relations {
        number += 1;
        append_relation(geometry, number, relation)?;
    }
    for dimension in dimensions {
        number += 1;
        append_dimension(candidate, geometry, number, dimension, claimed_parameters)?;
    }
    Ok(())
}
fn pair(kind: &str, ids: Vec<u64>) -> Result<[SketchEntityId; 2], PackageCodecError> {
    let ids: [u64; 2] = ids
        .try_into()
        .map_err(|ids| failure(format!("{kind} operands {ids:?}: expected two point IDs")))?;
    Ok(ids.map(SketchEntityId))
}
fn append_entity(geometry: &mut Sketch2D, entity: LegacyEntity) -> Result<(), PackageCodecError> {
    if entity.kind != "line" {
        return Err(failure(format!(
            "entity kind {:?}: expected a supported line",
            entity.kind
        )));
    }
    let id = SketchEntityId(entity.id);
    geometry
        .add_line(id, pair("line", entity.points)?)
        .map_err(failure)?;
    geometry
        .set_curve_construction(&[id], entity.construction)
        .map_err(failure)?;
    geometry
        .set_line_centerline(id, entity.centerline)
        .map_err(failure)?;
    Ok(())
}
fn append_relation(
    geometry: &mut Sketch2D,
    number: u64,
    item: LegacyConstraint,
) -> Result<(), PackageCodecError> {
    let relation = decode_legacy_relation(geometry, item)?;
    geometry
        .add_constraint(SketchConstraintId(number), relation)
        .map_err(failure)
}

fn decode_legacy_relation(
    geometry: &Sketch2D,
    item: LegacyConstraint,
) -> Result<PlanarConstraint, PackageCodecError> {
    match item.kind.as_str() {
        "fix" => fixed_point(geometry, item.points),
        "horizontal" => Ok(PlanarConstraint::Horizontal {
            points: pair("horizontal", item.points)?,
        }),
        "vertical" => Ok(PlanarConstraint::Vertical {
            points: pair("vertical", item.points)?,
        }),
        "coincident" => Ok(PlanarConstraint::Coincident {
            points: pair("coincident", item.points)?,
        }),
        other => Err(failure(format!(
            "constraint kind {other:?}: expected a supported point relation"
        ))),
    }
}
fn fixed_point(geometry: &Sketch2D, ids: Vec<u64>) -> Result<PlanarConstraint, PackageCodecError> {
    let [id]: [u64; 1] = ids
        .try_into()
        .map_err(|ids| failure(format!("fix operands {ids:?}: expected one point ID")))?;
    let point = geometry
        .read_index()
        .point(SketchEntityId(id))
        .map_err(failure)?;
    Ok(PlanarConstraint::Fix {
        point: point.id,
        position: point.position,
    })
}
fn append_dimension(
    candidate: &mut LegacySketchCandidate,
    geometry: &mut Sketch2D,
    number: u64,
    dim: LegacyDimension,
    claimed: &BTreeMap<String, u64>,
) -> Result<(), PackageCodecError> {
    let relation = decode_legacy_dimension(candidate, dim, claimed)?;
    geometry
        .add_constraint(SketchConstraintId(number), relation)
        .map_err(failure)
}

fn decode_legacy_dimension(
    candidate: &mut LegacySketchCandidate,
    dim: LegacyDimension,
    claimed: &BTreeMap<String, u64>,
) -> Result<PlanarConstraint, PackageCodecError> {
    if dim.kind != "distance" {
        return Err(failure(format!(
            "dimension kind {:?}: expected distance",
            dim.kind
        )));
    }
    let measure = distance_measure(&dim.orientation)?;
    let parameter = resolve_dimension_parameter(candidate, &dim, claimed)?;
    let points = pair("distance", dim.points)?;
    Ok(PlanarConstraint::Distance {
        points,
        measure,
        parameter,
    })
}

fn resolve_dimension_parameter(
    candidate: &mut LegacySketchCandidate,
    dimension: &LegacyDimension,
    claimed_parameters: &BTreeMap<String, u64>,
) -> Result<u64, PackageCodecError> {
    if let Some(name) = &dimension.parameter_name {
        return claimed_parameters.get(name).copied().ok_or_else(|| {
            failure(format!(
                "dimension parameter {name:?}: expected a preflighted owner"
            ))
        });
    }
    dimension_parameter(candidate, &dimension.expression)
}
fn preflight_dimension_owners(
    candidate: &LegacySketchCandidate,
    sketches: &[LegacySketch],
) -> Result<BTreeMap<String, u64>, PackageCodecError> {
    let (mut names, mut ids, mut unnamed) = (BTreeMap::new(), BTreeSet::new(), false);
    for dim in sketches.iter().flat_map(|s| &s.dimensions) {
        if let Some(name) = &dim.parameter_name {
            let id = named_dimension_parameter(candidate, dim, name, &mut ids)?;
            names.insert(name.clone(), id);
        } else {
            unnamed = true;
        }
    }
    if unnamed && !names.is_empty() {
        return Err(failure(
            "dimension parameter names: expected all or no dimensions to name an owner",
        ));
    }
    Ok(names)
}
fn named_dimension_parameter(
    candidate: &LegacySketchCandidate,
    dim: &LegacyDimension,
    name: &str,
    claims: &mut BTreeSet<u64>,
) -> Result<u64, PackageCodecError> {
    let invalid = || invalid_named_dimension(name, &dim.expression);
    let params = &candidate.parameters.parameters;
    let id = params.find(name).ok_or_else(invalid)?;
    let state = params.get(id).ok_or_else(invalid)?;
    let is_len = state
        .current_value()
        .is_some_and(|v| v.dimension == Dimension::Length);
    let ok = params.validate_owned_scalar(id).is_ok()
        && state.source == dim.expression
        && claims.insert(id)
        && is_len;
    ok.then_some(id).ok_or_else(invalid)
}

fn invalid_named_dimension(name: &str, expression: &str) -> PackageCodecError {
    failure(format!(
        "dimension parameter {name:?}: expected a uniquely owned model parameter with expression {expression:?}"
    ))
}
fn distance_measure(orientation: &str) -> Result<DistanceMeasure, PackageCodecError> {
    match orientation {
        "" | "aligned" => Ok(DistanceMeasure::Aligned),
        "horizontal" => Ok(DistanceMeasure::Horizontal),
        "vertical" => Ok(DistanceMeasure::Vertical),
        other => Err(failure(format!(
            "distance orientation {other:?}: expected aligned, horizontal, or vertical"
        ))),
    }
}
fn dimension_parameter(
    candidate: &mut LegacySketchCandidate,
    expression: &str,
) -> Result<u64, PackageCodecError> {
    let parameter = candidate.parameters.ids.allocate().map_err(failure)?;
    let params = &mut candidate.parameters.parameters;
    params
        .insert_auto_model(parameter, expression)
        .map_err(failure)?;
    let state = params
        .get(parameter)
        .ok_or_else(|| failure(format!("dimension parameter {parameter}: missing state")))?;
    require_resolved_length(expression, state)?;
    Ok(parameter)
}

fn require_resolved_length(
    expression: &str,
    state: &oblikovati_parameters::ParameterState<u64>,
) -> Result<(), PackageCodecError> {
    if !state
        .current_value()
        .is_some_and(|v| v.dimension == Dimension::Length)
    {
        return Err(failure(format!(
            "dimension expression {expression:?} has {:?}: expected a resolved length",
            state.health
        )));
    }
    Ok(())
}
