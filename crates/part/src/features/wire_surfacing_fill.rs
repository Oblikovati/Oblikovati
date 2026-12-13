// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F04 fill, fit, bridge, and offset surfacing kinds
//! (`fillSurface`, `fitSurface`, `bridgeSurface`, `surfaceOffset`) deserializing canonical
//! `oblikovati_api::wire::featureargs::*` DTOs (#4251, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingGeometryRef, SurfacingInputRefs, SurfacingMeshKind, SurfacingOperation,
            patch_to_triangle_mesh,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            collect_refs, eval_length_expr, finalize_with_refs, parse_continuity_str,
            resolve_last_n_surfaces, resolve_latest_surface_input, single_body_refs,
        },
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FreeformBlendSpec, SurfaceEdgeSide},
        mesh::TriangleMesh,
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_api::wire::featureargs::{
    BridgeSurface, FillSurface, FitSurface, KIND_BRIDGE_SURFACE, KIND_FILL_SURFACE,
    KIND_FIT_SURFACE, KIND_SURFACE_OFFSET, SurfaceOffset,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `fillSurface`.
pub(crate) fn wire_add_fill_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FillSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FILL_SURFACE, e))?;
    let cont = parse_continuity_str(&args.continuity, "fillSurface.continuity")?;
    validate_fill_sides(args.sides)?;
    let target = resolve_latest_surface_input(doc, eval, KIND_FILL_SURFACE)?;
    let op = build_fill_op(&target.patch, cont)?;
    finalize_with_refs(
        doc,
        KIND_FILL_SURFACE,
        None,
        op,
        single_body_refs(target.geom_ref),
    )
}

fn build_fill_op(
    patch: &NurbsSurfacePatch,
    cont: ContinuityOrder,
) -> Result<SurfacingOperation, DomainError> {
    let (c0, c1, d0, d1) = patch_boundary_curves(patch)?;
    Ok(SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown: 0.0,
        boundary_continuity: Some(cont),
    })
}

fn validate_fill_sides(sides: i64) -> Result<(), DomainError> {
    if sides != 0 && !(3..=8).contains(&sides) {
        return Err(wire_err(
            "fillSurface.sides",
            format!("0 (auto 4) or 3..=8, got {sides}"),
        ));
    }
    Ok(())
}

fn patch_boundary_curves(
    patch: &NurbsSurfacePatch,
) -> Result<(NurbsCurve3D, NurbsCurve3D, NurbsCurve3D, NurbsCurve3D), DomainError> {
    let nu = patch.cv_grid.len();
    let nv = patch.cv_grid.first().map_or(0, Vec::len);
    let c0_pts: Vec<[f64; 3]> = (0..nu).map(|i| patch.cv_grid[i][0]).collect();
    let c1_pts: Vec<[f64; 3]> = (0..nu).map(|i| patch.cv_grid[i][nv - 1]).collect();
    let d0_pts: Vec<[f64; 3]> = (0..nv).map(|j| patch.cv_grid[0][j]).collect();
    let d1_pts: Vec<[f64; 3]> = (0..nv).map(|j| patch.cv_grid[nu - 1][j]).collect();
    Ok((
        nurbs_from_pts(c0_pts)?,
        nurbs_from_pts(c1_pts)?,
        nurbs_from_pts(d0_pts)?,
        nurbs_from_pts(d1_pts)?,
    ))
}

fn nurbs_from_pts(pts: Vec<[f64; 3]>) -> Result<NurbsCurve3D, DomainError> {
    let deg = 3.min(pts.len().saturating_sub(1)).max(1);
    NurbsCurve3D::from_cvs(deg, pts, None).map_err(|e| wire_err(KIND_FILL_SURFACE, e))
}

/// Parse `features.add` for canonical `fitSurface`.
pub(crate) fn wire_add_fit_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FitSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FIT_SURFACE, e))?;
    let (deg, nu, nv) = validate_fit_dims(&args)?;
    let (mesh, geom_ref) = resolve_fit_cloud_mesh(doc, eval, nu, nv);
    let op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::FitNurbsFromMesh,
        mesh,
        iterations: deg,
        factor: f64::from(deg),
    };
    finalize_with_refs(doc, KIND_FIT_SURFACE, None, op, single_body_refs(geom_ref))
}

