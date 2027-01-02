// SPDX-License-Identifier: GPL-2.0-only
//! What the picture of one document has in addition to its camera: another scale in the vertical
//! direction, and the clipping planes (#4405).

use crate::runtime::scene_upload;
use oblikovati_viewport::ViewportCamera;
use oblikovati_workspace::CameraState;

/// The near plane is not nearer to the eye, in centimeters.
pub(super) const LEAST_NEAR: f64 = 0.0001;
/// The far plane is at least this many times as far as the near plane.
const LEAST_DEPTH: f64 = 10.0;
/// The limits of a scale of the window.
const SCALES: [f64; 2] = [0.01, 100.0];

/// The horizontal and the vertical scale of an orthographic window.
pub(super) type Scales = [f64; 2];
pub(super) const PROPORTIONAL: Scales = [1.0; 2];

/// One number is the vertical scale, and the horizontal one stays as it is.
pub(super) fn read_scales(numbers: &[f64]) -> Result<Scales, String> {
    let scales = match *numbers {
        [up] => [1.0, up],
        [across, up] => [across, up],
        _ => {
            return Err(format!(
                "{numbers:?}: expected a horizontal and a vertical scale"
            ));
        }
    };
    if scales.iter().any(|scale| *scale <= 0.0) {
        return Err(format!("{scales:?}: expected scales larger than zero"));
    }
    Ok(scales.map(|scale| scale.clamp(SCALES[0], SCALES[1])))
}

/// The nearest distances that the view can draw.
pub(super) fn valid_planes([near, far]: [f64; 2]) -> [f64; 2] {
    let near = near.max(LEAST_NEAR);
    [near, far.max(near * LEAST_DEPTH)]
}

/// The scales of the picture. A perspective view has the same scale in all directions.
pub(super) fn shown_scales(camera: &CameraState) -> Scales {
    let scales = camera.optics.scales.filter(|_| camera.orthographic);
    scales.unwrap_or(PROPORTIONAL)
}

/// The camera as the view draws it, with the scales and the clipping planes.
pub(in crate::runtime) fn drawn_camera(state: &CameraState) -> ViewportCamera {
    let camera = scene_upload::build_viewport_camera(state);
    let [near, far] = state.optics.planes.unwrap_or([camera.near, camera.far]);
    let [across, up] = shown_scales(state);
    ViewportCamera {
        near,
        far,
        scale: camera.scale / across,
        stretch: camera.stretch * up / across,
        ..camera
    }
}

/// The camera of the document for a camera of the picture, which already has the scales of the
/// camera `shown`.
pub(in crate::runtime) fn camera_of_picture(
    drawn: &ViewportCamera,
    shown: &CameraState,
) -> CameraState {
    let mut state = scene_upload::camera_state_from_viewport(drawn);
    state.optics = shown.optics;
    let [across, _] = shown_scales(&state);
    let camera = ViewportCamera {
        scale: drawn.scale * across,
        ..*drawn
    };
    CameraState {
        optics: shown.optics,
        ..scene_upload::camera_state_from_viewport(&camera)
    }
}

#[cfg(test)]
#[path = "optics_tests.rs"]
mod tests;
