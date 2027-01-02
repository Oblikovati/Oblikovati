// SPDX-License-Identifier: GPL-2.0-only
//! Cylindrical/conical face analysis and compatibility validation for Part Modify Thread (#3918).
use crate::feature::thread::ResolvedThread;
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dSurface,
    top_abs::{Orientation, State},
};
use martensite_tkmath::{geom_abs::SurfaceType, gp::Point3};
use martensite_tktopalgo::brep_class3d::BRepClass3dSolidClassifier;

pub(crate) use super::thread_overlay::build_thread_overlay_triangles;

/// Analytic geometry of a cylindrical or conical face eligible for a Thread feature.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadableFaceInfo {
    /// Nominal diameter in working units (cm).
    pub diameter_cm: f64,
    /// Minimum diameter along the face in cm.
    pub min_diameter_cm: f64,
    /// Maximum diameter along the face in cm.
    pub max_diameter_cm: f64,
    /// Exact generator length (axial height for cylinder, slant length for cone) in cm.
    pub full_depth_cm: f64,
    /// True when the outward solid normal points toward the axis (bore/hole wall).
    pub internal: bool,
    /// True for conical/tapered faces, false for cylindrical faces.
    pub conical: bool,
}

/// Fast surface-kind check for thread eligibility without 3D point-in-solid classification.
pub(crate) fn is_threadable_surface(face: &Shape) -> bool {
    let Ok(native) = topods::face(face) else {
        return false;
    };
    let Ok(adaptor) = BRepAdaptorSurface::with_face(&native, false) else {
        return false;
    };
    matches!(
        adaptor.get_type(),
        Ok(SurfaceType::Cylinder | SurfaceType::Cone)
    )
}

/// Inspect a face shape and return its threadable analytic properties if cylindrical or conical.
pub(crate) fn inspect_threadable_face(
    body: Option<&Shape>,
    face: &Shape,
) -> Result<Option<ThreadableFaceInfo>, String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, true).map_err(|cause| cause.to_string())?;
    let surface_type = adaptor.get_type().map_err(|cause| cause.to_string())?;
    match surface_type {
        SurfaceType::Cylinder => inspect_cylinder(body, &adaptor, face.orientation()).map(Some),
        SurfaceType::Cone => inspect_cone(body, &adaptor, face.orientation()).map(Some),
        _ => Ok(None),
    }
}

fn inspect_cylinder(
    body: Option<&Shape>,
    adaptor: &BRepAdaptorSurface,
    orientation: Orientation,
) -> Result<ThreadableFaceInfo, String> {
    let cyl = adaptor.cylinder().map_err(|c| c.to_string())?;
    let (u_mid, v_mid, p0, p1) = surface_v_endpoints(adaptor)?;
    let axis = axis_origin_dir(cyl.axis());
    let internal = check_inward(
        body,
        adaptor,
        orientation,
        (u_mid, v_mid),
        axis,
        cyl.radius(),
    )?;
    let d = 2.0 * cyl.radius();
    Ok(threadable_info(d, d, d, distance3(p0, p1), internal, false))
}

fn inspect_cone(
    body: Option<&Shape>,
    adaptor: &BRepAdaptorSurface,
    orientation: Orientation,
) -> Result<ThreadableFaceInfo, String> {
    let cone = adaptor.cone().map_err(|c| c.to_string())?;
    let (u, v, p0, p1) = surface_v_endpoints(adaptor)?;
    let axis = axis_origin_dir(cone.axis());
    let (r0, r1) = cone_end_radii(p0, p1, axis);
    let r_mid = 0.5 * (r0 + r1);
    let internal = check_inward(body, adaptor, orientation, (u, v), axis, r_mid)?;
    Ok(threadable_info(
        2.0 * r_mid,
        2.0 * r0.min(r1),
        2.0 * r0.max(r1),
        distance3(p0, p1),
        internal,
        true,
    ))
}

fn cone_end_radii(p0: [f64; 3], p1: [f64; 3], (origin, dir): ([f64; 3], [f64; 3])) -> (f64, f64) {
    (
        radial_distance(p0, origin, dir),
        radial_distance(p1, origin, dir),
    )
}

fn axis_origin_dir(axis: martensite_tkmath::gp::Axis1) -> ([f64; 3], [f64; 3]) {
    (
        point_coords(axis.location()),
        *axis.direction().coordinates(),
    )
}

fn check_inward(
    body: Option<&Shape>,
    adaptor: &BRepAdaptorSurface,
    orientation: Orientation,
    uv: (f64, f64),
    axis: ([f64; 3], [f64; 3]),
    radius: f64,
) -> Result<bool, String> {
    face_points_inward(body, adaptor, orientation, uv, axis, radius)
}

fn threadable_info(
    diameter_cm: f64,
    min_diameter_cm: f64,
    max_diameter_cm: f64,
    full_depth_cm: f64,
    internal: bool,
    conical: bool,
) -> ThreadableFaceInfo {
    ThreadableFaceInfo {
        diameter_cm,
        min_diameter_cm,
        max_diameter_cm,
        full_depth_cm,
        internal,
        conical,
    }
}

