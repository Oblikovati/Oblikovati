// SPDX-License-Identifier: GPL-2.0-only
//! What the picture of one document has in addition to its camera: another scale in the vertical
//! direction, and the clipping planes (#4405).

use oblikovati_foundation::DocumentId;
use oblikovati_viewport::ViewportCamera;

/// The near plane is not nearer to the eye, in centimeters.
pub(super) const LEAST_NEAR: f64 = 0.0001;
/// The far plane is at least this many times as far as the near plane.
const LEAST_DEPTH: f64 = 10.0;
/// The limits of a scale of the window.
const SCALES: [f64; 2] = [0.01, 100.0];

/// The horizontal and the vertical scale of an orthographic window.
pub(super) type Scales = [f64; 2];
pub(super) const PROPORTIONAL: Scales = [1.0; 2];

#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::runtime) struct ViewOptics {
    pub(super) document: Option<DocumentId>,
    /// The scales that the window shows now.
    pub(super) scales: Option<Scales>,
    /// The last scales, for the command that shows them again.
    pub(super) kept_scales: Option<Scales>,
    /// The distances of the near and the far plane in centimeters.
    pub(super) planes: Option<[f64; 2]>,
}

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

impl ViewOptics {
    /// The camera for the picture. A perspective view has the same scale in all directions.
    pub(super) fn dress(&self, camera: ViewportCamera) -> ViewportCamera {
        let [near, far] = self.planes.unwrap_or([camera.near, camera.far]);
        let scales = self.scales.filter(|_| !camera.perspective);
        let [across, up] = scales.unwrap_or(PROPORTIONAL);
        ViewportCamera {
            near,
            far,
            scale: camera.scale / across,
            stretch: camera.stretch * up / across,
            ..camera
        }
    }
}

#[cfg(test)]
#[path = "optics_tests.rs"]
mod tests;
