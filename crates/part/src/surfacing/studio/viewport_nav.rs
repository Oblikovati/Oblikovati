// SPDX-License-Identifier: GPL-2.0-only
//! Studio viewport navigation, camera controller, clipping planes, View Both/Flip,
//! non-proportional scaling, 1:1 true-scale display calibration, and grid presets (#4248, #4260, #4261).

use crate::named_view::NamedViewCamera;
use crate::vec3;
use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Minimum allowed near-clipping plane distance in millimetres.
pub const MIN_NEAR_CLIP_MM: f64 = 0.001;
/// Minimum allowed eye-to-COI dolly distance in millimetres.
pub const MIN_DOLLY_DISTANCE_MM: f64 = 0.01;

/// Rotate vector `v` around unitized `axis` by `angle_rad` (Rodrigues formula).
pub fn rotate_around_axis(v: [f64; 3], axis: [f64; 3], angle_rad: f64) -> [f64; 3] {
    let k = vec3::normalize(axis, 1e-12).unwrap_or([0.0, 0.0, 1.0]);
    let c = angle_rad.cos();
    let s = angle_rad.sin();
    let term1 = vec3::scale(v, c);
    let term2 = vec3::scale(vec3::cross(k, v), s);
    let term3 = vec3::scale(k, vec3::dot(k, v) * (1.0 - c));
    vec3::add(vec3::add(term1, term2), term3)
}

/// Construction-grid spacing and subdivision preset for the Class-A viewport.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridPreset {
    pub spacing_mm: f64,
    pub subdivisions: u32,
}

impl Default for GridPreset {
    fn default() -> Self {
        Self {
            spacing_mm: 100.0,
            subdivisions: 4,
        }
    }
}

impl GridPreset {
    /// Create a validated grid preset (`spacing_mm > 0`, `subdivisions >= 1`).
    pub fn new(spacing_mm: f64, subdivisions: u32) -> Result<Self, &'static str> {
        if !spacing_mm.is_finite() || spacing_mm <= 0.0 {
            return Err("grid spacing must be finite and > 0");
        }
        if subdivisions == 0 {
            return Err("grid subdivisions must be >= 1");
        }
        Ok(Self {
            spacing_mm,
            subdivisions,
        })
    }
}

/// Viewport display toggles: clipping planes, View Both/Flip, non-proportional scale, and 1:1 calibration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewportDisplaySettings {
    pub near_clip_mm: f64,
    pub far_clip_mm: f64,
    pub view_both: bool,
    pub view_flip: bool,
    pub mirror_plane: String,
    pub non_proportional_scale: Option<(f64, f64)>,
    pub non_proportional_active: bool,
    pub calibrated_displays: BTreeMap<String, f64>,
    pub active_display: String,
    pub true_scale_active: bool,
    pub ortho_height_mm: f64,
    pub saved_ortho_height_mm: f64,
}

impl Default for ViewportDisplaySettings {
    fn default() -> Self {
        Self {
            near_clip_mm: 1.0,
            far_clip_mm: 500.0,
            view_both: false,
            view_flip: false,
            mirror_plane: "XZ".into(),
            non_proportional_scale: None,
            non_proportional_active: false,
            calibrated_displays: BTreeMap::new(),
            active_display: "A".into(),
            true_scale_active: false,
            ortho_height_mm: 500.0,
            saved_ortho_height_mm: 500.0,
        }
    }
}

impl ViewportDisplaySettings {
    /// Set near clipping plane distance, clamped to `>= 0.001 mm`.
    pub fn set_near_clip_mm(&mut self, value_mm: f64) {
        self.near_clip_mm = value_mm.max(MIN_NEAR_CLIP_MM);
    }

    /// Set far clipping plane distance, clamped above `near_clip_mm`.
    pub fn set_far_clip_mm(&mut self, value_mm: f64) {
        self.far_clip_mm = value_mm.max(self.near_clip_mm + MIN_NEAR_CLIP_MM);
    }

    /// Toggle View Both (visual-only symmetry mirror display).
    pub fn toggle_view_both(&mut self) -> bool {
        self.view_both = !self.view_both;
        self.view_both
    }

