// SPDX-License-Identifier: GPL-2.0-only
//! The exact curves in which a plane cuts a surface body (#4405).
//!
//! A section stays inside the trims of each face. A plane that only touches the body, or that does
//! not meet it, gives no curve, and this is not an error.
use super::{collect_unique_shapes, nurbs_extract::edge_to_bspline_model};
use crate::{feature::non_parametric_base::BsplineCurveModel, tolerances::SPATIAL_CLOSURE_TOL_CM};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISection;
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topods::{self, Shape},
};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use martensite_tkmath::gp::{Direction3, Plane3, Point3};

/// The curves in which the infinite plane `[origin, normal]` cuts `sheet`.
///
/// # Example
/// `let curves = sheet_section_curves(&sheet, [[0.0; 3], [1.0, 0.0, 0.0]])?;`
pub(crate) fn sheet_section_curves(
    sheet: &Shape,
    [[x, y, z], [along_x, along_y, along_z]]: [[f64; 3]; 2],
) -> Result<Vec<BsplineCurveModel>, String> {
    let normal = Direction3::new(along_x, along_y, along_z).map_err(text)?;
    let plane = Plane3::new(Point3::new(x, y, z), normal).map_err(text)?;
    let section = BRepAlgoAPISection::from_shape_plane(sheet, plane, true).map_err(text)?;
    let edges = section.shape().to_shape();
    let edges = collect_unique_shapes(&edges, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let curves = edges
        .iter()
        .map(edge_curve)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(curves.into_iter().filter(has_length).collect())
}

fn edge_curve(edge: &Shape) -> Result<BsplineCurveModel, String> {
    let edge = topods::edge(edge).map_err(text)?;
    let adaptor = BRepAdaptorCurve::with_edge(&edge).map_err(text)?;
    let first = adaptor.first_parameter().map_err(text)?;
    let last = adaptor.last_parameter().map_err(text)?;
    edge_to_bspline_model(&edge, &adaptor, first, last)
}

/// A plane through a corner of the body gives an edge without length.
fn has_length(curve: &BsplineCurveModel) -> bool {
    let Some(start) = curve.poles.first() else {
        return false;
    };
    let is_away = |axis: f64| axis.abs() > SPATIAL_CLOSURE_TOL_CM;
    let mut others = curve.poles.iter();
    others.any(|pole| {
        is_away(pole.x - start.x) || is_away(pole.y - start.y) || is_away(pole.z - start.z)
    })
}

fn text(cause: Failure) -> String {
    cause.to_string()
}
