// SPDX-License-Identifier: GPL-2.0-only
//! Patch-level evaluation helpers and bundled inputs for `SurfacingOperation` variants
//! (#4251, #4252, #4253, #4254).

use super::cv_sculpt::eval_cv_sculpt;
use super::eval_ext::{DeformSurfaceInput, eval_deform_surface};
use super::eval_helpers::{apply_crown_and_mode, resolve_extend_distance};
use super::eval_mesh::eval_mesh_surface;
use super::eval_primitives::body_only_err;
use super::eval_square::{SquarePatchInput, eval_square_patch};
use super::{MeshFeatureOptions, SurfacingDeformKind, SurfacingOperation};
use crate::surfacing::advanced_ops::offset_surface;
use crate::surfacing::align_rebuild::{
    AlignSurfaceOptions, align_surface_edge_with_options, fair_surface_with_options,
    rebuild_surface_with_options,
};
use crate::surfacing::fillets_blends::{
    FilletTrimType, SurfaceFilletSpec, build_flange, build_freeform_blend, build_surface_fillet,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, SkinOptions, rail_surface, revolve_nurbs_surface,
    skin_surface, skin_surface_with_options,
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{ExtendMode, extend_surface_edge};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};

/// Bundled inputs for `eval_extend_patch` (#4253).
pub(super) struct ExtendPatchInput<'a> {
    pub base_surface: &'a NurbsSurfacePatch,
    pub edge: SurfaceBoundaryEdge,
    pub distance: Option<f64>,
    pub percent: Option<f64>,
    pub mode: ExtendMode,
    pub merge: bool,
}

/// Bundled inputs for `eval_align_patch` (#4254).
pub(super) struct AlignPatchInput<'a> {
    pub master_surface: &'a NurbsSurfacePatch,
    pub master_edge: SurfaceBoundaryEdge,
    pub slave_surface: &'a NurbsSurfacePatch,
    pub slave_edge: SurfaceBoundaryEdge,
    pub continuity: ContinuityOrder,
    pub gap: Option<f64>,
    pub options: Option<AlignSurfaceOptions>,
}

/// Bundled inputs for `eval_rebuild_patch` (#4254).
pub(super) struct RebuildPatchInput<'a> {
    pub base_surface: &'a NurbsSurfacePatch,
    pub u_degree: usize,
    pub v_degree: usize,
    pub u_spans: usize,
    pub v_spans: usize,
    pub non_rational: bool,
    pub max_deviation: Option<f64>,
}

/// Bundled inputs for `eval_fair_patch` (#4254).
pub(super) struct FairPatchInput<'a> {
    pub base_surface: &'a NurbsSurfacePatch,
    pub smoothing_factor: f64,
    pub iterations: usize,
    pub lock_boundary: bool,
    pub smooth_u: bool,
    pub smooth_v: bool,
    pub edge_influence: f64,
}

pub(super) fn unexpected_variant_err(
    group: &str,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    Err(PrimarySurfaceError::InvalidInput(format!(
        "surfacing dispatch mismatch: expected {group} variant"
    )))
}

pub(super) fn eval_primary(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::Skin { sections, options } => {
            eval_skin_patch(sections, options.as_ref())
        }
        SurfacingOperation::Rail { .. } => eval_rail_op(op),
        SurfacingOperation::Square { .. } => eval_square_op(op),
        SurfacingOperation::Revolve { .. } => eval_revolve_op(op),
        _ => unexpected_variant_err("primary"),
    }
}

pub(super) fn eval_dressup(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::SurfaceOffset {
            base_surface,
            distance,
        } => offset_surface(base_surface, *distance).map_err(PrimarySurfaceError::InvalidInput),
        SurfacingOperation::FreeformBlend { spec } => {
            build_freeform_blend(spec).map_err(PrimarySurfaceError::InvalidInput)
        }
        SurfacingOperation::Flange { spec } => {
            build_flange(spec).map_err(PrimarySurfaceError::InvalidInput)
        }
        _ => unexpected_variant_err("dressup"),
    }
}

pub(super) fn eval_fillet(
    spec: &SurfaceFilletSpec,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if spec.trim_type == FilletTrimType::Automatic {
        return body_only_err("SurfaceFillet with Automatic trim produces a multi-face B-Rep body");
    }
    build_surface_fillet(spec).map_err(PrimarySurfaceError::InvalidInput)
}