    /// Toggle View Flip (mirrored orthographic/perspective view).
    pub fn toggle_view_flip(&mut self) -> bool {
        self.view_flip = !self.view_flip;
        self.view_flip
    }

    /// Set non-proportional horizontal/vertical scale in an orthographic window.
    pub fn set_non_proportional_scale(
        &mut self,
        is_ortho: bool,
        hx: f64,
        vy: f64,
    ) -> Result<(), &'static str> {
        if !is_ortho {
            return Err("Non-proportional view is available in orthographic windows only.");
        }
        if !hx.is_finite() || !vy.is_finite() || hx <= 0.0 || vy <= 0.0 {
            return Err("Non-proportional scale factors must be finite and positive.");
        }
        self.non_proportional_scale = Some((hx, vy));
        self.non_proportional_active = true;
        Ok(())
    }

    /// Toggle non-proportional scaling if a scale has previously been configured.
    pub fn toggle_non_proportional(&mut self) -> Result<bool, &'static str> {
        if self.non_proportional_scale.is_none() {
            return Err("No non-proportional scale has been set.");
        }
        self.non_proportional_active = !self.non_proportional_active;
        Ok(self.non_proportional_active)
    }

    /// Calibrate the active display with a measured `px_per_mm` factor.
    pub fn calibrate_display(&mut self, px_per_mm: f64) {
        self.calibrated_displays
            .insert(self.active_display.clone(), px_per_mm);
    }

    /// Switch the window to another monitor; returns an `Err` prompt when uncalibrated.
    pub fn switch_display(&mut self, display_name: impl Into<String>) -> Result<(), String> {
        let name = display_name.into();
        self.active_display = name.clone();
        if !self.calibrated_displays.contains_key(&name) {
            return Err(format!(
                "Display {name} is not calibrated. Please calibrate display {name}."
            ));
        }
        Ok(())
    }

    /// Toggle 1:1 true-scale orthographic display, saving/restoring `ortho_height_mm`.
    pub fn toggle_true_scale(&mut self, physical_viewport_height_mm: f64) -> Result<bool, String> {
        if !self.calibrated_displays.contains_key(&self.active_display) {
            return Err(format!(
                "Display {} is not calibrated.",
                self.active_display
            ));
        }
        if !self.true_scale_active {
            self.saved_ortho_height_mm = self.ortho_height_mm;
            self.true_scale_active = true;
            self.ortho_height_mm = physical_viewport_height_mm;
        } else {
            self.true_scale_active = false;
            self.ortho_height_mm = self.saved_ortho_height_mm;
        }
        Ok(self.true_scale_active)
    }
}

/// Stateful Class-A camera navigation controller with history stack, framing, and display settings.
#[derive(Clone, Debug, PartialEq)]
pub struct StudioCameraController {
    pub camera: NamedViewCamera,
    pub history: Vec<NamedViewCamera>,
    pub is_ortho_top: bool,
    pub display: ViewportDisplaySettings,
    pub grid: GridPreset,
    pub look_at_snapshot: Option<NamedViewCamera>,
    pub look_around_point: Option<[f64; 3]>,
}

impl Default for StudioCameraController {
    fn default() -> Self {
        Self {
            camera: Self::default_iso_camera(),
            history: Vec::new(),
            is_ortho_top: false,
            display: ViewportDisplaySettings::default(),
            grid: GridPreset::default(),
            look_at_snapshot: None,
            look_around_point: None,
        }
    }
}

impl StudioCameraController {
    /// Default 45° azimuth / 30° elevation perspective camera.
    pub fn default_iso_camera() -> NamedViewCamera {
        let az = 45.0_f64.to_radians();
        let el = 30.0_f64.to_radians();
        let r = 380.0;
        NamedViewCamera {
            eye: [
                r * el.cos() * az.sin(),
                -r * el.cos() * az.cos(),
                r * el.sin(),
            ],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            fov: 44.0_f64.to_radians(),
            projection: PERSPECTIVE_PROJECTION,
        }
    }

    /// Reset to the default isometric perspective camera.
    pub fn reset_view(&mut self) {
        self.camera = Self::default_iso_camera();
        self.is_ortho_top = false;
    }

