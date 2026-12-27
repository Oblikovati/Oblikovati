// SPDX-License-Identifier: GPL-2.0-only
//! Public `u64`-keyed dimension inspection/reference and spline/ellipse helpers on [`Sketch2D`].

use super::{
    Sketch2D, SketchEllipse2D, SketchEntityId, SketchError, SketchSpline2D, SketchSplineKind,
};
use oblikovati_api::types::{
    SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET, SplineFitMethod,
};

impl Sketch2D {
    /// Add an interpolation spline through `points`. `fit_method` is the name in the API:
    /// `smooth` (also when it is empty), `chord`, or `sweet`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_interpolation_spline(10, vec![], false, "chord");
    /// ```
    pub fn add_interpolation_spline(
        &mut self,
        id: u64,
        points: Vec<SketchEntityId>,
        closed: bool,
        fit_method: &str,
    ) -> Result<(), SketchError> {
        let kind = SketchSplineKind::Fit {
            method: named_fit_method(fit_method)?,
        };
        self.add_spline(SketchSpline2D::new(
            SketchEntityId(id),
            points,
            closed,
            kind,
        )?)
    }

    /// Add a 2D ellipse centered on `center` with major `axis` and `[major_cm, minor_cm]` radii.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_ellipse_raw(2, oblikovati_sketch::SketchEntityId(1), [1.0, 0.0], [2.0, 1.0]);
    /// ```
    pub fn add_ellipse_raw(
        &mut self,
        id: u64,
        center: SketchEntityId,
        axis: [f64; 2],
        radii: [f64; 2],
    ) -> Result<(), SketchError> {
        self.add_ellipse(SketchEllipse2D::new(
            SketchEntityId(id),
            center,
            axis,
            radii,
        )?)
    }
}

fn named_fit_method(name: &str) -> Result<SplineFitMethod, SketchError> {
    match name {
        "" | "smooth" => Ok(SPLINE_FIT_SMOOTH),
        "chord" => Ok(SPLINE_FIT_CHORD),
        "sweet" => Ok(SPLINE_FIT_SWEET),
        other => Err(SketchError::Definition(format!(
            "spline fitMethod {other:?}: expected smooth, chord, or sweet"
        ))),
    }
}
