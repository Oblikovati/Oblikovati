// SPDX-License-Identifier: GPL-2.0-only
//! The curve that a different spline tension gives, beside the curve of the sketch (#4430).

use super::SketchClickStrokes;
use crate::{
    kernel::SketchKernelService,
    sketch::{Sketch2D, SketchEntityId, SketchError},
};
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use std::sync::Arc;

impl SketchKernelService {
    /// The strokes of `spline` with this tension in the color of a preview, and of the spline as it
    /// is in the color of the selection.
    ///
    /// # Errors
    /// Refuses a spline that cannot have the tension.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SketchRenderPlane;
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchKernelService};
    /// let sketch = (&Sketch2D::default(), SketchRenderPlane::XY);
    /// let spline = SketchEntityId(1);
    /// assert!(SketchKernelService::preview_spline_tension(sketch, spline, 50).is_err());
    /// ```
    pub fn preview_spline_tension(
        (sketch, plane): (&Sketch2D, SketchRenderPlane),
        spline: SketchEntityId,
        tension: u8,
    ) -> Result<Arc<dyn SketchOverlaySampler>, SketchError> {
        let mut changed = sketch.clone();
        let is_changed = changed.set_spline_tension(spline, tension)?;
        Ok(Arc::new(SketchClickStrokes {
            result: is_changed.then(|| (changed, vec![spline])),
            used: (sketch.clone(), Vec::new()),
            selected: vec![spline],
            ..SketchClickStrokes::empty(plane)
        }))
    }
}

#[cfg(test)]
#[path = "tension_preview_tests.rs"]
mod tests;
