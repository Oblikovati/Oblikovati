// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation of first-class `SurfacingOperation` variants into `NurbsSurfacePatch`
//! or ADR-0044 `BrepBodyModel` (#4251, #4252, #4253, #4254, #4257, #4261).

use super::eval_ext::{eval_curve_3d_body, eval_deform_surface, eval_mesh_surface};
use super::eval_helpers::{apply_crown_and_mode, build_subd_body_model, resolve_extend_distance};
use super::{
    SurfaceTrimTool, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingGeometryRef,
    SurfacingMeshKind, SurfacingOperation,
};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::advanced_ops::{offset_surface, set_planar};
use crate::surfacing::align_rebuild::{
    align_surface_edge_with_options, fair_surface_with_options, rebuild_surface_with_options,
};
use crate::surfacing::fillets_blends::{
    FilletTrimType, build_flange, build_freeform_blend, build_surface_fillet,
    build_surface_fillet_with_trim,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_cone_with_options,
    primitive_cube_with_options, primitive_cylinder_with_options, primitive_plane_with_options,
    primitive_sphere_with_options, primitive_torus_with_options, rail_surface,
    revolve_nurbs_surface, skin_surface, skin_surface_with_options, square_coons_patch,
};
use crate::surfacing::trim_extend::{
    ExtendMode, extend_surface_edge, trim_body_by_3d_curve, trim_body_by_plane,
    trim_body_with_uv_loop, trim_surface_by_3d_curve, trim_surface_by_plane,
    trim_surface_with_uv_loop, untrim_surface,
};