pub(super) fn eval_extend_align(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::ExtendSurface { .. } => eval_extend_op(op),
        SurfacingOperation::AlignSurface { .. } => eval_align_op(op),
        _ => unexpected_variant_err("extend/align"),
    }
}

pub(super) fn eval_rebuild_fair(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::RebuildSurface { .. } => eval_rebuild_op(op),
        SurfacingOperation::FairSurface { .. } => eval_fair_op(op),
        _ => unexpected_variant_err("rebuild/fair"),
    }
}

pub(super) fn ext_op(
    op: &SurfacingOperation,
    mesh_options: Option<MeshFeatureOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::DeformSurface { .. } => eval_deform_op(op),
        SurfacingOperation::MeshSurface {
            kind,
            mesh,
            iterations,
            factor,
        } => eval_mesh_surface(*kind, mesh, *iterations, *factor, mesh_options),
        SurfacingOperation::CvSculpt {
            base_surface,
            offsets,
        } => eval_cv_sculpt(base_surface, offsets),
        _ => unexpected_variant_err("deform/mesh/sculpt"),
    }
}

fn eval_skin_patch(
    sections: &[NurbsCurve3D],
    options: Option<&SkinOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match options {
        Some(opts) => skin_surface_with_options(sections, opts),
        None => skin_surface(sections),
    }
}

fn eval_rail_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Rail {
        profile,
        rail_1,
        rail_2,
        crown,
        parallel,
        ..
    } = op
    else {
        return unexpected_variant_err("rail");
    };
    let mut patch = rail_surface(profile, rail_1, rail_2.as_ref())?;
    if crown.abs() > crate::tolerances::CONFUSION_TOL || *parallel {
        apply_crown_and_mode(&mut patch, *crown, *parallel);
    }
    Ok(patch)
}

fn eval_square_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown,
        boundary_continuity,
    } = op
    else {
        return unexpected_variant_err("square");
    };
    eval_square_patch(&SquarePatchInput::new(
        (c0, c1, d0, d1),
        *crown,
        *boundary_continuity,
    ))
}

fn eval_revolve_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Revolve {
        profile,
        axis_origin,
        axis_dir,
        angle_rad,
    } = op
    else {
        return unexpected_variant_err("revolve");
    };
    revolve_nurbs_surface(profile, *axis_origin, *axis_dir, *angle_rad)
}

fn eval_extend_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::ExtendSurface {
        base_surface,
        edge,
        distance,
        percent,
        mode,
        merge,
    } = op
    else {
        return unexpected_variant_err("extend");
    };
    let input = build_extend_input(base_surface, *edge, (*distance, *percent), (*mode, *merge));
    eval_extend_patch(&input)
}

fn build_extend_input(
    base_surface: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    lengths: (Option<f64>, Option<f64>),
    flags: (ExtendMode, bool),
) -> ExtendPatchInput<'_> {
    ExtendPatchInput {
        base_surface,
        edge,
        distance: lengths.0,
        percent: lengths.1,
        mode: flags.0,
        merge: flags.1,
    }
}

fn eval_align_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::AlignSurface {
        master_surface,
        master_edge,
        slave_surface,
        slave_edge,
        continuity,
        gap,
        options,
    } = op
    else {
        return unexpected_variant_err("align");
    };
    let input = build_align_input(
        (master_surface, *master_edge),
        (slave_surface, *slave_edge),
        (*continuity, *gap, *options),
    );
    eval_align_patch(&input)
}

fn build_align_input<'a>(
    master: (&'a NurbsSurfacePatch, SurfaceBoundaryEdge),
    slave: (&'a NurbsSurfacePatch, SurfaceBoundaryEdge),
    opts: (ContinuityOrder, Option<f64>, Option<AlignSurfaceOptions>),
) -> AlignPatchInput<'a> {
    AlignPatchInput {
        master_surface: master.0,
        master_edge: master.1,
        slave_surface: slave.0,
        slave_edge: slave.1,
        continuity: opts.0,
        gap: opts.1,
        options: opts.2,
    }
}

fn eval_rebuild_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::RebuildSurface {
        base_surface,
        u_degree,
        v_degree,
        u_spans,
        v_spans,
        non_rational,
        max_deviation,
    } = op
    else {
        return unexpected_variant_err("rebuild");
    };
    let input = build_rebuild_input(
        base_surface,
        (*u_degree, *v_degree, *u_spans, *v_spans),
        (*non_rational, *max_deviation),
    );
    eval_rebuild_patch(&input)
}

