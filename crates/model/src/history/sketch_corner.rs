// SPDX-License-Identifier: GPL-2.0-only
#[path = "sketch_fillet.rs"]
mod sketch_fillet;
use super::{DocumentSnapshot, RecipeReservations, sketch_primitive::append_primitive};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{
        PlanarConstraint, Sketch2D, SketchCornerConstruction, SketchCornerSeed, SketchCornerSize,
        SketchEntityId, SketchError, SketchLineEnd, SketchPointInput, SketchPrimitiveCreation,
    },
};
pub use sketch_fillet::{
    SketchArcLineFilletCreation, SketchFilletBlendReport, SketchTFilletCreation,
};

/// A corner seed checked against the caller-provided bound and explicit source endpoints to replace.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchCornerCreation {
    pub lines: [SketchEntityId; 2],
    pub ends: [SketchLineEnd; 2],
    pub size: SketchCornerSize,
    pub construction: bool,
}
/// New blend entity and the persistent virtual corner and trimmed endpoints.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchCornerCreationReport {
    pub entity: SketchEntityId,
    pub points: Vec<SketchEntityId>,
    pub virtual_corners: [SketchEntityId; 2],
    pub trimmed: [SketchEntityId; 2],
    pub far: [SketchEntityId; 2],
}
impl DocumentSnapshot {
    /// Associate a newly authored relation with its blend; example: `snapshot.own_corner_relation(sketch, blend, constraint)?`.
    pub fn own_corner_relation(
        &mut self,
        sketch: DocumentSketchId,
        owner: SketchEntityId,
        constraint: crate::sketch::SketchConstraintId,
    ) -> Result<(), SketchError> {
        let mut geometry = self.sketches.get(sketch)?.geometry().clone();
        geometry.own_relation(owner, constraint)?;
        self.sketches.replace_geometry(sketch, geometry)
    }
    /// Apply one checked corner to an isolated snapshot; example: `snapshot.create_sketch_corner(sketch, &input, ids)?`.
    pub fn create_sketch_corner(
        &mut self,
        sketch: DocumentSketchId,
        input: &SketchCornerCreation,
        constructor: &dyn SketchCornerConstruction,
        residual_bound: f64,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchCornerCreationReport, SketchError> {
        let mut geometry = self.sketches.get(sketch)?.geometry().clone();
        let points = validate_corner_input(&geometry, input)?;
        let seed = constructor
            .construct_corner(points, input.size, residual_bound)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        let report = append_corner(&mut geometry, sketch, input, seed, ids)?;
        self.sketches.replace_geometry(sketch, geometry)?;
        Ok(report)
    }
}
fn validate_corner_input(
    geometry: &Sketch2D,
    input: &SketchCornerCreation,
) -> Result<[[f64; 2]; 3], SketchError> {
    if input.lines[0] == input.lines[1] {
        return Err(SketchError::Definition(format!(
            "corner lines {:?}: expected distinct line identities",
            input.lines
        )));
    }
    let first = corner_line_points(geometry, input.lines[0], input.ends[0])?;
    let second = corner_line_points(geometry, input.lines[1], input.ends[1])?;
    let first_id = corner_point_id(geometry, input.lines[0], input.ends[0])?;
    let second_id = corner_point_id(geometry, input.lines[1], input.ends[1])?;
    if !geometry.points_coincident(first_id, second_id)? {
        return Err(SketchError::Definition(format!(
            "corner endpoints {first_id:?} and {second_id:?}: expected a recorded coincidence or equal positions"
        )));
    }
    Ok([first[0], first[1], second[1]])
}
fn corner_point_id(
    geometry: &Sketch2D,
    line: SketchEntityId,
    end: SketchLineEnd,
) -> Result<SketchEntityId, SketchError> {
    let index = if end == SketchLineEnd::First { 0 } else { 1 };
    Ok(geometry.line(line)?.endpoints[index])
}
fn corner_line_points(
    geometry: &Sketch2D,
    line: SketchEntityId,
    end: SketchLineEnd,
) -> Result<[[f64; 2]; 2], SketchError> {
    let line = geometry.line(line)?;
    let index = if end == SketchLineEnd::First { 0 } else { 1 };
    Ok([
        geometry.point(line.endpoints[index])?.position,
        geometry.point(line.endpoints[1 - index])?.position,
    ])
}
fn append_corner(
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    input: &SketchCornerCreation,
    seed: SketchCornerSeed,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchCornerCreationReport, SketchError> {
    let far = corner_far_points(geometry, input)?;
    let [first, second] = detach_ends(geometry, input, seed, ids)?;
    let corners = [first.previous, second.previous];
    let trimmed = [first.created, second.created];
    let primitive = corner_primitive(input, seed, trimmed);
    let report = append_primitive(geometry, sketch, &primitive, ids)
        .map_err(|e| SketchError::Definition(e.to_string()))?;
    let bounded_lines = !matches!(input.size, SketchCornerSize::ExtendedChamfer(_));
    retain_corner_incidence(
        geometry,
        sketch,
        input.lines,
        corners,
        report.entity,
        bounded_lines,
        ids,
    )?;
    if seed.arc.is_some() {
        add_fillet_tangencies(geometry, sketch, input.lines, report.entity, ids)?;
    }
    Ok(SketchCornerCreationReport {
        entity: report.entity,
        points: report.points,
        virtual_corners: corners,
        trimmed,
        far,
    })
}
fn corner_far_points(
    geometry: &Sketch2D,
    input: &SketchCornerCreation,
) -> Result<[SketchEntityId; 2], SketchError> {
    let mut far = [SketchEntityId(0); 2];
    for (index, value) in far.iter_mut().enumerate() {
        let line = geometry.line(input.lines[index])?;
        let far_index = if input.ends[index] == SketchLineEnd::First {
            1
        } else {
            0
        };
        *value = line.endpoints[far_index];
    }
    Ok(far)
}
fn detach_ends(
    geometry: &mut Sketch2D,
    input: &SketchCornerCreation,
    seed: SketchCornerSeed,
    ids: &mut RecipeReservations<'_>,
) -> Result<[crate::sketch::SketchLineEndpointReport; 2], SketchError> {
    let mut result = Vec::new();
    for i in 0..2 {
        let report = geometry
            .replace_line_endpoint(
                input.lines[i],
                input.ends[i],
                seed.endpoints[i],
                &mut || ids.allocate_sketch_entity(),
            )
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        result.push(report);
    }
    result
        .try_into()
        .map_err(|_| SketchError::Definition("corner endpoint count: expected two".into()))
}
fn corner_primitive(
    input: &SketchCornerCreation,
    seed: SketchCornerSeed,
    trimmed: [SketchEntityId; 2],
) -> SketchPrimitiveCreation {
    let endpoints = trimmed.map(SketchPointInput::Owned);
    if let Some((center, counter_clockwise)) = seed.arc {
        SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New(center),
            endpoints,
            counter_clockwise,
            construction: input.construction,
        }
    } else {
        SketchPrimitiveCreation::Line {
            endpoints,
            construction: input.construction,
            centerline: false,
        }
    }
}
fn retain_corner_incidence(
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    lines: [SketchEntityId; 2],
    corners: [SketchEntityId; 2],
    owner: SketchEntityId,
    bounded_lines: bool,
    ids: &mut RecipeReservations<'_>,
) -> Result<(), SketchError> {
    for i in 0..2 {
        let id = ids
            .allocate_sketch_constraint(sketch)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        geometry.add_constraint(
            id,
            PlanarConstraint::PointOnLine {
                point: corners[i],
                line: lines[i],
            },
        )?;
        if bounded_lines {
            geometry.own_relation(owner, id)?;
        }
    }
    if !geometry.coincidence_path(corners[0], corners[1], &std::collections::BTreeSet::new()) {
        let id = ids
            .allocate_sketch_constraint(sketch)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        geometry.add_constraint(id, PlanarConstraint::Coincident { points: corners })?;
        geometry.own_relation(owner, id)?;
    }
    Ok(())
}
fn add_fillet_tangencies(
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    lines: [SketchEntityId; 2],
    arc: SketchEntityId,
    ids: &mut RecipeReservations<'_>,
) -> Result<(), SketchError> {
    for line in lines {
        let id = ids
            .allocate_sketch_constraint(sketch)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        geometry.add_line_tangent(id, line, arc)?;
        geometry.own_relation(arc, id)?;
    }
    Ok(())
}
