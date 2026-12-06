// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space shaded display triangles for shaded drawing view styles.
use crate::{
    model::DrawingBaseViewDefinition,
    tolerances::{NORM_EPS, SHADE_FACING_EPS},
};
use oblikovati_api::types::*;
use oblikovati_assembly::EvaluatedAssembly;
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

/// One projected shaded triangle in sheet millimetres with a normalized lambert shade.
#[derive(Clone, Debug, PartialEq)]
pub struct ShadedDrawingTriangle {
    pub points: [[f64; 2]; 3],
    pub shade: f32,
}

/// Project display triangles of an immutable [`EvaluatedPart`] into sheet millimetres.
pub fn sample_shaded_triangles(
    view: &DrawingBaseViewDefinition,
    part: &EvaluatedPart,
) -> Result<Vec<ShadedDrawingTriangle>, DomainError> {
    let raw = collect_evaluated_part_triangles(part)?;
    sample_shaded_triangles_from_meshes(view, &raw).map_err(shaded_err)
}

/// Project display triangles of an immutable [`EvaluatedAssembly`] into sheet millimetres.
pub fn sample_shaded_triangles_assembly(
    view: &DrawingBaseViewDefinition,
    assembly: &EvaluatedAssembly,
) -> Result<Vec<ShadedDrawingTriangle>, DomainError> {
    let raw = assembly.world_display_triangles(crate::DISPLAY_MESH)?;
    sample_shaded_triangles_from_meshes(view, &raw).map_err(shaded_err)
}

/// Pure 3D-to-sheet shaded triangle projection from pre-tessellated triangles.
pub fn sample_shaded_triangles_from_meshes(
    view: &DrawingBaseViewDefinition,
    raw_triangles: &[[[f64; 3]; 3]],
) -> Result<Vec<ShadedDrawingTriangle>, String> {
    if raw_triangles.is_empty() {
        return Ok(Vec::new());
    }
    let origin = bounds_center(raw_triangles);
    let basis = view_basis(view)?;
    let rot = view.rotation_deg.to_radians().sin_cos();
    let mut depth_sorted = Vec::with_capacity(raw_triangles.len());
    for tri in raw_triangles {
        if let Some(entry) = project_shaded_triangle(*tri, origin, basis, view, rot) {
            depth_sorted.push(entry);
        }
    }
    depth_sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(depth_sorted.into_iter().map(|(_, tri)| tri).collect())
}

pub(crate) fn collect_evaluated_part_triangles(
    part: &EvaluatedPart,
) -> Result<Vec<[[f64; 3]; 3]>, DomainError> {
    let mut tris = Vec::new();
    for (fid, _) in part.live_body_slots() {
        for face in part.tessellate_body(fid, crate::DISPLAY_MESH)? {
            tris.extend(face.triangles);
        }
    }
    Ok(tris)
}

fn bounds_center(raw_triangles: &[[[f64; 3]; 3]]) -> [f64; 3] {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in raw_triangles.iter().flatten() {
        for axis in 0..3 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    std::array::from_fn(|axis| 0.5 * (min[axis] + max[axis]))
}

fn view_basis(view: &DrawingBaseViewDefinition) -> Result<[[f64; 3]; 3], String> {
    if let Some(aux) = view.auxiliary_frame {
        let z = normalize(aux.normal);
        let x = normalize(aux.x_direction);
        return Ok([x, normalize(cross(z, x)), z]);
    }
    orientation_basis(view.orientation)
}

fn project_shaded_triangle(
    tri: [[f64; 3]; 3],
    origin: [f64; 3],
    [x_axis, y_axis, z_axis]: [[f64; 3]; 3],
    view: &DrawingBaseViewDefinition,
    (sin, cos): (f64, f64),
) -> Option<(f64, ShadedDrawingTriangle)> {
    let normal = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
    if dot(normal, z_axis) < -SHADE_FACING_EPS {
        return None;
    }
    let light = normalize([
        z_axis[0] * 0.8 + x_axis[0] * 0.3 - y_axis[0] * 0.4,
        z_axis[1] * 0.8 + x_axis[1] * 0.3 - y_axis[1] * 0.4,
        z_axis[2] * 0.8 + x_axis[2] * 0.3 - y_axis[2] * 0.4,
    ]);
    let shade = (0.45 + 0.45 * dot(normal, light).abs()) as f32;
    let (depth, points) =
        map_triangle_points(tri, origin, [x_axis, y_axis, z_axis], view, (sin, cos));
    Some((depth / 3.0, ShadedDrawingTriangle { points, shade }))
}

fn map_triangle_points(
    tri: [[f64; 3]; 3],
    origin: [f64; 3],
    [x_axis, y_axis, z_axis]: [[f64; 3]; 3],
    view: &DrawingBaseViewDefinition,
    (sin, cos): (f64, f64),
) -> (f64, [[f64; 2]; 3]) {
    let mut depth = 0.0;
    let mut points = [[0.0; 2]; 3];
    for (slot, vertex) in points.iter_mut().zip(tri.iter()) {
        let rel = sub(*vertex, origin);
        let px = dot(rel, x_axis) * view.scale * 10.0;
        let py = -dot(rel, y_axis) * view.scale * 10.0;
        depth += dot(rel, z_axis);
        *slot = [
            view.center_x_mm + (px * cos - py * sin),
            view.center_y_mm + (px * sin + py * cos),
        ];
    }
    (depth, points)
}

fn orientation_basis(orientation: BaseViewOrientation) -> Result<[[f64; 3]; 3], String> {
    let (normal, x_dir) = match orientation {
        BASE_VIEW_FRONT => ([0., -1., 0.], [-1., 0., 0.]),
        BASE_VIEW_BACK => ([0., 1., 0.], [1., 0., 0.]),
        BASE_VIEW_TOP => ([0., 0., 1.], [-1., 0., 0.]),
        BASE_VIEW_BOTTOM => ([0., 0., -1.], [-1., 0., 0.]),
        BASE_VIEW_RIGHT => ([1., 0., 0.], [0., -1., 0.]),
        BASE_VIEW_LEFT => ([-1., 0., 0.], [0., 1., 0.]),
        BASE_VIEW_ISO => ([1., -1., 1.], [-1., -1., 0.]),
        _ => {
            return Err(format!(
                "drawing orientation {orientation:?}: expected standard orientation"
            ));
        }
    };
    let z = normalize(normal);
    let x = normalize(x_dir);
    Ok([x, normalize(cross(z, x)), z])
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = dot(v, v).sqrt();
    if len <= NORM_EPS {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

fn shaded_err(detail: String) -> DomainError {
    DomainError::Validation {
        subject: "drawing.shaded".into(),
        expected: detail,
    }
}
