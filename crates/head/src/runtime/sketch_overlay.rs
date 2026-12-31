// SPDX-License-Identifier: GPL-2.0-only
//! The sketch strokes of the active document, drawn over the solids (#4308).

use super::{
    DesktopRuntime, selected_strokes::SelectedStrokes,
    shell_actions::spatial_pick_cue::SpatialHover,
};
use oblikovati_command_core::{
    SketchOverlayPalette, SketchOverlaySampler, SketchRenderBatch, SketchRenderDecline,
    SketchRenderPrimitive,
};
use oblikovati_viewport::ViewportSketchOverlaySource;
use oblikovati_workspace::DocumentFiles;
use std::{collections::BTreeSet, sync::Arc};

/// Chord distance for the bounds of a view, in model units; the bounds need no fine curves.
const BOUNDS_DEFLECTION: f64 = 0.1;

/// The strokes that the window does not show.
#[derive(Clone, Default)]
struct StrokeFilter {
    /// The sketch and the entity of each stroke.
    left_out: BTreeSet<(u64, u64)>,
    /// The window shows this sketch only.
    only: Option<u64>,
    /// The window does not show the tangent handles of the splines.
    handles_hidden: bool,
}

impl StrokeFilter {
    fn shows(&self, key: Option<(u64, u64)>) -> bool {
        let is_shown = |key: (u64, u64)| {
            !self.left_out.contains(&key) && self.only.is_none_or(|only| only == key.0)
        };
        key.map_or(self.only.is_none(), is_shown)
    }

    fn sample(
        &self,
        sampler: &dyn SketchOverlaySampler,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        match self.handles_hidden {
            true => sampler.sample_without_handles(deflection, palette),
            false => sampler.sample(deflection, palette),
        }
    }
}

/// The strokes to show, and whether the window has them already.
#[derive(Default)]
pub(super) struct SketchOverlayState {
    sampler: Option<Arc<dyn SketchOverlaySampler>>,
    revision: u64,
    dirty: bool,
    /// Object Visibility hides the strokes that the window has.
    hidden: bool,
    filter: StrokeFilter,
    pub(super) selected: SelectedStrokes,
    /// The selected items that show their new format in place of the color of the selection.
    pub(super) formatted: Vec<String>,
    pub(super) hover: SpatialHover,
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

    /// Do not show the strokes of these entities.
    pub(super) fn leave_out(&mut self, entities: BTreeSet<(u64, u64)>) {
        if entities != self.filter.left_out {
            self.filter.left_out = entities;
            self.revision += 1;
            self.dirty = true;
        }
    }

    /// Show the strokes of `sketch` only, or those of all sketches.
    pub(super) fn show_only(&mut self, sketch: Option<u64>) {
        if sketch != self.filter.only {
            self.filter.only = sketch;
            self.revision += 1;
            self.dirty = true;
        }
    }

    /// Show the tangent handles of the splines, or hide them.
    pub(super) fn hide_handles(&mut self, hidden: bool) {
        if hidden != self.filter.handles_hidden {
            self.filter.handles_hidden = hidden;
            self.revision += 1;
            self.dirty = true;
        }
    }

    fn shown_strokes(
        &self,
        sampler: Arc<dyn SketchOverlaySampler>,
    ) -> Box<dyn ViewportSketchOverlaySource> {
        Box::new(RevisionedSketches {
            sampler,
            revision: self.revision,
            filter: self.filter.clone(),
            selected: self.selected.clone(),
            hover: self.hover.strokes().to_vec(),
        })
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

    /// Nearest sampled point of any allowed planar sketch within `aperture` of `line`.
    pub(super) fn nearest_planar_point_on_ray(
        &self,
        line: [[f64; 3]; 2],
        aperture: [f64; 2],
        allowed: &[u64],
    ) -> Option<(u64, u64, [f64; 3])> {
        let palette = SketchOverlayPalette::default();
        let batch = self
            .sampler
            .as_ref()?
            .sample(BOUNDS_DEFLECTION, &palette)
            .ok()?;
        let hits = batch.items.into_iter().filter_map(|it| {
            nearest_item_point(it.entity_key, &it.primitive, line, aperture, allowed)
        });
        hits.min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, sid, eid, pt)| (sid, eid, pt))
    }
}

fn nearest_item_point(
    entity_key: Option<(u64, u64)>,
    primitive: &SketchRenderPrimitive,
    line: [[f64; 3]; 2],
    aperture: [f64; 2],
    allowed: &[u64],
) -> Option<(f64, u64, u64, [f64; 3])> {
    let (sid, eid) = entity_key?;
    if !allowed.contains(&sid) {
        return None;
    }
    primitive
        .model_points()
        .into_iter()
        .filter_map(|pt| Some((ray_point_distance(line, aperture, pt)?, sid, eid, pt)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

fn ray_point_distance(line: [[f64; 3]; 2], aperture: [f64; 2], pt: [f64; 3]) -> Option<f64> {
    let [origin, dir] = line;
    let rel = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
    let t = rel[0] * dir[0] + rel[1] * dir[1] + rel[2] * dir[2];
    if t < 0.0 {
        return None;
    }
    let perp = [
        rel[0] - t * dir[0],
        rel[1] - t * dir[1],
        rel[2] - t * dir[2],
    ];
    let dist = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    let radius = aperture[0] + t * aperture[1];
    (dist <= radius).then_some(dist)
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
    filter: StrokeFilter,
    selected: SelectedStrokes,
    /// The item below the pointer.
    hover: Vec<SketchRenderPrimitive>,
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
        let mut batch = self
            .filter
            .sample(self.sampler.as_ref(), deflection, palette)?;
        batch
            .items
            .retain(|item| self.filter.shows(item.entity_key));
        self.selected.paint(&mut batch.items);
        Ok(batch)
    }

    fn sample_hover(
        &self,
        _deflection: f64,
        _palette: &SketchOverlayPalette,
    ) -> Result<Vec<SketchRenderPrimitive>, String> {
        Ok(self.hover.clone())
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
        filter: StrokeFilter::default(),
        selected: SelectedStrokes::default(),
        hover: Vec::new(),
    }))
}

/// The new strokes for the window; the inner value is empty when the window must clear them.
pub(super) type SketchOverlayUpdate = Option<Box<dyn ViewportSketchOverlaySource>>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Take the strokes that the window does not show yet.
    pub(super) fn take_sketch_overlay(&mut self) -> Option<SketchOverlayUpdate> {
        // The sketch that the user edits stays in the window.
        let hidden = !self.workspace.object_visibility().sketches && !self.frame.in_sketch;
        let repainted = self.refresh_spatial_hover() | self.refresh_selected_strokes();
        let state = &mut self.frame.sketches;
        let changed = std::mem::replace(&mut state.hidden, hidden) != hidden || repainted;
        if !std::mem::take(&mut state.dirty) && !changed {
            return None;
        }
        state.revision += u64::from(changed);
        self.frame.sketch_preview.draw_over_new_sketches();
        let sampler = state.sampler.clone().filter(|_| !hidden);
        Some(sampler.map(|sampler| state.shown_strokes(sampler)))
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
