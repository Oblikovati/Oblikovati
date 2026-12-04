// SPDX-License-Identifier: GPL-2.0-only
//! Reusable construction-plane, construction-vector, and construction-point aids for M49 (#4248).

use crate::sketch::{SketchPlane, SketchPlaneOptions};
use crate::vec3;
use serde::{Deserialize, Serialize};

const COLLINEAR_TOLERANCE: f64 = 1e-6;
const DIRECTION_EPS: f64 = 1e-12;

/// Creation mode for a surfacing construction plane (`construction-plane` P2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConstructionPlaneMode {
    #[default]
    View,
    Slice,
    ThreePoint,
    Geom,
    World,
}

/// Named construction plane defining an alternative origin and orientation for surfacing.
#[derive(Clone, Debug, PartialEq)]
pub struct ConstructionPlaneAid {
    pub name: String,
    pub frame: SketchPlane,
    pub mode: ConstructionPlaneMode,
    pub show_name: bool,
}

impl ConstructionPlaneAid {
    /// Create a construction plane aligned to the world XY axes at the origin.
    /// Example: `ConstructionPlaneAid::world("cplane#1")`.
    pub fn world(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            frame: SketchPlane::xy(),
            mode: ConstructionPlaneMode::World,
            show_name: true,
        }
    }

    /// Build a construction plane from three non-collinear points (`construction-plane` P3).
    /// Example: `ConstructionPlaneAid::from_three_points("cplane#1", [0.;3], [1.,0.,0.], [0.,1.,0.])?`.
    pub fn from_three_points(
        name: impl Into<String>,
        p1: [f64; 3],
        p2: [f64; 3],
        p3: [f64; 3],
    ) -> Result<Self, String> {
        let x_raw = vec3::sub(p2, p1);
        let Some(x_axis) = vec3::normalize(x_raw, COLLINEAR_TOLERANCE) else {
            return Err("points are collinear: origin and X-axis point coincide".into());
        };
        let v2 = vec3::sub(p3, p1);
        let z_raw = vec3::cross(x_axis, v2);
        let Some(z_axis) = vec3::normalize(z_raw, COLLINEAR_TOLERANCE) else {
            return Err("points are collinear: three points do not span a plane".into());
        };
        let y_axis = vec3::cross(z_axis, x_axis);
        let frame = SketchPlane::new(p1, x_axis, y_axis, SketchPlaneOptions::default())
            .map_err(|cause| format!("construction plane three-point frame: {cause}"))?;
        Ok(Self {
            name: name.into(),
            frame,
            mode: ConstructionPlaneMode::ThreePoint,
            show_name: true,
        })
    }

    /// Build a construction plane through `origin` parallel to the view (`view_right`, `view_up`).
    /// Example: `ConstructionPlaneAid::from_view("cplane#1", [0.;3], [1.,0.,0.], [0.,1.,0.])?`.
    pub fn from_view(
        name: impl Into<String>,
        origin: [f64; 3],
        view_right: [f64; 3],
        view_up: [f64; 3],
    ) -> Result<Self, String> {
        let x_axis = vec3::normalize(view_right, DIRECTION_EPS).ok_or_else(|| {
            "construction plane view right vector: expected non-zero direction".to_string()
        })?;
        let z_raw = vec3::cross(x_axis, view_up);
        let z_axis = vec3::normalize(z_raw, COLLINEAR_TOLERANCE).ok_or_else(|| {
            "construction plane view basis: right and up vectors are collinear".to_string()
        })?;
        let y_axis = vec3::cross(z_axis, x_axis);
        let frame = SketchPlane::new(origin, x_axis, y_axis, SketchPlaneOptions::default())
            .map_err(|cause| format!("construction plane view frame: {cause}"))?;
        Ok(Self {
            name: name.into(),
            frame,
            mode: ConstructionPlaneMode::View,
            show_name: true,
        })
    }

    /// Build a construction plane containing a dragged slice line and the view direction (P3-2).
    /// Example: `ConstructionPlaneAid::from_slice("cplane#1", [0.;3], [1.,0.,0.], [0.,0.,-1.], [1.,0.,0.])?`.
    pub fn from_slice(
        name: impl Into<String>,
        start: [f64; 3],
        end: [f64; 3],
        view_dir: [f64; 3],
        view_right: [f64; 3],
    ) -> Result<Self, String> {
        let view_unit = vec3::normalize(view_dir, DIRECTION_EPS).ok_or_else(|| {
            "construction plane slice view direction: expected non-zero vector".to_string()
        })?;
        let drag = vec3::sub(end, start);
        let x_source = vec3::normalize(drag, COLLINEAR_TOLERANCE)
            .or_else(|| vec3::normalize(view_right, DIRECTION_EPS))
            .ok_or_else(|| {
                "construction plane slice drag: expected non-zero drag or view right".to_string()
            })?;
        let z_raw = vec3::cross(x_source, view_unit);
        let z_axis = vec3::normalize(z_raw, COLLINEAR_TOLERANCE).ok_or_else(|| {
            "construction plane slice: drag direction is parallel to view".to_string()
        })?;
        let y_axis = vec3::cross(z_axis, x_source);
        let frame = SketchPlane::new(start, x_source, y_axis, SketchPlaneOptions::default())
            .map_err(|cause| format!("construction plane slice frame: {cause}"))?;
        Ok(Self {
            name: name.into(),
            frame,
            mode: ConstructionPlaneMode::Slice,
            show_name: true,
        })
    }

    /// Transform a local construction-plane coordinate `(x, y, z)` into world coordinates.
    /// Example: `plane.local_to_world([1.0, 2.0, 0.0])`.
    pub fn local_to_world(&self, local: [f64; 3]) -> [f64; 3] {
        let recipe = self.frame.recipe();
        let z_axis = self.frame.normal();
        let px = vec3::scale(recipe.x_axis, local[0]);
        let py = vec3::scale(recipe.y_axis, local[1]);
        let pz = vec3::scale(z_axis, local[2]);
        vec3::add(recipe.origin, vec3::add(vec3::add(px, py), pz))
    }

    /// Transform a world coordinate `(x, y, z)` into this construction plane's local frame.
    /// Example: `plane.world_to_local([1.0, 2.0, 0.0])`.
    pub fn world_to_local(&self, world: [f64; 3]) -> [f64; 3] {
        let recipe = self.frame.recipe();
        let delta = vec3::sub(world, recipe.origin);
        [
            vec3::dot(delta, recipe.x_axis),
            vec3::dot(delta, recipe.y_axis),
            vec3::dot(delta, self.frame.normal()),
        ]
    }

    /// Promote this construction plane aid into a persisted, sketch-selectable `WorkPlaneDefinition`.
    /// Example: `let def = plane.to_work_plane_definition();`.
    pub fn to_work_plane_definition(&self) -> crate::feature::work_plane::WorkPlaneDefinition {
        crate::feature::work_plane::WorkPlaneDefinition::Fixed(self.frame)
    }

    /// Construct a construction plane aid from an existing `SketchPlane` (e.g. a persisted Work Plane or UCS).
    /// Example: `ConstructionPlaneAid::from_sketch_plane("cplane#1", SketchPlane::xy(), ConstructionPlaneMode::Geom)`.
    pub fn from_sketch_plane(
        name: impl Into<String>,
        frame: SketchPlane,
        mode: ConstructionPlaneMode,
    ) -> Self {
        Self {
            name: name.into(),
            frame,
            mode,
            show_name: true,
        }
    }
}

