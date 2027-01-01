// SPDX-License-Identifier: GPL-2.0-only
//! The layer on which Sort Sections puts a planar curve (#4405).
use super::symmetric_fillet::curve_edges;
use crate::{
    eval::EvaluatedPart,
    surfacing::{NurbsCurve3D, curve_tools::plane_through},
    vec3,
};

/// A section curve is this near to its plane, in cm: 0.01 mm.
const PLANAR_CM: f64 = 1e-3; // tol:sew
/// The normal of a section is this near to an axis of the model.
const AXIS_DEGREES: f64 = 1.0;
const AXIS_LAYERS: [&str; 3] = ["sections_X", "sections_Y", "sections_Z"];
const OBLIQUE: &str = "sections_oblique";

impl EvaluatedPart {
    /// The name of the layer for the section curve with these edges. `None` when the edges are not
    /// in one plane, or when one of them is not an edge of a curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.section_layer(&[]), None);
    /// ```
    pub fn section_layer(&self, edges: &[String]) -> Option<&'static str> {
        let known = curve_edges(self);
        let curve_of = |key: &String| known.iter().find(|(other, _)| other == key);
        let curves = edges.iter().map(|key| Some(&curve_of(key)?.1));
        layer_of(&curves.collect::<Option<Vec<_>>>()?)
    }
}

fn layer_of(curves: &[&NurbsCurve3D]) -> Option<&'static str> {
    let cvs: Vec<_> = curves
        .iter()
        .flat_map(|it| it.control_points.iter().copied())
        .collect();
    if cvs.is_empty() {
        return None;
    }
    // The points of a straight line have no single plane.
    let Ok((origin, normal)) = plane_through(&cvs) else {
        return Some(OBLIQUE);
    };
    let is_in_plane = |cv: &[f64; 3]| vec3::dot(vec3::sub(*cv, origin), normal).abs() <= PLANAR_CM;
    let least = AXIS_DEGREES.to_radians().cos();
    let axis = normal.iter().position(|part| part.abs() >= least);
    let is_planar = cvs.iter().all(is_in_plane);
    is_planar.then(|| axis.map_or(OBLIQUE, |axis| AXIS_LAYERS[axis]))
}

#[cfg(test)]
#[path = "curve_sections_tests.rs"]
mod tests;
