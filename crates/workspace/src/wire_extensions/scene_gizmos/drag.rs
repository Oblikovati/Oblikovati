// SPDX-License-Identifier: GPL-2.0-only
//! One drag of a gizmo: the pointer line becomes a move along an axis, in a plane, or about an
//! axis, and each step becomes an event (#4423).

use super::{
    GizmoEvents, SceneGizmosState,
    grips::{GRIP_PIXELS, Grip, Part, axes, coordinates, part_of},
};
use oblikovati_api::{
    types::{
        INFERENCE_NONE, INFERENCE_POINT, Matrix, Point, PointInferenceKind, TRIAD_FREE,
        TRIAD_ROTATE, TRIAD_TRANSLATE, TRIAD_TRANSLATE_PLANAR, TriadMoveType, TriadSegment,
    },
    wire::{
        DragContext, EVENT_MANIPULATOR_DRAG, EVENT_TRIAD_DRAG, ManipulatorDragEvent, TriadDragEvent,
    },
};
use oblikovati_foundation::Vec3;
use serde_json::json;

/// The least sine between the view line and an axis, or a plane, that gives a stable position.
/// Below it (0.6 degrees) one pixel moves the grip more than the height of the view.
const LEAST_SIGHT_SINE: f64 = 0.01;

type V = [f64; 3];

/// How the grip can move. The vectors have unit length.
#[derive(Clone, Copy, Debug)]
enum Motion {
    Axis(V),
    Plane(V),
    Turn(V),
}

/// A gesture between the press and the release of the button.
pub(super) struct Gesture {
    pub(super) grip: Grip,
    motion: Motion,
    /// The position of the gizmo at the press.
    origin: V,
    /// The point of the gizmo that the pointer took.
    taken: V,
    /// The last correct transform, and the snap that it landed on.
    delta: Matrix,
    inference: PointInferenceKind,
    snap: f64,
    points: Vec<V>,
}

/// The pointer line: its start and its unit direction.
struct Sight {
    start: V,
    direction: V,
}

impl Sight {
    fn of(pointer: &DragContext) -> Self {
        let direction = &pointer.ray_dir;
        let direction = [direction.x, direction.y, direction.z];
        Self {
            start: coordinates(&pointer.ray_origin),
            direction: Vec3::scale(direction, 1. / Vec3::norm(direction)),
        }
    }

    /// The point of the axis that is nearest to the line, as a distance from `origin`.
    fn along_axis(&self, origin: V, axis: V) -> Option<f64> {
        let between = Vec3::sub(self.start, origin);
        let cosine = Vec3::dot(axis, self.direction);
        let square = 1. - cosine * cosine;
        let along = Vec3::dot(axis, between) - cosine * Vec3::dot(self.direction, between);
        (square > LEAST_SIGHT_SINE * LEAST_SIGHT_SINE).then_some(along / square)
    }

    fn on_plane(&self, origin: V, normal: V) -> Option<V> {
        let slope = Vec3::dot(self.direction, normal);
        let distance = Vec3::dot(Vec3::sub(origin, self.start), normal) / slope;
        let seen = slope.abs() > LEAST_SIGHT_SINE && distance > 0.;
        seen.then(|| Vec3::add(self.start, Vec3::scale(self.direction, distance)))
    }
}

impl Motion {
    /// The place of the pointer on the axis or on the plane; `None` when the view is along it.
    fn place(self, origin: V, sight: &Sight) -> Option<V> {
        match self {
            Self::Axis(axis) => {
                let along = sight.along_axis(origin, axis)?;
                Some(Vec3::add(origin, Vec3::scale(axis, along)))
            }
            Self::Plane(normal) | Self::Turn(normal) => sight.on_plane(origin, normal),
        }
    }
}

fn move_type(segment: TriadSegment) -> TriadMoveType {
    match part_of(segment) {
        Part::Origin => TRIAD_FREE,
        Part::Axis(_) => TRIAD_TRANSLATE,
        Part::Plane(_) => TRIAD_TRANSLATE_PLANAR,
        Part::Ring(_) => TRIAD_ROTATE,
    }
}