/// Named construction vector with origin, unit direction, and positive length.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConstructionVectorAid {
    pub name: String,
    pub origin: [f64; 3],
    direction: [f64; 3],
    pub length: f64,
}

impl ConstructionVectorAid {
    /// Construct a vector between two distinct 3D points.
    /// Example: `ConstructionVectorAid::from_points("cvec#1", [0.;3], [0.,0.,5.])?`.
    pub fn from_points(
        name: impl Into<String>,
        start: [f64; 3],
        end: [f64; 3],
    ) -> Result<Self, String> {
        let delta = vec3::sub(end, start);
        let length = vec3::norm(delta);
        let direction = vec3::normalize(delta, DIRECTION_EPS).ok_or_else(|| {
            "construction vector endpoints coincide: expected non-zero length".to_string()
        })?;
        Ok(Self {
            name: name.into(),
            origin: start,
            direction,
            length,
        })
    }

    /// Construct a vector from an origin, direction, and positive length.
    /// Example: `ConstructionVectorAid::from_origin_direction("cvec#1", [0.;3], [1.,0.,0.], 10.)?`.
    pub fn from_origin_direction(
        name: impl Into<String>,
        origin: [f64; 3],
        direction: [f64; 3],
        length: f64,
    ) -> Result<Self, String> {
        if !length.is_finite() || length <= 0.0 {
            return Err(format!(
                "construction vector length {length}: expected a finite positive value"
            ));
        }
        let unit = vec3::normalize(direction, DIRECTION_EPS)
            .ok_or_else(|| "construction vector direction: expected non-zero vector".to_string())?;
        Ok(Self {
            name: name.into(),
            origin,
            direction: unit,
            length,
        })
    }

