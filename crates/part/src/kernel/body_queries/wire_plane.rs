// SPDX-License-Identifier: GPL-2.0-only
//! Whether the corners of a wire are in one plane (#4217).
use super::collect_unique_shapes;
use crate::vec3::{cross as cross3, dot as dot3, sub as sub3};
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;

pub(super) fn wire_is_planar(wire: &Shape) -> Result<bool, String> {
    let pts = wire_vertex_points(wire)?;
    if pts.len() <= 3 {
        return Ok(true);
    }
    let Some(n) = first_noncollinear_normal(&pts) else {
        return Ok(true);
    };
    Ok(pts
        .iter()
        .all(|&p| dot3(sub3(p, pts[0]), n).abs() <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL))
}

fn wire_vertex_points(wire: &Shape) -> Result<Vec<[f64; 3]>, String> {
    let vertices = collect_unique_shapes(wire, ShapeEnum::Vertex, ShapeEnum::Shape)?;
    let mut pts = Vec::with_capacity(vertices.len());
    for v_shape in &vertices {
        let v = topods::vertex(v_shape).map_err(|cause| cause.to_string())?;
        let p = BRepTool::pnt(&v).map_err(|cause| cause.to_string())?;
        pts.push([p.x(), p.y(), p.z()]);
    }
    Ok(pts)
}

pub(super) fn first_noncollinear_normal(pts: &[[f64; 3]]) -> Option<[f64; 3]> {
    let p0 = pts[0];
    for i in 1..pts.len() {
        let a = sub3(pts[i], p0);
        for &pj in &pts[(i + 1)..] {
            let n = cross3(a, sub3(pj, p0));
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len > crate::tolerances::DIRECTION_TOL {
                return Some([n[0] / len, n[1] / len, n[2] / len]);
            }
        }
    }
    None
}