fn build_rebuild_input(
    base_surface: &NurbsSurfacePatch,
    grid: (usize, usize, usize, usize),
    opts: (bool, Option<f64>),
) -> RebuildPatchInput<'_> {
    RebuildPatchInput {
        base_surface,
        u_degree: grid.0,
        v_degree: grid.1,
        u_spans: grid.2,
        v_spans: grid.3,
        non_rational: opts.0,
        max_deviation: opts.1,
    }
}

fn eval_fair_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::FairSurface {
        base_surface,
        smoothing_factor,
        iterations,
        lock_boundary,
        smooth_u,
        smooth_v,
        edge_influence,
    } = op
    else {
        return unexpected_variant_err("fair");
    };
    let input = build_fair_input(
        base_surface,
        (*smoothing_factor, *iterations, *edge_influence),
        (*lock_boundary, *smooth_u, *smooth_v),
    );
    eval_fair_patch(&input)
}

fn build_fair_input(
    base_surface: &NurbsSurfacePatch,
    scalars: (f64, usize, f64),
    flags: (bool, bool, bool),
) -> FairPatchInput<'_> {
    FairPatchInput {
        base_surface,
        smoothing_factor: scalars.0,
        iterations: scalars.1,
        lock_boundary: flags.0,
        smooth_u: flags.1,
        smooth_v: flags.2,
        edge_influence: scalars.2,
    }
}

fn eval_deform_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::DeformSurface {
        kind,
        base_surface,
        magnitude,
        axis,
        axis_origin,
        range_min,
        range_max,
        lattice_counts,
    } = op
    else {
        return unexpected_variant_err("deform");
    };
    let input = build_deform_input(
        (*kind, base_surface, *magnitude),
        (*axis, *axis_origin, *range_min, *range_max, *lattice_counts),
    );
    eval_deform_surface(&input)
}

fn build_deform_input<'a>(
    head: (SurfacingDeformKind, &'a NurbsSurfacePatch, f64),
    frame: (u8, Option<[f64; 3]>, f64, f64, Option<[usize; 3]>),
) -> DeformSurfaceInput<'a> {
    DeformSurfaceInput {
        kind: head.0,
        base_surface: head.1,
        magnitude: head.2,
        axis: frame.0,
        axis_origin: frame.1,
        range_min: frame.2,
        range_max: frame.3,
        lattice_counts: frame.4,
    }
}

fn eval_extend_patch(
    input: &ExtendPatchInput<'_>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let dist = resolve_extend_distance(
        input.base_surface,
        input.edge,
        input.distance,
        input.percent,
    )
    .map_err(PrimarySurfaceError::InvalidInput)?;
    let effective = if input.merge {
        ExtendMode::Merge
    } else {
        input.mode
    };
    extend_surface_edge(input.base_surface, input.edge, dist, effective)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}

fn eval_align_patch(input: &AlignPatchInput<'_>) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_align_gap(input.gap)?;
    align_surface_edge_with_options(
        input.master_surface,
        input.master_edge,
        input.slave_surface,
        input.slave_edge,
        input.continuity,
        input.options.unwrap_or_default(),
    )
    .map_err(PrimarySurfaceError::InvalidInput)
}

fn validate_align_gap(gap: Option<f64>) -> Result<(), PrimarySurfaceError> {
    if let Some(g) = gap
        && (!g.is_finite() || !(0.0..=100.0).contains(&g))
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "alignSurface: gap ({g}) out of 0..=100"
        )));
    }
    Ok(())
}

fn eval_rebuild_patch(
    input: &RebuildPatchInput<'_>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    rebuild_surface_with_options(
        input.base_surface,
        input.u_degree,
        input.v_degree,
        input.u_spans,
        input.v_spans,
        input.non_rational,
        input.max_deviation,
    )
    .map(|res| res.patch)
    .map_err(PrimarySurfaceError::InvalidInput)
}

fn eval_fair_patch(input: &FairPatchInput<'_>) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    fair_surface_with_options(
        input.base_surface,
        input.smoothing_factor,
        input.iterations,
        input.lock_boundary,
        input.smooth_u,
        input.smooth_v,
        input.edge_influence,
    )
    .map_err(PrimarySurfaceError::InvalidInput)
}
