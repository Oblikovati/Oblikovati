// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation of first-class `SurfacingOperation` variants into `NurbsSurfacePatch`
//! or ADR-0044 `BrepBodyModel` (#4251, #4252, #4253, #4254, #4257, #4261).

use super::cv_sculpt::eval_cv_sculpt;
use super::eval_ext::{
    DeformSurfaceInput, eval_curve_3d_body, eval_deform_surface, eval_mesh_surface,
    eval_solid_mesh_body, is_solid_mesh_mode,
};
use super::eval_helpers::{apply_crown_and_mode, build_subd_body_model, resolve_extend_distance};
use super::eval_primitives::{
    ConePatchInput, CylinderPatchInput, body_only_err, eval_cone_patch, eval_cylinder_patch,
    eval_primitive_body,
};
use super::{SurfaceTrimTool, SurfacingCurveKind, SurfacingMeshKind, SurfacingOperation};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::advanced_ops::offset_surface;
use crate::surfacing::align_rebuild::{
    AlignSurfaceOptions, align_surface_edge_with_options, fair_surface_with_options,
    rebuild_surface_with_options,
};
use crate::surfacing::fillets_blends::{
    FilletTrimType, build_flange, build_freeform_blend, build_surface_fillet,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_plane_with_options,
    primitive_sphere_with_options, primitive_torus_with_options, rail_surface,
    revolve_nurbs_surface, skin_surface, skin_surface_with_options, square_coons_patch,
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{
    ExtendMode, TrimKeepRegion, extend_surface_edge, trim_body_by_3d_curve, trim_body_by_plane,
    trim_body_with_uv_loop, trim_surface_by_3d_curve, trim_surface_by_plane,
    trim_surface_with_uv_loop, untrim_surface,
};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};

