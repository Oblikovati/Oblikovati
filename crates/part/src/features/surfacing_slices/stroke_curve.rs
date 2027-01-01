// SPDX-License-Identifier: GPL-2.0-only
//! New Sketch Curve: a freehand stroke becomes a CV curve (#4405).
use crate::{
    document::PartDocument,
    surfacing::curve_tools::{StrokeFit, fit_stroke},
};
use oblikovati_api::wire::featureargs::KIND_CV_CURVE;
use serde_json::{Value, json};

const MM_IN_CM: f64 = 10.0;

impl PartDocument {
    /// The `features.add` request for the curve near the places `samples` (cm) of a stroke, and
    /// its largest distance from them in cm. `tolerance` is in mm.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let stroke = [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]];
    /// let (request, distance) = part.stroke_curve(&stroke, (3, 1.0, 2)).unwrap();
    /// assert_eq!(request["args"]["degree"], 2, "three places do not give degree 3");
    /// assert!(distance < 1e-6);
    /// ```
    pub fn stroke_curve(
        &self,
        samples: &[[f64; 3]],
        (degree, tolerance, max_spans): (usize, f64, usize),
    ) -> Result<(Value, f64), String> {
        let wanted = StrokeFit {
            degree,
            tolerance: tolerance / MM_IN_CM,
            max_spans,
        };
        let (curve, distance) = fit_stroke(samples, wanted)?;
        let args = json!({
            "degree": curve.degree,
            "points": curve.control_points,
            "knots": curve.knots,
        });
        Ok((json!({ "kind": KIND_CV_CURVE, "args": args }), distance))
    }
}
