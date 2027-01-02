// SPDX-License-Identifier: GPL-2.0-only
//! The lines and the names that show the gizmos in the view (#4423).

use super::{
    SceneGizmosState,
    drag::moved_point,
    grips::{
        AXIS_PIXELS, Grip, Part, RING_RATIO, SQUARE_RATIO, axes, coordinates, part_of, radius_of,
        ring,
    },
};
use crate::client_graphics::GraphicsColors;
use oblikovati_api::{
    types::{Matrix, TriadSegment},
    wire::ManipulatorHandleSpec,
};
use oblikovati_foundation::Vec3;

/// A line through model points, its color, and a name at its first point.
pub(crate) type GizmoStroke = (Vec<[f64; 3]>, [f32; 4], String);

/// X, Y, and Z in the usual colors.
const AXIS_COLORS: [[f32; 4]; 3] = [
    [0.9, 0.2, 0.2, 1.],
    [0.2, 0.8, 0.2, 1.],
    [0.25, 0.45, 1., 1.],
];
const HANDLE_COLOR: [f32; 4] = [1., 0.8, 0.2, 1.];
const LIT_COLOR: [f32; 4] = [1., 1., 1., 1.];
/// The length of the line that shows the direction of a handle, in pixels.
const DIRECTION_PIXELS: f64 = 40.;

/// One line along each axis of the model, with `at` in the middle.
fn cross(at: [f64; 3], half: f64) -> [Vec<[f64; 3]>; 3] {
    [0, 1, 2].map(|axis| {
        let mut arm = [0.; 3];
        arm[axis] = half;
        vec![Vec3::sub(at, arm), Vec3::add(at, arm)]
    })
}

/// A handle without a direction gives only the point for its name.
fn direction_line(handle: &ManipulatorHandleSpec, at: [f64; 3], length: f64) -> Vec<[f64; 3]> {
    let way = handle.direction.as_deref();
    let end = way.map(|way| Vec3::add(at, Vec3::scale([way.x, way.y, way.z], length)));
    [at].into_iter().chain(end).collect()
}

impl SceneGizmosState {
    /// The strokes of all visible gizmos. `pixel` gives the size of a pixel at a point.
    pub(crate) fn strokes(
        &self,
        pixel: &dyn Fn([f64; 3]) -> f64,
        colors: &dyn GraphicsColors,
    ) -> Vec<GizmoStroke> {
        let mut strokes = self.triad_strokes(pixel);
        for group in &self.manipulators {
            for handle in group.handles.iter().flatten() {
                self.handle_strokes((&group.id, handle), pixel, colors, &mut strokes);
            }
        }
        strokes
    }

    fn is_lit(&self, grip: &Grip) -> bool {
        let taken = self.gesture.as_ref().map(|gesture| &gesture.grip);
        taken.or(self.hovered.as_ref()) == Some(grip)
    }

    fn triad_strokes(&self, pixel: &dyn Fn([f64; 3]) -> f64) -> Vec<GizmoStroke> {
        if !self.triad.visible {
            return Vec::new();
        }
        let delta = self.moved(|grip| matches!(grip, Grip::Triad(_)));
        let length = AXIS_PIXELS * pixel(coordinates(&self.triad.position));
        (1..=9)
            .map(TriadSegment)
            .filter(|segment| self.allows(*segment))
            .map(|segment| self.triad_segment_stroke(segment, length, delta))
            .collect()
    }

    fn triad_segment_stroke(
        &self,
        segment: TriadSegment,
        length: f64,
        delta: Option<&Matrix>,
    ) -> GizmoStroke {
        let (mut points, axis) = self.segment_points(segment, length);
        if let Some(delta) = delta {
            points
                .iter_mut()
                .for_each(|at| *at = moved_point(delta, *at));
        }
        let color = if self.is_lit(&Grip::Triad(segment)) {
            LIT_COLOR
        } else {
            AXIS_COLORS[axis]
        };
        (points, color, String::new())
    }

    fn segment_points(&self, segment: TriadSegment, length: f64) -> (Vec<[f64; 3]>, usize) {
        let (center, axes) = (coordinates(&self.triad.position), axes(&self.triad));
        let along = |axis: usize, ratio: f64| Vec3::scale(axes[axis], length * ratio);
        match part_of(segment) {
            Part::Origin => (vec![center], 0),
            Part::Axis(axis) => (vec![center, Vec3::add(center, along(axis, 1.))], axis),
            Part::Ring(axis) => (ring(center, &axes, axis, length * RING_RATIO), axis),
            Part::Plane(normal) => {
                let sides = [(normal + 1) % 3, (normal + 2) % 3];
                let [u, v] = sides.map(|axis| along(axis, SQUARE_RATIO));
                let corner = Vec3::add(Vec3::add(center, u), v);
                (
                    vec![Vec3::add(center, u), corner, Vec3::add(center, v)],
                    normal,
                )
            }
        }
    }

    /// A cross in the directions of the model shows a handle from each side.
    fn handle_strokes(
        &self,
        (group, handle): (&String, &ManipulatorHandleSpec),
        pixel: &dyn Fn([f64; 3]) -> f64,
        colors: &dyn GraphicsColors,
        strokes: &mut Vec<GizmoStroke>,
    ) {
        let grip = Grip::Handle {
            group: group.clone(),
            handle: handle.id.clone(),
        };
        let at = self.handle_point(&grip, handle);
        let color = self.handle_color(&grip, handle, colors);
        let arms = cross(at, radius_of(handle) * pixel(at));
        strokes.extend(arms.map(|arm| (arm, color, String::new())));
        let line = direction_line(handle, at, DIRECTION_PIXELS * pixel(at));
        strokes.push((line, color, handle.label.clone()));
    }

    fn handle_point(&self, grip: &Grip, handle: &ManipulatorHandleSpec) -> [f64; 3] {
        let own = coordinates(&handle.position);
        self.moved(|one| *one == *grip)
            .map_or(own, |delta| moved_point(delta, own))
    }

    fn handle_color(
        &self,
        grip: &Grip,
        handle: &ManipulatorHandleSpec,
        colors: &dyn GraphicsColors,
    ) -> [f32; 4] {
        if self.is_lit(grip) {
            LIT_COLOR
        } else {
            colors.role(&handle.color_role).unwrap_or(HANDLE_COLOR)
        }
    }
}
