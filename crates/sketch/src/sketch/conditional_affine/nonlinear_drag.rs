// SPDX-License-Identifier: GPL-2.0-only
//! Unified constraint-preserving 2D sketch drag combining exact affine and nonlinear KKT/SOSC certification (#4171).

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
        CertificateOptions, NonlinearPreferenceCertificate, NonlinearPreferenceDecline,
        NonlinearPreferenceOutcome, PreferenceOptimumKind, SolveOptions,
        certify_nonlinear_preference,
    },
    residual::{ResidualBlock, evaluate_residuals},
};
use std::collections::{BTreeMap, BTreeSet};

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

impl CertifiedConstrainedDrag {
    /// Read the verified candidate sketch; example: `drag.candidate()`.
    pub fn candidate(&self) -> &Sketch2D {
        &self.candidate
    }

    /// Take the verified candidate sketch; example: `drag.into_candidate()`.
    pub fn into_candidate(self) -> Sketch2D {
        self.candidate
    }

    /// Read the mathematical certification kind; example: `drag.kind()`.
    pub fn kind(&self) -> CertifiedDragKind {
        self.kind
    }

    /// Read the verified maximum constraint residual on the stored binary64 sketch.
    pub fn max_constraint_residual(&self) -> f64 {
        self.max_constraint_residual
    }

    /// Read the KKT projected-gradient residual (`0.0` for exact affine certificates).
    pub fn kkt_residual(&self) -> f64 {
        self.kkt_residual
    }

    /// Read the tolerance used to verify the stored binary64 coordinates.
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
}

/// Outcome of unified exact-affine + nonlinear KKT/SOSC constrained sketch drag certification.
#[derive(Clone, Debug)]
pub enum ConstrainedDragOutcome {
    Certified(Box<CertifiedConstrainedDrag>),
    Declined(SketchDragDecline),
}

struct ComponentSlice {
    active_vars: Vec<usize>,
    block_indices: Vec<usize>,
    remapped_vars: Vec<Vec<usize>>,
}

impl Sketch2D {
    /// Certify a constraint-preserving 2D sketch drag, returning `Ok(candidate)` or `Err(decline_reason)` without mutating `self`.
    /// Example: `sketch.certify_constrained_drag_candidate(&parameters, &anchors, &targets)?`.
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

