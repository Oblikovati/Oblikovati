// SPDX-License-Identifier: GPL-2.0-only
//! Primitive solid builders (`block`, `cylinderCone`, `sphere`, `torus`) for transient B-Rep.

use super::xyz_arg;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCone, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
    BRepPrimAPIMakeSphere, BRepPrimAPIMakeTorus,
};
use oblikovati_api::wire::CreatePrimitiveArgs;

pub(super) fn build_primitive(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    match args.kind.as_str() {
        "block" => build_block(args),
        "cylinderCone" => build_cylinder_cone(args),
        "sphere" => build_sphere(args),
        "torus" => build_torus(args),
        other => Err(format!(
            "unknown primitive kind {other:?} (want block, cylinderCone, sphere or torus)"
        )),
    }
}

fn build_block(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let min = xyz_arg(args.min.as_deref(), "min")?;
    let max = xyz_arg(args.max.as_deref(), "max")?;
    let mut maker = BRepPrimAPIMakeBox::from_points(
        Point3::new(min[0], min[1], min[2]),
        Point3::new(max[0], max[1], max[2]),
    )
    .map_err(|cause| format!("brep block: {cause}"))?;
    maker
        .solid()
        .map(Shape::from)
        .map_err(|cause| format!("brep block solid: {cause}"))
}

fn build_cylinder_cone(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let (axes, height) = cylinder_cone_frame(args)?;
    let (r1, r2) = cylinder_cone_radii(args)?;
    if (r1 - r2).abs() <= crate::tolerances::SINGULARITY_TOL {
        let mut maker = BRepPrimAPIMakeCylinder::with_axes(axes, r1, height);
        maker
            .solid()
            .map(Shape::from)
            .map_err(|cause| format!("brep cylinder solid: {cause}"))
    } else {
        let mut maker = BRepPrimAPIMakeCone::with_axes(axes, r1, r2, height)
            .map_err(|cause| format!("brep cone: {cause}"))?;
        maker
            .solid()
            .map(Shape::from)
            .map_err(|cause| format!("brep cone solid: {cause}"))
    }
}

fn cylinder_cone_frame(args: &CreatePrimitiveArgs) -> Result<(Axis2, f64), String> {
    let bottom = xyz_arg(args.bottom.as_deref(), "bottom")?;
    let top = xyz_arg(args.top.as_deref(), "top")?;
    let (dx, dy, dz) = (top[0] - bottom[0], top[1] - bottom[1], top[2] - bottom[2]);
    let height = (dx * dx + dy * dy + dz * dz).sqrt();
    if !height.is_finite() || height <= crate::tolerances::SINGULARITY_TOL {
        return Err("brep cylinderCone: bottom and top must be distinct points".into());
    }
    let dir =
        Direction3::new(dx, dy, dz).map_err(|cause| format!("brep cylinderCone axis: {cause}"))?;
    let axes = Axis2::new(Point3::new(bottom[0], bottom[1], bottom[2]), dir)
        .map_err(|cause| format!("brep cylinderCone frame: {cause}"))?;
    Ok((axes, height))
}

fn cylinder_cone_radii(args: &CreatePrimitiveArgs) -> Result<(f64, f64), String> {
    let (r1, r2) = (args.bottom_radius, args.top_radius);
    if !r1.is_finite() || !r2.is_finite() || r1 < 0.0 || r2 < 0.0 || (r1 == 0.0 && r2 == 0.0) {
        return Err(format!(
            "brep cylinderCone radii ({r1}, {r2}): expected non-negative radii with at least one positive"
        ));
    }
    Ok((r1, r2))
}

fn build_sphere(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let center = xyz_arg(args.center.as_deref(), "center")?;
    if !args.radius.is_finite() || args.radius <= 0.0 {
        return Err(format!(
            "brep sphere radius {}: expected finite positive radius",
            args.radius
        ));
    }
    let mut maker =
        BRepPrimAPIMakeSphere::at_center(Point3::new(center[0], center[1], center[2]), args.radius)
            .map_err(|cause| format!("brep sphere: {cause}"))?;
    maker
        .solid()
        .map(Shape::from)
        .map_err(|cause| format!("brep sphere solid: {cause}"))
}

fn build_torus(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let axes = torus_frame(args)?;
    let (major, minor) = (args.major_radius, args.minor_radius);
    if !major.is_finite() || !minor.is_finite() || major <= 0.0 || minor <= 0.0 {
        return Err(format!(
            "brep torus radii ({major}, {minor}): expected finite positive major and minor radii"
        ));
    }
    let mut maker = BRepPrimAPIMakeTorus::with_axes(axes, major, minor)
        .map_err(|cause| format!("brep torus: {cause}"))?;
    maker
        .solid()
        .map(Shape::from)
        .map_err(|cause| format!("brep torus solid: {cause}"))
}

fn torus_frame(args: &CreatePrimitiveArgs) -> Result<Axis2, String> {
    let center = xyz_arg(args.center.as_deref(), "center")?;
    let axis = xyz_arg(args.axis.as_deref(), "axis")?;
    let dir = Direction3::new(axis[0], axis[1], axis[2])
        .map_err(|cause| format!("brep torus axis: {cause}"))?;
    Axis2::new(Point3::new(center[0], center[1], center[2]), dir)
        .map_err(|cause| format!("brep torus frame: {cause}"))
}
