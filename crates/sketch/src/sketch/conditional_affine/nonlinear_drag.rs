// SPDX-License-Identifier: GPL-2.0-only
//! Unified constraint-preserving 2D sketch drag combining exact affine and nonlinear KKT/SOSC certification (#4171).

#[path = "nonlinear_drag_slice.rs"]
mod slice;

use super::{
    CertifiedRoundedSketchOptimum, SketchDragDecline, SketchDragOutcome,
    drag::{blocked_anchor, drag_domain_box, validate_drag_anchors, validate_drag_targets},
};
use crate::{
    parameter::ParameterCollection,
    sketch::{Sketch2D, SketchError, SketchPoint2D, grounded},
};
use oblikovati_solve::{
    affine_preference::AffineLimits,
    nonlinear::{
        CertificateOptions, NonlinearPreferenceOutcome, SolveOptions, certify_nonlinear_preference,
    },
};
use slice::{
    build_sub_blocks, drag_decline_label, extract_connected_component, finalize_candidate,
    map_nonlinear_decline, remap_preferences,
};

/// Mathematical certification strength achieved for a constrained 2D sketch drag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CertifiedDragKind {
    /// Exact rational affine KKT optimum with interval-verified rounded residuals.
    GlobalAffine,
    /// Nonlinear feasible target reached within tolerance (`f(x*) = 0`).
    ExactFeasibleTarget,
    /// Strict local constrained minimum verified by LICQ, KKT stationarity, and `H_Z > 0`.
    LocalStrictMinimum { min_reduced_eigenvalue: f64 },
}

/// Verified candidate sketch geometry backed by either exact affine or nonlinear KKT/SOSC certification.
#[derive(Clone, Debug)]
pub struct CertifiedConstrainedDrag {
    candidate: Sketch2D,
    kind: CertifiedDragKind,
    max_constraint_residual: f64,
    kkt_residual: f64,
    tolerance: f64,
}

/// Named decline diagnostic returned by [`Sketch2D::certify_constrained_drag_details`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedDragDecline {
    label: &'static str,
    detail: String,
}

impl CertifiedDragDecline {
    /// Return the stable machine-readable decline category label.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Err(d)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = d.label(); }
    /// ```
    pub fn label(&self) -> &'static str {
        self.label
    }

    /// Return the human-readable decline explanation.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Err(d)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = d.detail(); }
    /// ```
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl CertifiedConstrainedDrag {
    /// Read the verified candidate sketch.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.candidate(); }
    /// ```
    pub fn candidate(&self) -> &Sketch2D {
        &self.candidate
    }

    /// Take the verified candidate sketch.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.into_candidate(); }
    /// ```
    pub fn into_candidate(self) -> Sketch2D {
        self.candidate
    }

    /// Read the mathematical certification kind.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.kind(); }
    /// ```
    pub fn kind(&self) -> CertifiedDragKind {
        self.kind
    }

    /// Read the stable certification kind label (`"GlobalAffine"`, `"ExactFeasibleTarget"`, or `"LocalStrictMinimum"`).
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.kind_label(); }
    /// ```
    pub fn kind_label(&self) -> &'static str {
        match self.kind {
            CertifiedDragKind::GlobalAffine => "GlobalAffine",
            CertifiedDragKind::ExactFeasibleTarget => "ExactFeasibleTarget",
            CertifiedDragKind::LocalStrictMinimum { .. } => "LocalStrictMinimum",
        }
    }

    /// Read the minimum reduced-Hessian eigenvalue when certified as a strict local minimum.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.min_reduced_eigenvalue(); }
    /// ```
    pub fn min_reduced_eigenvalue(&self) -> Option<f64> {
        match self.kind {
            CertifiedDragKind::LocalStrictMinimum {
                min_reduced_eigenvalue,
            } => Some(min_reduced_eigenvalue),
            _ => None,
        }
    }

    /// Read the verified maximum constraint residual on the stored binary64 sketch.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.max_constraint_residual(); }
    /// ```
    pub fn max_constraint_residual(&self) -> f64 {
        self.max_constraint_residual
    }

    /// Read the KKT projected-gradient residual (`0.0` for exact affine certificates).
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.kkt_residual(); }
    /// ```
    pub fn kkt_residual(&self) -> f64 {
        self.kkt_residual
    }

    /// Read the tolerance used to verify the stored binary64 coordinates.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// if let Ok(Ok(c)) = oblikovati_sketch::Sketch2D::default().certify_constrained_drag_details(&params, &[], &[]) { let _ = c.tolerance(); }
    /// ```
    pub fn tolerance(&self) -> f64 {
        self.tolerance
    }

    fn from_affine(certified: CertifiedRoundedSketchOptimum) -> Self {
        let residual = certified
            .residual_upper()
            .max(certified.sketch_residual_upper());
        let tolerance = certified.tolerance();
        Self {
            candidate: certified.into_candidate(),
            kind: CertifiedDragKind::GlobalAffine,
            max_constraint_residual: residual,
            kkt_residual: 0.0,
            tolerance,
        }
    }

    pub(super) fn from_nonlinear(
        candidate: Sketch2D,
        kind: CertifiedDragKind,
        max_constraint_residual: f64,
        kkt_residual: f64,
        tolerance: f64,
    ) -> Self {
        Self {
            candidate,
            kind,
            max_constraint_residual,
            kkt_residual,
            tolerance,
        }
    }
}

