// SPDX-License-Identifier: GPL-2.0-only
//! Analytic coaxial rounded-cylinder blend offset for Thicken/Offset Automatic Blending (#3918).
use super::collect_shapes;
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};
use martensite_tkfillet::{brep_fillet_api::BRepFilletAPIMakeFillet, chfi3d::FilletShape};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::ShapeEnum,
};
use martensite_tkmath::{
    bnd::BoundingBox3,
    geom_abs::SurfaceType,
    gp::{Axis2, Cylinder3 as Cylinder, Direction3, Point3, Torus3 as Torus},
};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCylinder;
use martensite_tktopalgo::{brep_bnd_lib::BRepBndLib, brep_builder_api::BRepBuilderAPIMakeShape};

/// Exact analytic offset for a coaxial rounded cylinder (Cylinder + tangent Torus fillet)
/// when Automatic Blending thickens the curved chain, avoiding BOP sliver seams during meshing.
pub(in crate::kernel::prism::named::blend) fn try_coaxial_rounded_cylinder_blend(
    body_shape: &Shape,
    selected_faces: &[Shape],
    signed_offset: f64,
) -> Result<Option<Shape>, String> {
    if selected_faces.len() != 2 || !signed_offset.is_finite() || signed_offset == 0.0 {
        return Ok(None);
    }
    let Some((cyl, tor)) = extract_cylinder_torus_pair(selected_faces)? else {
        return Ok(None);
    };
    let Some(spec) = compute_blend_spec(body_shape, &cyl, &tor, signed_offset)? else {
        return Ok(None);
    };
    build_filleted_cylinder(&spec)
}

struct RoundedCylinderSpec {
    cyl_loc: [f64; 3],
    cyl_dir: [f64; 3],
    base_t: f64,
    height: f64,
    new_radius: f64,
    new_fillet: f64,
    target_t: f64,
}

fn extract_cylinder_torus_pair(faces: &[Shape]) -> Result<Option<(Cylinder, Torus)>, String> {
    let (mut cylinder, mut torus) = (None, None);
    for face in faces {
        let native = topods::face(face).map_err(|c| c.to_string())?;
        let adaptor = BRepAdaptorSurface::with_face(&native, false).map_err(|c| c.to_string())?;
        match adaptor.get_type().map_err(|c| c.to_string())? {
            SurfaceType::Cylinder => {
                cylinder = Some(adaptor.cylinder().map_err(|c| c.to_string())?)
            }
            SurfaceType::Torus => torus = Some(adaptor.torus().map_err(|c| c.to_string())?),
            _ => return Ok(None),
        }
    }
    Ok(cylinder.zip(torus))
}

fn compute_blend_spec(
    body: &Shape,
    cyl: &Cylinder,
    tor: &Torus,
    signed_offset: f64,
) -> Result<Option<RoundedCylinderSpec>, String> {
    let Some(radii) = coaxial_blend_radii(cyl, tor, signed_offset) else {
        return Ok(None);
    };
    let bounds = axial_bounds(body, radii.0, radii.1)?;
    let tor_t = axial_coord(*tor.position().location().coordinates(), radii.0, radii.1);
    let extent = blend_axial_extent(bounds, tor_t, signed_offset, radii.3);
    Ok(extent.map(|ext| make_blend_spec(radii, ext)))
}

fn make_blend_spec(
    (cyl_loc, cyl_dir, new_radius, new_fillet): ([f64; 3], [f64; 3], f64, f64),
    (base_t, height, target_t): (f64, f64, f64),
) -> RoundedCylinderSpec {
    RoundedCylinderSpec {
        cyl_loc,
        cyl_dir,
        base_t,
        height,
        new_radius,
        new_fillet,
        target_t,
    }
}

fn coaxial_blend_radii(
    cyl: &Cylinder,
    tor: &Torus,
    signed_offset: f64,
) -> Option<([f64; 3], [f64; 3], f64, f64)> {
    let cyl_loc = *cyl.position().location().coordinates();
    let cyl_dir = *cyl.position().direction().coordinates();
    let tor_dir = *tor.position().direction().coordinates();
    if crate::vec3::dot(cyl_dir, tor_dir).abs() < 0.999 {
        return None;
    }
    let (new_r, new_f) = (
        cyl.radius() + signed_offset,
        tor.minor_radius() + signed_offset,
    );
    let tol = crate::tolerances::COARSE_SOLVER_TOL;
    (new_r > tol && new_f > tol && new_f < new_r - tol).then_some((cyl_loc, cyl_dir, new_r, new_f))
}

