// SPDX-License-Identifier: GPL-2.0-only
//! Viewport camera, navigation math (orbit/pan/zoom/fit/home), and view history stack.

use oblikovati_foundation::Vec3;
use serde::{Deserialize, Serialize};

/// 3D perspective/orthographic camera for viewport rendering and hit-testing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewportCamera {
    pub eye_cm: Vec3,
    pub target_cm: Vec3,
    pub up: Vec3,
    pub fov_deg: f64,
    pub orthographic: bool,
}

impl Default for ViewportCamera {
    fn default() -> Self {
        Self::home()
    }
}

impl ViewportCamera {
    pub fn home() -> Self {
        Self {
            eye_cm: Vec3::new(10.0, -10.0, 8.0),
            target_cm: Vec3::new(2.0, 1.5, 1.0),
            up: Vec3::new(0.0, 0.0, 1.0),
            fov_deg: 35.0,
            orthographic: false,
        }
    }

    pub fn front() -> Self {
        Self {
            eye_cm: Vec3::new(2.0, -12.0, 1.0),
            target_cm: Vec3::new(2.0, 1.5, 1.0),
            up: Vec3::new(0.0, 0.0, 1.0),
            fov_deg: 35.0,
            orthographic: true,
        }
    }

    pub fn top() -> Self {
        Self {
            eye_cm: Vec3::new(2.0, 1.5, 14.0),
            target_cm: Vec3::new(2.0, 1.5, 1.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            fov_deg: 35.0,
            orthographic: true,
        }
    }

    pub fn distance(&self) -> f64 {
        let d = self.eye_cm - self.target_cm;
        (d.x * d.x + d.y * d.y + d.z * d.z).sqrt().max(1e-4)
    }

    pub fn forward(&self) -> Vec3 {
        normalize(self.target_cm - self.eye_cm)
    }

    pub fn right(&self) -> Vec3 {
        normalize(cross(self.forward(), self.up))
    }

    pub fn true_up(&self) -> Vec3 {
        normalize(cross(self.right(), self.forward()))
    }
}

/// Interactive camera navigation operations.
pub struct ViewportNavigation;

impl ViewportNavigation {
    pub fn orbit(cam: &mut ViewportCamera, delta_yaw_rad: f64, delta_pitch_rad: f64) {
        let offset = cam.eye_cm - cam.target_cm;
        let r = cam.distance();
        let azimuth = offset.y.atan2(offset.x) + delta_yaw_rad;
        let elev = (offset.z / r).clamp(-0.99, 0.99).asin() + delta_pitch_rad;
        let elev = elev.clamp(-1.5, 1.5);
        cam.eye_cm = cam.target_cm
            + Vec3::new(
                r * elev.cos() * azimuth.cos(),
                r * elev.cos() * azimuth.sin(),
                r * elev.sin(),
            );
    }

    pub fn pan(cam: &mut ViewportCamera, dx_cm: f64, dy_cm: f64) {
        let right = cam.right();
        let up = cam.true_up();
        let shift = Vec3::new(
            right.x * dx_cm + up.x * dy_cm,
            right.y * dx_cm + up.y * dy_cm,
            right.z * dx_cm + up.z * dy_cm,
        );
        cam.eye_cm = cam.eye_cm + shift;
        cam.target_cm = cam.target_cm + shift;
    }

    pub fn zoom(cam: &mut ViewportCamera, factor: f64) {
        let scale = factor.clamp(0.1, 10.0);
        let dir = cam.eye_cm - cam.target_cm;
        cam.eye_cm = cam.target_cm + Vec3::new(dir.x * scale, dir.y * scale, dir.z * scale);
    }

    pub fn fit_bounds(cam: &mut ViewportCamera, min_cm: Vec3, max_cm: Vec3) {
        let center = Vec3::new(
            (min_cm.x + max_cm.x) * 0.5,
            (min_cm.y + max_cm.y) * 0.5,
            (min_cm.z + max_cm.z) * 0.5,
        );
        let diag = max_cm - min_cm;
        let radius = ((diag.x * diag.x + diag.y * diag.y + diag.z * diag.z).sqrt() * 0.5).max(1.0);
        let dir = normalize(cam.eye_cm - cam.target_cm);
        let dist = radius * 3.0;
        cam.target_cm = center;
        cam.eye_cm = center + Vec3::new(dir.x * dist, dir.y * dist, dir.z * dist);
    }
}

/// Bounded undo/redo stack for viewport camera transitions.
#[derive(Clone, Debug, Default)]
pub struct ViewHistory {
    past: Vec<ViewportCamera>,
    future: Vec<ViewportCamera>,
}

impl ViewHistory {
    pub fn record(&mut self, current: ViewportCamera) {
        self.past.push(current);
        if self.past.len() > 64 {
            self.past.remove(0);
        }
        self.future.clear();
    }

    pub fn previous(&mut self, current: ViewportCamera) -> Option<ViewportCamera> {
        let prev = self.past.pop()?;
        self.future.push(current);
        Some(prev)
    }

    pub fn next(&mut self, current: ViewportCamera) -> Option<ViewportCamera> {
        let next = self.future.pop()?;
        self.past.push(current);
        Some(next)
    }
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub(crate) fn dot(a: Vec3, b: Vec3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub(crate) fn normalize(v: Vec3) -> Vec3 {
    let len = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    if len < 1e-12 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::new(v.x / len, v.y / len, v.z / len)
    }
}
