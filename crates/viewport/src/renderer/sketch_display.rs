// SPDX-License-Identifier: GPL-2.0-only
//! Pure committed sketch overlay state consuming host-sampled `ViewportSketchOverlaySource` (#4308).

use super::sketch_hover::SketchHoverOverlay;
use super::sketch_structure::{self, SketchStructure};
use crate::{
    ViewportSketchOverlay, ViewportSketchOverlaySource, ViewportSketchPalette,
    ViewportSketchRenderDecline,
};
use martensite_tkservice::graphic3d::Graphic3dStructureSource;
use martensite_tkv3d::v3d::V3dViewer;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct SketchDisplayOverlay {
    pub(super) source: Option<Box<dyn ViewportSketchOverlaySource>>,
    pub(super) last_revision: Option<u64>,
    pub(super) last_deflection: f64,
    pub(super) palette: ViewportSketchPalette,
    pub(super) declines: Vec<ViewportSketchRenderDecline>,
    structures: Vec<SketchStructure>,
    text_structures: BTreeMap<(u64, u64), usize>,
    pub(super) replaced_text: Option<(u64, u64)>,
}

impl SketchDisplayOverlay {
    pub(super) fn is_empty(&self) -> bool {
        self.structures.is_empty()
    }

    pub(super) fn matches(
        &self,
        revision: Option<u64>,
        deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> bool {
        if self.last_revision.is_none() && revision.is_none() {
            return true;
        }
        self.last_revision == revision
            && self.last_deflection == deflection
            && self.palette == *palette
    }

    pub(super) fn world_bounds(&self) -> Result<Option<[[f64; 3]; 2]>, String> {
        let hidden = self
            .replaced_text
            .and_then(|id| self.text_structures.get(&id).copied());
        sketch_structure::structures_world_bounds(&self.structures, hidden)
    }

    pub(super) fn build_from_overlay(
        viewer: &V3dViewer,
        overlay: ViewportSketchOverlay,
        revision: Option<u64>,
        deflection: f64,
        palette: &ViewportSketchPalette,
        replaced_text: Option<(u64, u64)>,
    ) -> Self {
        let mut result = Self {
            source: None,
            last_revision: revision,
            last_deflection: deflection,
            palette: palette.clone(),
            declines: overlay.declines,
            structures: Vec::with_capacity(overlay.items.len()),
            text_structures: BTreeMap::new(),
            replaced_text,
        };
        for item in overlay.items {
            match sketch_structure::build_primitive(viewer, &item.primitive) {
                Ok(structure) => {
                    if item.is_text
                        && let Some(key) = item.entity_key
                    {
                        result.text_structures.insert(key, result.structures.len());
                    }
                    result.structures.push(structure);
                }
                Err(cause) => {
                    if let Some((sketch, entity)) = item.entity_key {
                        result.declines.push(ViewportSketchRenderDecline {
                            sketch,
                            entity,
                            cause,
                        });
                    }
                }
            }
        }
        result
    }

    pub(super) fn show(&self) {
        let hidden = self
            .replaced_text
            .and_then(|key| self.text_structures.get(&key).copied());
        for (index, structure) in self.structures.iter().enumerate() {
            if Some(index) != hidden {
                structure.0.display();
            }
        }
    }

    pub(super) fn replace_text(&mut self, target: Option<(u64, u64)>) -> bool {
        if target == self.replaced_text {
            return false;
        }
        if let Some(index) = target.and_then(|key| self.text_structures.get(&key).copied()) {
            self.structures[index].0.erase();
        }
        if let Some(index) = self
            .replaced_text
            .and_then(|key| self.text_structures.get(&key).copied())
        {
            self.structures[index].0.display();
        }
        self.replaced_text = target;
        true
    }

    pub(super) fn clear(&mut self) {
        self.structures.clear();
        self.text_structures.clear();
        self.declines.clear();
        self.source = None;
        self.last_revision = None;
    }
}

impl super::RenderView {
    pub(crate) fn set_sketch_overlay_source(
        &mut self,
        source: Option<Box<dyn ViewportSketchOverlaySource>>,
    ) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        let revision = source.as_ref().map(|item| item.revision());
        if self
            .sketches
            .matches(revision, deflection, &self.sketch_palette)
        {
            self.sketches.source = source;
            return Ok(false);
        }
        let (overlay, hover_primitives) = match source.as_ref() {
            Some(item) => {
                // Sample hover before publishing committed structures so an invalid hover leaves
                // existing overlays intact.
                let hover = item.sample_hover(deflection, &self.sketch_palette)?;
                let display = item.sample_display(deflection, &self.sketch_palette)?;
                (display, hover)
            }
            None => (ViewportSketchOverlay::default(), Vec::new()),
        };
        let hover = SketchHoverOverlay::build(&self.viewer, &hover_primitives)?;
        let mut replacement = SketchDisplayOverlay::build_from_overlay(
            &self.viewer,
            overlay,
            revision,
            deflection,
            &self.sketch_palette,
            self.sketches.replaced_text,
        );
        replacement.source = source;
        replacement.show();
        self.sketches = replacement;
        self.replace_sketch_hover(hover);
        Ok(true)
    }

    pub(crate) fn refresh_sketch_display(&mut self) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        let Some(source) = self.sketches.source.as_ref() else {
            return Ok(false);
        };
        if self.sketches.last_deflection == deflection {
            return Ok(false);
        }
        let revision = Some(source.revision());
        let hover_primitives = source.sample_hover(deflection, &self.sketch_palette)?;
        let overlay = source.sample_display(deflection, &self.sketch_palette)?;
        let hover = SketchHoverOverlay::build(&self.viewer, &hover_primitives)?;
        let mut replacement = SketchDisplayOverlay::build_from_overlay(
            &self.viewer,
            overlay,
            revision,
            deflection,
            &self.sketch_palette,
            self.sketches.replaced_text,
        );
        replacement.source = self.sketches.source.take();
        replacement.show();
        self.sketches = replacement;
        self.replace_sketch_hover(hover);
        Ok(true)
    }

    pub(crate) fn sketch_declines(&self) -> &[ViewportSketchRenderDecline] {
        &self.sketches.declines
    }
}