impl SurfacingOperation {
    /// Evaluate this operation into its exact NURBS surface patch (for untrimmed single-patch ops).
    pub fn build_patch(&self) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        match self {
            Self::Skin { sections, options } => match options {
                Some(opts) => skin_surface_with_options(sections, opts),
                None => skin_surface(sections),
            },
            Self::Rail {
                profile,
                rail_1,
                rail_2,
                crown,
                parallel,
                ..
            } => {
                let mut patch = rail_surface(profile, rail_1, rail_2.as_ref())?;
                if crown.abs() > 1e-9 || *parallel {
                    apply_crown_and_mode(&mut patch, *crown, *parallel);
                }
                Ok(patch)
            }
            Self::Square {
                c0,
                c1,
                d0,
                d1,
                crown,
                ..
            } => {
                let mut patch = square_coons_patch(c0, c1, d0, d1)?;
                if crown.abs() > 1e-9 {
                    apply_crown_and_mode(&mut patch, *crown, false);
                }
                Ok(patch)
            }
            Self::Revolve {
                profile,
                axis_origin,
                axis_dir,
                angle_rad,
            } => revolve_nurbs_surface(profile, *axis_origin, *axis_dir, *angle_rad),
            Self::PrimitivePlane {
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
            Self::PrimitiveCylinder {
                origin,
                axis,
                radius,
                height,
                degree,
                spans,
                sweep,
                caps,
            } => {
                if caps.unwrap_or(0) > 0 {
                    return Err(PrimarySurfaceError::InvalidInput(
                        "PrimitiveCylinder with caps produces a multi-face B-Rep body; use build_body_model()".into(),
                    ));
                }
                let body = primitive_cylinder_with_options(
                    *origin, *axis, *radius, *height, *degree, *spans, *sweep, None,
                )?;
                let bs =
                    body.faces[0].surface.bspline.as_ref().ok_or_else(|| {
                        PrimarySurfaceError::InvalidInput("missing bspline".into())
                    })?;
                NurbsSurfacePatch::from_bspline_surface_model(bs)
            }
            Self::PrimitiveSphere {
                center,
                radius,
                degree,
                spans,
                sweep,
            } => primitive_sphere_with_options(*center, *radius, *degree, *spans, *sweep),
            Self::PrimitiveCone {
                origin,
                axis,
                bottom_radius,
                top_radius,
                height,
                degree,
                spans,
                sweep,
                caps,
            } => {
                if caps.unwrap_or(0) > 0 {
                    return Err(PrimarySurfaceError::InvalidInput(
                        "PrimitiveCone with caps produces a multi-face B-Rep body; use build_body_model()".into(),
                    ));
                }
                let body = primitive_cone_with_options(
                    *origin,
                    *axis,
                    *bottom_radius,
                    *top_radius,
                    *height,
                    *degree,
                    *spans,
                    *sweep,
                    None,
                )?;
                let bs =
                    body.faces[0].surface.bspline.as_ref().ok_or_else(|| {
                        PrimarySurfaceError::InvalidInput("missing bspline".into())
                    })?;
                NurbsSurfacePatch::from_bspline_surface_model(bs)
            }
            Self::PrimitiveTorus {
                center,
                axis,
                major_radius,
                minor_radius,
                degree,
                spans,
                sweep,
            } => primitive_torus_with_options(
                *center,
                *axis,
                *major_radius,
                *minor_radius,
                *degree,
                *spans,
                *sweep,
            ),
            Self::PrimitiveCube { .. } => Err(PrimarySurfaceError::InvalidInput(
                "PrimitiveCube produces a 6-face B-Rep body; use build_body_model()".into(),
            )),
            Self::SetPlanar { .. } => Err(PrimarySurfaceError::InvalidInput(
                "SetPlanar produces a trimmed B-Rep body; use build_body_model()".into(),
            )),
            Self::SurfaceOffset {
                base_surface,
                distance,
            } => offset_surface(base_surface, *distance).map_err(PrimarySurfaceError::InvalidInput),
            Self::FreeformBlend { spec } => {
                build_freeform_blend(spec).map_err(PrimarySurfaceError::InvalidInput)
            }
            Self::Flange { spec } => build_flange(spec).map_err(PrimarySurfaceError::InvalidInput),
            Self::SurfaceFillet { spec } => {
                if spec.trim_type == FilletTrimType::Automatic {
                    return Err(PrimarySurfaceError::InvalidInput(
                        "SurfaceFillet with Automatic trim produces a multi-face B-Rep body; use build_body_model()".into(),
                    ));
                }
                build_surface_fillet(spec).map_err(PrimarySurfaceError::InvalidInput)
            }
            Self::TrimSurface { .. } => Err(PrimarySurfaceError::InvalidInput(
                "TrimSurface produces a trimmed B-Rep body; use build_body_model()".into(),
            )),
            Self::UntrimSurface { .. } => Err(PrimarySurfaceError::InvalidInput(
                "UntrimSurface operates on a B-Rep body; use build_body_model()".into(),
            )),
            Self::ExtendSurface {
                base_surface,
                edge,
                distance,
                percent,
                mode,
                merge,
            } => {
                let resolved_dist =
                    resolve_extend_distance(base_surface, *edge, *distance, *percent)
                        .map_err(PrimarySurfaceError::InvalidInput)?;
                let effective_mode = if *merge { ExtendMode::Merge } else { *mode };
                extend_surface_edge(base_surface, *edge, resolved_dist, effective_mode)
                    .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
            }
            Self::AlignSurface {
                master_surface,
                master_edge,
                slave_surface,
                slave_edge,
                continuity,
                gap,
                options,
            } => {
                if let Some(g) = *gap
                    && (!g.is_finite() || !(0.0..=100.0).contains(&g))
                {
                    return Err(PrimarySurfaceError::InvalidInput(format!(
                        "alignSurface: gap ({g}) must be finite and between 0.0 and 100.0"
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
            Self::RebuildSurface {
                base_surface,
                u_degree,
                v_degree,
                u_spans,
                v_spans,
                non_rational,
                max_deviation,
            } => rebuild_surface_with_options(
                base_surface,
                *u_degree,
                *v_degree,
                *u_spans,
                *v_spans,
                *non_rational,
                *max_deviation,
            )
            .map(|res| res.patch)
            .map_err(PrimarySurfaceError::InvalidInput),
            Self::FairSurface {
                base_surface,
                smoothing_factor,
                iterations,
                lock_boundary,
                smooth_u,
                smooth_v,
                edge_influence,
            } => fair_surface_with_options(
                base_surface,
                *smoothing_factor,
                *iterations,
                *lock_boundary,
                *smooth_u,
                *smooth_v,
                *edge_influence,
            )
            .map_err(PrimarySurfaceError::InvalidInput),
            Self::SubdSurface { .. } => Err(PrimarySurfaceError::InvalidInput(
                "SubdSurface produces a multi-patch NURBS B-Rep body; use build_body_model()"
                    .into(),
            )),
            Self::Curve3D { .. } => Err(PrimarySurfaceError::InvalidInput(
                "Curve3D produces a 0-face 3D wire B-Rep body; use build_body_model()".into(),
            )),
            Self::DeformSurface {
                kind,
                base_surface,
                magnitude,
                axis,
                range_min,
                range_max,
                lattice_counts,
            } => eval_deform_surface(
                *kind,
                base_surface,
                *magnitude,
                *axis,
                *range_min,
                *range_max,
                *lattice_counts,
            ),
            Self::MeshSurface {
                kind,
                mesh,
                iterations,
                factor,
            } => eval_mesh_surface(*kind, mesh, *iterations, *factor),
        }
    }

    /// Evaluate this operation into an ADR-0044 `BrepBodyModel` (supporting untrimmed patches,
    /// trimmed surfaces, stitched fillets, and multi-patch SubD-to-NURBS surface bodies).
    pub fn build_body_model(&self) -> Result<BrepBodyModel, String> {
        match self {
            Self::PrimitiveCylinder {
                origin,
                axis,
                radius,
                height,
                degree,
                spans,
                sweep,
                caps,
            } => primitive_cylinder_with_options(
                *origin, *axis, *radius, *height, *degree, *spans, *sweep, *caps,
            )
            .map_err(|e| e.to_string()),
            Self::PrimitiveCone {
                origin,
                axis,
                bottom_radius,
                top_radius,
                height,
                degree,
                spans,
                sweep,
                caps,
            } => primitive_cone_with_options(
                *origin,
                *axis,
                *bottom_radius,
                *top_radius,
                *height,
                *degree,
                *spans,
                *sweep,
                *caps,
            )
            .map_err(|e| e.to_string()),
            Self::PrimitiveCube {
                origin,
                size_x,
                size_y,
                size_z,
                degree,
                spans,
            } => primitive_cube_with_options(*origin, *size_x, *size_y, *size_z, *degree, *spans)
                .map_err(|e| e.to_string()),
            Self::SetPlanar {
                boundary,
                planarity_tol,
            } => set_planar(boundary, *planarity_tol),
            Self::SurfaceFillet { spec } => {
                build_surface_fillet_with_trim(spec).map(|res| res.stitched_shell)
            }
            Self::TrimSurface {
                base_surface,
                base_body,
                tool,
                keep,
            } => {
                if let Some(body) = base_body {
                    match tool {
                        SurfaceTrimTool::UvLoop { uv_loop } => {
                            trim_body_with_uv_loop(body, uv_loop, *keep).map_err(|e| e.to_string())
                        }
                        SurfaceTrimTool::Curve3D { curve, direction } => {
                            trim_body_by_3d_curve(body, curve, *direction, *keep)
                                .map_err(|e| e.to_string())
                        }
                        SurfaceTrimTool::Plane { origin, normal } => {
                            trim_body_by_plane(body, *origin, *normal, *keep)
                                .map_err(|e| e.to_string())
                        }
                    }
                } else {
                    match tool {
                        SurfaceTrimTool::UvLoop { uv_loop } => {
                            trim_surface_with_uv_loop(base_surface, uv_loop, *keep)
                                .map_err(|e| e.to_string())
                        }
                        SurfaceTrimTool::Curve3D { curve, direction } => {
                            trim_surface_by_3d_curve(base_surface, curve, *direction, *keep)
                                .map_err(|e| e.to_string())
                        }
                        SurfaceTrimTool::Plane { origin, normal } => {
                            trim_surface_by_plane(base_surface, *origin, *normal, *keep)
                                .map_err(|e| e.to_string())
                        }
                    }
                }
            }
            Self::UntrimSurface { body, face_index } => {
                untrim_surface(body, *face_index).map_err(|e| e.to_string())
            }
            Self::SubdSurface {
                vertices,
                faces,
                subdiv_levels,
                edge_creases,
                vertex_creases,
            } => build_subd_body_model(
                vertices,
                faces,
                *subdiv_levels,
                edge_creases,
                vertex_creases,
            ),
            Self::Curve3D { curve, .. } => eval_curve_3d_body(curve),
            other => other
                .build_patch()
                .map(|patch| patch.to_brep_body_model())
                .map_err(|cause| cause.to_string()),
        }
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
            | Self::DeformSurface { .. } => true,
            Self::Curve3D { kind, .. } => matches!(
                kind,
                SurfacingCurveKind::ReverseCurve
                    | SurfacingCurveKind::RebuildCurve
                    | SurfacingCurveKind::FairCurve
                    | SurfacingCurveKind::PlanarizeCurve
            ),
            Self::MeshSurface { kind, .. } => matches!(
                kind,
                SurfacingMeshKind::MeshSmooth
                    | SurfacingMeshKind::MeshReduce
                    | SurfacingMeshKind::MeshHoleFill
                    | SurfacingMeshKind::MeshOffset
            ),
            _ => false,
        }
    }
}

impl SurfacingFeatureDefinition {
    /// Return the referenced upstream feature name whose body this feature replaces in place,
    /// or `None` for creation operations and unreferenced standalone operations.
    pub fn in_place_target_feature_name(&self) -> Option<&str> {
        if !self.operation().is_in_place_edit() {
            return None;
        }
        fn ref_feature_name(r: &SurfacingGeometryRef) -> Option<&str> {
            match r {
                SurfacingGeometryRef::SurfaceBody { feature, .. }
                | SurfacingGeometryRef::ModelEdge { feature, .. } => Some(feature.as_str()),
                SurfacingGeometryRef::SketchCurve { .. }
                | SurfacingGeometryRef::WorkPlane { .. } => None,
            }
        }
        let refs = self.input_refs();
        if matches!(self.operation(), SurfacingOperation::AlignSurface { .. }) {
            return refs
                .body_refs
                .iter()
                .chain(&refs.face_refs)
                .nth(1)
                .and_then(ref_feature_name);
        }
        refs.body_refs
            .iter()
            .chain(&refs.face_refs)
            .chain(&refs.sketch_curve_refs)
            .find_map(ref_feature_name)
    }
}
