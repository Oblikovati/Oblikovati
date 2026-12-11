// SPDX-License-Identifier: GPL-2.0-only
use super::NativeHeadWindow;
use oblikovati_model::spatial_sketch::SpatialSketchPoint;
use oblikovati_viewport::ViewportSpatialPreview;

impl NativeHeadWindow {
    fn spatial_projection_scope(&self) -> [u64; 3] {
        let [camera, surface] = self.view.projection_generations();
        [self.view_slot, camera, surface]
    }

    fn spatial_scene_source(&self) -> Option<(u64, u64)> {
        self.sketch_scene.as_ref()?.source
    }

    pub(super) fn note_spatial_source_presented(&mut self) {
        self.presented_spatial_source = self
            .spatial_scene_source()
            .map(|source| (source, self.spatial_projection_scope()));
    }

    pub(super) fn displayed_spatial_scope(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<[u64; 3]> {
        let source = (document, generation);
        let projection = self.spatial_projection_scope();
        (self.spatial_scene_source() == Some(source)
            && self.presented_spatial_source == Some((source, projection)))
        .then_some(projection)
    }

    pub(super) fn displayed_spatial_point(
        &self,
        document: u64,
        generation: u64,
        points: &[SpatialSketchPoint],
        pixel: [i32; 2],
    ) -> Result<Option<SpatialSketchPoint>, String> {
        if self.displayed_spatial_scope(document, generation).is_none() {
            return Ok(None);
        }
        self.view
            .spatial_point_hit(points, |point| point.position, pixel)
    }

    pub(super) fn set_displayed_spatial_preview(
        &mut self,
        update: Option<(u64, u64, &ViewportSpatialPreview)>,
    ) -> Result<bool, String> {
        let preview = update
            .filter(|(document, generation, _)| {
                self.displayed_spatial_scope(*document, *generation)
                    .is_some()
            })
            .map(|(_, _, preview)| preview);
        self.view.set_spatial_preview(preview)
    }
}
impl NativeHeadWindow {
    pub(super) fn update_tool_hover(
        &mut self,
        hover: Option<&oblikovati_model::sketch_presentation::ViewportSketchHover>,
    ) -> Result<bool, String> {
        let feedback = hover
            .cloned()
            .map(oblikovati_model::sketch_presentation::ViewportSketchFeedback::Entities);
        self.update_tool_feedback(feedback.as_ref())
    }
    pub(super) fn update_tool_feedback(
        &mut self,
        feedback: Option<&oblikovati_model::sketch_presentation::ViewportSketchFeedback>,
    ) -> Result<bool, String> {
        let next = feedback.cloned();
        let changed = self
            .sketch_overlay
            .set_feedback(&mut self.view, self.glyph_hover.as_ref().or(next.as_ref()))?;
        self.tool_hover = next;
        Ok(changed)
    }
    pub(super) fn update_sketch_scene(
        &mut self,
        update: crate::HeadSketchSceneUpdate,
    ) -> Result<(), String> {
        let changed = self
            .sketch_scene
            .as_ref()
            .is_none_or(|scene| scene.source != update.source || scene.sketches != update.sketches);
        if changed {
            self.view.set_spatial_preview(None)?;
            self.presented_spatial_source = None;
            self.sketch_overlay.set_feedback(&mut self.view, None)?;
            self.glyph_hover = None;
            self.glyph_target = None;
            self.glyph_candidates = None;
            self.tool_hover = None;
        }
        self.sketch_overlay
            .set_display(&mut self.view, &update.sketches)?;
        if changed {
            self.refresh_presentation_bounds()?;
        }
        self.sketch_scene = Some(update);
        self.refresh_title()
    }
    pub(super) fn update_glyph_hover(
        &mut self,
        hover: Option<&oblikovati_gui::GuiConstraintHover>,
        document: Option<u64>,
    ) -> Result<bool, String> {
        let source = self.sketch_scene.as_ref().and_then(|scene| scene.source);
        let hover = hover.filter(|_| source.is_some_and(|value| Some(value.0) == document));
        self.glyph_target = hover
            .filter(|hit| hit.candidates.len() == 1)
            .map(|hit| (hit.sketch, hit.constraint));
        self.glyph_candidates = hover.map(|hit| (hit.sketch, hit.candidates.clone()));
        let next = hover
            .filter(|value| !value.related.is_empty())
            .map(|value| {
                oblikovati_model::sketch_presentation::ViewportSketchFeedback::Entities(
                    oblikovati_model::sketch_presentation::ViewportSketchHover {
                        sketch: value.sketch,
                        entities: value.related.clone(),
                    },
                )
            });
        let changed = self
            .sketch_overlay
            .set_feedback(&mut self.view, next.as_ref().or(self.tool_hover.as_ref()))?;
        self.glyph_hover = next;
        Ok(changed)
    }

    /// Inspect the authoring source and plane failures; example: `window.sketch_scene_status()` for a health panel.
    pub fn sketch_scene_status(&self) -> Option<&crate::HeadSketchSceneUpdate> {
        self.sketch_scene.as_ref()
    }
    /// Inspect current entity failures, including failures after view resampling.
    /// Example: `window.sketch_display_declines()?` to identify unsupported entities.
    pub fn sketch_display_declines(
        &self,
    ) -> Result<Vec<oblikovati_model::sketch_presentation::ViewportSketchDecline>, String> {
        self.sketch_overlay.declines(&self.view)
    }
    pub(super) fn sketch_display_title(&self) -> Result<String, String> {
        let Some(scene) = self
            .sketch_scene
            .as_ref()
            .filter(|scene| scene.source.is_some())
        else {
            return Ok(String::new());
        };
        let declines = self.sketch_display_declines()?;
        let mut title = format!(
            " - {} sketches, {} sketch display failures",
            scene.sketches.len(),
            scene.plane_declines.len() + scene.block_declines.len() + declines.len()
        );
        append_failure_names(&mut title, scene, &declines);
        Ok(title)
    }
}

fn append_failure_names(
    title: &mut String,
    scene: &crate::HeadSketchSceneUpdate,
    declines: &[oblikovati_model::sketch_presentation::ViewportSketchDecline],
) {
    if let Some((sketch, cause)) = scene.plane_declines.first() {
        title.push_str(&format!(" - sketch {}: {cause}", sketch.0));
    }
    if let Some((sketch, cause)) = scene.block_declines.first() {
        title.push_str(&format!(" - sketch {}: {cause}", sketch.0));
    }
    if let Some(decline) = declines.first() {
        title.push_str(&format!(
            " - sketch {}, entity {}: {}",
            decline.sketch.0, decline.entity.0, decline.cause
        ));
    }
}
