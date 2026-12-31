// SPDX-License-Identifier: GPL-2.0-only
//! A view with a different scale in the vertical direction (#4405). The kernel camera fits its scale
//! to the smaller side of its aspect, thus the aspect and the scale change together.
use crate::ViewportCamera;
use martensite_tkernel::standard::Handle;
use martensite_tkservice::graphic3d::Graphic3dCamera;
use std::cell::Cell;

/// The stretch of the camera, and its scale as the window gave it and as the kernel has it.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    factor: f64,
    given: f64,
    native: f64,
}

impl Default for Stretch {
    fn default() -> Self {
        Self {
            factor: 1.,
            given: 1.,
            native: 1.,
        }
    }
}

#[derive(Default)]
pub(super) struct ViewStretch(Cell<Stretch>);

/// The scale and the aspect of the kernel camera.
fn native_frame(scale: f64, factor: f64, extent: [u32; 2]) -> [f64; 2] {
    let [width, height] = extent.map(f64::from);
    if factor == 1. {
        return [scale, width / height];
    }
    let unit = scale / width.min(height);
    let [across, up] = [unit * width, unit * height / factor];
    [across.min(up), across / up]
}

impl ViewStretch {
    /// Give `camera` the scale and the aspect of `input`.
    pub(super) fn apply(
        &self,
        camera: &Handle<Graphic3dCamera>,
        input: ViewportCamera,
        extent: [u32; 2],
    ) {
        // The scale of a perspective camera is its distance, and it has the same scale everywhere.
        if input.perspective {
            camera.set_aspect(f64::from(extent[0]) / f64::from(extent[1]));
            return self.0.set(Stretch::default());
        }
        let [native, aspect] = native_frame(input.scale, input.stretch, extent);
        camera.set_scale(native);
        camera.set_aspect(aspect);
        self.0.set(Stretch {
            factor: input.stretch,
            given: input.scale,
            native,
        });
    }

    pub(super) fn factor(&self) -> f64 {
        self.0.get().factor
    }

    /// The scale for the window. It is exactly the given one until the kernel changes the camera.
    pub(super) fn scale_of(&self, native: f64) -> f64 {
        let known = self.0.get();
        if native == known.native {
            known.given
        } else if known.factor == 1. {
            native
        } else {
            native * known.given / known.native
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stretch_changes_only_the_vertical_extent() {
        assert_eq!(native_frame(20., 1., [400, 200]), [20., 2.]);
        // 40 across and 20 up become 40 across and 4 up.
        assert_eq!(native_frame(20., 5., [400, 200]), [4., 10.]);
        // 40 across and 20 up become 40 across and 80 up: the smaller side is the horizontal one.
        assert_eq!(native_frame(20., 0.25, [400, 200]), [40., 0.5]);
    }

    #[test]
    fn the_scale_comes_back_exactly_and_follows_a_zoom_of_the_kernel() {
        let stretch = ViewStretch(Cell::new(Stretch {
            factor: 3.,
            given: 0.1,
            native: 0.1 / 3.,
        }));
        assert_eq!(stretch.scale_of(0.1 / 3.), 0.1);
        assert!((stretch.scale_of(0.2 / 3.) - 0.2).abs() < 1e-15);
        assert_eq!(ViewStretch::default().scale_of(7.), 7.);
    }
}
