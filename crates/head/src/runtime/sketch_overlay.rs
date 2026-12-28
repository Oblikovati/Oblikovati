// SPDX-License-Identifier: GPL-2.0-only
//! The sketch strokes of the active document, drawn over the solids (#4308).

use super::DesktopRuntime;
use oblikovati_command_core::{
    SketchOverlayPalette, SketchOverlaySampler, SketchRenderBatch, SketchRenderDecline,
    SketchRenderPrimitive,
};
use oblikovati_viewport::ViewportSketchOverlaySource;
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// Chord distance for the bounds of a view, in model units; the bounds need no fine curves.
const BOUNDS_DEFLECTION: f64 = 0.1;

/// The strokes to show, and whether the window has them already.
#[derive(Default)]
pub(super) struct SketchOverlayState {
    sampler: Option<Arc<dyn SketchOverlaySampler>>,
    revision: u64,
    dirty: bool,
    /// Object Visibility hides the strokes that the window has.
    hidden: bool,
}

impl SketchOverlayState {
    pub(super) fn show(&mut self, sampler: Option<Arc<dyn SketchOverlaySampler>>) {
        if sampler.is_none() && self.sampler.is_none() {
            return;
        }
        self.sampler = sampler;
        self.revision += 1;
        self.dirty = true;
    }

    /// Model points of all strokes. A sketch that cannot be sampled adds no points.
    pub(super) fn model_points(&self) -> Vec<[f64; 3]> {
        let palette = SketchOverlayPalette::default();
        let sampled = self.sampler.iter();
        let sampled = sampled.filter_map(|item| item.sample(BOUNDS_DEFLECTION, &palette).ok());
        let items = sampled.flat_map(|batch| batch.items);
        items
            .flat_map(|item| item.primitive.model_points())
            .collect()
    }

    /// Distinct sketch IDs whose sampled overlay geometry has a point within `tol_sq` of `at`.
    pub(super) fn sketch_ids_near(&self, at: [f64; 3], tol_sq: f64) -> Vec<u64> {
        let palette = SketchOverlayPalette::default();
        let Some(batch) = self
            .sampler
            .as_ref()
            .and_then(|s| s.sample(BOUNDS_DEFLECTION, &palette).ok())
        else {
            return Vec::new();
        };
        let mut ids = Vec::new();
        for item in batch.items {
            if let Some((sid, _)) = item.entity_key
                && primitive_near(&item.primitive, at, tol_sq)
                && !ids.contains(&sid)
            {
                ids.push(sid);
            }
        }
        ids
    }
}

fn primitive_near(primitive: &SketchRenderPrimitive, at: [f64; 3], tol_sq: f64) -> bool {
    primitive
        .model_points()
        .into_iter()
        .any(|p| (0..3).map(|i| (p[i] - at[i]).powi(2)).sum::<f64>() <= tol_sq)
}

/// One document state in the form that the viewport reads.
struct RevisionedSketches {
    sampler: Arc<dyn SketchOverlaySampler>,
    revision: u64,
}

impl ViewportSketchOverlaySource for RevisionedSketches {
    fn revision(&self) -> u64 {
        self.revision
    }

    fn sample_display(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        self.sampler.sample(deflection, palette)
    }

    fn sample_hover(
        &self,
        _deflection: f64,
        _palette: &SketchOverlayPalette,
    ) -> Result<Vec<SketchRenderPrimitive>, String> {
        Ok(Vec::new())
    }
}

/// The strokes of one picture, which is drawn only one time.
pub(super) fn strokes_of(
    shown: &oblikovati_workspace::WorkspaceDisplaySnapshot,
) -> SketchOverlayUpdate {
    let sampler = shown.sketches.clone()?;
    Some(Box::new(RevisionedSketches {
        sampler,
        revision: 1,
    }))
}

/// The new strokes for the window; the inner value is empty when the window must clear them.
pub(super) type SketchOverlayUpdate = Option<Box<dyn ViewportSketchOverlaySource>>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Take the strokes that the window does not show yet.
    pub(super) fn take_sketch_overlay(&mut self) -> Option<SketchOverlayUpdate> {
        // The sketch that the user edits stays in the window.
        let hidden = !self.workspace.object_visibility().sketches && !self.frame.in_sketch;
        let state = &mut self.frame.sketches;
        let changed = std::mem::replace(&mut state.hidden, hidden) != hidden;
        if !std::mem::take(&mut state.dirty) && !changed {
            return None;
        }
        state.revision += u64::from(changed);
        let revision = state.revision;
        let sampler = state.sampler.clone().filter(|_| !hidden);
        Some(sampler.map(|sampler| {
            Box::new(RevisionedSketches { sampler, revision })
                as Box<dyn ViewportSketchOverlaySource>
        }))
    }

    /// Tell the user about strokes that the window cannot draw.
    pub(super) fn report_sketch_declines(&mut self, declines: &[SketchRenderDecline]) {
        let Some(first) = declines.first() else {
            return;
        };
        let place = match first.entity {
            0 => format!("sketch {}", first.sketch),
            entity => format!("sketch {} entity {entity}", first.sketch),
        };
        let count = declines.len();
        self.status_message = format!("{count} sketch item(s) not drawn: {place}: {}", first.cause);
    }
}
