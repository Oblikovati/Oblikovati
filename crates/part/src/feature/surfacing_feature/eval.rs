// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation of first-class `SurfacingOperation` variants into `NurbsSurfacePatch`
//! or ADR-0044 `BrepBodyModel` (#4251, #4252, #4253, #4254, #4257, #4261).

use super::cv_sculpt::eval_cv_sculpt;
use super::eval_ext::{eval_curve_3d_body, eval_deform_surface, eval_mesh_surface};
use super::eval_helpers::{apply_crown_and_mode, build_subd_body_model, resolve_extend_distance};
use super::eval_primitives::{body_only_err, eval_primitive_body, eval_primitive_patch};
use super::{SurfaceTrimTool, SurfacingCurveKind, SurfacingMeshKind, SurfacingOperation};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::advanced_ops::offset_surface;
use crate::surfacing::align_rebuild::{
    align_surface_edge_with_options, fair_surface_with_options, rebuild_surface_with_options,
};
use crate::surfacing::fillets_blends::{
    FilletTrimType, build_flange, build_freeform_blend, build_surface_fillet,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, rail_surface, revolve_nurbs_surface, skin_surface,
    skin_surface_with_options, square_coons_patch,
};
use crate::surfacing::trim_extend::{
    ExtendMode, TrimKeepRegion, extend_surface_edge, trim_body_by_3d_curve, trim_body_by_plane,
    trim_body_with_uv_loop, trim_surface_by_3d_curve, trim_surface_by_plane,
    trim_surface_with_uv_loop, untrim_surface,
};