fn validate_fit_dims(args: &FitSurface) -> Result<(u32, usize, usize), DomainError> {
    if args.cloud.trim().is_empty() {
        return Err(wire_err("fitSurface.cloud", "non-empty point cloud name"));
    }
    if !(0..=5).contains(&args.degree) {
        return Err(wire_err(
            "fitSurface.degree",
            format!("0..=5, got {}", args.degree),
        ));
    }
    if args.nu < 0 || args.nv < 0 {
        return Err(wire_err("fitSurface.spans", "non-negative nu and nv"));
    }
    let deg = if args.degree == 0 {
        3
    } else {
        args.degree as u32
    };
    let clamp_span = |n: i64| if n == 0 { 4 } else { (n as usize).max(3) };
    Ok((deg, clamp_span(args.nu), clamp_span(args.nv)))
}

fn resolve_fit_cloud_mesh(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    nu: usize,
    nv: usize,
) -> (TriangleMesh, Option<SurfacingGeometryRef>) {
    if let Ok(surf) = resolve_latest_surface_input(doc, eval, KIND_FIT_SURFACE) {
        return (patch_to_triangle_mesh(&surf.patch, nu, nv), surf.geom_ref);
    }
    (default_fit_grid_mesh(nu, nv), None)
}

fn default_fit_grid_mesh(nu: usize, nv: usize) -> TriangleMesh {
    let vertices = grid_vertices(nu, nv);
    let mut triangles = Vec::new();
    for iu in 0..(nu - 1) {
        for iv in 0..(nv - 1) {
            let a = iu * nv + iv;
            triangles.push([a, a + nv, a + nv + 1]);
            triangles.push([a, a + nv + 1, a + 1]);
        }
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}

fn grid_vertices(nu: usize, nv: usize) -> Vec<[f64; 3]> {
    let mut vertices = Vec::with_capacity(nu * nv);
    for iu in 0..nu {
        for iv in 0..nv {
            let interior = iu > 0 && iu + 1 < nu && iv > 0 && iv + 1 < nv;
            vertices.push([iu as f64, iv as f64, if interior { 0.3 } else { 0.0 }]);
        }
    }
    vertices
}

/// Parse `features.add` for canonical `bridgeSurface`.
pub(crate) fn wire_add_bridge_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: BridgeSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_BRIDGE_SURFACE, e))?;
    let cont_a = parse_continuity_str(&args.continuity_a, "bridgeSurface.continuityA")?;
    let cont_b = parse_continuity_str(&args.continuity_b, "bridgeSurface.continuityB")?;
    let mut pair = resolve_last_n_surfaces(doc, eval, 2, KIND_BRIDGE_SURFACE)?;
    let (b, a) = (pair.remove(1), pair.remove(0));
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    let spec = default_bridge_spec(a.patch, b.patch, cont_a, cont_b);
    let op = SurfacingOperation::FreeformBlend {
        spec: Box::new(spec),
    };
    finalize_with_refs(doc, KIND_BRIDGE_SURFACE, None, op, refs)
}

fn default_bridge_spec(
    surface_a: NurbsSurfacePatch,
    surface_b: NurbsSurfacePatch,
    continuity_a: ContinuityOrder,
    continuity_b: ContinuityOrder,
) -> FreeformBlendSpec {
    FreeformBlendSpec {
        surface_a,
        edge_a: SurfaceEdgeSide::UMax,
        surface_b,
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a,
        continuity_b,
        scale_a: 1.0,
        scale_b: 1.0,
        crown: 0.0,
        flip_edge_b: false,
    }
}

/// Parse `features.add` for canonical `surfaceOffset` using `featureargs::SurfaceOffset`.
pub(crate) fn wire_add_surface_offset(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: SurfaceOffset =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_SURFACE_OFFSET, e))?;
    let distance = eval_length_expr(doc, &args.distance, "surfaceOffset.distance")?;
    let resolved = resolve_latest_surface_input(doc, eval, KIND_SURFACE_OFFSET)?;
    let op = SurfacingOperation::SurfaceOffset {
        base_surface: resolved.patch,
        distance,
    };
    finalize_with_refs(
        doc,
        KIND_SURFACE_OFFSET,
        None,
        op,
        single_body_refs(resolved.geom_ref),
    )
}
