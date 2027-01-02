// SPDX-License-Identifier: GPL-2.0-only
//! Pure camera moves of the 3D view: orient, pan, orbit, zoom, roll, and frame (#4308).
//! The model is Y-up; Front looks along -Z. The distance to the target gives the view scale.

use oblikovati_foundation::Vec3;
use oblikovati_gui::{GuiCubeFace, GuiOrientCommand, GuiViewAxes, GuiViewStep};
use oblikovati_workspace::CameraState;

type Vector = [f64; 3];

fn dot(a: Vector, b: Vector) -> f64 {
    Vec3::dot(a, b)
}

fn cross(a: Vector, b: Vector) -> Vector {
    Vec3::cross(a, b)
}

/// Smallest vector length that still gives a direction.
const MIN_DIRECTION_LENGTH: f64 = 1.0e-12; // tol:camera degenerate view direction guard

/// The directions of the screen in the model, and the distance from the target to the eye.
#[derive(Clone, Copy, Debug)]
pub(in crate::runtime) struct ViewFrame {
    pub(in crate::runtime) right: Vector,
    pub(in crate::runtime) up: Vector,
    pub(in crate::runtime) toward: Vector,
    pub(in crate::runtime) distance: f64,
}

/// The origin and the two axes of the plane that has the edge from `start` to `end` across the
/// screen, with the smallest turn of the view. `None` for an edge without a direction.
pub(super) fn plane_along_edge(
    camera: &CameraState,
    [start, end]: [Vector; 2],
) -> Option<[Vector; 3]> {
    let view = ViewFrame::of(camera)?;
    let along = unit(difference(end, start))?;
    let across = if dot(along, view.right) < 0.0 {
        along.map(|part| -part)
    } else {
        along
    };
    // A view along the edge has no such plane, thus the top of the screen tells the direction.
    let up = unit(cross(view.toward, across)).or_else(|| unit(cross(view.up, across)))?;
    Some([start, across, up])
}

impl ViewFrame {
    /// Return `None` when the eye is at the target, or when `up` is along the view direction.
    pub(in crate::runtime) fn of(camera: &CameraState) -> Option<Self> {
        let delta = difference(camera.eye, camera.target);
        let toward = unit(delta)?;
        let right = unit(cross(camera.up, toward))?;
        Some(Self {
            right,
            up: cross(toward, right),
            toward,
            distance: dot(delta, delta).sqrt(),
        })
    }

    pub(super) fn axes(&self) -> GuiViewAxes {
        let narrow = |value: Vector| value.map(|part| part as f32);
        GuiViewAxes {
            right: narrow(self.right),
            up: narrow(self.up),
            toward: narrow(self.toward),
        }
    }

    /// Model vector for a move of the pointer by `pixels`, in the plane of the target.
    fn pixels_to_model(&self, pixels: [f64; 2], units_per_pixel: f64) -> Vector {
        let [x, y] = pixels.map(|part| part * units_per_pixel);
        std::array::from_fn(|axis| self.right[axis] * x - self.up[axis] * y)
    }
}

fn difference(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

fn along(origin: Vector, direction: Vector, distance: f64) -> Vector {
    std::array::from_fn(|axis| origin[axis] + direction[axis] * distance)
}

fn unit(value: Vector) -> Option<Vector> {
    let length = dot(value, value).sqrt();
    (length.is_finite() && length > MIN_DIRECTION_LENGTH).then(|| value.map(|part| part / length))
}

fn units_per_pixel(camera: &CameraState, extent: [u32; 2]) -> f64 {
    camera.frustum_bounds().0 / f64::from(extent[1].max(1))
}

fn looking(camera: &CameraState, frame: &ViewFrame, toward: Vector, up: Vector) -> CameraState {
    CameraState {
        eye: along(camera.target, toward, frame.distance),
        up,
        ..camera.clone()
    }
}

/// Move the model with the pointer.
pub(super) fn panned(camera: &CameraState, pixels: [f64; 2], extent: [u32; 2]) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let shift = frame.pixels_to_model(pixels, units_per_pixel(camera, extent));
    translated(camera, shift.map(|part| -part))
}

fn translated(camera: &CameraState, shift: Vector) -> CameraState {
    CameraState {
        eye: along(camera.eye, shift, 1.0),
        target: along(camera.target, shift, 1.0),
        ..camera.clone()
    }
}