impl SurfacingOperation {
    /// Evaluate this operation into its exact NURBS surface patch (for untrimmed single-patch ops).
    pub fn build_patch(&self) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        if let Some(res) = self.eval_primary_patch() {
            return res;
        }
        if let Some(res) = eval_primitive_patch(self) {
            return res;
        }
        if let Some(res) = self.eval_modify_patch() {
            return res;
        }
        self.eval_ext_patch()
    }

    /// Evaluate this operation into an ADR-0044 `BrepBodyModel`.
    pub fn build_body_model(&self) -> Result<BrepBodyModel, String> {
        if let Some(res) = eval_primitive_body(self) {
            return res;
        }
        if let Some(res) = self.eval_trim_or_subd_body() {
            return res;
        }
        self.build_patch()
            .map(|patch| patch.to_brep_body_model())
            .map_err(|cause| cause.to_string())
    }

    /// Return `true` when this operation edits/deforms an existing body in place rather than
    /// creating a new independent body (#4250, #4253, #4254, #4258, #4259).
    pub fn is_in_place_edit(&self) -> bool {
        match self {
            Self::TrimSurface { .. }
            | Self::UntrimSurface { .. }
            | Self::ExtendSurface { .. }
            | Self::AlignSurface { .. }
            | Self::RebuildSurface { .. }
            | Self::FairSurface { .. }
            | Self::SubdSurface { .. }
            | Self::DeformSurface { .. }
            | Self::CvSculpt { .. } => true,
            Self::Curve3D { kind, .. } => is_in_place_curve(*kind),
            Self::MeshSurface { kind, .. } => is_in_place_mesh(*kind),
            _ => false,
        }
    }

    fn eval_primary_patch(&self) -> Option<Result<NurbsSurfacePatch, PrimarySurfaceError>> {
        match self {
            Self::Skin { sections, options } => Some(eval_skin_patch(sections, options.as_ref())),
            Self::Rail { .. } => Some(eval_rail_op(self)),
            Self::Square { .. } => Some(eval_square_op(self)),
            Self::Revolve { .. } => Some(eval_revolve_op(self)),
            Self::SurfaceOffset {
                base_surface,
                distance,
            } => Some(
                offset_surface(base_surface, *distance).map_err(PrimarySurfaceError::InvalidInput),
            ),
            Self::FreeformBlend { spec } => {
                Some(build_freeform_blend(spec).map_err(PrimarySurfaceError::InvalidInput))
            }
            Self::Flange { spec } => {
                Some(build_flange(spec).map_err(PrimarySurfaceError::InvalidInput))
            }
            _ => None,
        }
    }

    fn eval_modify_patch(&self) -> Option<Result<NurbsSurfacePatch, PrimarySurfaceError>> {
        match self {
            Self::SurfaceFillet { spec } => Some(eval_fillet_patch(spec)),
            Self::ExtendSurface { .. } => Some(eval_extend_op(self)),
            Self::AlignSurface { .. } => Some(eval_align_op(self)),
            Self::RebuildSurface { .. } => Some(eval_rebuild_op(self)),
            Self::FairSurface { .. } => Some(eval_fair_op(self)),
            _ => None,
        }
    }

    fn eval_ext_patch(&self) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        match self {
            Self::SetPlanar { .. } => body_only_err("SetPlanar produces a trimmed B-Rep body"),
            Self::TrimSurface { .. } => body_only_err("TrimSurface produces a trimmed B-Rep body"),
            Self::UntrimSurface { .. } => body_only_err("UntrimSurface operates on a B-Rep body"),
            Self::SubdSurface { .. } => {
                body_only_err("SubdSurface produces a multi-patch NURBS B-Rep body")
            }
            Self::Curve3D { .. } => body_only_err("Curve3D produces a 0-face 3D wire B-Rep body"),
            Self::DeformSurface { .. } => eval_deform_op(self),
            Self::MeshSurface {
                kind,
                mesh,
                iterations,
                factor,
            } => eval_mesh_surface(*kind, mesh, *iterations, *factor),
            Self::CvSculpt {
                base_surface,
                offsets,
            } => eval_cv_sculpt(base_surface, offsets),
            _ => unreachable!("handled by earlier patch groups"),
        }
    }

    fn eval_trim_or_subd_body(&self) -> Option<Result<BrepBodyModel, String>> {
        match self {
            Self::TrimSurface {
                base_surface,
                base_body,
                tool,
                keep,
            } => Some(eval_trim_body(
                base_surface,
                base_body.as_deref(),
                tool,
                *keep,
            )),
            Self::UntrimSurface { body, face_index } => {
                Some(untrim_surface(body, *face_index).map_err(|e| e.to_string()))
            }
            Self::SubdSurface { .. } => Some(eval_subd_op(self)),
            Self::Curve3D { curve, .. } => Some(eval_curve_3d_body(curve)),
            _ => None,
        }
    }
}

fn eval_skin_patch(
    sections: &[crate::surfacing::NurbsCurve3D],
    options: Option<&crate::surfacing::primary_surfaces::SkinOptions>,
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
        unreachable!();
    };
    let mut patch = rail_surface(profile, rail_1, rail_2.as_ref())?;
    if crown.abs() > crate::tolerances::DIRECTION_TOL || *parallel {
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
        ..
    } = op
    else {
        unreachable!();
    };
    let mut patch = square_coons_patch(c0, c1, d0, d1)?;
    if crown.abs() > crate::tolerances::DIRECTION_TOL {
        apply_crown_and_mode(&mut patch, *crown, false);
    }
    Ok(patch)
}

fn eval_revolve_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Revolve {
        profile,
        axis_origin,
        axis_dir,
        angle_rad,
    } = op
    else {
        unreachable!();
    };
    revolve_nurbs_surface(profile, *axis_origin, *axis_dir, *angle_rad)
}