    /// Configure an orthographic side view camera.
    pub fn set_side_ortho(&mut self) {
        self.camera.projection = ORTHOGRAPHIC_PROJECTION;
        self.camera.eye = [0.0, -300.0, 0.0];
        self.camera.target = [0.0, 0.0, 0.0];
        self.camera.up = [0.0, 0.0, 1.0];
        self.is_ortho_top = false;
    }

    /// Configure an orthographic top view camera.
    pub fn set_top_ortho(&mut self) {
        self.camera.projection = ORTHOGRAPHIC_PROJECTION;
        self.camera.eye = [0.0, 0.0, 300.0];
        self.camera.target = [0.0, 0.0, 0.0];
        self.camera.up = [0.0, 1.0, 0.0];
        self.is_ortho_top = true;
    }

    /// Track (pan) horizontally along the camera's right vector by `delta_mm`.
    pub fn track_right(&mut self, delta_mm: f64) {
        self.history.push(self.camera);
        let forward = vec3::normalize(vec3::sub(self.camera.target, self.camera.eye), 1e-12)
            .unwrap_or([0.0, 1.0, 0.0]);
        let right = vec3::normalize(vec3::cross(forward, self.camera.up), 1e-12)
            .unwrap_or([1.0, 0.0, 0.0]);
        let shift = vec3::scale(right, delta_mm);
        self.camera.eye = vec3::add(self.camera.eye, shift);
        self.camera.target = vec3::add(self.camera.target, shift);
    }

    /// Dolly toward the COI by multiplying eye-COI distance by `scale_factor`, clamped to `>= 0.01 mm`.
    pub fn dolly(&mut self, scale_factor: f64) {
        self.history.push(self.camera);
        let rel = vec3::sub(self.camera.eye, self.camera.target);
        let dist = vec3::norm(rel);
        let new_dist = (dist * scale_factor).max(MIN_DOLLY_DISTANCE_MM);
        let dir = vec3::normalize(rel, 1e-12).unwrap_or([0.0, -1.0, 0.0]);
        self.camera.eye = vec3::add(self.camera.target, vec3::scale(dir, new_dist));
    }