    /// Return the normalized direction vector.
    pub fn unit_direction(&self) -> [f64; 3] {
        self.direction
    }

    /// Return the vector tip point (`origin + direction * length`).
    pub fn end_point(&self) -> [f64; 3] {
        vec3::add(self.origin, vec3::scale(self.direction, self.length))
    }
}

/// Named 3D construction point aid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConstructionPointAid {
    pub name: String,
    pub position: [f64; 3],
}

/// Document-level registry of surfacing construction planes, vectors, and points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstructionAidRegistry {
    planes: Vec<ConstructionPlaneAid>,
    vectors: Vec<ConstructionVectorAid>,
    points: Vec<ConstructionPointAid>,
    active_plane: Option<usize>,
    last_active_plane: Option<usize>,
    next_plane_index: u32,
}

impl ConstructionAidRegistry {
    /// Allocate the next default construction plane name (`cplane#1`, `cplane#2`, ...).
    pub fn next_plane_name(&mut self) -> String {
        self.next_plane_index += 1;
        format!("cplane#{}", self.next_plane_index)
    }

    /// Add a construction plane without activating it (`construction-plane` P4).
    pub fn add_plane(&mut self, plane: ConstructionPlaneAid) -> usize {
        self.planes.push(plane);
        self.planes.len() - 1
    }

    /// Add a construction vector.
    pub fn add_vector(&mut self, vector: ConstructionVectorAid) -> usize {
        self.vectors.push(vector);
        self.vectors.len() - 1
    }

    /// Add a construction point.
    pub fn add_point(&mut self, point: ConstructionPointAid) -> usize {
        self.points.push(point);
        self.points.len() - 1
    }

    /// Activate an existing construction plane by index (`set-construction-plane`).
    pub fn set_active_plane(&mut self, index: Option<usize>) -> Result<(), String> {
        if let Some(i) = index
            && i >= self.planes.len()
        {
            return Err(format!(
                "construction plane index {i}: expected index below {}",
                self.planes.len()
            ));
        }
        if index.is_some() {
            self.last_active_plane = index;
        }
        self.active_plane = index;
        Ok(())
    }

    /// Toggle between the active construction plane and World coordinates (`toggle-construction-plane`).
    pub fn toggle_active_plane(&mut self) -> Option<usize> {
        if let Some(current) = self.active_plane.take() {
            self.last_active_plane = Some(current);
            return None;
        }
        let restored = self.last_active_plane.filter(|&i| i < self.planes.len());
        self.active_plane = restored;
        restored
    }

    /// Return the currently active construction plane, if any.
    pub fn active_plane(&self) -> Option<&ConstructionPlaneAid> {
        self.active_plane.and_then(|i| self.planes.get(i))
    }

    /// Borrow all registered construction planes.
    pub fn planes(&self) -> &[ConstructionPlaneAid] {
        &self.planes
    }