fn eval_fillet_patch(
    spec: &crate::surfacing::fillets_blends::SurfaceFilletSpec,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if spec.trim_type == FilletTrimType::Automatic {
        return body_only_err("SurfaceFillet with Automatic trim produces a multi-face B-Rep body");
    }
    build_surface_fillet(spec).map_err(PrimarySurfaceError::InvalidInput)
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
        unreachable!();
    };
    let dist = resolve_extend_distance(base_surface, *edge, *distance, *percent)
        .map_err(PrimarySurfaceError::InvalidInput)?;
    let effective = if *merge { ExtendMode::Merge } else { *mode };
    extend_surface_edge(base_surface, *edge, dist, effective)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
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
        unreachable!();
    };
    if let Some(g) = *gap
        && (!g.is_finite() || !(0.0..=100.0).contains(&g))
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "alignSurface: gap ({g}) out of 0..=100"
        )));
    }
    align_surface_edge_with_options(
        master_surface,
        *master_edge,
        slave_surface,
        *slave_edge,
        *continuity,
        options.unwrap_or_default(),
    )
    .map_err(PrimarySurfaceError::InvalidInput)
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
        unreachable!();
    };
    rebuild_surface_with_options(
        base_surface,
        *u_degree,
        *v_degree,
        *u_spans,
        *v_spans,
        *non_rational,
        *max_deviation,
    )
    .map(|res| res.patch)
    .map_err(PrimarySurfaceError::InvalidInput)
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
        unreachable!();
    };
    fair_surface_with_options(
        base_surface,
        *smoothing_factor,
        *iterations,
        *lock_boundary,
        *smooth_u,
        *smooth_v,
        *edge_influence,
    )
    .map_err(PrimarySurfaceError::InvalidInput)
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
        unreachable!();
    };
    eval_deform_surface(
        *kind,
        base_surface,
        *magnitude,
        *axis,
        *axis_origin,
        *range_min,
        *range_max,
        *lattice_counts,
    )
}

fn eval_subd_op(op: &SurfacingOperation) -> Result<BrepBodyModel, String> {
    let SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels,
        edge_creases,
        vertex_creases,
    } = op
    else {
        unreachable!();
    };
    build_subd_body_model(
        vertices,
        faces,
        *subdiv_levels,
        edge_creases,
        vertex_creases,
    )
}

fn eval_trim_body(
    base_surface: &NurbsSurfacePatch,
    base_body: Option<&BrepBodyModel>,
    tool: &SurfaceTrimTool,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, String> {
    if let Some(body) = base_body {
        return eval_trim_existing_body(body, tool, keep);
    }
    match tool {
        SurfaceTrimTool::UvLoop { uv_loop } => {
            trim_surface_with_uv_loop(base_surface, uv_loop, keep)
        }
        SurfaceTrimTool::Curve3D { curve, direction } => {
            trim_surface_by_3d_curve(base_surface, curve, *direction, keep)
        }
        SurfaceTrimTool::Plane { origin, normal } => {
            trim_surface_by_plane(base_surface, *origin, *normal, keep)
        }
    }
    .map_err(|e| e.to_string())
}

fn eval_trim_existing_body(
    body: &BrepBodyModel,
    tool: &SurfaceTrimTool,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, String> {
    match tool {
        SurfaceTrimTool::UvLoop { uv_loop } => trim_body_with_uv_loop(body, uv_loop, keep),
        SurfaceTrimTool::Curve3D { curve, direction } => {
            trim_body_by_3d_curve(body, curve, *direction, keep)
        }
        SurfaceTrimTool::Plane { origin, normal } => {
            trim_body_by_plane(body, *origin, *normal, keep)
        }
    }
    .map_err(|e| e.to_string())
}

fn is_in_place_curve(kind: SurfacingCurveKind) -> bool {
    matches!(
        kind,
        SurfacingCurveKind::ReverseCurve
            | SurfacingCurveKind::RebuildCurve
            | SurfacingCurveKind::FairCurve
            | SurfacingCurveKind::PlanarizeCurve
    )
}

fn is_in_place_mesh(kind: SurfacingMeshKind) -> bool {
    matches!(
        kind,
        SurfacingMeshKind::MeshSmooth
            | SurfacingMeshKind::MeshReduce
            | SurfacingMeshKind::MeshHoleFill
            | SurfacingMeshKind::MeshOffset
    )
}