impl Gesture {
    /// Move to the pointer. The transform stays when the view does not give a position.
    fn follow(&mut self, pointer: &DragContext) {
        let Some(place) = self.motion.place(self.origin, &Sight::of(pointer)) else {
            return;
        };
        self.inference = INFERENCE_NONE;
        if let Motion::Turn(axis) = self.motion {
            let [from, to] = [self.taken, place].map(|at| Vec3::sub(at, self.origin));
            let sine = Vec3::dot(Vec3::cross(from, to), axis);
            self.delta = turn(self.origin, axis, sine.atan2(Vec3::dot(from, to)));
            return;
        }
        let moved = Vec3::sub(place, self.taken);
        self.delta = shift(self.snapped(moved));
    }

    /// Land on a work point when the gizmo comes near to it.
    fn snapped(&mut self, moved: V) -> V {
        let landed = Vec3::add(self.origin, moved);
        let away = |point: &V| Vec3::norm(Vec3::sub(*point, landed));
        let near = self.points.iter().filter(|point| away(point) <= self.snap);
        let Some(point) = near.min_by(|a, b| away(a).total_cmp(&away(b))) else {
            return moved;
        };
        self.inference = INFERENCE_POINT;
        Vec3::sub(*point, self.origin)
    }

    fn landed(&self) -> Point {
        let cells = &self.delta.cells;
        let [x, y, z] = Vec3::add(self.origin, [cells[3], cells[7], cells[11]]);
        Point { x, y, z }
    }

    fn start(
        grip: Grip,
        motion: Motion,
        origin: V,
        sight: &Sight,
        snap: f64,
        points: Vec<V>,
    ) -> Self {
        Self {
            grip,
            taken: motion.place(origin, sight).unwrap_or(origin),
            motion,
            origin,
            delta: shift([0.; 3]),
            inference: INFERENCE_NONE,
            snap,
            points,
        }
    }

    fn event(&self, phase: &str, pointer: &DragContext) -> serde_json::Value {
        let [x, y, z] = self.taken;
        let context = DragContext {
            start: Point { x, y, z },
            inference: self.inference,
            ..pointer.clone()
        };
        let phase = phase.to_owned();
        match &self.grip {
            Grip::Triad(segment) => self.triad_event(*segment, phase, context),
            Grip::Handle { group, handle } => self.handle_event(group, handle, phase, context),
        }
    }

    fn triad_event(
        &self,
        segment: TriadSegment,
        phase: String,
        context: DragContext,
    ) -> serde_json::Value {
        json!(TriadDragEvent {
            type_: EVENT_TRIAD_DRAG.into(),
            phase,
            segment,
            move_type: move_type(segment),
            delta: self.delta,
            context,
        })
    }

    fn handle_event(
        &self,
        group: &str,
        handle: &str,
        phase: String,
        context: DragContext,
    ) -> serde_json::Value {
        json!(ManipulatorDragEvent {
            type_: EVENT_MANIPULATOR_DRAG.into(),
            gizmo: group.to_owned(),
            handle: handle.to_owned(),
            phase,
            position: self.landed(),
            context,
        })
    }
}

impl SceneGizmosState {
    /// Start a gesture when a gizmo is under the pointer. The gizmo snaps to `points`.
    pub(crate) fn press(
        &mut self,
        pointer: &DragContext,
        pixel: &dyn Fn([f64; 3]) -> f64,
        points: Vec<V>,
    ) -> Option<GizmoEvents> {
        let grip = self.grip_at(pointer, pixel)?;
        let sight = Sight::of(pointer);
        let (origin, motion) = self.motion_of(&grip, &sight);
        let snap = GRIP_PIXELS * pixel(origin);
        let gesture = Gesture::start(grip, motion, origin, &sight, snap, points);
        let started = gesture.event("start", pointer);
        self.gesture = Some(gesture);
        Some(vec![started])
    }