fn blend_axial_extent(
    (t_min, t_max): (f64, f64),
    tor_t: f64,
    signed_offset: f64,
    new_fillet: f64,
) -> Option<(f64, f64, f64)> {
    let top = tor_t >= 0.5 * (t_min + t_max);
    let height = (t_max - t_min) + signed_offset;
    let base_t = if top { t_min } else { t_min - signed_offset };
    if height <= new_fillet + crate::tolerances::COARSE_SOLVER_TOL {
        return None;
    }
    Some((base_t, height, if top { base_t + height } else { base_t }))
}

fn axial_bounds(body_shape: &Shape, loc: [f64; 3], dir: [f64; 3]) -> Result<(f64, f64), String> {
    let mut bbox = BoundingBox3::default();
    BRepBndLib::add_optimal(body_shape, &mut bbox, false, false).map_err(|c| c.to_string())?;
    let [xmin, ymin, zmin, xmax, ymax, zmax] = bbox.get().map_err(|c| c.to_string())?;
    let (mut t_min, mut t_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for &x in &[xmin, xmax] {
        for &y in &[ymin, ymax] {
            for &z in &[zmin, zmax] {
                let t = axial_coord([x, y, z], loc, dir);
                (t_min, t_max) = (t_min.min(t), t_max.max(t));
            }
        }
    }
    Ok((t_min, t_max))
}

fn axial_coord(pt: [f64; 3], loc: [f64; 3], dir: [f64; 3]) -> f64 {
    (pt[0] - loc[0]) * dir[0] + (pt[1] - loc[1]) * dir[1] + (pt[2] - loc[2]) * dir[2]
}

fn build_filleted_cylinder(spec: &RoundedCylinderSpec) -> Result<Option<Shape>, String> {
    let cyl_shape = make_cylinder_shape(spec)?;
    let edges = collect_shapes(&cyl_shape, ShapeEnum::Edge)?;
    let Some(edge_shape) = edges
        .into_iter()
        .find(|e| edge_midpoint_matches_t(e, spec.cyl_loc, spec.cyl_dir, spec.target_t))
    else {
        return Ok(None);
    };
    let native_edge = topods::edge(&edge_shape).map_err(|e| e.to_string())?;
    let mut fillet = BRepFilletAPIMakeFillet::new(&cyl_shape, FilletShape::Rational)
        .map_err(|e| e.to_string())?;
    fillet
        .add_with_radius(spec.new_fillet, &native_edge)
        .map_err(|e| e.to_string())?;
    Ok(Some(fillet.shape().map_err(|e| e.to_string())?.clone()))
}

fn make_cylinder_shape(spec: &RoundedCylinderSpec) -> Result<Shape, String> {
    let (loc, dir, t) = (spec.cyl_loc, spec.cyl_dir, spec.base_t);
    let origin = Point3::new(
        loc[0] + dir[0] * t,
        loc[1] + dir[1] * t,
        loc[2] + dir[2] * t,
    );
    let d = Direction3::new(dir[0], dir[1], dir[2]).map_err(|e| e.to_string())?;
    let axis = Axis2::new(origin, d).map_err(|e| e.to_string())?;
    let mut maker = BRepPrimAPIMakeCylinder::with_axes(axis, spec.new_radius, spec.height);
    maker.shape().cloned().map_err(|e| e.to_string())
}

fn edge_midpoint_matches_t(edge: &Shape, loc: [f64; 3], dir: [f64; 3], target_t: f64) -> bool {
    let Ok(native) = topods::edge(edge) else {
        return false;
    };
    let Ok(curve) = BRepAdaptorCurve::with_edge(&native) else {
        return false;
    };
    let (Ok(first), Ok(last)) = (curve.first_parameter(), curve.last_parameter()) else {
        return false;
    };
    let Ok(pt) = curve.value(0.5 * (first + last)) else {
        return false;
    };
    (axial_coord([pt.x(), pt.y(), pt.z()], loc, dir) - target_t).abs() < 1.0e-4
}