/// Scale the view height by `factor`; the model point below `anchor` stays at that pixel.
pub(super) fn zoomed(
    camera: &CameraState,
    factor: f64,
    anchor: Option<[f64; 2]>,
    extent: [u32; 2],
) -> CameraState {
    let Some(frame) = ViewFrame::of(camera).filter(|_| factor.is_finite() && factor > 0.0) else {
        return camera.clone();
    };
    let scaled = CameraState {
        eye: along(camera.target, frame.toward, frame.distance * factor),
        ..camera.clone()
    };
    let Some(pixel) = anchor else {
        return scaled;
    };
    let offset = [0, 1].map(|axis| pixel[axis] - f64::from(extent[axis]) / 2.0);
    let shift = frame.pixels_to_model(offset, units_per_pixel(camera, extent));
    translated(&scaled, shift.map(|part| part * (1.0 - factor)))
}

/// Move a view from one part of the window to another one. The short side of the part gives the
/// scale, thus the way back gives the same camera again.
pub(super) fn moved_to_area(
    camera: &CameraState,
    [from, to]: [[u32; 4]; 2],
    extent: [u32; 2],
) -> CameraState {
    let [back, forth] = [from, to].map(|part| offset_from_middle(part, extent).map(f64::from));
    let centred = panned(camera, back.map(|part| -part), extent);
    let scaled = zoomed(&centred, short_side(from) / short_side(to), None, extent);
    panned(&scaled, forth, extent)
}

fn short_side([left, top, right, bottom]: [u32; 4]) -> f64 {
    let side = right.saturating_sub(left).min(bottom.saturating_sub(top));
    f64::from(side.max(1))
}

/// From the middle of the window to the middle of a part of it.
fn offset_from_middle([left, top, right, bottom]: [u32; 4], extent: [u32; 2]) -> [i32; 2] {
    let middle = |low: u32, high: u32, size: u32| {
        ((i64::from(low) + i64::from(high) - i64::from(size)) / 2) as i32
    };
    [
        middle(left, right, extent[0]),
        middle(top, bottom, extent[1]),
    ]
}

/// Turn the eye about the target: `yaw` about the screen's up, then `pitch` about its right.
pub(super) fn orbited(camera: &CameraState, yaw: f64, pitch: f64) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let (yaw_sin, yaw_cos) = yaw.sin_cos();
    let combine = |a: Vector, s: f64, b: Vector, t: f64| -> Vector {
        std::array::from_fn(|axis| a[axis] * s + b[axis] * t)
    };
    let level = combine(frame.toward, yaw_cos, frame.right, yaw_sin);
    let (pitch_sin, pitch_cos) = pitch.sin_cos();
    let toward = combine(level, pitch_cos, frame.up, -pitch_sin);
    let up = combine(frame.up, pitch_cos, level, pitch_sin);
    looking(camera, &frame, toward, up)
}

/// Turn the picture on the screen by `angle` radians; the eye stays.
pub(super) fn rolled(camera: &CameraState, angle: f64) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let (sin, cos) = angle.sin_cos();
    let up = std::array::from_fn(|axis| frame.up[axis] * cos + frame.right[axis] * sin);
    looking(camera, &frame, frame.toward, up)
}

/// The camera that a press on the orientation control asks for. Scale and target stay.
pub(super) fn oriented(camera: &CameraState, command: GuiOrientCommand) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let (toward, up) = oriented_axes(&frame, command);
    looking(camera, &frame, toward, up)
}

fn oriented_axes(frame: &ViewFrame, command: GuiOrientCommand) -> (Vector, Vector) {
    let ViewFrame {
        right, up, toward, ..
    } = *frame;
    let neg = |v: Vector| v.map(|part| -part);
    match command {
        GuiOrientCommand::Face(face) => face_view(face),
        GuiOrientCommand::Corner { right: r, up: u } => corner_view(frame, r, u),
        GuiOrientCommand::Bevel(normal) => bevel_view(toward, normal),
        GuiOrientCommand::Step(GuiViewStep::Right) => (right, up),
        GuiOrientCommand::Step(GuiViewStep::Left) => (neg(right), up),
        GuiOrientCommand::Step(GuiViewStep::Up) => (up, neg(toward)),
        GuiOrientCommand::Step(GuiViewStep::Down) => (neg(up), toward),
        GuiOrientCommand::Roll { clockwise: true } => (toward, neg(right)),
        GuiOrientCommand::Roll { clockwise: false } => (toward, right),
    }
}