/// Outcome of unified exact-affine + nonlinear KKT/SOSC constrained sketch drag certification.
#[derive(Clone, Debug)]
pub enum ConstrainedDragOutcome {
    Certified(Box<CertifiedConstrainedDrag>),
    Declined(SketchDragDecline),
}

impl Sketch2D {
    /// Certify a constraint-preserving 2D sketch drag, returning `Ok(candidate)` or `Err(decline_reason)` without mutating `self`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::UnitsOfMeasure;
    /// # use oblikovati_parameters::ParameterCollection;
    /// # use oblikovati_sketch::Sketch2D;
    /// let sketch = Sketch2D::default();
    /// let params = ParameterCollection::new(UnitsOfMeasure::default());
    /// let _res = sketch.certify_constrained_drag_candidate(&params, &[], &[]);
    /// ```
    pub fn certify_constrained_drag_candidate(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        targets: &[SketchPoint2D],
    ) -> Result<Result<Sketch2D, String>, SketchError> {
        match self.certify_constrained_point_drag_default(parameters, anchors, targets)? {
            ConstrainedDragOutcome::Certified(cert) => Ok(Ok(cert.into_candidate())),
            ConstrainedDragOutcome::Declined(decline) => Ok(Err(format!("{decline:?}"))),
        }
    }

    /// Certify a constraint-preserving 2D sketch drag and return full certificate metadata or a typed named decline without mutating `self`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::UnitsOfMeasure;
    /// # use oblikovati_parameters::ParameterCollection;
    /// # use oblikovati_sketch::Sketch2D;
    /// let sketch = Sketch2D::default();
    /// let params = ParameterCollection::new(UnitsOfMeasure::default());
    /// let _res = sketch.certify_constrained_drag_details(&params, &[], &[]);
    /// ```
    pub fn certify_constrained_drag_details(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        targets: &[SketchPoint2D],
    ) -> Result<Result<CertifiedConstrainedDrag, CertifiedDragDecline>, SketchError> {
        match self.certify_constrained_point_drag_default(parameters, anchors, targets)? {
            ConstrainedDragOutcome::Certified(cert) => Ok(Ok(*cert)),
            ConstrainedDragOutcome::Declined(decline) => Ok(Err(CertifiedDragDecline {
                label: drag_decline_label(&decline),
                detail: format!("{decline:?}"),
            })),
        }
    }

