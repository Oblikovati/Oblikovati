// SPDX-License-Identifier: GPL-2.0-only
//! The moves of the camera that a tool of the view makes: along the window, toward the center of
//! interest, and by an angle (#4405). The model is Y-up. The azimuth starts at +X and increases
//! counter-clockwise when seen from above.

use crate::runtime::navigation::ViewFrame;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::CameraState;

type Vector = [f64; 3];

/// The eye does not come nearer to the center of interest, in centimeters.
pub(super) const LEAST_DISTANCE: f64 = 0.001;
/// A camera that looks along the vertical direction has no azimuth.
const MOST_ELEVATION: f64 = 89.9;
const WORLD_UP: Vector = [0.0, 1.0, 0.0];
/// The top of the screen in a view along the vertical direction without a twist.
const TOP_OF_PLAN: Vector = [0.0, 0.0, -1.0];
/// Smallest part of a direction that is not along the vertical direction.
const LEVEL_PART: f64 = 1.0e-6; // tol:angular

fn sum(terms: [(Vector, f64); 2]) -> Vector {
    let [(a, s), (b, t)] = terms;
    std::array::from_fn(|axis| a[axis] * s + b[axis] * t)
}

fn unit(value: Vector) -> Option<Vector> {
    let length = Vec3::dot(value, value).sqrt();
    (length > LEVEL_PART).then(|| value.map(|part| part / length))
}

fn direction([azimuth, elevation]: [f64; 2]) -> Vector {
    let [azimuth, elevation] = [azimuth, elevation].map(f64::to_radians);
    let level = elevation.cos();
    [
        level * azimuth.cos(),
        elevation.sin(),
        -level * azimuth.sin(),
    ]
}

/// The azimuth and the elevation of the eye in degrees, from the center of interest.
pub(super) fn angles_of(camera: &CameraState) -> Option<[f64; 2]> {
    let frame = ViewFrame::of(camera)?;
    let toward = frame.toward;
    let level = unit([toward[0], 0.0, toward[2]]);
    // In a plan view, the top of the screen is away from the eye.
    let level = level.unwrap_or_else(|| frame.up.map(|part| -part * toward[1].signum()));
    let azimuth = (-level[2]).atan2(level[0]);
    Some([azimuth, toward[1].clamp(-1.0, 1.0).asin()].map(f64::to_degrees))
}

fn clamped(elevation: f64) -> f64 {
    elevation.clamp(-MOST_ELEVATION, MOST_ELEVATION)
}

/// Put the eye at these angles from the center of interest. A twist of the camera goes away.
pub(super) fn at_angles(camera: &CameraState, [azimuth, elevation]: [f64; 2]) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let toward = direction([azimuth, clamped(elevation)]);
    CameraState {
        eye: sum([(camera.target, 1.0), (toward, frame.distance)]),
        up: WORLD_UP,
        ..camera.clone()
    }
}

/// Turn the camera in its place: `yaw` to the right and `pitch` up, in degrees.
pub(super) fn yawed(camera: &CameraState, [yaw, pitch]: [f64; 2]) -> CameraState {
    let Some((frame, [azimuth, elevation])) = ViewFrame::of(camera).zip(angles_of(camera)) else {
        return camera.clone();
    };
    // The view is opposite to the direction of the eye, thus the pitch lowers the eye.
    let toward = direction([azimuth - yaw, clamped(elevation - pitch)]);
    CameraState {
        target: sum([(camera.eye, 1.0), (toward, -frame.distance)]),
        up: WORLD_UP,
        ..camera.clone()
    }
}

/// The right and the top of a screen without a twist.
fn level_screen(frame: &ViewFrame) -> [Vector; 2] {
    let right = unit(Vec3::cross(WORLD_UP, frame.toward));
    let right = right.unwrap_or_else(|| Vec3::cross(TOP_OF_PLAN, frame.toward));
    [right, Vec3::cross(frame.toward, right)]
}

/// The twist of the camera in degrees, counter-clockwise along the view.
pub(super) fn twist_of(camera: &CameraState) -> Option<f64> {
    let frame = ViewFrame::of(camera)?;
    let [right, up] = level_screen(&frame);
    let [across, along] = [right, up].map(|axis| Vec3::dot(frame.up, axis));
    Some((-across).atan2(along).to_degrees())
}

/// Twist the camera to `angle` degrees from the level position.
pub(super) fn twisted(camera: &CameraState, angle: f64) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let [right, up] = level_screen(&frame);
    let (sin, cos) = angle.to_radians().sin_cos();
    CameraState {
        up: sum([(up, cos), (right, -sin)]),
        ..camera.clone()
    }
}

/// Multiply the distance from the eye to the center of interest by `factor`.
pub(super) fn dollied(camera: &CameraState, factor: f64) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let distance = (frame.distance * factor).max(LEAST_DISTANCE);
    CameraState {
        eye: sum([(camera.target, 1.0), (frame.toward, distance)]),
        ..camera.clone()
    }
}

/// Move the camera to the right and up along the window, in centimeters.
pub(super) fn tracked(camera: &CameraState, [right, up]: [f64; 2]) -> CameraState {
    let Some(frame) = ViewFrame::of(camera) else {
        return camera.clone();
    };
    let shift = sum([(frame.right, right), (frame.up, up)]);
    CameraState {
        eye: Vec3::add(camera.eye, shift),
        target: Vec3::add(camera.target, shift),
        ..camera.clone()
    }
}

#[cfg(test)]
#[path = "angles_tests.rs"]
mod tests;