impl SurfacingOperation {
    /// Evaluate this operation into its exact NURBS surface patch (for untrimmed single-patch ops).
    pub fn build_patch(&self) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        use SurfacingOperation as Op;
        match self {
            Op::Skin { sections, options } => eval_skin_patch(sections, options.as_ref()),
            Op::Rail {
                profile,
                rail_1,
                rail_2,
                crown,
                parallel,
                ..
            } => eval_rail_patch(profile, rail_1, rail_2.as_ref(), *crown, *parallel),
            Op::Square {
                c0,
                c1,
                d0,
                d1,
                crown,
                ..
            } => eval_square_patch(c0, c1, d0, d1, *crown),
            Op::Revolve {
                profile,
                axis_origin,
                axis_dir,
                angle_rad,
            } => revolve_nurbs_surface(profile, *axis_origin, *axis_dir, *angle_rad),
            Op::PrimitivePlane {
                origin,
                u_axis,
                v_axis,
                width,
                height,
                degree,
                spans,
            } => primitive_plane_with_options(
                *origin, *u_axis, *v_axis, *width, *height, *degree, *spans,
            ),
            Op::PrimitiveCylinder {
                origin,
                axis,
                radius,
                height,
                degree,
                spans,
                sweep,
                caps,
            } => eval_cylinder_patch(CylinderPatchInput {
                origin: *origin,
                axis: *axis,
                radius: *radius,
                height: *height,
                degree: *degree,
                spans: *spans,
                sweep: *sweep,
                caps: *caps,
            }),
            Op::PrimitiveSphere {
                center,
                radius,
                degree,
                spans,
                sweep,
            } => primitive_sphere_with_options(*center, *radius, *degree, *spans, *sweep),
            Op::PrimitiveCone {
                origin,
                axis,
                bottom_radius,
                top_radius,
                height,
                degree,
                spans,
                sweep,
                caps,
            } => eval_cone_patch(ConePatchInput {
                origin: *origin,
                axis: *axis,
                bottom_radius: *bottom_radius,
                top_radius: *top_radius,
                height: *height,
                degree: *degree,
                spans: *spans,
                sweep: *sweep,
                caps: *caps,
            }),
            Op::PrimitiveTorus {
                center: c,
                axis: a,
                major_radius: r_maj,
                minor_radius: r_min,
                degree: d,
                spans: s,
                sweep: w,
            } => primitive_torus_with_options(*c, *a, *r_maj, *r_min, *d, *s, *w),
            Op::PrimitiveCube { .. } => body_only_err("PrimitiveCube produces a 6-face B-Rep body"),
            Op::SetPlanar { .. } => body_only_err("SetPlanar produces a trimmed B-Rep body"),
            Op::SurfaceOffset {
                base_surface,
                distance,
            } => offset_surface(base_surface, *distance).map_err(PrimarySurfaceError::InvalidInput),
            Op::FreeformBlend { spec } => {
                build_freeform_blend(spec).map_err(PrimarySurfaceError::InvalidInput)
            }
            Op::Flange { spec } => build_flange(spec).map_err(PrimarySurfaceError::InvalidInput),
            Op::SurfaceFillet { spec } => eval_fillet_patch(spec),
            Op::TrimSurface { .. } => body_only_err("TrimSurface produces a trimmed B-Rep body"),
            Op::UntrimSurface { .. } => body_only_err("UntrimSurface operates on a B-Rep body"),
            Op::ExtendSurface {
                base_surface,
                edge,
                distance,
                percent,
                mode,
                merge,
            } => eval_extend_patch(base_surface, *edge, *distance, *percent, *mode, *merge),
            Op::AlignSurface {
                master_surface: m,
                master_edge: me,
                slave_surface: s,
                slave_edge: se,
                continuity: c,
                gap: g,
                options: opt,
            } => eval_align_patch(m, *me, s, *se, *c, *g, *opt),
            Op::RebuildSurface {
                base_surface: b,
                u_degree: ud,
                v_degree: vd,
                u_spans: us,
                v_spans: vs,
                non_rational: nr,
                max_deviation: md,
            } => eval_rebuild_patch(b, *ud, *vd, *us, *vs, *nr, *md),
            Op::FairSurface {
                base_surface: b,
                smoothing_factor: sf,
                iterations: it,
                lock_boundary: lb,
                smooth_u: su,
                smooth_v: sv,
                edge_influence: ei,
            } => eval_fair_patch(b, *sf, *it, *lb, *su, *sv, *ei),
            Op::SubdSurface { .. } => {
                body_only_err("SubdSurface produces a multi-patch NURBS B-Rep body")
            }
            Op::Curve3D { .. } => body_only_err("Curve3D produces a 0-face 3D wire B-Rep body"),
            Op::DeformSurface {
                kind,
                base_surface,
                magnitude,
                axis,
                axis_origin,
                range_min,
                range_max,
                lattice_counts,
            } => eval_deform_surface(&DeformSurfaceInput {
                kind: *kind,
                base_surface,
                magnitude: *magnitude,
                axis: *axis,
                axis_origin: *axis_origin,
                range_min: *range_min,
                range_max: *range_max,
                lattice_counts: *lattice_counts,
            }),
            Op::MeshSurface {
                kind,
                mesh,
                iterations,
                factor,
            } => eval_mesh_surface(*kind, mesh, *iterations, *factor),
            Op::CvSculpt {
                base_surface,
                offsets,
            } => eval_cv_sculpt(base_surface, offsets),
        }
    }

    /// Evaluate this operation into an ADR-0044 `BrepBodyModel`.
    pub fn build_body_model(&self) -> Result<BrepBodyModel, String> {
        self.build_body_model_with_mesh_options(None)
    }

    /// Evaluate this operation into an ADR-0044 `BrepBodyModel` honoring optional [`super::MeshFeatureOptions`].
    /// Example: `op.build_body_model_with_mesh_options(None)`.
    pub fn build_body_model_with_mesh_options(
        &self,
        _mesh_options: Option<super::MeshFeatureOptions>,
    ) -> Result<BrepBodyModel, String> {
        if let Some(res) = eval_primitive_body(self) {
            return res;
        }
        if let Some(res) = self.eval_special_body() {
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

    fn eval_special_body(&self) -> Option<Result<BrepBodyModel, String>> {
        self.try_eval_trim_or_untrim_body()
            .or_else(|| self.try_eval_subd_body())
            .or_else(|| self.try_eval_curve_or_solid_mesh_body())
    }

    fn try_eval_trim_or_untrim_body(&self) -> Option<Result<BrepBodyModel, String>> {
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
            _ => None,
        }
    }

    fn try_eval_subd_body(&self) -> Option<Result<BrepBodyModel, String>> {
        let Self::SubdSurface {
            vertices,
            faces,
            subdiv_levels,
            edge_creases,
            vertex_creases,
        } = self
        else {
            return None;
        };
        Some(build_subd_body_model(
            vertices,
            faces,
            *subdiv_levels,
            edge_creases,
            vertex_creases,
        ))
    }

    fn try_eval_curve_or_solid_mesh_body(&self) -> Option<Result<BrepBodyModel, String>> {
        match self {
            Self::Curve3D { curve, .. } => Some(eval_curve_3d_body(curve)),
            Self::MeshSurface {
                kind: SurfacingMeshKind::NurbsToMesh,
                mesh,
                iterations,
                factor,
            } if is_solid_mesh_mode(*iterations, *factor) => Some(eval_solid_mesh_body(mesh)),
            _ => None,
        }
    }
}

