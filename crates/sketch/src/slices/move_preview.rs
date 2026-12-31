// SPDX-License-Identifier: GPL-2.0-only
//! The place of moved geometry before the user gives the end point (#4430).

use super::click_preview::no_strokes;
use crate::{
    kernel::SketchKernelService,
    presentation::{SketchClickStrokes, with_above},
    sketch::{Sketch2D, SketchEntityId},
};
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use std::sync::Arc;

impl SketchKernelService {
    /// The strokes `under` with `entities` above them, moved by `by` centimeters. Geometry that
    /// cannot move has no preview; the click tells the reason.
    ///
    /// # Example
    /// `SketchKernelService::preview_move(strokes, plane, &sketch, (&[7], [1.0, 0.0]))`
    pub fn preview_move(
        under: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
        sketch: &Sketch2D,
        (entities, by): (&[u64], [f64; 2]),
    ) -> Arc<dyn SketchOverlaySampler> {
        let entities: Vec<_> = entities.iter().copied().map(SketchEntityId).collect();
        let mut moved = sketch.clone();
        if moved.translate_entities(&entities, by).is_err() {
            return under;
        }
        let above = SketchClickStrokes {
            result: Some((moved, entities)),
            ..no_strokes(plane)
        };
        with_above(under, above)
    }
}