    /// Certify a constraint-preserving 2D sketch drag with default tolerances and affine limits.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::UnitsOfMeasure;
    /// # use oblikovati_parameters::ParameterCollection;
    /// # use oblikovati_sketch::Sketch2D;
    /// let sketch = Sketch2D::default();
    /// let params = ParameterCollection::new(UnitsOfMeasure::default());
    /// let _outcome = sketch.certify_constrained_point_drag_default(&params, &[], &[]);
    /// ```
    pub fn certify_constrained_point_drag_default(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        targets: &[SketchPoint2D],
    ) -> Result<ConstrainedDragOutcome, SketchError> {
        self.certify_constrained_point_drag(
            parameters,
            anchors,
            targets,
            SolveOptions::default(),
            super::DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
    }

    /// Certify a constraint-preserving 2D sketch drag using exact affine KKT first, promoting nonlinear sketches to KKT+SOSC.
    ///
    /// # Example
    /// ```no_run
    /// let params = oblikovati_parameters::ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// let limits = oblikovati_solve::affine_preference::AffineLimits { max_order: 64, max_bits: 4096 };
    /// let _outcome = oblikovati_sketch::Sketch2D::default().certify_constrained_point_drag(&params, &[], &[], Default::default(), limits, || false);
    /// ```
    pub fn certify_constrained_point_drag(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        targets: &[SketchPoint2D],
        options: SolveOptions,
        limits: AffineLimits,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<ConstrainedDragOutcome, SketchError> {
        let affine = self.certify_point_drag(
            parameters,
            anchors,
            targets,
            options,
            limits,
            &mut cancelled,
        )?;
        match affine {
            SketchDragOutcome::Certified(opt) => Ok(ConstrainedDragOutcome::Certified(Box::new(
                CertifiedConstrainedDrag::from_affine(*opt),
            ))),
            SketchDragOutcome::Declined(decline) if promotes_to_nonlinear(&decline) => {
                certify_nonlinear_drag(self, parameters, anchors, targets, options, cancelled)
            }
            SketchDragOutcome::Declined(decline) => Ok(ConstrainedDragOutcome::Declined(decline)),
        }
    }
}

fn promotes_to_nonlinear(decline: &SketchDragDecline) -> bool {
    matches!(
        decline,
        SketchDragDecline::UncertifiedRelation { .. }
            | SketchDragDecline::Indeterminate { .. }
            | SketchDragDecline::ResourceLimit(_)
    )
}

fn certify_nonlinear_drag(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    anchors: &[SketchPoint2D],
    targets: &[SketchPoint2D],
    options: SolveOptions,
    mut cancelled: impl FnMut() -> bool,
) -> Result<ConstrainedDragOutcome, SketchError> {
    let raw_prefs = validate_drag_targets(sketch, targets)?;
    validate_drag_anchors(sketch, anchors)?;
    if let Some(decline) = check_pre_solve_decline(anchors, targets, &mut cancelled) {
        return Ok(ConstrainedDragOutcome::Declined(decline));
    }
    let full_bounds = match drag_domain_box(&sketch.variable_values(), &raw_prefs, sketch, anchors)
    {
        Ok(bounds) => bounds,
        Err(decline) => return Ok(ConstrainedDragOutcome::Declined(decline)),
    };
    run_nonlinear_component_cert(
        sketch,
        parameters,
        anchors,
        &raw_prefs,
        &full_bounds,
        options,
        cancelled,
    )
}

fn run_nonlinear_component_cert(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    anchors: &[SketchPoint2D],
    raw_prefs: &[(usize, f64)],
    full_bounds: &[[f64; 2]],
    options: SolveOptions,
    cancelled: impl FnMut() -> bool,
) -> Result<ConstrainedDragOutcome, SketchError> {
    let prepared = grounded::prepare(sketch, parameters, anchors)?;
    let (active_prefs, active_bounds) =
        map_active_preferences_and_bounds(&prepared, raw_prefs, full_bounds);
    if active_prefs.is_empty() {
        return Ok(ConstrainedDragOutcome::Declined(
            SketchDragDecline::UnavailableCoordinate { free_directions: 0 },
        ));
    }
    solve_component_and_verify(
        sketch,
        &prepared,
        &active_prefs,
        &active_bounds,
        options,
        cancelled,
    )
}

fn check_pre_solve_decline(
    anchors: &[SketchPoint2D],
    targets: &[SketchPoint2D],
    cancelled: &mut impl FnMut() -> bool,
) -> Option<SketchDragDecline> {
    if cancelled() {
        return Some(SketchDragDecline::Cancelled);
    }
    blocked_anchor(anchors, targets)
}

fn map_active_preferences_and_bounds(
    prepared: &grounded::GroundedSketch,
    raw_prefs: &[(usize, f64)],
    full_bounds: &[[f64; 2]],
) -> (Vec<(usize, f64)>, Vec<[f64; 2]>) {
    let active_prefs = raw_prefs
        .iter()
        .filter_map(
            |&(col, target)| match prepared.preference_slot(col, target) {
                (Some(slot), false) => Some((slot, target)),
                _ => None,
            },
        )
        .collect();
    let active_bounds = prepared
        .active_slots()
        .iter()
        .zip(full_bounds)
        .filter_map(|(slot, &bound)| slot.map(|_| bound))
        .collect();
    (active_prefs, active_bounds)
}

fn solve_component_and_verify(
    sketch: &Sketch2D,
    prepared: &grounded::GroundedSketch,
    active_prefs: &[(usize, f64)],
    active_bounds: &[[f64; 2]],
    options: SolveOptions,
    cancelled: impl FnMut() -> bool,
) -> Result<ConstrainedDragOutcome, SketchError> {
    let full_blocks = prepared.blocks();
    let slice = extract_connected_component(&full_blocks, active_prefs);
    let (sub_initial, sub_bounds, sub_prefs) =
        gather_component_inputs(prepared, &slice.active_vars, active_bounds, active_prefs);
    let sub_blocks = build_sub_blocks(&full_blocks, &slice);
    let cert_opts = CertificateOptions {
        solve: options,
        ..CertificateOptions::default()
    };
    let outcome = certify_nonlinear_preference(
        &sub_initial,
        &sub_blocks,
        &[],
        &sub_prefs,
        &sub_bounds,
        cert_opts,
        cancelled,
    )?;
    match outcome {
        NonlinearPreferenceOutcome::Declined(decline) => Ok(ConstrainedDragOutcome::Declined(
            map_nonlinear_decline(decline),
        )),
        NonlinearPreferenceOutcome::Certified(cert) => {
            finalize_candidate(sketch, prepared, &full_blocks, &slice, *cert, options)
        }
    }
}

type ComponentInputs = (Vec<f64>, Vec<[f64; 2]>, Vec<(usize, f64)>);

fn gather_component_inputs(
    prepared: &grounded::GroundedSketch,
    active_vars: &[usize],
    active_bounds: &[[f64; 2]],
    active_prefs: &[(usize, f64)],
) -> ComponentInputs {
    let sub_initial = active_vars.iter().map(|&i| prepared.values[i]).collect();
    let sub_bounds = active_vars.iter().map(|&i| active_bounds[i]).collect();
    let sub_prefs = remap_preferences(active_vars, active_prefs);
    (sub_initial, sub_bounds, sub_prefs)
}
