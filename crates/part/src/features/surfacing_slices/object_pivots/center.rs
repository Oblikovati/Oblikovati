// SPDX-License-Identifier: GPL-2.0-only
//! The center of an object for its pivots.
use super::super::object_copy::ObjectSource;
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::non_parametric_base::{BrepBodyModel, BrepCurveModel, BrepFaceModel},
    features::{wire_ext::body_key_and_topo, wire_helpers::wire_err},
    kernel::{NamedSolid, body_queries::hex_key},
    vec3,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

const LABEL: &str = "center of an object";

/// The mean of the CVs, each with its weight.
pub(super) const CV_CENTROID: &str = "CV Centroid";
/// The middle of the box around the CVs.
pub(super) const CV_BOX: &str = "CV Bounding Box";
/// The middle of the box around the visible geometry.
pub(super) const GEOMETRY_BOX: &str = "Geometry Bounding Box";

/// A CV and its weight.
type WeightedCv = ([f64; 3], f64);

impl EvaluatedPart {
    /// The methods of `object_center`. The first one is the usual one.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_part::EvaluatedPart::CENTERS[0], "CV Centroid");
    /// ```
    pub const CENTERS: [&str; 3] = [CV_CENTROID, CV_BOX, GEOMETRY_BOX];

    /// The center in cm of the body number `body`. The boxes are along the axes of the part.
    ///
    /// # Example
    /// ```ignore
    /// let middle = evaluated.object_center(&doc, 0, "CV Bounding Box")?;
    /// ```
    pub fn object_center(
        &self,
        doc: &PartDocument,
        body: usize,
        method: &str,
    ) -> Result<[f64; 3], DomainError> {
        let found = self.evaluation().ordered_bodies().nth(body);
        let found = found.ok_or_else(|| wire_err(LABEL, format!("a body number, got {body}")))?;
        match method {
            CV_CENTROID => Ok(centroid(&self.cvs_of(doc, found)?)),
            CV_BOX => Ok(box_middle(&self.cvs_of(doc, found)?)),
            GEOMETRY_BOX => self.geometry_middle(found),
            _ => Err(wire_err(
                format!("{LABEL} by {method:?}"),
                format!("one of {:?}", Self::CENTERS),
            )),
        }
    }

    fn geometry_middle(&self, body: &NamedSolid) -> Result<[f64; 3], DomainError> {
        let all = body.bounding_box(self.scope(), self.document_guid());
        let all = all.map_err(|cause| wire_err(LABEL, cause))?;
        Ok(std::array::from_fn(|axis| {
            (all[axis] + all[axis + 3]) / 2.0
        }))
    }

    fn cvs_of(
        &self,
        doc: &PartDocument,
        body: &NamedSolid,
    ) -> Result<Vec<WeightedCv>, DomainError> {
        let (key, _) = body_key_and_topo(body, self, LABEL)?;
        let selector = SurfacingEntityRef {
            reference_key: hex_key(key),
            ..Default::default()
        };
        let hint = |cause| wire_err(LABEL, format!("{cause}; use {GEOMETRY_BOX} for a solid"));
        let source = ObjectSource::of((doc, self), &selector, LABEL);
        let cvs = cvs(&source.map_err(hint)?.into_body());
        let without_cvs = || wire_err(LABEL, format!("an object with CVs; use {GEOMETRY_BOX}"));
        let cvs = (!cvs.is_empty()).then_some(cvs);
        cvs.ok_or_else(without_cvs)
    }
}

/// The CVs of the surfaces, or those of the curves of an object without a surface.
fn cvs(body: &BrepBodyModel) -> Vec<WeightedCv> {
    match body.faces.is_empty() {
        true => body
            .edges
            .iter()
            .flat_map(|it| curve_cvs(&it.curve))
            .collect(),
        false => body.faces.iter().flat_map(face_cvs).collect(),
    }
}

fn curve_cvs(curve: &BrepCurveModel) -> Vec<WeightedCv> {
    let Some(spline) = &curve.bspline else {
        return Vec::new();
    };
    let poles = spline.poles.iter().map(|it| [it.x, it.y, it.z]);
    weighted(poles, spline.weights.as_deref())
}

fn face_cvs(face: &BrepFaceModel) -> Vec<WeightedCv> {
    let Some(spline) = &face.surface.bspline else {
        return Vec::new();
    };
    let poles = spline.poles.iter().map(|it| [it.x, it.y, it.z]);
    weighted(poles, spline.weights.as_deref())
}

/// A spline that is not rational has no weights.
pub(super) fn weighted(
    poles: impl Iterator<Item = [f64; 3]>,
    weights: Option<&[f64]>,
) -> Vec<WeightedCv> {
    let weights = weights.unwrap_or_default().iter().copied();
    let weights = weights.chain(std::iter::repeat(1.0));
    poles.zip(weights).collect()
}

pub(super) fn centroid(cvs: &[WeightedCv]) -> [f64; 3] {
    let total: f64 = cvs.iter().map(|(_, weight)| weight).sum();
    let add = |sum, (at, weight): &WeightedCv| vec3::add(sum, vec3::scale(*at, *weight));
    vec3::scale(cvs.iter().fold([0.0; 3], add), 1.0 / total)
}

pub(super) fn box_middle(cvs: &[WeightedCv]) -> [f64; 3] {
    std::array::from_fn(|axis| {
        let along = || cvs.iter().map(|(at, _)| at[axis]);
        let low = along().fold(f64::INFINITY, f64::min);
        (low + along().fold(f64::NEG_INFINITY, f64::max)) / 2.0
    })
}
