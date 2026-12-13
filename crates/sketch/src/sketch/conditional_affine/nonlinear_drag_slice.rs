// SPDX-License-Identifier: GPL-2.0-only
//! Connected-component extraction and decline mapping helpers for nonlinear sketch drag (#4171).

use super::{
    CertifiedConstrainedDrag, CertifiedDragKind, ConstrainedDragOutcome, SketchDragDecline,
};
use crate::sketch::{Sketch2D, SketchError, grounded};
use oblikovati_solve::{
    nonlinear::{
        CertificateOptions, NonlinearPreferenceCertificate, NonlinearPreferenceDecline,
        NonlinearPreferenceOutcome, PreferenceOptimumKind, SolveOptions,
        certify_nonlinear_preference,
    },
    residual::{ResidualBlock, evaluate_residuals},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct ComponentSlice {
    pub(super) active_vars: Vec<usize>,
    block_indices: Vec<usize>,
    remapped_vars: Vec<Vec<usize>>,
}

pub(super) fn extract_connected_component(
    blocks: &[ResidualBlock<'_>],
    active_prefs: &[(usize, f64)],
) -> ComponentSlice {
    let mut vars: BTreeSet<usize> = active_prefs.iter().map(|&(col, _)| col).collect();
    let mut chosen = vec![false; blocks.len()];
    while grow_connected_component(blocks, &mut vars, &mut chosen) {}
    build_component_slice(blocks, vars, chosen)
}

fn grow_connected_component(
    blocks: &[ResidualBlock<'_>],
    vars: &mut BTreeSet<usize>,
    chosen: &mut [bool],
) -> bool {
    let mut grew = false;
    for (idx, block) in blocks.iter().enumerate() {
        if !chosen[idx] && block.variables.iter().any(|v| vars.contains(v)) {
            chosen[idx] = true;
            vars.extend(block.variables.iter().copied());
            grew = true;
        }
    }
    grew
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
    let (block_indices, remapped_vars) = collect_remapped_blocks(blocks, &chosen, &old_to_new);
    ComponentSlice {
        active_vars,
        block_indices,
        remapped_vars,
    }
}

fn collect_remapped_blocks(
    blocks: &[ResidualBlock<'_>],
    chosen: &[bool],
    old_to_new: &BTreeMap<usize, usize>,
) -> (Vec<usize>, Vec<Vec<usize>>) {
    let mut block_indices = Vec::new();
    let mut remapped_vars = Vec::new();
    for (idx, &is_chosen) in chosen.iter().enumerate() {
        if !is_chosen {
            continue;
        }
        block_indices.push(idx);
        remapped_vars.push(
            blocks[idx]
                .variables
                .iter()
                .map(|old| old_to_new[old])
                .collect(),
        );
    }
    (block_indices, remapped_vars)
}

pub(super) fn remap_preferences(
    active_vars: &[usize],
    prefs: &[(usize, f64)],
) -> Vec<(usize, f64)> {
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

pub(super) fn build_sub_blocks<'a>(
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

pub(super) fn finalize_candidate(
    sketch: &Sketch2D,
    prepared: &grounded::GroundedSketch,
    full_blocks: &[ResidualBlock<'_>],
    slice: &ComponentSlice,
    cert: NonlinearPreferenceCertificate,
    options: SolveOptions,
) -> Result<ConstrainedDragOutcome, SketchError> {
    let full_active = scatter_component_values(&prepared.values, &slice.active_vars, &cert.values);
    let max_res = max_block_residual(&full_active, full_blocks)?;
    let tolerance = options.relative_tolerance;
    if !max_res.is_finite() || max_res > tolerance {
        return Ok(tolerance_exceeded_decline(max_res, tolerance));
    }
    let candidate = sketch.candidate_values(&prepared.restore(&full_active)?)?;
    Ok(ConstrainedDragOutcome::Certified(Box::new(
        CertifiedConstrainedDrag::from_nonlinear(
            candidate,
            map_optimum_kind(&cert),
            max_res.max(cert.residual_upper),
            cert.kkt_residual,
            tolerance,
        ),
    )))
}

fn tolerance_exceeded_decline(residual_upper: f64, tolerance: f64) -> ConstrainedDragOutcome {
    ConstrainedDragOutcome::Declined(SketchDragDecline::ToleranceExceeded {
        coordinate_error_upper: 0.0,
        residual_upper,
        tolerance,
    })
}

fn scatter_component_values(base: &[f64], active_vars: &[usize], values: &[f64]) -> Vec<f64> {
    let mut full = base.to_vec();
    for (&idx, &val) in active_vars.iter().zip(values) {
        full[idx] = val;
    }
    full
}

fn max_block_residual(
    full_active: &[f64],
    full_blocks: &[ResidualBlock<'_>],
) -> Result<f64, SketchError> {
    let eval = evaluate_residuals(full_active, full_blocks)
        .map_err(oblikovati_solve::nonlinear::SolveError::from)?;
    Ok(eval
        .values()
        .iter()
        .fold(0.0_f64, |acc, &v| acc.max(v.abs())))
}

fn map_optimum_kind(cert: &NonlinearPreferenceCertificate) -> CertifiedDragKind {
    match cert.kind {
        PreferenceOptimumKind::ExactFeasibleTarget => CertifiedDragKind::ExactFeasibleTarget,
        PreferenceOptimumKind::LocalStrictMinimum => CertifiedDragKind::LocalStrictMinimum {
            min_reduced_eigenvalue: cert.min_reduced_hessian_eigenvalue.unwrap_or(0.0),
        },
    }
}

pub(super) fn map_nonlinear_decline(decline: NonlinearPreferenceDecline) -> SketchDragDecline {
    use NonlinearPreferenceDecline as N;
    use SketchDragDecline as S;
    match decline {
        N::ConstraintFailed => S::Inconsistent,
        N::SingularConstraint { rows, rank } => S::SingularConstraint { rows, rank },
        N::UnavailableCoordinate { free_directions } => {
            S::UnavailableCoordinate { free_directions }
        }
        N::NonMinimalStationary { min_eigenvalue } => S::NonMinimalStationary { min_eigenvalue },
        N::IndeterminateCurvature { min_eigenvalue } => {
            S::IndeterminateCurvature { min_eigenvalue }
        }
        N::OutsideDomain { .. } => S::OutsideDomain,
        N::NotConverged { kkt_residual } => S::NotConverged { kkt_residual },
        N::Cancelled => S::Cancelled,
    }
}

pub(super) struct ActiveComponentSpec<'a> {
    pub(super) prepared: &'a grounded::GroundedSketch,
    pub(super) prefs: &'a [(usize, f64)],
    pub(super) bounds: &'a [[f64; 2]],
}

pub(super) fn certify_component_slice(
    spec: &ActiveComponentSpec<'_>,
    full_blocks: &[ResidualBlock<'_>],
    slice: &ComponentSlice,
    options: SolveOptions,
    cancelled: impl FnMut() -> bool,
) -> Result<NonlinearPreferenceOutcome, SketchError> {
    let (sub_initial, sub_bounds, sub_prefs) =
        gather_component_inputs(spec.prepared, &slice.active_vars, spec.bounds, spec.prefs);
    let sub_blocks = build_sub_blocks(full_blocks, slice);
    let cert_opts = CertificateOptions {
        solve: options,
        ..CertificateOptions::default()
    };
    Ok(certify_nonlinear_preference(
        &sub_initial,
        &sub_blocks,
        &[],
        &sub_prefs,
        &sub_bounds,
        cert_opts,
        cancelled,
    )?)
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

pub(super) fn drag_decline_label(decline: &SketchDragDecline) -> &'static str {
    match decline {
        SketchDragDecline::BlockedAnchor { .. } => "BlockedAnchor",
        SketchDragDecline::Inconsistent => "Inconsistent",
        SketchDragDecline::SingularConstraint { .. } => "SingularConstraint",
        SketchDragDecline::UnavailableCoordinate { .. } => "UnavailableCoordinate",
        SketchDragDecline::NonMinimalStationary { .. } => "NonMinimalStationary",
        SketchDragDecline::IndeterminateCurvature { .. } => "IndeterminateCurvature",
        SketchDragDecline::OutsideDomain => "OutsideDomain",
        SketchDragDecline::ToleranceExceeded { .. } => "ToleranceExceeded",
        SketchDragDecline::NotConverged { .. } => "NotConverged",
        SketchDragDecline::UncertifiedRelation { .. } => "UncertifiedRelation",
        SketchDragDecline::Indeterminate { .. } => "Indeterminate",
        SketchDragDecline::ResourceLimit(_) => "ResourceLimit",
        SketchDragDecline::InvalidInput(_) => "InvalidInput",
        SketchDragDecline::Cancelled => "Cancelled",
    }
}
