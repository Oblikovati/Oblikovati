// SPDX-License-Identifier: GPL-2.0-only
//! Object pivot metadata and NURBS body inspection helpers built on ADR-0044 (`BrepBodyModel`).

use crate::feature::non_parametric_base::BrepBodyModel;
use crate::vec3;
use serde::{Deserialize, Serialize};

const AXIS_EPS: f64 = 1e-9;

/// Local pivot origin and right-handed local axes for surfacing transforms (`set-pivot`, `center-pivot`, `set-local-axes`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectPivot {
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub z_axis: [f64; 3],
}

impl Default for ObjectPivot {
    fn default() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            x_axis: [1.0, 0.0, 0.0],
            y_axis: [0.0, 1.0, 0.0],
            z_axis: [0.0, 0.0, 1.0],
        }
    }
}

impl ObjectPivot {
    /// Place a pivot at `origin` with world-aligned local axes.
    /// Example: `ObjectPivot::at([1.0, 2.0, 3.0])`.
    pub fn at(origin: [f64; 3]) -> Self {
        Self {
            origin,
            ..Self::default()
        }
    }

    /// Compute a world-aligned pivot centered on the bounding box of `points` (`center-pivot`).
    /// Example: `ObjectPivot::center_of_points(&[[0.;3], [2.,4.,6.]])?`.
    pub fn center_of_points(points: &[[f64; 3]]) -> Result<Self, String> {
        let Some((min, max)) = bounding_box_of_points(points) else {
            return Err("center pivot: expected at least one finite 3D point".into());
        };
        Ok(Self::at([
            0.5 * (min[0] + max[0]),
            0.5 * (min[1] + max[1]),
            0.5 * (min[2] + max[2]),
        ]))
    }

    /// Compute a centered pivot from all NURBS poles and vertices of an ADR-0044 `BrepBodyModel`.
    /// Example: `ObjectPivot::center_of_brep_body(&body)?`.
    pub fn center_of_brep_body(body: &BrepBodyModel) -> Result<Self, String> {
        let inspection = NurbsBodyInspection::inspect(body);
        let Some((min, max)) = inspection.bounding_box else {
            return Err(
                "center pivot: B-Rep body contains no finite control points or vertices".into(),
            );
        };
        Ok(Self::at([
            0.5 * (min[0] + max[0]),
            0.5 * (min[1] + max[1]),
            0.5 * (min[2] + max[2]),
        ]))
    }

    /// Update local axes from an X direction and an in-plane Y hint, orthonormalizing to right-handed axes.
    /// Example: `pivot.set_axes([0., 1., 0.], [-1., 0., 0.])?`.
    pub fn set_axes(&mut self, x_dir: [f64; 3], y_hint: [f64; 3]) -> Result<(), String> {
        let x_axis = vec3::normalize(x_dir, AXIS_EPS)
            .ok_or_else(|| "pivot local axes: X direction must be non-zero".to_string())?;
        let z_axis = vec3::normalize(vec3::cross(x_axis, y_hint), AXIS_EPS)
            .ok_or_else(|| "pivot local axes: X and Y directions are collinear".to_string())?;
        let y_axis = vec3::cross(z_axis, x_axis);
        self.x_axis = x_axis;
        self.y_axis = y_axis;
        self.z_axis = z_axis;
        Ok(())
    }

    /// Convert a world-space point into this pivot's local coordinates.
    pub fn world_to_local(&self, world: [f64; 3]) -> [f64; 3] {
        let delta = vec3::sub(world, self.origin);
        [
            vec3::dot(delta, self.x_axis),
            vec3::dot(delta, self.y_axis),
            vec3::dot(delta, self.z_axis),
        ]
    }

    /// Convert a local-space point into world coordinates.
    pub fn local_to_world(&self, local: [f64; 3]) -> [f64; 3] {
        let px = vec3::scale(self.x_axis, local[0]);
        let py = vec3::scale(self.y_axis, local[1]);
        let pz = vec3::scale(self.z_axis, local[2]);
        vec3::add(self.origin, vec3::add(vec3::add(px, py), pz))
    }
}

/// Summary metrics extracted from an ADR-0044 `BrepBodyModel` for surfacing pick filters and diagnostics.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NurbsBodyInspection {
    pub nurbs_surface_count: usize,
    pub nurbs_curve_count: usize,
    pub total_cv_count: usize,
    pub cos_curve_count: usize,
    pub trimmed_face_count: usize,
    pub bounding_box: Option<([f64; 3], [f64; 3])>,
}

