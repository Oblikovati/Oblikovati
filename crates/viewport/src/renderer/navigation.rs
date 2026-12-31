// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::ViewportNavigation;

const ORTHO_CLEARANCE_RATIO: f64 = 0.05; // tol:camera orthographic near clearance fraction of scene diagonal
const ORTHO_COORD_CLEARANCE_RATIO: f64 = 1.0e-4; // tol:camera orthographic near margin above f32 depth epsilon
const ORTHO_MIN_CLEARANCE: f64 = 1.0e-2; // tol:camera minimum orthographic near clearance in model units
const ORTHO_TRIGGER_FRACTION: f64 = 0.25; // tol:camera hysteresis fraction so repeated FitDepth is idempotent

fn reset_tile_for_fit(command: ViewportNavigation, candidate: &Handle<Graphic3dCamera>) {
    if matches!(
        command,
        ViewportNavigation::Fit { .. } | ViewportNavigation::Home { .. }
    ) {
        candidate.set_tile(&Default::default());
    }
}

impl RenderView {
    pub(crate) fn camera_state(&self) -> ViewportCamera {
        let camera = self.view.camera();
        let eye = camera.eye();
        let target = camera.center();
        let up = camera.up();
        ViewportCamera {
            eye: [eye.x(), eye.y(), eye.z()],
            target: [target.x(), target.y(), target.z()],
            up: [up.x(), up.y(), up.z()],
            scale: self.stretch.scale_of(camera.scale()),
            near: camera.z_near(),
            far: camera.z_far(),
            perspective: !camera.is_orthographic(),
            stretch: self.stretch.factor(),
        }
    }
    pub(crate) fn navigate(
        &self,
        command: ViewportNavigation,
        framing: Option<crate::fit_region::FitFraming>,
    ) -> Result<(), String> {
        let previous = self.view.camera();
        let candidate = Handle::new(previous.copy_members());
        self.view
            .set_camera(&candidate)
            .map_err(|c| c.to_string())?;
        reset_tile_for_fit(command, &candidate);
        let outcome = self
            .apply_navigation(command)
            .and_then(|()| self.apply_fit_region(framing))
            .and_then(|()| self.camera_state().validate());
        self.finish_navigation(command, &previous, outcome)
    }