    /// Continue the gesture; the last step puts the gizmo at its new position.
    pub(crate) fn drag(&mut self, pointer: &DragContext, last: bool) -> GizmoEvents {
        let Some(mut gesture) = self.gesture.take() else {
            return GizmoEvents::new();
        };
        gesture.follow(pointer);
        let event = gesture.event(if last { "end" } else { "move" }, pointer);
        match last {
            true => self.settle(&gesture),
            false => self.gesture = Some(gesture),
        }
        vec![event]
    }

    fn motion_of(&self, grip: &Grip, sight: &Sight) -> (V, Motion) {
        // A free move stays in the plane that faces the viewer.
        let free = Motion::Plane(sight.direction);
        match grip {
            Grip::Triad(segment) => (
                coordinates(&self.triad.position),
                self.triad_motion(*segment, free),
            ),
            Grip::Handle { group, handle } => {
                let at = self
                    .handle(group, handle)
                    .map(|handle| coordinates(&handle.position));
                (at.unwrap_or_default(), free)
            }
        }
    }

    fn triad_motion(&self, segment: TriadSegment, free: Motion) -> Motion {
        let axes = axes(&self.triad);
        match part_of(segment) {
            Part::Origin => free,
            Part::Axis(axis) => Motion::Axis(axes[axis]),
            Part::Plane(normal) => Motion::Plane(axes[normal]),
            Part::Ring(axis) => Motion::Turn(axes[axis]),
        }
    }

    fn handle(&self, group: &str, id: &str) -> Option<&super::ManipulatorHandleSpec> {
        let group = self.manipulators.iter().find(|one| one.id == group)?;
        group.handles.iter().flatten().find(|one| one.id == id)
    }

    fn settle(&mut self, gesture: &Gesture) {
        match &gesture.grip {
            Grip::Triad(_) if matches!(gesture.motion, Motion::Turn(_)) => {}
            Grip::Triad(_) => self.triad.position = gesture.landed(),
            Grip::Handle { group, handle } => {
                let mut groups = self.manipulators.iter_mut();
                let group = groups.find(|one| one.id == *group);
                let handles = group.into_iter().flat_map(|one| one.handles.iter_mut());
                let own = handles.flatten().filter(|one| one.id == *handle);
                own.for_each(|one| one.position = gesture.landed());
            }
        }
    }

    /// The transform of the active gesture on the triad, and on the named handle.
    pub(super) fn moved(&self, grip: impl Fn(&Grip) -> bool) -> Option<&Matrix> {
        let gesture = self.gesture.as_ref().filter(|one| grip(&one.grip))?;
        Some(&gesture.delta)
    }
}

pub(super) fn moved_point(delta: &Matrix, at: V) -> V {
    std::array::from_fn(|row| {
        let cells = &delta.cells[row * 4..row * 4 + 4];
        cells[0] * at[0] + cells[1] * at[1] + cells[2] * at[2] + cells[3]
    })
}

fn shift([x, y, z]: V) -> Matrix {
    let cells = [1., 0., 0., x, 0., 1., 0., y, 0., 0., 1., z, 0., 0., 0., 1.];
    Matrix { cells }
}

/// The rotation about the unit `axis` through `center`.
fn turn(center: V, axis: V, angle: f64) -> Matrix {
    let turned = |at: V| {
        let along = Vec3::scale(axis, Vec3::dot(axis, at) * (1. - angle.cos()));
        let across = Vec3::scale(Vec3::cross(axis, at), angle.sin());
        Vec3::add(Vec3::add(Vec3::scale(at, angle.cos()), across), along)
    };
    let columns = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(turned);
    let offset = Vec3::sub(center, turned(center));
    let mut matrix = shift(offset);
    for (index, column) in columns.iter().enumerate() {
        (0..3).for_each(|row| matrix.cells[row * 4 + index] = column[row]);
    }
    matrix
}
