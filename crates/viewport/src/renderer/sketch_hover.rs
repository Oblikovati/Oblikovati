// SPDX-License-Identifier: GPL-2.0-only
//! Transient hover overlay rendering pure `SketchRenderPrimitive` batches (#4308).

use super::{
    RenderView,
    sketch_structure::{self, SketchStructure},
};
use martensite_tkservice::graphic3d::Graphic3dStructureSource;
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_command_core::SketchRenderPrimitive;

#[derive(Default)]
pub(super) struct SketchHoverOverlay {
    structures: Vec<SketchStructure>,
}

impl SketchHoverOverlay {
    pub(super) fn build(
        viewer: &V3dViewer,
        primitives: &[SketchRenderPrimitive],
    ) -> Result<Self, String> {
        let structures = primitives
            .iter()
            .map(|primitive| sketch_structure::build_primitive(viewer, primitive))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { structures })
    }
}

impl RenderView {
    pub(super) fn replace_sketch_hover(&mut self, replacement: SketchHoverOverlay) {
        for structure in &replacement.structures {
            structure.0.display();
        }
        self.sketch_hover = replacement;
    }
}