impl NurbsBodyInspection {
    /// Inspect an authored `BrepBodyModel` for NURBS surfaces, curves, CVs, COS, trims, and bounds.
    /// Example: `NurbsBodyInspection::inspect(&body)`.
    pub fn inspect(body: &BrepBodyModel) -> Self {
        let mut summary = Self::default();
        let mut points = Vec::new();
        for vertex in &body.vertices {
            if vertex.position.len() == 3 {
                points.push([vertex.position[0], vertex.position[1], vertex.position[2]]);
            }
        }
        for face in &body.faces {
            if !face.loops.is_empty() {
                summary.trimmed_face_count += 1;
            }
            summary.cos_curve_count += face.curves_on_surface.len();
            if let Some(surface) = &face.surface.bspline {
                summary.nurbs_surface_count += 1;
                summary.total_cv_count += surface.poles.len();
                points.extend(surface.poles.iter().map(|p| [p.x, p.y, p.z]));
            }
        }
        for edge in &body.edges {
            if let Some(curve) = &edge.curve.bspline {
                summary.nurbs_curve_count += 1;
                summary.total_cv_count += curve.poles.len();
                points.extend(curve.poles.iter().map(|p| [p.x, p.y, p.z]));
            }
        }
        summary.bounding_box = bounding_box_of_points(&points);
        summary
    }
}

fn bounding_box_of_points(points: &[[f64; 3]]) -> Option<([f64; 3], [f64; 3])> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut count = 0usize;
    for &p in points {
        if !p.iter().all(|c| c.is_finite()) {
            continue;
        }
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
        count += 1;
    }
    (count > 0).then_some((min, max))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::non_parametric_base::{
        BrepCurveModel, BrepEdgeModel, BrepFaceModel, BrepSurfaceModel, BsplineCurve2dModel,
        BsplineCurveModel, BsplinePoint2, BsplinePoint3, BsplineSurfaceModel,
    };

    fn sample_nurbs_body() -> BrepBodyModel {
        let surface = BsplineSurfaceModel {
            degree_u: 1,
            degree_v: 1,
            poles_u: 2,
            poles_v: 2,
            poles: vec![
                BsplinePoint3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                BsplinePoint3 {
                    x: 0.0,
                    y: 10.0,
                    z: 0.0,
                },
                BsplinePoint3 {
                    x: 10.0,
                    y: 0.0,
                    z: 2.0,
                },
                BsplinePoint3 {
                    x: 10.0,
                    y: 10.0,
                    z: 2.0,
                },
            ],
            weights: None,
            knots_u: vec![0.0, 0.0, 1.0, 1.0],
            knots_v: vec![0.0, 0.0, 1.0, 1.0],
            periodic_u: false,
            periodic_v: false,
        };
        let curve = BsplineCurveModel {
            degree: 1,
            poles: vec![
                BsplinePoint3 {
                    x: 0.0,
                    y: -2.0,
                    z: 0.0,
                },
                BsplinePoint3 {
                    x: 10.0,
                    y: -2.0,
                    z: 0.0,
                },
            ],
            weights: None,
            knots: vec![0.0, 0.0, 1.0, 1.0],
            periodic: false,
        };
        let cos = BsplineCurve2dModel {
            degree: 1,
            poles: vec![
                BsplinePoint2 { x: 0.1, y: 0.1 },
                BsplinePoint2 { x: 0.9, y: 0.9 },
            ],
            weights: None,
            knots: vec![0.0, 0.0, 1.0, 1.0],
            periodic: false,
        };
        BrepBodyModel {
            solid: false,
            vertices: vec![],
            edges: vec![BrepEdgeModel {
                start_vertex: 0,
                end_vertex: 1,
                curve: BrepCurveModel {
                    kind: "bspline".into(),
                    bspline: Some(curve),
                    ..Default::default()
                },
                associative_id: 0,
            }],
            faces: vec![BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".into(),
                    bspline: Some(surface),
                    ..Default::default()
                },
                loops: vec![],
                curves_on_surface: vec![cos],
                param_reversed: false,
                associative_id: 0,
            }],
            lumps: vec![],
        }
    }

    #[test]
    fn inspects_nurbs_body_and_centers_pivot() {
        let body = sample_nurbs_body();
        let info = NurbsBodyInspection::inspect(&body);
        assert_eq!(info.nurbs_surface_count, 1);
        assert_eq!(info.nurbs_curve_count, 1);
        assert_eq!(info.total_cv_count, 6);
        assert_eq!(info.cos_curve_count, 1);
        assert_eq!(info.trimmed_face_count, 0);
        assert_eq!(
            info.bounding_box,
            Some(([0.0, -2.0, 0.0], [10.0, 10.0, 2.0]))
        );

        let pivot = ObjectPivot::center_of_brep_body(&body).unwrap();
        assert_eq!(pivot.origin, [5.0, 4.0, 1.0]);
    }

    #[test]
    fn pivot_local_axes_transform_round_trips() {
        let mut pivot = ObjectPivot::at([2.0, 3.0, 4.0]);
        pivot.set_axes([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]).unwrap();
        assert_eq!(pivot.z_axis, [0.0, 0.0, 1.0]);
        let world = pivot.local_to_world([1.0, 2.0, 3.0]);
        assert_eq!(world, [0.0, 4.0, 7.0]);
        assert_eq!(pivot.world_to_local(world), [1.0, 2.0, 3.0]);
        assert!(pivot.set_axes([1.0, 0.0, 0.0], [2.0, 0.0, 0.0]).is_err());
    }
}
