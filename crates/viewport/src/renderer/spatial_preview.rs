// SPDX-License-Identifier: GPL-2.0-only
use super::{
    RenderView,
    sketch_marker::SketchPointGlyph,
    sketch_structure::{SketchStructure, grouped_structure, line_aspect, marker_aspect},
    sketch_vertices::world_vertices,
};
use crate::ViewportSpatialPreview;
use martensite_tkservice::{
    aspect::AspectTypeOfLine,
    graphic3d::{
        Graphic3dGroupMembers, Graphic3dStructureMembers, Graphic3dStructureSource,
        Graphic3dTypeOfPrimitiveArray,
    },
};
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_api::types::Rgba;

pub(super) struct SpatialPreviewOverlay {
    source: ViewportSpatialPreview,
    structure: SketchStructure,
}

impl SpatialPreviewOverlay {
    fn replacement(
        viewer: &V3dViewer,
        source: &ViewportSpatialPreview,
        color: &Rgba,
    ) -> Result<Self, String> {
        let (structure, points) = grouped_structure(viewer, true)?;
        if !source.points.is_empty() {
            marker_aspect(&points, SketchPointGlyph::from_center_role(false), color)?;
            let array = world_vertices(Graphic3dTypeOfPrimitiveArray::Points, &source.points)?;
            points.add_primitive_array(&array.cast(), true);
        }
        add_spatial_segments(&structure, &source.segments, color)?;
        Ok(Self {
            source: source.clone(),
            structure,
        })
    }

    pub(super) fn restyled(&self, viewer: &V3dViewer, color: &Rgba) -> Result<Self, String> {
        Self::replacement(viewer, &self.source, color)
    }

    pub(super) fn show(&self) {
        self.structure.0.display();
    }
}

impl RenderView {
    pub(crate) fn has_spatial_preview(&self) -> bool {
        self.spatial_preview.is_some()
    }

    pub(crate) fn set_spatial_preview(
        &mut self,
        preview: Option<&ViewportSpatialPreview>,
    ) -> Result<bool, String> {
        if self.spatial_preview.as_ref().map(|value| &value.source) == preview {
            return Ok(false);
        }
        let color = &self.sketch_palette.preview;
        let replacement = preview
            .map(|src| SpatialPreviewOverlay::replacement(&self.viewer, src, color))
            .transpose()?;
        if let Some(overlay) = &replacement {
            overlay.show();
        }
        self.spatial_preview = replacement;
        Ok(true)
    }
}

fn add_spatial_segments(
    structure: &SketchStructure,
    segments: &[[[f64; 3]; 2]],
    color: &Rgba,
) -> Result<(), String> {
    if segments.is_empty() {
        return Ok(());
    }
    let lines = structure.0.new_group().map_err(|cause| cause.to_string())?;
    line_aspect(&lines, color, AspectTypeOfLine::Solid, 1.)?;
    let array = world_vertices(
        Graphic3dTypeOfPrimitiveArray::Segments,
        segments.as_flattened(),
    )?;
    lines.add_primitive_array(&array.cast(), true);
    Ok(())
}