    /// Certify a constraint-preserving 2D sketch drag with default tolerances and affine limits.
    /// Example: `sketch.certify_constrained_point_drag_default(&parameters, &anchors, &targets)?`.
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
    /// Example: `sketch.certify_constrained_point_drag(&parameters, &anchors, &targets, options, limits, || false)?`.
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
    if cancelled() {
        return Ok(ConstrainedDragOutcome::Declined(
            SketchDragDecline::Cancelled,
        ));
    }
    if let Some(decline) = blocked_anchor(anchors, targets) {
        return Ok(ConstrainedDragOutcome::Declined(decline));
    }
    let initial_full = sketch.variable_values();
    let full_bounds = match drag_domain_box(&initial_full, &raw_prefs, sketch, anchors) {
        Ok(bounds) => bounds,
        Err(decline) => return Ok(ConstrainedDragOutcome::Declined(decline)),
    };
    let prepared = grounded::prepare(sketch, parameters, anchors)?;
    let (active_prefs, active_bounds) =
        map_active_preferences_and_bounds(&prepared, &raw_prefs, &full_bounds);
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

fn map_active_preferences_and_bounds(
    prepared: &grounded::GroundedSketch,
    raw_prefs: &[(usize, f64)],
    full_bounds: &[[f64; 2]],
) -> (Vec<(usize, f64)>, Vec<[f64; 2]>) {
    let mut active_prefs = Vec::with_capacity(raw_prefs.len());
    for &(col, target) in raw_prefs {
        if let (Some(slot), false) = prepared.preference_slot(col, target) {
            active_prefs.push((slot, target));
        }
    }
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
    let sub_initial: Vec<f64> = slice
        .active_vars
        .iter()
        .map(|&i| prepared.values[i])
        .collect();
    let sub_bounds: Vec<[f64; 2]> = slice
        .active_vars
        .iter()
        .map(|&i| active_bounds[i])
        .collect();
    let sub_prefs = remap_preferences(&slice.active_vars, active_prefs);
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

fn extract_connected_component(
    blocks: &[ResidualBlock<'_>],
    active_prefs: &[(usize, f64)],
) -> ComponentSlice {
    let mut vars: BTreeSet<usize> = active_prefs.iter().map(|&(col, _)| col).collect();
    let mut chosen = vec![false; blocks.len()];
    loop {
        let mut grew = false;
        for (idx, block) in blocks.iter().enumerate() {
            if !chosen[idx] && block.variables.iter().any(|v| vars.contains(v)) {
                chosen[idx] = true;
                vars.extend(block.variables.iter().copied());
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    build_component_slice(blocks, vars, chosen)
}

fn build_component_slice(
    blocks: &[ResidualBlock<'_>],
    vars: BTreeSet<usize>,
    chosen: Vec<bool>,
) -> ComponentSlice {
    let active_vars: Vec<usize> = vars.into_iter().collect();
    let old_to_new: BTreeMap<usize, usize> = active_vars
        .iter()
        .enumerate()
        .map(|(new, &old)| (old, new))
        .collect();
    let mut block_indices = Vec::new();
    let mut remapped_vars = Vec::new();
    for (idx, is_chosen) in chosen.into_iter().enumerate() {
        if is_chosen {
            block_indices.push(idx);
            remapped_vars.push(
                blocks[idx]
                    .variables
                    .iter()
                    .map(|old| old_to_new[old])
                    .collect(),
            );
        }
    }
    ComponentSlice {
        active_vars,
        block_indices,
        remapped_vars,
    }
}

fn remap_preferences(active_vars: &[usize], prefs: &[(usize, f64)]) -> Vec<(usize, f64)> {
    let old_to_new: BTreeMap<usize, usize> = active_vars
        .iter()
        .enumerate()
        .map(|(new, &old)| (old, new))
        .collect();
    prefs
        .iter()
        .map(|&(old, target)| (old_to_new[&old], target))
        .collect()
}

fn build_sub_blocks<'a>(
    full_blocks: &[ResidualBlock<'a>],
    slice: &'a ComponentSlice,
) -> Vec<ResidualBlock<'a>> {
    slice
        .block_indices
        .iter()
        .zip(&slice.remapped_vars)
        .map(|(&idx, vars)| ResidualBlock {
            source: full_blocks[idx].source,
            variables: vars,
            equations: full_blocks[idx].equations,
        })
        .collect()
}

fn finalize_candidate(
    sketch: &Sketch2D,
    prepared: &grounded::GroundedSketch,
    full_blocks: &[ResidualBlock<'_>],
    slice: &ComponentSlice,
    cert: NonlinearPreferenceCertificate,
    options: SolveOptions,
) -> Result<ConstrainedDragOutcome, SketchError> {
    let mut full_active = prepared.values.clone();
    for (&active_idx, &value) in slice.active_vars.iter().zip(&cert.values) {
        full_active[active_idx] = value;
    }
    let eval = evaluate_residuals(&full_active, full_blocks)
        .map_err(oblikovati_solve::nonlinear::SolveError::from)?;
    let max_res = eval
        .values()
        .iter()
        .fold(0.0_f64, |acc, &v| acc.max(v.abs()));
    let tolerance = options.relative_tolerance;
    if !max_res.is_finite() || max_res > tolerance {
        return Ok(ConstrainedDragOutcome::Declined(
            SketchDragDecline::ToleranceExceeded {
                coordinate_error_upper: 0.0,
                residual_upper: max_res,
                tolerance,
            },
        ));
    }
    let candidate = sketch.candidate_values(&prepared.restore(&full_active)?)?;
    Ok(ConstrainedDragOutcome::Certified(Box::new(
        CertifiedConstrainedDrag {
            candidate,
            kind: map_optimum_kind(&cert),
            max_constraint_residual: max_res.max(cert.residual_upper),
            kkt_residual: cert.kkt_residual,
            tolerance,
        },
    )))
}

fn map_optimum_kind(cert: &NonlinearPreferenceCertificate) -> CertifiedDragKind {
    match cert.kind {
        PreferenceOptimumKind::ExactFeasibleTarget => CertifiedDragKind::ExactFeasibleTarget,
        PreferenceOptimumKind::LocalStrictMinimum => CertifiedDragKind::LocalStrictMinimum {
            min_reduced_eigenvalue: cert.min_reduced_hessian_eigenvalue.unwrap_or(0.0),
        },
    }
}

fn map_nonlinear_decline(decline: NonlinearPreferenceDecline) -> SketchDragDecline {
    match decline {
        NonlinearPreferenceDecline::ConstraintFailed => SketchDragDecline::Inconsistent,
        NonlinearPreferenceDecline::SingularConstraint { rows, rank } => {
            SketchDragDecline::SingularConstraint { rows, rank }
        }
        NonlinearPreferenceDecline::UnavailableCoordinate { free_directions } => {
            SketchDragDecline::UnavailableCoordinate { free_directions }
        }
        NonlinearPreferenceDecline::NonMinimalStationary { min_eigenvalue } => {
            SketchDragDecline::NonMinimalStationary { min_eigenvalue }
        }
        NonlinearPreferenceDecline::IndeterminateCurvature { min_eigenvalue } => {
            SketchDragDecline::IndeterminateCurvature { min_eigenvalue }
        }
        NonlinearPreferenceDecline::OutsideDomain { .. } => SketchDragDecline::OutsideDomain,
        NonlinearPreferenceDecline::NotConverged { kkt_residual } => {
            SketchDragDecline::NotConverged { kkt_residual }
        }
        NonlinearPreferenceDecline::Cancelled => SketchDragDecline::Cancelled,
    }
}