fn corner_view(frame: &ViewFrame, right: bool, up: bool) -> (Vector, Vector) {
    let across = if right {
        frame.right
    } else {
        frame.right.map(|v| -v)
    };
    let over = if up { frame.up } else { frame.up.map(|v| -v) };
    let sum = std::array::from_fn(|axis| frame.toward[axis] + across[axis] + over[axis]);
    (unit(sum).unwrap_or(frame.toward), frame.up)
}

fn bevel_view(toward: Vector, normal: [i8; 3]) -> (Vector, Vector) {
    let direction = unit(normal.map(|axis| f64::from(axis.signum())));
    (direction.unwrap_or(toward), [0.0, 1.0, 0.0])
}

/// Top and Bottom keep Front on the side nearest to the viewer.
fn face_view(face: GuiCubeFace) -> (Vector, Vector) {
    let up = match face {
        GuiCubeFace::Top => [0.0, 0.0, -1.0],
        GuiCubeFace::Bottom => [0.0, 0.0, 1.0],
        _ => [0.0, 1.0, 0.0],
    };
    (face.normal().map(f64::from), up)
}

/// Move and scale the view so that `points` fill `fill` of the pixel rectangle `area`.
/// `area` is `[left, top, right, bottom]` in a drawable of size `extent`.
pub(super) fn framed(
    camera: &CameraState,
    points: impl Iterator<Item = Vector>,
    area: [u32; 4],
    extent: [u32; 2],
    fill: f64,
) -> Option<CameraState> {
    let frame = ViewFrame::of(camera)?;
    let bounds = projected_bounds(&frame, points)?;
    let [left, top, right, bottom] = area.map(f64::from);
    let rect = [left, top, right - left, bottom - top];
    let distance = framed_distance(camera, &frame, bounds, [rect[2], rect[3]], extent, fill);
    let centred = centred_camera(camera, &frame, bounds, distance);
    Some(recenter_in_area(&centred, &frame, rect, extent))
}

fn centred_camera(
    camera: &CameraState,
    frame: &ViewFrame,
    [low, high]: [Vector; 2],
    distance: f64,
) -> CameraState {
    let target = framed_target(frame, low, high);
    CameraState {
        eye: along(target, frame.toward, distance),
        target,
        ..camera.clone()
    }
}

fn framed_distance(
    camera: &CameraState,
    frame: &ViewFrame,
    [low, high]: [Vector; 2],
    [width, height]: [f64; 2],
    extent: [u32; 2],
    fill: f64,
) -> f64 {
    let pixel =
        ((high[0] - low[0]) / width.max(1.0)).max((high[1] - low[1]) / height.max(1.0)) / fill;
    let factor = (pixel / units_per_pixel(camera, extent)).max(MIN_DIRECTION_LENGTH);
    // A single point has no size: keep the scale and only centre it.
    if pixel > 0.0 {
        frame.distance * factor
    } else {
        frame.distance.max(high[2] - low[2])
    }
}

fn framed_target(frame: &ViewFrame, low: Vector, high: Vector) -> Vector {
    let centre = [0, 1, 2].map(|axis| (low[axis] + high[axis]) / 2.0);
    std::array::from_fn(|axis| {
        frame.right[axis] * centre[0] + frame.up[axis] * centre[1] + frame.toward[axis] * centre[2]
    })
}

fn recenter_in_area(
    centred: &CameraState,
    frame: &ViewFrame,
    [left, top, width, height]: [f64; 4],
    extent: [u32; 2],
) -> CameraState {
    let middle = [
        left + width / 2.0 - f64::from(extent[0]) / 2.0,
        top + height / 2.0 - f64::from(extent[1]) / 2.0,
    ];
    let shift = frame.pixels_to_model(middle, units_per_pixel(centred, extent));
    translated(centred, shift.map(|part| -part))
}

/// Bounds of the points along right, up, and toward; `None` without a finite point.
fn projected_bounds(
    frame: &ViewFrame,
    points: impl Iterator<Item = Vector>,
) -> Option<[Vector; 2]> {
    let axes = [frame.right, frame.up, frame.toward];
    let start = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    let bounds = points.fold(start, |[low, high], point| {
        let at = axes.map(|axis| dot(point, axis));
        [
            std::array::from_fn(|axis| low[axis].min(at[axis])),
            std::array::from_fn(|axis| high[axis].max(at[axis])),
        ]
    });
    let finite = bounds.iter().flatten().all(|value| value.is_finite());
    finite.then_some(bounds)
}

#[cfg(test)]
#[path = "camera_math_tests.rs"]
mod tests;