    fn finish_navigation(
        &self,
        command: ViewportNavigation,
        previous: &Handle<Graphic3dCamera>,
        outcome: Result<(), String>,
    ) -> Result<(), String> {
        let Err(cause) = outcome else {
            return Ok(());
        };
        self.view
            .set_camera(previous)
            .map_err(|rb| format!("navigation {command:?}: {cause}; camera restore: {rb}"))?;
        Err(format!(
            "navigation {command:?}: expected a valid camera: {cause}"
        ))
    }
    /// The same displayed bounds Fit uses, with the transient preview excluded.
    pub(crate) fn fit_visible_bounds(&self) -> Result<[[f64; 3]; 2], String> {
        self.visible_presentation_bounds()?
            .ok_or_else(|| "display fit bounds: expected nonempty finite bounds".into())
    }
    /// Presentation-only bounds; an empty scene has no bounds.
    pub(crate) fn visible_presentation_bounds(&self) -> Result<Option<[[f64; 3]; 2]>, String> {
        if !self.has_visible_geometry() {
            return Ok(None);
        }
        let (count, values) = self
            .preview
            .without_preview(|| self.view.min_max_world())
            .map_err(|cause| {
                format!("display fit bounds: expected visible scene bounds: {cause}")
            })?;
        parse_world_bounds(count, values)
    }
    /// Presentation-only bounds for committed sketch geometry, excluding solids and datums.
    pub(crate) fn visible_sketch_bounds(&self) -> Result<Option<[[f64; 3]; 2]>, String> {
        self.sketches.world_bounds()
    }
    fn has_visible_geometry(&self) -> bool {
        !self.structures.is_empty()
            || !self.sketches.is_empty()
            || !self.datums.is_empty()
            || !self.client_graphics.is_empty()
    }
    fn apply_fit_region(
        &self,
        framing: Option<crate::fit_region::FitFraming>,
    ) -> Result<(), String> {
        let Some(framing) = framing else {
            return Ok(());
        };
        if !self.has_visible_geometry() {
            return Ok(());
        }
        let camera = self.view.camera();
        camera.set_scale(camera.scale() * framing.scale);
        camera.set_tile(&framing.tile());
        self.ensure_unclipped_depth()
            .map_err(|cause| cause.to_string())
    }
    fn apply_navigation(&self, command: ViewportNavigation) -> Result<(), String> {
        let result = match command {
            ViewportNavigation::Fit { margin } => self.fit_displayed(margin),
            ViewportNavigation::Home { margin } => self.home_displayed(margin),
            ViewportNavigation::FitDepth => self.ensure_unclipped_depth(),
            ViewportNavigation::Pan([x, y]) => self.pan_and_fit_depth(x, y),
            ViewportNavigation::Orbit { yaw, pitch } => self.orbit_and_fit_depth(yaw, pitch),
            ViewportNavigation::Zoom { factor, anchor } => self.zoom_and_fit_depth(factor, anchor),
        };
        result.map_err(|cause| cause.to_string())
    }
    fn ensure_unclipped_depth(&self) -> Result<(), martensite_tkernel::standard::Failure> {
        if !self.has_visible_geometry() {
            return Ok(());
        }
        self.ensure_orthographic_standoff()?;
        self.view.z_fit_all(1.)
    }
    fn ensure_orthographic_standoff(&self) -> Result<(), martensite_tkernel::standard::Failure> {
        let camera = self.view.camera();
        if !camera.is_orthographic() {
            return Ok(());
        }
        let (count, values) = self.view.min_max_world()?;
        if count == 0 || values.iter().any(|value| !value.is_finite()) {
            return Ok(());
        }
        if let Some(required) = required_orthographic_distance(&camera, values) {
            camera.set_distance(required);
        }
        Ok(())
    }
    fn pan_and_fit_depth(
        &self,
        x: i32,
        y: i32,
    ) -> Result<(), martensite_tkernel::standard::Failure> {
        self.view.pan(x, -y, 1., true)?;
        self.ensure_unclipped_depth()
    }
    fn orbit_and_fit_depth(
        &self,
        yaw: f64,
        pitch: f64,
    ) -> Result<(), martensite_tkernel::standard::Failure> {
        self.orbit_screen_axes(yaw, pitch)?;
        self.ensure_unclipped_depth()
    }
    fn zoom_and_fit_depth(
        &self,
        factor: f64,
        anchor: Option<[i32; 2]>,
    ) -> Result<(), martensite_tkernel::standard::Failure> {
        self.zoom_anchor(factor, anchor)?;
        self.ensure_unclipped_depth()
    }
    fn fit_displayed(&self, margin: f64) -> Result<(), martensite_tkernel::standard::Failure> {
        self.preview.without_preview(|| self.fit_scene(margin))
    }
    fn fit_scene(&self, margin: f64) -> Result<(), martensite_tkernel::standard::Failure> {
        if !self.has_visible_geometry() {
            return Ok(());
        }
        let camera = self.view.camera();
        let distance = camera.distance();
        self.view.fit_all(margin, false)?;
        // Orthographic framing changes scale, not standoff; keep at least the fitted depth
        // so large models and workplanes stay strictly in front of the eye (#4348).
        if camera.is_orthographic() {
            camera.set_distance(distance.max(camera.distance()));
        }
        self.ensure_unclipped_depth()
    }
    fn home_displayed(&self, margin: f64) -> Result<(), martensite_tkernel::standard::Failure> {
        let camera = self.view.camera();
        // Preserve Go scene/camera.go Home: eye offset (+X,+Y,+Z), Y-up.
        camera.set_direction(&Direction3::new(-1., -1., -1.)?);
        camera.set_up(&Direction3::new(0., 1., 0.)?);
        self.fit_displayed(margin)
    }
    fn orbit_screen_axes(
        &self,
        yaw: f64,
        pitch: f64,
    ) -> Result<(), martensite_tkernel::standard::Failure> {
        // Preserve the Go yaw-then-pitch order and the current target as the orbit pivot.
        // Kernel 193572dc Rotate uses -Ax about up and Ay about right.
        self.view.rotate(-yaw, 0., 0., true)?;
        self.view.rotate(0., pitch, 0., true)
    }
    fn zoom_anchor(
        &self,
        factor: f64,
        anchor: Option<[i32; 2]>,
    ) -> Result<(), martensite_tkernel::standard::Failure> {
        let (x, y) = match anchor {
            Some([x, y]) => self.view.convert_to_view(x, y)?,
            None => (0., 0.),
        };
        self.view
            .panning(-x * (1. - factor), -y * (1. - factor), factor.recip(), true)
    }
}

fn parse_world_bounds(count: i32, values: [f64; 6]) -> Result<Option<[[f64; 3]; 2]>, String> {
    if count == 0 {
        return Ok(None);
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(format!(
            "display fit bounds {values:?}, structures {count}: expected finite bounds"
        ));
    }
    Ok(Some([
        [values[0], values[1], values[2]],
        [values[3], values[4], values[5]],
    ]))
}

fn required_orthographic_distance(camera: &Graphic3dCamera, values: [f64; 6]) -> Option<f64> {
    let target = camera.center();
    let dir = camera.direction();
    let min_from_target = axis_min_depth(values[0], values[3], target.x(), dir.x())
        + axis_min_depth(values[1], values[4], target.y(), dir.y())
        + axis_min_depth(values[2], values[5], target.z(), dir.z());
    let clearance = orthographic_clearance(values);
    let distance = camera.distance();
    if min_from_target + distance > clearance * ORTHO_TRIGGER_FRACTION {
        return None;
    }
    Some((clearance - min_from_target).max(distance))
}

fn orthographic_clearance(values: [f64; 6]) -> f64 {
    let diag = (values[3] - values[0])
        .hypot(values[4] - values[1])
        .hypot(values[5] - values[2]);
    let max_coord = values.into_iter().fold(0.0_f64, |acc, v| acc.max(v.abs()));
    (diag * ORTHO_CLEARANCE_RATIO)
        .max(max_coord * ORTHO_COORD_CLEARANCE_RATIO)
        .max(ORTHO_MIN_CLEARANCE)
}

fn axis_min_depth(low: f64, high: f64, target: f64, dir: f64) -> f64 {
    ((low - target) * dir).min((high - target) * dir)
}
