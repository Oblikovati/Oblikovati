// SPDX-License-Identifier: GPL-2.0-only
//! The exact geometry that a reference of an assembly names on an evaluated part (#4380).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    feature::work_axis::WorkAxisLine,
    kernel::{ReferenceShape, body_queries::decode_hex_key},
};
use oblikovati_foundation::{DatumFeatureId, DomainError};

impl EvaluatedPart {
    /// Read the geometry of `entity`: the reference key of a face, an edge, or a vertex, or a work
    /// feature such as `plane/4`, `axis/5`, `point/6`, or `ucs/7/xy`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.reference_shape("no such face").is_err());
    /// ```
    pub fn reference_shape(&self, entity: &str) -> Result<ReferenceShape, DomainError> {
        if let Some((kind, number)) = entity.split_once('/') {
            return self.work_feature_shape(entity, kind, number);
        }
        let key = decode_hex_key(entity).map_err(|cause| not_found(entity, &cause))?;
        let mut last = "the part has no body".to_owned();
        for body in self.evaluation().ordered_bodies() {
            match body.reference_shape(self.scope(), self.document_guid(), &key) {
                Ok(shape) => return Ok(shape),
                Err(cause) => last = cause,
            }
        }
        Err(not_found(entity, &last))
    }

    fn work_feature_shape(
        &self,
        entity: &str,
        kind: &str,
        number: &str,
    ) -> Result<ReferenceShape, DomainError> {
        if kind == "ucs" {
            return self.ucs_feature_shape(entity, number);
        }
        let id = parse_datum_id(entity, number)?;
        let found = match kind {
            "plane" => self.datum_plane(id).map(plane_reference_shape),
            "axis" => self.datum_axis(id).map(axis_reference_shape),
            "point" => self.datum_point(id).map(|at| ReferenceShape::Point { at }),
            _ => return Err(not_found(entity, "unknown kind of work feature")),
        };
        found.map_err(|cause| not_found(entity, &cause.to_string()))
    }

    fn ucs_feature_shape(&self, entity: &str, rest: &str) -> Result<ReferenceShape, DomainError> {
        let (number, part) = rest
            .split_once('/')
            .ok_or_else(|| not_found(entity, "expected ucs/<id>/<plane|axis|point>"))?;
        let id = parse_datum_id(entity, number)?;
        let ucs = self
            .datum_ucs(id)
            .map_err(|cause| not_found(entity, &cause.to_string()))?;
        ucs_subentity_shape(ucs, part).map_err(|cause| not_found(entity, &cause))
    }
}

fn ucs_subentity_shape(
    ucs: crate::feature::ucs::ResolvedUcs,
    part: &str,
) -> Result<ReferenceShape, String> {
    match part {
        "xy" | "plane/xy" => ucs.xy_plane().map(plane_reference_shape),
        "yz" | "plane/yz" => ucs.yz_plane().map(plane_reference_shape),
        "xz" | "plane/xz" => ucs.xz_plane().map(plane_reference_shape),
        "axis/x" => ucs.x_axis().map(axis_reference_shape),
        "axis/y" => ucs.y_axis().map(axis_reference_shape),
        "axis/z" => ucs.z_axis().map(axis_reference_shape),
        "point/center" => Ok(ReferenceShape::Point {
            at: ucs.center_point(),
        }),
        _ => Err("unknown UCS sub-entity".into()),
    }
}

fn axis_reference_shape(line: WorkAxisLine) -> ReferenceShape {
    ReferenceShape::Line {
        at: line.origin(),
        along: line.direction(),
    }
}

fn parse_datum_id(entity: &str, number: &str) -> Result<DatumFeatureId, DomainError> {
    number
        .parse()
        .map(DatumFeatureId)
        .map_err(|cause| not_found(entity, &cause.to_string()))
}

fn plane_reference_shape(plane: crate::sketch::SketchPlane) -> ReferenceShape {
    let recipe = plane.recipe();
    ReferenceShape::Plane {
        at: recipe.origin,
        normal: plane.normal(),
        across: recipe.x_axis,
    }
}

fn not_found(entity: &str, cause: &str) -> DomainError {
    let expected = "expected a flat, cylindrical, or spherical face, a straight or circular edge, \
                    a vertex, or a work feature";
    eval_err("reference", format!("{entity:?}: {expected} ({cause})"))
}