fn surface_v_endpoints(
    adaptor: &BRepAdaptorSurface,
) -> Result<(f64, f64, [f64; 3], [f64; 3]), String> {
    let (u_mid, v_min, v_max) = uv_span(adaptor)?;
    let p0 = point_coords(adaptor.value(u_mid, v_min).map_err(|e| e.to_string())?);
    let p1 = point_coords(adaptor.value(u_mid, v_max).map_err(|e| e.to_string())?);
    Ok((u_mid, 0.5 * (v_min + v_max), p0, p1))
}

/// Reject geometrically incompatible thread specs (such as straight JIS Pipe Threads with model
/// display on a conical face).
pub(crate) fn validate_thread_compatibility(
    info: &ThreadableFaceInfo,
    input: &ResolvedThread,
) -> Result<(), String> {
    let depth = info.full_depth_cm;
    if !depth.is_finite() || depth <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "thread face length {depth}: expected a finite positive face length"
        ));
    }
    let s = &input.spec;
    let jis = s.thread_type.eq_ignore_ascii_case("JIS Pipe Threads");
    if info.conical && input.display_in_model && jis {
        return Err(format!(
            "Edit Thread Feature Failed: {} (size {}, class {}) cannot display on a conical face",
            s.thread_type, s.size, s.class
        ));
    }
    Ok(())
}

fn uv_span(adaptor: &BRepAdaptorSurface) -> Result<(f64, f64, f64), String> {
    let u_min = adaptor.first_u_parameter().map_err(|e| e.to_string())?;
    let u_max = adaptor.last_u_parameter().map_err(|e| e.to_string())?;
    let v_min = adaptor.first_v_parameter().map_err(|e| e.to_string())?;
    let v_max = adaptor.last_v_parameter().map_err(|e| e.to_string())?;
    if !u_min.is_finite() || !u_max.is_finite() || !v_min.is_finite() || !v_max.is_finite() {
        return Err("thread face UV bounds: expected finite trimmed parameters".into());
    }
    Ok((0.5 * (u_min + u_max), v_min, v_max))
}

fn face_points_inward(
    body: Option<&Shape>,
    adaptor: &BRepAdaptorSurface,
    orientation: Orientation,
    (u, v): (f64, f64),
    (axis_origin, axis_dir): ([f64; 3], [f64; 3]),
    radius: f64,
) -> Result<bool, String> {
    let d1 = adaptor.d1(u, v).map_err(|e| e.to_string())?;
    let p = point_coords(d1.point);
    let radial = radial_vector(p, axis_origin, axis_dir);
    if let Some(inward) = body.and_then(|s| classify_solid_inward(s, p, radial, radius)) {
        return Ok(inward);
    }
    let n = cross3(vec_coords(d1.d1u), vec_coords(d1.d1v));
    Ok(dot3(n, radial) * orient_sign(orientation) < 0.0)
}

fn orient_sign(orientation: Orientation) -> f64 {
    if orientation == Orientation::Reversed {
        -1.0
    } else {
        1.0
    }
}

fn vec_coords(v: martensite_tkmath::gp::Vector3) -> [f64; 3] {
    [v.x(), v.y(), v.z()]
}

fn radial_vector(p: [f64; 3], axis_origin: [f64; 3], axis_dir: [f64; 3]) -> [f64; 3] {
    let rel = [
        p[0] - axis_origin[0],
        p[1] - axis_origin[1],
        p[2] - axis_origin[2],
    ];
    let proj = dot3(rel, axis_dir);
    [
        rel[0] - proj * axis_dir[0],
        rel[1] - proj * axis_dir[1],
        rel[2] - proj * axis_dir[2],
    ]
}

fn classify_solid_inward(
    solid: &Shape,
    p: [f64; 3],
    radial: [f64; 3],
    radius: f64,
) -> Option<bool> {
    let r_hat = normalize3(radial);
    let eps = (radius * 0.02).clamp(1e-4, 1e-2);
    let (p_out, p_in) = (offset_pt(p, r_hat, eps), offset_pt(p, r_hat, -eps));
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let mut clf = BRepClass3dSolidClassifier::with_shape(solid).ok()?;
    clf.perform(&p_out, tol).ok()?;
    let out_state = clf.state();
    clf.perform(&p_in, tol).ok()?;
    match (out_state == State::In, clf.state() == State::In) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

fn offset_pt(p: [f64; 3], dir: [f64; 3], dist: f64) -> Point3 {
    Point3::new(
        p[0] + dist * dir[0],
        p[1] + dist * dir[1],
        p[2] + dist * dir[2],
    )
}

pub(super) fn radial_distance(p: [f64; 3], axis_origin: [f64; 3], axis_dir: [f64; 3]) -> f64 {
    let rel = [
        p[0] - axis_origin[0],
        p[1] - axis_origin[1],
        p[2] - axis_origin[2],
    ];
    let proj = dot3(rel, axis_dir);
    let radial = [
        rel[0] - proj * axis_dir[0],
        rel[1] - proj * axis_dir[1],
        rel[2] - proj * axis_dir[2],
    ];
    dot3(radial, radial).sqrt()
}

pub(super) fn point_coords(point: Point3) -> [f64; 3] {
    [point.x(), point.y(), point.z()]
}

fn distance3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    dot3(d, d).sqrt()
}

pub(super) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = dot3(v, v).sqrt();
    if len <= crate::tolerances::SINGULARITY_TOL {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
