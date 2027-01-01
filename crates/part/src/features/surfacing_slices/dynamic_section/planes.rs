// SPDX-License-Identifier: GPL-2.0-only
//! The sections of complete bodies at planes that the caller gives, each with its own place and
//! normal. A group of cross sections can have planes in several directions (#4405).

use super::{
    NAME, ShownSection,
    evaluate::{CutCurve, cut_all, with_combs},
    first::{body_reference, joined},
    settings::CombSettings,
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::wire_helpers::wire_err,
    surfacing::{NurbsCurve3D, align_rebuild::rebuild_curve},
};
use oblikovati_api::wire::featureargs::{KIND_CV_CURVE, SurfacingEntityRef};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// The degree and the span counts of the curves that replace sections. The first count that gives
/// the tolerance is the result.
const FIT_DEGREE: usize = 3;
const FIT_SPANS: [usize; 6] = [1, 2, 4, 8, 16, 32];

type Vec3 = [f64; 3];
/// A place on a plane, and its normal.
type Plane = [Vec3; 2];

impl EvaluatedPart {
    /// The sections of the `bodies` at each of the `planes`, in centimeters. `comb` has the scale
    /// and the number of the curvature lines; without it the sections have no such lines.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let plane = [[0.0; 3], [1.0, 0.0, 0.0]];
    /// assert!(evaluated.plane_sections(&doc, &[], &[plane], None).unwrap().is_empty());
    /// ```
    pub fn plane_sections(
        &self,
        doc: &PartDocument,
        bodies: &[String],
        planes: &[Plane],
        comb: Option<(f64, usize)>,
    ) -> Result<Vec<ShownSection>, DomainError> {
        let curves = self.cut_bodies(doc, bodies, planes)?;
        // Two samples are the smallest number, and no line of them is visible.
        let (scale, samples) = comb.unwrap_or((1.0, 2));
        let comb = CombSettings {
            scale,
            samples: samples.max(2),
            is_shown: comb.is_some(),
        };
        Ok(with_combs(&curves, &comb))
    }

    /// The `features.add` arguments of one free cubic curve for each section, and how far the
    /// curve is from its section in cm. More spans than 32 are not used, thus a curve can be
    /// farther away than `tolerance`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(evaluated.section_curve_args(&doc, &[], &[], 0.001).unwrap().is_empty());
    /// ```
    pub fn section_curve_args(
        &self,
        doc: &PartDocument,
        bodies: &[String],
        planes: &[Plane],
        tolerance: f64,
    ) -> Result<Vec<(Value, f64)>, DomainError> {
        let curves = self.cut_bodies(doc, bodies, planes)?;
        let fitted = curves.iter().map(|(_, _, curve)| fit(curve, tolerance));
        let fitted: Result<Vec<_>, String> = fitted.collect();
        fitted.map_err(|cause| wire_err(NAME, cause))
    }

    /// The lowest and the highest corner of the box around the `bodies`; `None` without a body.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert_eq!(evaluated.limits_of(&[]).unwrap(), None);
    /// ```
    pub fn limits_of(&self, bodies: &[String]) -> Result<Option<[Vec3; 2]>, DomainError> {
        let mut limits = None;
        for body in self.evaluation().ordered_bodies() {
            let read = self.key_and_limits(body);
            let (key, own) = read.map_err(|cause| wire_err(NAME, cause))?;
            if bodies.contains(&key) {
                let before = limits.unwrap_or([f64::MAX, f64::MIN].map(|end| [end; 3]));
                limits = Some(joined(before, own));
            }
        }
        Ok(limits)
    }

    fn cut_bodies(
        &self,
        doc: &PartDocument,
        bodies: &[String],
        planes: &[Plane],
    ) -> Result<Vec<CutCurve>, DomainError> {
        let bodies = bodies.iter().cloned().map(body_reference);
        let bodies: Vec<SurfacingEntityRef> = bodies.collect();
        let shapes = self.cut_shapes(doc, &bodies)?;
        cut_all(&shapes, planes).map_err(|cause| wire_err(NAME, cause))
    }
}

fn fit(section: &NurbsCurve3D, tolerance: f64) -> Result<(Value, f64), String> {
    let mut best: Option<(NurbsCurve3D, f64)> = None;
    for spans in FIT_SPANS {
        let made = rebuild_curve(section, FIT_DEGREE, spans)?;
        let is_better = |(_, gap): &(NurbsCurve3D, f64)| made.max_deviation < *gap;
        if best.as_ref().is_none_or(is_better) {
            best = Some((made.curve, made.max_deviation));
        }
        if made.max_deviation <= tolerance {
            break;
        }
    }
    let (curve, gap) = best.ok_or("expected a span count for the curve of a section")?;
    let args = json!({
        "degree": curve.degree, "points": curve.control_points, "knots": curve.knots,
    });
    Ok((json!({ "kind": KIND_CV_CURVE, "args": args }), gap))
}
