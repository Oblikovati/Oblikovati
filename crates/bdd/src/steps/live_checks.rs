// SPDX-License-Identifier: GPL-2.0-only
//! Checks of the live application that the steps of all areas use (#4406).

use crate::world::BddWorld;
use oblikovati_api::wire::ModelHealthArgs;

/// The camera has a position and an angle that can show a model.
pub(crate) fn assert_camera_valid(world: &BddWorld) {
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
}

/// No feature of the active document is sick.
pub(crate) fn assert_model_healthy(world: &BddWorld) {
    let health = world
        .client()
        .expect("wire client")
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.modelHealth");
    assert_eq!(health.sick_count, 0, "unexpected sick features: {health:?}");
}
