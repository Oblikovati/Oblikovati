// SPDX-License-Identifier: GPL-2.0-only
//! Pure transient sketch preview overlay consuming `ViewportSketchPreviewSource` (#4308).

use super::sketch_structure::{self, SketchStructure};
use crate::ViewportSketchPreviewSource;
use martensite_tkservice::graphic3d::Graphic3dStructureSource;
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_api::types::Rgba;

#[derive(Default)]
pub(super) struct SketchPreviewOverlay {
    pub(super) source: Option<Box<dyn ViewportSketchPreviewSource>>,
    pub(super) last_revision: Option<u64>,
    pub(super) last_deflection: f64,
    structures: Vec<SketchStructure>,
    color: Option<Rgba>,
}

impl SketchPreviewOverlay {
    pub(super) fn matches(&self, revision: Option<u64>, deflection: f64, color: &Rgba) -> bool {
        if self.last_revision.is_none() && revision.is_none() {
            return true;
        }
        self.last_revision == revision
            && self.last_deflection == deflection
            && self.color.as_ref() == Some(color)
    }

    pub(super) fn build_from_source(
        viewer: &V3dViewer,
        source: Option<&dyn ViewportSketchPreviewSource>,
        deflection: f64,
        color: &Rgba,
    ) -> Result<Self, String> {
        let structures = sample_preview_structures(viewer, source, deflection, color)?;
        Ok(Self {
            source: None,
            last_revision: source.map(ViewportSketchPreviewSource::revision),
            last_deflection: deflection,
            structures,
            color: Some(color.clone()),
        })
    }

    pub(super) fn show(&self) {
        for structure in &self.structures {
            structure.0.display();
        }
    }

    pub(super) fn clear(&mut self) {
        self.structures.clear();
        self.source = None;
        self.last_revision = None;
    }

    pub(super) fn without_preview<T>(&self, operation: impl FnOnce() -> T) -> T {
        // v0.2.5 ZFitAll includes infinite structures in its graphic depth bounds.
        // Exclude transient presentation for the whole fit, including error returns.
        let _restore = HiddenPreview(&self.structures);
        for structure in &self.structures {
            structure.0.erase();
        }
        operation()
    }
}

struct HiddenPreview<'a>(&'a [SketchStructure]);

fn sample_preview_structures(
    viewer: &V3dViewer,
    source: Option<&dyn ViewportSketchPreviewSource>,
    deflection: f64,
    color: &Rgba,
) -> Result<Vec<SketchStructure>, String> {
    match source {
        Some(item) => item
            .sample_preview(deflection, color)?
            .iter()
            .map(|primitive| sketch_structure::build_primitive(viewer, primitive))
            .collect(),
        None => Ok(Vec::new()),
    }
}
impl Drop for HiddenPreview<'_> {
    fn drop(&mut self) {
        for structure in self.0 {
            structure.0.display();
        }
    }
}

impl super::RenderView {
    pub(crate) fn set_sketch_preview_source(
        &mut self,
        source: Option<Box<dyn ViewportSketchPreviewSource>>,
    ) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        let revision = source.as_ref().map(|item| item.revision());
        let replacement_text = source.as_ref().and_then(|item| item.replaced_text());
        let changed = self.apply_preview_source(source, revision, deflection)?;
        Ok(self.sketches.replace_text(replacement_text) || changed)
    }

    fn apply_preview_source(
        &mut self,
        source: Option<Box<dyn ViewportSketchPreviewSource>>,
        revision: Option<u64>,
        deflection: f64,
    ) -> Result<bool, String> {
        let color = &self.sketch_palette.preview;
        if self.preview.matches(revision, deflection, color) {
            self.preview.source = source;
            return Ok(false);
        }
        let next = SketchPreviewOverlay::build_from_source(
            &self.viewer,
            source.as_deref(),
            deflection,
            color,
        )?;
        self.install_preview(next, source);
        Ok(true)
    }

    fn install_preview(
        &mut self,
        mut next: SketchPreviewOverlay,
        source: Option<Box<dyn ViewportSketchPreviewSource>>,
    ) {
        next.source = source;
        next.show();
        self.preview = next;
    }

    pub(crate) fn refresh_sketch_preview(&mut self) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        let Some(source) = self.preview.source.as_ref() else {
            return Ok(false);
        };
        if self.preview.last_deflection == deflection {
            return Ok(false);
        }
        let mut next = SketchPreviewOverlay::build_from_source(
            &self.viewer,
            Some(source.as_ref()),
            deflection,
            &self.sketch_palette.preview,
        )?;
        next.source = self.preview.source.take();
        next.show();
        self.preview = next;
        Ok(true)
    }
}
