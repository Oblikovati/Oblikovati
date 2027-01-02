// SPDX-License-Identifier: GPL-2.0-only
//! The selections of the surface tools: surfaces, curves, and points in space.
use super::{PanelInput, PickedSketch, datum_link::is_geometry};
use crate::{
    feature::{
        surfacing_feature::sketch2d_curves, work_geometry::WorkPointReference,
        work_point::cloud_anchor::cloud_of_item,
    },
    features::wire_helpers::{
        dto::{decode_wire_ref, resolve_body_selector},
        point_ref,
    },
    kernel::{body_queries::hex_key, prism::named::work_point_queries::face_centroid},
    sketch::{SketchEntityId, SketchPlane},
    surfacing::iso_curve::IsoCurve,
};
use oblikovati_command_core::GeometryKind;
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};

const CURVE: &str = "a curve of a 2D sketch (sketch:<id>/entity/<n>), an edge, or a curve feature";

impl PanelInput<'_> {
    /// The reference keys of surfaces; a surface is a face, or a body for its first face.
    pub(crate) fn surfaces(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.required_picks(id)?;
        let key = |item: &String| match item.starts_with("face:") || item.contains("/face/") {
            true => self.face_key(id, item),
            false => resolve_body_selector(self.part, item, id).map(|key| hex_key(&key)),
        };
        items.iter().map(key).collect()
    }

    /// Curves as `SurfacingEntityRef` values of the API.
    pub(crate) fn curves(&mut self, id: &'static str) -> Result<Vec<Value>, DomainError> {
        let items = self.required_picks(id)?;
        items.iter().map(|item| self.curve(id, item)).collect()
    }

    fn curve(&self, id: &str, item: &str) -> Result<Value, DomainError> {
        let feature = item
            .strip_prefix("feature:")
            .or_else(|| item.strip_prefix("body:"));
        if let Some(number) = feature {
            let number: u64 = number.parse().map_err(|_| self.refuse(id, CURVE))?;
            return Ok(json!({ "featureId": number }));
        }
        if item.starts_with("sketch:") {
            let (sketch, number) = self.curve_number(id, item)?;
            return Ok(json!({ "sketchIndex": sketch.index, "entityId": number }));
        }
        // Only some tools can use a curve inside a surface; the others refuse its name.
        let key = match IsoCurve::parse(item) {
            Some(curve) => curve.map_err(|cause| self.refuse(id, cause))?.to_string(),
            None => self.entity_key(id, item, "edge")?,
        };
        Ok(json!({ "referenceKey": key }))
    }

    /// Edges as keys, and curves of a sketch as `sketch:<id>/entity/<n>`. A field without a
    /// selection gives an empty list.
    pub(crate) fn edge_or_curve_refs(
        &mut self,
        id: &'static str,
    ) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        let reference = |item: &String| match item.starts_with("sketch:") {
            true => self.curve_number(id, item).map(|_| item.clone()),
            false => self.entity_key(id, item, "edge"),
        };
        items.iter().map(reference).collect()
    }

    /// Edges as keys, and isoparametric curves of a surface as `iso:<u or v>:<fraction>:<key>`.
    pub(crate) fn edges_or_iso(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.required_picks(id)?;
        let reference = |item: &String| match IsoCurve::parse(item) {
            Some(curve) => curve
                .map(|curve| curve.to_string())
                .map_err(|cause| self.refuse(id, cause)),
            None => self.entity_key(id, item, "edge"),
        };
        items.iter().map(reference).collect()
    }

    /// The sketch and the number of a curve, as the surface tools of the API count them.
    pub(crate) fn curve_number(
        &self,
        id: &str,
        item: &str,
    ) -> Result<(PickedSketch, usize), DomainError> {
        let refuse = || self.refuse(id, CURVE);
        let pick = self.sketch_pick(id, item)?;
        let entity = match pick.item {
            Some((kind, number)) if kind == "entity" => SketchEntityId(number),
            _ => return Err(refuse()),
        };
        let sketch = self.doc.sketches().get(pick.sketch.id);
        let sketch = sketch.map_err(|_| refuse())?;
        let curves = sketch2d_curves(sketch.geometry(), SketchPlane::xy());
        let curves = curves.map_err(|cause| self.refuse(id, cause))?;
        let number = curves.iter().position(|(curve, _)| *curve == entity);
        Ok((pick.sketch, number.ok_or_else(refuse)?))
    }

    /// The arguments for one profile or curve of a sketch, or nothing for a selection of edges.
    pub(crate) fn sketch_profile(
        &mut self,
        id: &'static str,
    ) -> Result<Option<Value>, DomainError> {
        let items = self.required_picks(id)?;
        if !items.iter().any(|item| item.starts_with("sketch:")) {
            return Ok(None);
        }
        let [item] = items.as_slice() else {
            return Err(self.refuse(id, "edges, or one profile or curve of a sketch"));
        };
        let pick = self.sketch_pick(id, item)?;
        let mut args = json!({ "sketchIndex": pick.sketch.index, "profileIndex": 0 });
        match pick.item {
            None => {}
            Some((kind, number)) if kind == "profile" => args["profileIndex"] = json!(number),
            Some(_) => args["curve"] = self.curve(id, item)?,
        }
        Ok(Some(args))
    }

    /// Points in space, in cm. An item is a datum point or the coordinates `x,y,z`.
    pub(crate) fn points(&mut self, id: &'static str) -> Result<Vec<[f64; 3]>, DomainError> {
        let items = self.picks(id)?;
        items.iter().map(|item| self.point(id, item)).collect()
    }

    /// The middles of selected triangles of a mesh, in cm. An item is a face, or a place of a feature
    /// that exists.
    pub(crate) fn triangle_places(
        &mut self,
        id: &'static str,
    ) -> Result<Vec<[f64; 3]>, DomainError> {
        let items = self.picks(id)?;
        let place = |item: &String| match item.contains(',') {
            true => self.point(id, item),
            false => self.face_middle(id, item),
        };
        items.iter().map(place).collect()
    }

    fn face_middle(&self, id: &str, item: &str) -> Result<[f64; 3], DomainError> {
        let key = decode_wire_ref(&self.face_key(id, item)?, id)?;
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let mut bodies = self.part.evaluation().ordered_bodies();
        let face = bodies.find_map(|body| body.native_face(scope, guid, &key).ok());
        let face = face.ok_or_else(|| self.refuse(id, "a face that the part has now"))?;
        face_centroid(face).map_err(|cause| self.refuse(id, cause))
    }

    /// The size of an angle in degrees, which is more than zero.
    pub(crate) fn angle_deg(&mut self, id: &'static str) -> Result<f64, DomainError> {
        let text = self.expression(id)?;
        let size = self.evaluate(id, &text)?;
        let degrees = match size.dimension {
            Dimension::Angle => size.value.to_degrees(),
            _ => size.value,
        };
        match degrees > 0.0 {
            true => Ok(degrees),
            false => Err(self.refuse(id, "an angle of more than zero")),
        }
    }

    pub(super) fn point(&self, id: &str, item: &str) -> Result<[f64; 3], DomainError> {
        if let Some((cloud, index)) = cloud_of_item(item) {
            let anchor = self.doc.cloud_anchor(cloud, index)?;
            return anchor.resolve().map_err(|cause| self.refuse(id, cause));
        }
        if item.contains(',') {
            return point_of_text(item).ok_or_else(|| self.refuse(id, "x,y,z in cm"));
        }
        if is_geometry(item, GeometryKind::Vertex) {
            return self.vertex_place(id, item);
        }
        match point_ref(item).map_err(|cause| self.refuse(id, cause))? {
            WorkPointReference::Origin => Ok([0.0; 3]),
            WorkPointReference::Feature(point) => self.part.datum_point(point),
        }
    }
}

/// The start of a place that stays where it is. A click on a vertex gives only its coordinates,
/// thus a stored place at a vertex needs a different text (#4432).
const FIXED_PLACE: &str = "fixed:";

/// The text of a stored place; example: `fixed_point_text([1.0, 0.0, 2.5])` is `fixed:1,0,2.5`.
pub(crate) fn fixed_point_text(point: [f64; 3]) -> String {
    format!("{FIXED_PLACE}{}", point_text(point))
}

/// The point of a text such as `1,0,2.5`, in centimeters.
pub(crate) fn point_of_text(text: &str) -> Option<[f64; 3]> {
    let text = text.strip_prefix(FIXED_PLACE).unwrap_or(text);
    let numbers = text.split(',').map(|text| text.trim().parse::<f64>().ok());
    let point = <[f64; 3]>::try_from(numbers.collect::<Option<Vec<_>>>()?).ok()?;
    point.iter().all(|value| value.is_finite()).then_some(point)
}

/// The text of a point that [`PanelInput::points`] reads.
pub(crate) fn point_text(point: [f64; 3]) -> String {
    point.map(|value| value.to_string()).join(",")
}
