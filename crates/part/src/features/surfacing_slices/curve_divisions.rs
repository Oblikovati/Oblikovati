// SPDX-License-Identifier: GPL-2.0-only
//! Where Break Curve at Inflections and Intersect Curves and Detach divide curves (#4405).
use super::symmetric_fillet::curve_edges;
use crate::{
    eval::EvaluatedPart,
    surfacing::{
        NurbsCurve3D,
        curve_tools::{crossing_places, divisions, inflections},
    },
};

impl EvaluatedPart {
    /// The values `at` of the `detach` features that divide the curve with each edge key at its
    /// inflections. Each feature after the first one divides the first piece of the one before it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.inflection_divisions(&[]).unwrap().is_empty());
    /// ```
    pub fn inflection_divisions(&self, edges: &[String]) -> Result<Vec<Vec<f64>>, String> {
        self.divisions_at(edges, |curves, index| inflections(&curves[index]))
    }

    /// As [`Self::inflection_divisions`], at the places where the curves cross each other or
    /// themselves.
    pub fn crossing_divisions(&self, edges: &[String]) -> Result<Vec<Vec<f64>>, String> {
        self.divisions_at(edges, crossing_places)
    }

    fn divisions_at(
        &self,
        edges: &[String],
        places: impl Fn(&[NurbsCurve3D], usize) -> Vec<f64>,
    ) -> Result<Vec<Vec<f64>>, String> {
        let curves = self.curves_with(edges)?;
        let cuts = curves.iter().enumerate().map(|(index, curve)| {
            divisions(
                curve.domain(),
                curve.meets_itself(),
                &places(&curves, index),
            )
        });
        Ok(cuts.collect())
    }

    fn curves_with(&self, edges: &[String]) -> Result<Vec<NurbsCurve3D>, String> {
        let known = curve_edges(self);
        let curve_of = |key: &String| {
            let curve = known.iter().find(|(other, _)| other == key);
            let curve = curve.map(|(_, curve)| curve.clone());
            curve.ok_or_else(|| {
                format!("edge {key}: expected a curve that is not an edge of a surface")
            })
        };
        edges.iter().map(curve_of).collect()
    }
}

#[cfg(test)]
#[path = "curve_divisions_tests.rs"]
mod tests;