    /// Borrow all registered construction vectors.
    pub fn vectors(&self) -> &[ConstructionVectorAid] {
        &self.vectors
    }

    /// Borrow all registered construction points.
    pub fn points(&self) -> &[ConstructionPointAid] {
        &self.points
    }

    /// Resolve typed coordinates in the active construction plane frame unless `force_world` is set (P3-1).
    pub fn resolve_input_point(&self, coords: [f64; 3], force_world: bool) -> [f64; 3] {
        if force_world {
            return coords;
        }
        match self.active_plane() {
            Some(plane) => plane.local_to_world(coords),
            None => coords,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_point_plane_builds_right_handed_frame_and_rejects_collinear() {
        let plane = ConstructionPlaneAid::from_three_points(
            "cplane#1",
            [1.0, 2.0, 3.0],
            [4.0, 2.0, 3.0],
            [1.0, 5.0, 3.0],
        )
        .unwrap();
        assert_eq!(plane.frame.recipe().origin, [1.0, 2.0, 3.0]);
        assert_eq!(plane.frame.recipe().x_axis, [1.0, 0.0, 0.0]);
        assert_eq!(plane.frame.recipe().y_axis, [0.0, 1.0, 0.0]);
        assert_eq!(plane.frame.normal(), [0.0, 0.0, 1.0]);

        let world = plane.local_to_world([2.0, 3.0, 4.0]);
        assert_eq!(world, [3.0, 5.0, 7.0]);
        assert_eq!(plane.world_to_local(world), [2.0, 3.0, 4.0]);

        let err = ConstructionPlaneAid::from_three_points(
            "bad",
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
        )
        .unwrap_err();
        assert!(err.contains("points are collinear"));
    }

    #[test]
    fn registry_activates_toggles_and_resolves_coordinates() {
        let mut reg = ConstructionAidRegistry::default();
        let name = reg.next_plane_name();
        assert_eq!(name, "cplane#1");
        let plane = ConstructionPlaneAid::from_three_points(
            name,
            [10.0, 0.0, 0.0],
            [11.0, 0.0, 0.0],
            [10.0, 1.0, 0.0],
        )
        .unwrap();
        let idx = reg.add_plane(plane);
        // Adding a plane does not activate it (P4).
        assert!(reg.active_plane().is_none());
        assert_eq!(
            reg.resolve_input_point([1.0, 2.0, 0.0], false),
            [1.0, 2.0, 0.0]
        );

        reg.set_active_plane(Some(idx)).unwrap();
        assert_eq!(
            reg.resolve_input_point([1.0, 2.0, 0.0], false),
            [11.0, 2.0, 0.0]
        );
        assert_eq!(
            reg.resolve_input_point([1.0, 2.0, 0.0], true),
            [1.0, 2.0, 0.0]
        );

        assert_eq!(reg.toggle_active_plane(), None);
        assert!(reg.active_plane().is_none());
        assert_eq!(reg.toggle_active_plane(), Some(idx));
        assert_eq!(reg.active_plane().unwrap().name, "cplane#1");
    }

    #[test]
    fn slice_plane_falls_back_to_view_right_on_zero_drag() {
        let plane = ConstructionPlaneAid::from_slice(
            "slice#1",
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0],
        )
        .unwrap();
        assert_eq!(plane.frame.recipe().x_axis, [1.0, 0.0, 0.0]);
        assert_eq!(plane.mode, ConstructionPlaneMode::Slice);
    }

    #[test]
    fn construction_vector_computes_direction_and_tip() {
        let vec_aid =
            ConstructionVectorAid::from_points("cvec#1", [1.0, 0.0, 0.0], [1.0, 0.0, 5.0]).unwrap();
        assert_eq!(vec_aid.unit_direction(), [0.0, 0.0, 1.0]);
        assert_eq!(vec_aid.length, 5.0);
        assert_eq!(vec_aid.end_point(), [1.0, 0.0, 5.0]);
        assert!(ConstructionVectorAid::from_points("bad", [1.0; 3], [1.0; 3]).is_err());
    }
}
