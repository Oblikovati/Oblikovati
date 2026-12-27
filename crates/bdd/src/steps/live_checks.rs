// SPDX-License-Identifier: GPL-2.0-only
//! Checks of the live application that the steps of all areas use (#4406).

use crate::driver::WireCaller;
use crate::world::BddWorld;
use oblikovati_api::client::Client;
use oblikovati_api::wire::{CameraView, ModelHealthArgs};

/// The camera has a position and an angle that can show a model.
pub(crate) fn assert_camera_valid(world: &BddWorld) -> CameraView {
    let camera = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    assert!(
        eye.iter().all(|value| value.is_finite()) && camera.fov.is_finite() && camera.fov > 0.0,
        "camera: expected a finite eye and a positive angle, got {eye:?} and {}",
        camera.fov
    );
    camera
}

/// No feature of the active document is sick, and the document says that it is healthy.
///
/// ```no_run
/// use oblikovati_bdd::{AppProcess, steps::live_checks::assert_model_healthy};
/// fn check(app: &AppProcess) {
///     assert_model_healthy(&app.client());
/// }
/// ```
pub fn assert_model_healthy(client: &Client<&WireCaller>) {
    let health = client
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.modelHealth");
    assert_eq!(health.overall, "ok", "expected ok model health: {health:?}");
    assert_eq!(health.sick_count, 0, "expected 0 sick features: {health:?}");
}
