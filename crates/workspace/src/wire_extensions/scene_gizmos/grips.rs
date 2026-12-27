// SPDX-License-Identifier: GPL-2.0-only
//! The parts of the gizmos that a pointer can take, and which one is under the pointer (#4423).

use super::{GizmoEvents, SceneGizmosState};
use oblikovati_api::{
    types::{Point, TRIAD_ORIGIN, TriadSegment, UnitVector},
    wire::{DragContext, EVENT_TRIAD_SEGMENT, ManipulatorHandleSpec, TriadSegmentEvent, TriadSpec},
};
use oblikovati_foundation::Vec3;
use serde_json::json;

/// The length of an axis on the screen, in pixels.
pub(super) const AXIS_PIXELS: f64 = 90.;
/// The place of the rings and of the plane squares on the axis length.
pub(super) const RING_RATIO: f64 = 0.75;
pub(super) const SQUARE_RATIO: f64 = 0.33;
/// The parts of an axis that a pointer can take. The start belongs to the origin.
const AXIS_GRIPS: [f64; 3] = [0.5, 0.75, 1.];
const RING_STEPS: usize = 32;
/// The largest distance between the pointer and a grip, in pixels.
pub(super) const GRIP_PIXELS: f64 = 9.;

/// One part of a gizmo.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Grip {
    Triad(TriadSegment),
    Handle { group: String, handle: String },
}

/// The kind of a triad segment and its axis 0, 1, or 2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Part {
    Origin,
    Axis(usize),
    /// The plane through the two axes that are not its normal.
    Plane(usize),
    Ring(usize),
}

pub(super) fn part_of(segment: TriadSegment) -> Part {
    match segment.0 {
        0 => Part::Origin,
        code @ 1..=3 => Part::Axis(usize::from(code) - 1),
        4 => Part::Plane(2),
        5 => Part::Plane(0),
        6 => Part::Plane(1),
        code => Part::Ring((usize::from(code) - 7).min(2)),
    }
}

pub(super) fn coordinates(point: &Point) -> [f64; 3] {
    [point.x, point.y, point.z]
}

/// The axes of the triad; the axes of the model when the add-in gives none.
pub(super) fn axes(spec: &TriadSpec) -> [[f64; 3]; 3] {
    let own = [&spec.axis_x, &spec.axis_y, &spec.axis_z];
    let other = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    let vector = |axis: &UnitVector| [axis.x, axis.y, axis.z];
    std::array::from_fn(|index| own[index].as_deref().map_or(other[index], vector))
}

/// A closed ring about axis `normal`, as points on a circle.
pub(super) fn ring(
    center: [f64; 3],
    axes: &[[f64; 3]; 3],
    normal: usize,
    radius: f64,
) -> Vec<[f64; 3]> {
    let [u, v] = [axes[(normal + 1) % 3], axes[(normal + 2) % 3]];
    let point = |step: usize| {
        let angle = std::f64::consts::TAU * step as f64 / RING_STEPS as f64;
        let side = Vec3::add(Vec3::scale(u, angle.cos()), Vec3::scale(v, angle.sin()));
        Vec3::add(center, Vec3::scale(side, radius))
    };
    (0..=RING_STEPS).map(point).collect()
}

/// The points of one triad segment that a pointer can take. `length` is the axis length.
fn grip_points(spec: &TriadSpec, segment: TriadSegment, length: f64) -> Vec<[f64; 3]> {
    let (center, axes) = (coordinates(&spec.position), axes(spec));
    let along = |axis: usize, ratio: f64| Vec3::scale(axes[axis], length * ratio);
    match part_of(segment) {
        Part::Origin => vec![center],
        Part::Axis(axis) => {
            let points = AXIS_GRIPS.map(|ratio| Vec3::add(center, along(axis, ratio)));
            points.to_vec()
        }
        Part::Plane(normal) => {
            let half = SQUARE_RATIO * 0.75;
            let first = Vec3::add(center, along((normal + 1) % 3, half));
            vec![Vec3::add(first, along((normal + 2) % 3, half))]
        }
        Part::Ring(axis) => ring(center, &axes, axis, length * RING_RATIO),
    }
}

