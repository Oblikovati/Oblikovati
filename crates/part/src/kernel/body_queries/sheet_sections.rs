// SPDX-License-Identifier: GPL-2.0-only
//! The exact curves in which a plane cuts a surface body (#4405).
//!
//! A section stays inside the trims of each face. A plane that only touches the body, or that does
//! not meet it, gives no curve, and this is not an error.
use super::collect_unique_shapes;
use crate::{
    kernel::curve_projection::space_curve, surfacing::NurbsCurve3D,
    tolerances::SPATIAL_CLOSURE_TOL_CM, vec3,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISection;
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

/// The curves in which the infinite plane `[origin, normal]` cuts `sheet`.
///
/// # Example
/// `let curves = sheet_section_curves(&sheet, [[0.0; 3], [1.0, 0.0, 0.0]])?;`
pub(crate) fn sheet_section_curves(
    sheet: &Shape,
    [[x, y, z], [along_x, along_y, along_z]]: [[f64; 3]; 2],
) -> Result<Vec<NurbsCurve3D>, String> {
    let normal = Direction3::new(along_x, along_y, along_z).map_err(text)?;
    let plane = Plane3::new(Point3::new(x, y, z), normal).map_err(text)?;
    let curves = plane_section_edges(sheet, plane)?
        .iter()
        .map(space_curve)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(curves.into_iter().filter(has_length).collect())
}

/// The edges in which `plane` cuts `shape`. An edge on a free surface is one smooth curve.
///
/// # Example
/// `let edges = plane_section_edges(&body, plane)?;`
pub(crate) fn plane_section_edges(shape: &Shape, plane: Plane3) -> Result<Vec<Shape>, String> {
    let mut section = BRepAlgoAPISection::from_shape_plane(shape, plane, false).map_err(text)?;
    // Without this, a section of a free surface is a line through points and has no curvature.
    section.approximation(true);
    section.build().map_err(text)?;
    if !section.is_done() {
        return Err("plane section: expected a completed section of the body".into());
    }
    let edges = section.shape().to_shape();
    collect_unique_shapes(&edges, ShapeEnum::Edge, ShapeEnum::Shape)
}

/// A plane through a corner of the body gives an edge without length.
fn has_length(curve: &NurbsCurve3D) -> bool {
    let Some(start) = curve.control_points.first() else {
        return false;
    };
    let mut others = curve.control_points.iter();
    others.any(|pole| vec3::dist(*pole, *start) > SPATIAL_CLOSURE_TOL_CM)
}

fn text(cause: Failure) -> String {
    cause.to_string()
}
