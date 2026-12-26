// SPDX-License-Identifier: GPL-2.0-only
//! Analytic surfaces of a B-Rep definition and the frame that their UV space uses.
//!
//! The contract gives an axis but no start direction for the angle `u`. One rule for the
//! start direction lets a reader and the builder agree on recorded parameter curves (#4388).
use crate::feature::non_parametric_base::BrepSurfaceModel;
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::{
    GeomConicalSurface, GeomCylindricalSurface, GeomPlane, GeomSphericalSurface, GeomSurface,
    GeomToroidalSurface,
};
use martensite_tkmath::gp::{Axis2, Axis3, Cone3, Cylinder3, Direction3, Point3, Sphere3, Torus3};

const Z_AXIS: [f64; 3] = [0.0, 0.0, 1.0];

/// Give the right-handed frame whose X direction depends only on `main`.
/// Example: `canonical_frame(origin, axis)?`.
pub(crate) fn canonical_frame(origin: Point3, main: Direction3) -> Result<Axis3, String> {
    let frame = Axis2::new(origin, main).map_err(|cause| cause.to_string())?;
    Axis3::new(origin, main, frame.x_direction()).map_err(|cause| cause.to_string())
}

/// Build the surface of an analytic definition face. Example: `analytic_surface(&face.surface)?`.
pub(super) fn analytic_surface(s: &BrepSurfaceModel) -> Result<Handle<dyn GeomSurface>, String> {
    let frame = surface_frame(s)?;
    let surface = match s.kind.as_str() {
        "plane" => Ok(Handle::new(GeomPlane::new(frame)).cast()),
        "cylinder" => Cylinder3::new(frame, s.radius)
            .map(|cylinder| Handle::new(GeomCylindricalSurface::from_cylinder(cylinder)).cast()),
        "cone" => Cone3::new(frame, s.half_angle, s.radius.max(0.0))
            .map(|cone| Handle::new(GeomConicalSurface::from_cone(cone)).cast()),
        "sphere" => Sphere3::new(frame, s.radius)
            .map(|sphere| Handle::new(GeomSphericalSurface::from_sphere(sphere)).cast()),
        "torus" => Torus3::new(frame, s.major_radius, s.minor_radius)
            .map(|torus| Handle::new(GeomToroidalSurface::from_torus(torus)).cast()),
        other => return Err(format!("unsupported surface kind {other:?}")),
    };
    surface.map_err(|cause| format!("definition {} surface: {cause}", s.kind))
}

/// The place of the surface; its main direction is the normal of a plane, or the axis.
fn surface_frame(s: &BrepSurfaceModel) -> Result<Axis3, String> {
    let main = match s.kind.as_str() {
        "plane" => &s.normal,
        _ => &s.axis,
    };
    canonical_frame(
        point(s.origin.as_deref().unwrap_or(&[0.0; 3])),
        direction(main.as_deref().unwrap_or(&Z_AXIS))?,
    )
}

/// Read a validated `[x, y, z]`. Example: `point(&[0.0, 0.0, 1.0])`.
pub(super) fn point(xyz: &[f64]) -> Point3 {
    Point3::new(xyz[0], xyz[1], xyz[2])
}

/// Read a validated `[x, y, z]` as a unit direction. Example: `direction(&[0.0, 0.0, 2.0])?`.
pub(super) fn direction(xyz: &[f64]) -> Result<Direction3, String> {
    Direction3::new(xyz[0], xyz[1], xyz[2])
        .map_err(|cause| format!("direction {xyz:?}: expected a nonzero vector: {cause}"))
}