/// The distance in pixels between the pointer line and a point in front of the viewer.
fn pixels_away(pointer: &DragContext, at: [f64; 3], pixel: f64) -> Option<f64> {
    let direction = &pointer.ray_dir;
    let direction = [direction.x, direction.y, direction.z];
    let offset = Vec3::sub(at, coordinates(&pointer.ray_origin));
    let along = Vec3::dot(offset, direction) / Vec3::norm_sq(direction);
    let nearest = Vec3::scale(direction, along);
    let away = Vec3::norm(Vec3::sub(offset, nearest)) / pixel;
    (along > 0. && away.is_finite()).then_some(away)
}

impl SceneGizmosState {
    /// The part of a gizmo under the pointer. `pixel` gives the size of a pixel at a point.
    pub(super) fn grip_at(
        &self,
        pointer: &DragContext,
        pixel: &dyn Fn([f64; 3]) -> f64,
    ) -> Option<Grip> {
        self.triad_at(pointer, pixel)
            .or_else(|| self.handle_at(pointer, pixel))
    }

    fn triad_at(&self, pointer: &DragContext, pixel: &dyn Fn([f64; 3]) -> f64) -> Option<Grip> {
        if !self.triad.visible {
            return None;
        }
        let size = pixel(coordinates(&self.triad.position));
        let segments = (0..=9).map(TriadSegment);
        let allowed = segments.filter(|segment| self.allows(*segment));
        let near = allowed.filter_map(|segment| {
            let points = grip_points(&self.triad, segment, AXIS_PIXELS * size);
            let away = points.into_iter();
            let away = away.filter_map(|at| pixels_away(pointer, at, size));
            let least = away.min_by(f64::total_cmp)?;
            (least <= GRIP_PIXELS).then_some((least, segment))
        });
        let nearest = near.min_by(|a, b| a.0.total_cmp(&b.0));
        nearest.map(|(_, segment)| Grip::Triad(segment))
    }

    fn handle_at(&self, pointer: &DragContext, pixel: &dyn Fn([f64; 3]) -> f64) -> Option<Grip> {
        let groups = self.manipulators.iter();
        let mut handles = groups.flat_map(|group| {
            let handles = group.handles.iter().flatten();
            handles.map(move |handle| (group, handle))
        });
        let found = handles.find(|(_, handle)| {
            let at = coordinates(&handle.position);
            let away = pixels_away(pointer, at, pixel(at));
            away.is_some_and(|away| away <= radius_of(handle))
        });
        found.map(|(group, handle)| Grip::Handle {
            group: group.id.clone(),
            handle: handle.id.clone(),
        })
    }

    /// Follow the pointer without a button. The answer tells if a gizmo is under it.
    pub(crate) fn hover(
        &mut self,
        pointer: &DragContext,
        pixel: &dyn Fn([f64; 3]) -> f64,
    ) -> (bool, GizmoEvents) {
        let now = self.grip_at(pointer, pixel);
        let before = std::mem::replace(&mut self.hovered, now.clone());
        let shown = triad_segment(&now);
        let mut events = GizmoEvents::new();
        if triad_segment(&before) != shown {
            events.push(json!(TriadSegmentEvent {
                type_: EVENT_TRIAD_SEGMENT.into(),
                segment: shown.unwrap_or(TRIAD_ORIGIN),
                hovered: shown.is_some(),
            }));
        }
        (now.is_some(), events)
    }
}

fn triad_segment(grip: &Option<Grip>) -> Option<TriadSegment> {
    match grip {
        Some(Grip::Triad(segment)) => Some(*segment),
        _ => None,
    }
}

pub(super) fn radius_of(handle: &ManipulatorHandleSpec) -> f64 {
    match handle.radius_px > 0. {
        true => handle.radius_px,
        false => GRIP_PIXELS,
    }
}
