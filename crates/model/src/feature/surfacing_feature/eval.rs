// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation of first-class `SurfacingOperation` variants into `NurbsSurfacePatch`
//! or ADR-0044 `BrepBodyModel` (#4251, #4252, #4253, #4254, #4257, #4261).

use super::eval_ext::{eval_curve_3d_body, eval_deform_surface, eval_mesh_surface};
use super::{SubdEdgeCrease, SurfaceTrimTool, SurfacingOperation};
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
use crate::surfacing::subd::{SubdCage, canonical_edge, subd_to_nurbs_patches};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{
    ExtendMode, extend_surface_edge, trim_surface_by_3d_curve, trim_surface_by_plane,
    trim_surface_with_uv_loop, untrim_surface,
};
use crate::vec3;
use std::collections::BTreeMap;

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
                options,
            } => align_surface_edge_with_options(
                master_surface,
                *master_edge,
                slave_surface,
                *slave_edge,
                *continuity,
                options.unwrap_or_default(),
            )
            .map_err(PrimarySurfaceError::InvalidInput),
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
                tool,
                keep,
            } => match tool {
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
            },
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
}

fn resolve_extend_distance(
    base_surface: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    distance: Option<f64>,
    percent: Option<f64>,
) -> Result<f64, String> {
    match (distance, percent) {
        (Some(d), None) => Ok(d),
        (None, Some(pct)) => {
            if !pct.is_finite() || pct <= 0.0 {
                return Err(format!(
                    "extendSurface percent ({pct}) must be finite and > 0"
                ));
            }
            let span = average_surface_span_length(base_surface, edge);
            if !span.is_finite() || span <= 1e-9 {
                return Err(
                    "extendSurface percent: base surface has degenerate span length along extend direction"
                        .into(),
                );
            }
            Ok(span * (pct / 100.0))
        }
        (Some(_), Some(_)) => {
            Err("extendSurface: specify either distance or percent, not both".into())
        }
        (None, None) => Err("extendSurface: missing distance or percent".into()),
    }
}

fn average_surface_span_length(patch: &NurbsSurfacePatch, edge: SurfaceBoundaryEdge) -> f64 {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let samples = 5usize;
    let mut total = 0.0;
    for i in 0..samples {
        let s = i as f64 / (samples - 1) as f64;
        let len = match edge {
            SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => {
                let v = v0 + s * (v1 - v0);
                vec3::dist(patch.eval(u0, v), patch.eval(u1, v))
            }
            SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => {
                let u = u0 + s * (u1 - u0);
                vec3::dist(patch.eval(u, v0), patch.eval(u, v1))
            }
        };
        total += len;
    }
    total / samples as f64
}

fn build_subd_body_model(
    vertices: &[[f64; 3]],
    faces: &[Vec<usize>],
    subdiv_levels: usize,
    edge_creases: &[SubdEdgeCrease],
    vertex_creases: &BTreeMap<usize, f64>,
) -> Result<BrepBodyModel, String> {
    let mut cage = SubdCage::new(vertices.to_vec(), faces.to_vec()).map_err(|e| e.to_string())?;
    for crease in edge_creases {
        cage.edge_creases
            .insert(canonical_edge(crease.v0, crease.v1), crease.sharpness);
    }
    cage.vertex_creases = vertex_creases.clone();
    cage.validate().map_err(|e| e.to_string())?;
    let conv = subd_to_nurbs_patches(&cage, subdiv_levels).map_err(|e| e.to_string())?;
    Ok(conv.brep_body)
}

fn apply_crown_and_mode(patch: &mut NurbsSurfacePatch, crown: f64, parallel: bool) {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    if nu < 2 || nv < 2 {
        return;
    }
    let normal = patch.normal(0.5, 0.5).unwrap_or([0.0, 0.0, 1.0]);
    for iu in 0..nu {
        let su = if nu > 1 {
            (std::f64::consts::PI * (iu as f64 / (nu - 1) as f64)).sin()
        } else {
            1.0
        };
        for iv in 0..nv {
            let sv = if nv > 1 {
                (std::f64::consts::PI * (iv as f64 / (nv - 1) as f64)).sin()
            } else {
                1.0
            };
            if crown.abs() > 1e-9 {
                let offset = crown * su * sv;
                patch.cv_grid[iu][iv] = vec3::add(patch.cv_grid[iu][iv], vec3::scale(normal, offset));
            }
            if parallel && iu > 0 && iu + 1 < nu {
                let p0 = patch.cv_grid[0][iv];
                let p1 = patch.cv_grid[nu - 1][iv];
                let t = iu as f64 / (nu - 1) as f64;
                let linear = vec3::lerp(p0, p1, t);
                patch.cv_grid[iu][iv] = vec3::lerp(patch.cv_grid[iu][iv], linear, 0.5);
            }
        }
    }
}
