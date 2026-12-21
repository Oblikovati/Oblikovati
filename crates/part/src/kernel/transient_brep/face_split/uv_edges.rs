// SPDX-License-Identifier: GPL-2.0-only
//! Lift a (u, v) polyline onto the surface of a face as model edges.
use super::{Imprint, UvSplitCurve};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_tools::uv_bounds,
    topods::{self, Shape},
};
use martensite_tkernel::standard::Handle;
use martensite_tkg2d::geom2d::{Geom2dCurve, Geom2dLine};
use martensite_tkg3d::geom::GeomSurface;
use martensite_tkmath::gp::{Direction2, Point2};
use martensite_tktopalgo::{
    brep_builder_api::BRepBuilderAPIMakeEdge, brep_lib::build_curves3d_default,
};

/// Build one edge for each segment of `curve` on the surface of `face`.
/// Example: `imprint_uv_curve(&face, &curve)?.edges.len()`.
pub(super) fn imprint_uv_curve(face: &Shape, curve: &UvSplitCurve) -> Result<Imprint, String> {
    let points = &curve.points;
    if points.len() < 2 {
        return Err(format!(
            "points count {}: expected at least two (u, v) points",
            points.len()
        ));
    }
    let face = topods::face(face).map_err(|cause| cause.to_string())?;
    let surface = BRepTool::surface(&face).map_err(|cause| cause.to_string())?;
    let edges = points
        .windows(2)
        .map(|pair| segment_edge(&surface, pair[0], pair[1]))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Imprint {
        edges,
        associative_id: curve.associative_id.trim().to_owned(),
        names_left_side: !is_clockwise_loop(points),
    })
}

/// Describe the (u, v) box of a face for an error message. Example: `uv_range_label(&face)`.
pub(super) fn uv_range_label(face: &Shape) -> String {
    let bounds = topods::face(face).and_then(|face| uv_bounds(&face));
    bounds.map_or_else(
        |cause| format!("an unknown (u, v) range ({cause})"),
        |(u0, u1, v0, v1)| format!("u [{u0}, {u1}] v [{v0}, {v1}]"),
    )
}

/// A closed curve names the region that it encloses, whichever way the caller drew it.
fn is_clockwise_loop(points: &[[f64; 2]]) -> bool {
    let doubled_area: f64 = points
        .windows(2)
        .map(|pair| pair[0][0] * pair[1][1] - pair[1][0] * pair[0][1])
        .sum();
    points.first() == points.last() && doubled_area < 0.0
}

fn segment_edge(
    surface: &Handle<dyn GeomSurface>,
    from: [f64; 2],
    to: [f64; 2],
) -> Result<Shape, String> {
    let (du, dv) = (to[0] - from[0], to[1] - from[1]);
    let direction = Direction2::new(du, dv)
        .map_err(|_| format!("segment {from:?} to {to:?}: expected two distinct finite points"))?;
    let line: Handle<dyn Geom2dCurve> = Handle::new(Geom2dLine::from_point(
        Point2::new(from[0], from[1]),
        direction,
    ))
    .cast();
    let maker = BRepBuilderAPIMakeEdge::from_pcurve_params(&line, surface, 0.0, du.hypot(dv))
        .map_err(|cause| format!("segment {from:?} to {to:?}: {cause}"))?;
    let edge = Shape::from(maker.edge().map_err(|cause| cause.to_string())?);
    let lifted = build_curves3d_default(&edge).map_err(|cause| cause.to_string())?;
    if !lifted {
        return Err(format!(
            "segment {from:?} to {to:?}: expected a curve inside the surface parameter range"
        ));
    }
    Ok(edge)
}
