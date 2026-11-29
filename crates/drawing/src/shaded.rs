// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space shaded display triangles for shaded drawing view styles.
use oblikovati_api::types::*;
use oblikovati_martensite::{BodyPresentationSource, EvaluationFailure, NamedSolid};
use oblikovati_model::{drawing::DrawingBaseViewDefinition, feature::part::PartFeatureEvaluation};

/// One projected shaded triangle in sheet millimetres with a normalized lambert shade.
#[derive(Clone, Debug, PartialEq)]
pub struct ShadedDrawingTriangle {
    pub points: [[f64; 2]; 3],
    pub shade: f32,
}

/// Project display triangles of an evaluated part into sheet millimetres for shaded views.
pub fn sample_shaded_triangles(
    view: &DrawingBaseViewDefinition,
    part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<Vec<ShadedDrawingTriangle>, String> {
    let bodies: Vec<_> = part.ordered_bodies().collect();
    let mut raw_triangles = Vec::new();
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for body in &bodies {
        let faces = body.body_face_display_triangles(crate::DISPLAY_MESH)?;
        for face in faces {
            for tri in face {
                let positions = tri.positions;
                for p in &positions {
                    for axis in 0..3 {
                        min[axis] = min[axis].min(p[axis]);
                        max[axis] = max[axis].max(p[axis]);
                    }
                }
                raw_triangles.push(positions);
            }
        }
    }
    if raw_triangles.is_empty() {
        return Ok(Vec::new());
    }
    let origin = std::array::from_fn(|axis| 0.5 * (min[axis] + max[axis]));
    let [x_axis, y_axis, z_axis] = match view.auxiliary_frame {
        Some(aux) => {
            let z = normalize(aux.normal);
            let x = normalize(aux.x_direction);
            let y = normalize(cross(z, x));
            [x, y, z]
        }
        None => orientation_basis(view.orientation)?,
    };
    let (sin, cos) = view.rotation_deg.to_radians().sin_cos();
    let mut depth_sorted = Vec::with_capacity(raw_triangles.len());
    for tri in raw_triangles {
        let e1 = sub(tri[1], tri[0]);
        let e2 = sub(tri[2], tri[0]);
        let normal = normalize(cross(e1, e2));
        let facing = dot(normal, z_axis);
        if facing < -1e-4 {
            continue;
        }
        let light = normalize([
            z_axis[0] * 0.8 + x_axis[0] * 0.3 - y_axis[0] * 0.4,
            z_axis[1] * 0.8 + x_axis[1] * 0.3 - y_axis[1] * 0.4,
            z_axis[2] * 0.8 + x_axis[2] * 0.3 - y_axis[2] * 0.4,
        ]);
        let shade = (0.45 + 0.45 * dot(normal, light).abs()) as f32;
        let mut depth = 0.;
        let mut points = [[0.; 2]; 3];
        for (slot, vertex) in points.iter_mut().zip(tri.iter()) {
            let rel = sub(*vertex, origin);
            let px = dot(rel, x_axis) * view.scale * 10.;
            let py = -dot(rel, y_axis) * view.scale * 10.;
            depth += dot(rel, z_axis);
            *slot = [
                view.center_x_mm + (px * cos - py * sin),
                view.center_y_mm + (px * sin + py * cos),
            ];
        }
        depth_sorted.push((depth / 3., ShadedDrawingTriangle { points, shade }));
    }
    depth_sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(depth_sorted.into_iter().map(|(_, tri)| tri).collect())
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
                "drawing orientation {orientation:?}: expected a standard base orientation"
            ));
        }
    };
    let z = normalize(normal);
    let x = normalize(x_dir);
    let y = normalize(cross(z, x));
    Ok([x, y, z])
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
    if len <= 1e-12 {
        [0., 0., 1.]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
