// SPDX-License-Identifier: GPL-2.0-only
//! Pure committed sketch overlay state consuming host-sampled `ViewportSketchOverlaySource` (#4308).

use super::sketch_hover::SketchHoverOverlay;
use super::sketch_structure::{self, SketchStructure};
use crate::ViewportSketchOverlaySource;
use martensite_tkservice::graphic3d::Graphic3dStructureSource;
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderBatch, SketchRenderDecline};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct SketchDisplayOverlay {
    pub(super) source: Option<Box<dyn ViewportSketchOverlaySource>>,
    pub(super) last_revision: Option<u64>,
    pub(super) last_deflection: f64,
    pub(super) palette: SketchOverlayPalette,
    pub(super) declines: Vec<SketchRenderDecline>,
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
        palette: &SketchOverlayPalette,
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
        overlay: SketchRenderBatch,
        revision: Option<u64>,
        deflection: f64,
        palette: &SketchOverlayPalette,
        replaced_text: Option<(u64, u64)>,
    ) -> Self {
        let mut result = Self {
            last_revision: revision,
            last_deflection: deflection,
            palette: palette.clone(),
            declines: overlay.declines,
            structures: Vec::with_capacity(overlay.items.len()),
            replaced_text,
            ..Self::default()
        };
        result.push_items(viewer, overlay.items);
        result
    }

    fn push_items(
        &mut self,
        viewer: &V3dViewer,
        items: Vec<oblikovati_command_core::SketchRenderItem>,
    ) {
        for item in items {
            self.push_item(viewer, item);
        }
    }

    fn push_item(&mut self, viewer: &V3dViewer, item: oblikovati_command_core::SketchRenderItem) {
        match sketch_structure::build_primitive(viewer, &item.primitive) {
            Ok(structure) => {
                if let Some(key) = item.entity_key.filter(|_| item.is_text) {
                    self.text_structures.insert(key, self.structures.len());
                }
                self.structures.push(structure);
            }
            Err(cause) => {
                if let Some((sketch, entity)) = item.entity_key {
                    self.declines.push(SketchRenderDecline {
                        sketch,
                        entity,
                        cause,
                    });
                }
            }
        }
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
        self.rebuild_sketch_overlay(source, revision, deflection)?;
        Ok(true)
    }

    pub(crate) fn refresh_sketch_display(&mut self) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        let Some(source) = self.sketches.source.as_deref() else {
            return Ok(false);
        };
        if self.sketches.last_deflection == deflection {
            return Ok(false);
        }
        let revision = Some(source.revision());
        let (overlay, hover) = self.build_sketch_overlay(Some(source), revision, deflection)?;
        let mut replacement = overlay;
        replacement.source = self.sketches.source.take();
        replacement.show();
        self.sketches = replacement;
        self.replace_sketch_hover(hover);
        Ok(true)
    }

    fn rebuild_sketch_overlay(
        &mut self,
        source: Option<Box<dyn ViewportSketchOverlaySource>>,
        revision: Option<u64>,
        deflection: f64,
    ) -> Result<(), String> {
        let (mut replacement, hover) =
            self.build_sketch_overlay(source.as_deref(), revision, deflection)?;
        replacement.source = source;
        replacement.show();
        self.sketches = replacement;
        self.replace_sketch_hover(hover);
        Ok(())
    }

    fn build_sketch_overlay(
        &self,
        source: Option<&dyn ViewportSketchOverlaySource>,
        revision: Option<u64>,
        deflection: f64,
    ) -> Result<(SketchDisplayOverlay, SketchHoverOverlay), String> {
        let (overlay, hover_primitives) =
            sample_sketch_overlay(source, deflection, &self.sketch_palette)?;
        let hover = SketchHoverOverlay::build(&self.viewer, &hover_primitives)?;
        let display = SketchDisplayOverlay::build_from_overlay(
            &self.viewer,
            overlay,
            revision,
            deflection,
            &self.sketch_palette,
            self.sketches.replaced_text,
        );
        Ok((display, hover))
    }

    pub(crate) fn sketch_declines(&self) -> &[SketchRenderDecline] {
        &self.sketches.declines
    }
}

type SampledOverlay = (
    SketchRenderBatch,
    Vec<oblikovati_command_core::SketchRenderPrimitive>,
);

fn sample_sketch_overlay(
    source: Option<&dyn ViewportSketchOverlaySource>,
    deflection: f64,
    palette: &SketchOverlayPalette,
) -> Result<SampledOverlay, String> {
    let Some(item) = source else {
        return Ok((SketchRenderBatch::default(), Vec::new()));
    };
    // Sample hover before publishing committed structures so an invalid hover leaves
    // existing overlays intact.
    let hover = item.sample_hover(deflection, palette)?;
    let display = item.sample_display(deflection, palette)?;
    Ok((display, hover))
}