fn eval_skin_patch(
    sections: &[NurbsCurve3D],
    options: Option<&crate::surfacing::primary_surfaces::SkinOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match options {
        Some(opts) => skin_surface_with_options(sections, opts),
        None => skin_surface(sections),
    }
}

fn eval_rail_patch(
    profile: &NurbsCurve3D,
    rail_1: &NurbsCurve3D,
    rail_2: Option<&NurbsCurve3D>,
    crown: f64,
    parallel: bool,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let mut patch = rail_surface(profile, rail_1, rail_2)?;
    if crown.abs() > crate::tolerances::DIRECTION_TOL || parallel {
        apply_crown_and_mode(&mut patch, crown, parallel);
    }
    Ok(patch)
}

fn eval_square_patch(
    c0: &NurbsCurve3D,
    c1: &NurbsCurve3D,
    d0: &NurbsCurve3D,
    d1: &NurbsCurve3D,
    crown: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let mut patch = square_coons_patch(c0, c1, d0, d1)?;
    if crown.abs() > crate::tolerances::DIRECTION_TOL {
        apply_crown_and_mode(&mut patch, crown, false);
    }
    Ok(patch)
}

fn eval_fillet_patch(
    spec: &crate::surfacing::fillets_blends::SurfaceFilletSpec,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if spec.trim_type == FilletTrimType::Automatic {
        return body_only_err("SurfaceFillet with Automatic trim produces a multi-face B-Rep body");
    }
    build_surface_fillet(spec).map_err(PrimarySurfaceError::InvalidInput)
}

fn eval_extend_patch(
    base_surface: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    distance: Option<f64>,
    percent: Option<f64>,
    mode: ExtendMode,
    merge: bool,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let dist = resolve_extend_distance(base_surface, edge, distance, percent)
        .map_err(PrimarySurfaceError::InvalidInput)?;
    let effective = if merge { ExtendMode::Merge } else { mode };
    extend_surface_edge(base_surface, edge, dist, effective)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}

fn eval_align_patch(
    master_surface: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave_surface: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    continuity: ContinuityOrder,
    gap: Option<f64>,
    options: Option<AlignSurfaceOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_align_gap(gap)?;
    align_surface_edge_with_options(
        master_surface,
        master_edge,
        slave_surface,
        slave_edge,
        continuity,
        options.unwrap_or_default(),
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
    base: &NurbsSurfacePatch,
    u_deg: usize,
    v_deg: usize,
    u_spans: usize,
    v_spans: usize,
    non_rational: bool,
    max_dev: Option<f64>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    rebuild_surface_with_options(base, u_deg, v_deg, u_spans, v_spans, non_rational, max_dev)
        .map(|res| res.patch)
        .map_err(PrimarySurfaceError::InvalidInput)
}

fn eval_fair_patch(
    base: &NurbsSurfacePatch,
    smooth: f64,
    iters: usize,
    lock: bool,
    smooth_u: bool,
    smooth_v: bool,
    edge_inf: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    fair_surface_with_options(base, smooth, iters, lock, smooth_u, smooth_v, edge_inf)
        .map_err(PrimarySurfaceError::InvalidInput)
}

fn eval_trim_body(
    base: &NurbsSurfacePatch,
    base_body: Option<&BrepBodyModel>,
    tool: &SurfaceTrimTool,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, String> {
    if let Some(body) = base_body {
        return eval_trim_existing_body(body, tool, keep);
    }
    let res = match tool {
        SurfaceTrimTool::UvLoop { uv_loop } => trim_surface_with_uv_loop(base, uv_loop, keep),
        SurfaceTrimTool::Curve3D { curve, direction } => {
            trim_surface_by_3d_curve(base, curve, *direction, keep)
        }
        SurfaceTrimTool::Plane { origin, normal } => {
            trim_surface_by_plane(base, *origin, *normal, keep)
        }
    };
    res.map_err(|e| e.to_string())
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