    /// Tumble around world Z by `angle_deg`; rejected in orthographic windows.
    pub fn tumble(&mut self, angle_deg: f64) -> Result<(), &'static str> {
        if self.camera.projection == ORTHOGRAPHIC_PROJECTION || self.is_ortho_top {
            return Err("Tumble is not available in an orthographic window");
        }
        self.history.push(self.camera);
        let rel = vec3::sub(self.camera.eye, self.camera.target);
        let rot = rotate_around_axis(rel, [0.0, 0.0, 1.0], angle_deg.to_radians());
        self.camera.eye = vec3::add(self.camera.target, rot);
        Ok(())
    }

    /// Set camera field of view in degrees, clamped to `[1.0, 170.0]`.
    pub fn zoom_fov_deg(&mut self, fov_deg: f64, record_history: bool) {
        if record_history {
            self.history.push(self.camera);
        }
        self.camera.fov = fov_deg.clamp(1.0, 170.0).to_radians();
    }

    /// Twist (roll) camera up vector about the view direction by `angle_deg`.
    pub fn twist(&mut self, angle_deg: f64) {
        self.history.push(self.camera);
        let view_dir = vec3::normalize(vec3::sub(self.camera.target, self.camera.eye), 1e-12)
            .unwrap_or([0.0, 1.0, 0.0]);
        self.camera.up = rotate_around_axis(self.camera.up, view_dir, angle_deg.to_radians());
    }

    /// Position eye at explicit `(azimuth_deg, elevation_deg)` preserving distance to COI.
    pub fn set_azimuth_elevation(&mut self, az_deg: f64, el_deg: f64) {
        self.history.push(self.camera);
        let dist = vec3::dist(self.camera.eye, self.camera.target);
        let az = az_deg.to_radians();
        let el = el_deg.to_radians();
        let t = self.camera.target;
        self.camera.eye = [
            t[0] + dist * el.cos() * az.sin(),
            t[1] - dist * el.cos() * az.cos(),
            t[2] + dist * el.sin(),
        ];
        self.camera.up = [0.0, 0.0, 1.0];
    }

    /// Yaw view direction about the camera's up vector while keeping eye fixed.
    pub fn yaw(&mut self, angle_deg: f64) {
        self.history.push(self.camera);
        let rel = vec3::sub(self.camera.target, self.camera.eye);
        let rotated = rotate_around_axis(rel, self.camera.up, angle_deg.to_radians());
        self.camera.target = vec3::add(self.camera.eye, rotated);
    }

    /// Turn camera toward `point` without moving the eye.
    pub fn look_around(&mut self, point: [f64; 3]) {
        self.history.push(self.camera);
        self.look_around_point = Some(point);
        self.camera.target = point;
    }

    /// Swap eye and COI positions.
    pub fn swap_eye_and_target(&mut self) {
        self.history.push(self.camera);
        std::mem::swap(&mut self.camera.eye, &mut self.camera.target);
    }

    /// Frame the camera on `bounds` `(min, max)`; returns prompt status or error if empty.
    pub fn look_at_bounds(
        &mut self,
        bounds: Option<([f64; 3], [f64; 3])>,
    ) -> Result<&'static str, &'static str> {
        let Some((min, max)) = bounds else {
            return Err("Nothing to frame.");
        };
        let center = [
            0.5 * (min[0] + max[0]),
            0.5 * (min[1] + max[1]),
            0.5 * (min[2] + max[2]),
        ];
        let dir = vec3::normalize(vec3::sub(self.camera.eye, self.camera.target), 1e-12)
            .unwrap_or([0.0, -1.0, 0.0]);
        let diag = vec3::dist(min, max).max(10.0);
        self.history.push(self.camera);
        self.camera.target = center;
        self.camera.eye = vec3::add(center, vec3::scale(dir, diag * 2.0));
        self.look_at_snapshot = Some(self.camera);
        Ok("Looking at all objects.")
    }

    /// Restore the previous camera from history if available.
    pub fn previous_view(&mut self) -> bool {
        if let Some(prev) = self.history.pop() {
            self.camera = prev;
            true
        } else {
            false
        }
    }

    /// Toggle between perspective and orthographic projection, preserving apparent size at COI.
    pub fn toggle_perspective(&mut self) {
        self.history.push(self.camera);
        if self.camera.projection == PERSPECTIVE_PROJECTION {
            self.camera.projection = ORTHOGRAPHIC_PROJECTION;
            let dist = vec3::dist(self.camera.eye, self.camera.target);
            self.display.ortho_height_mm = 2.0 * dist * (self.camera.fov * 0.5).tan();
        } else {
            self.camera.projection = PERSPECTIVE_PROJECTION;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_tumble_dolly_and_history_roundtrip() {
        let mut ctrl = StudioCameraController::default();
        let orig = ctrl.camera;
        ctrl.tumble(30.0).expect("tumble perspective");
        assert!(vec3::dist(ctrl.camera.eye, orig.eye) > 1.0);
        ctrl.dolly(0.00001);
        assert!((vec3::dist(ctrl.camera.eye, ctrl.camera.target) - MIN_DOLLY_DISTANCE_MM).abs() < 1e-9);
        assert!(ctrl.previous_view());
        assert!(ctrl.previous_view());
        assert!(vec3::dist(ctrl.camera.eye, orig.eye) < 1e-9);
    }

    #[test]
    fn ortho_tumble_rejected_and_clip_clamped() {
        let mut ctrl = StudioCameraController::default();
        ctrl.set_top_ortho();
        assert!(ctrl.tumble(15.0).is_err());
        ctrl.display.set_near_clip_mm(0.0);
        assert!((ctrl.display.near_clip_mm - MIN_NEAR_CLIP_MM).abs() < 1e-9);
    }

    #[test]
    fn true_scale_and_non_prop_display_settings() {
        let mut d = ViewportDisplaySettings::default();
        assert!(d.set_non_proportional_scale(false, 1.0, 5.0).is_err());
        d.set_non_proportional_scale(true, 1.0, 5.0).unwrap();
        assert!(!d.toggle_non_proportional().unwrap());
        d.calibrate_display(4.0);
        assert!(d.toggle_true_scale(270.0).unwrap());
        assert!((d.ortho_height_mm - 270.0).abs() < 1e-9);
        assert!(!d.toggle_true_scale(270.0).unwrap());
        assert!((d.ortho_height_mm - 500.0).abs() < 1e-9);
        assert!(d.switch_display("B").is_err());
    }
}
