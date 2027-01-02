// SPDX-License-Identifier: GPL-2.0-only
//! The grid of the edited sketch, over the solids and below the curves of the sketch (#4429).

use super::{
    RenderView,
    sketch_structure::{SketchStructure, layered_structure, line_aspect},
    sketch_vertices,
};
use crate::ViewportGridLines;
use martensite_tkservice::{
    aspect::AspectTypeOfLine,
    graphic3d::{
        Graphic3dGroupMembers, Graphic3dStructureSource, Graphic3dTypeOfPrimitiveArray,
        Graphic3dZLayerId,
    },
};
use martensite_tkv3d::v3d::V3dViewer;

const GRID_WIDTH: f64 = 1.;

#[derive(Default)]
pub(super) struct SketchGridOverlay {
    source: Vec<ViewportGridLines>,
    structures: Vec<SketchStructure>,
}

impl SketchGridOverlay {
    pub(super) fn clear(&mut self) {
        self.structures.clear();
        self.source.clear();
    }
}

impl RenderView {
    /// Replace the grid. Later lines come over earlier ones.
    pub(crate) fn sketch_grid(&mut self, grid: Vec<ViewportGridLines>) -> Result<bool, String> {
        if self.datums.grid.source == grid {
            return Ok(false);
        }
        let structures = self.build_grid(&grid)?;
        for structure in &structures {
            structure.0.display();
        }
        self.datums.grid = SketchGridOverlay {
            source: grid,
            structures,
        };
        Ok(true)
    }

    /// Without a grid the view needs no layer for it.
    fn build_grid(&mut self, grid: &[ViewportGridLines]) -> Result<Vec<SketchStructure>, String> {
        let mut shown = grid
            .iter()
            .filter(|batch| !batch.lines.is_empty())
            .peekable();
        if shown.peek().is_none() {
            return Ok(Vec::new());
        }
        let layer = self.grid_layer()?;
        shown
            .map(|batch| build(&self.viewer, batch, layer))
            .collect()
    }
}

fn build(
    viewer: &V3dViewer,
    batch: &ViewportGridLines,
    layer: Graphic3dZLayerId,
) -> Result<SketchStructure, String> {
    // The grid must not change Fit or Home.
    let (structure, group) = layered_structure(viewer, true, layer)?;
    line_aspect(&group, &batch.color, AspectTypeOfLine::Solid, GRID_WIDTH)?;
    let kind = Graphic3dTypeOfPrimitiveArray::Segments;
    let vertices = sketch_vertices::world_vertices(kind, batch.lines.as_flattened())?;
    group.add_primitive_array(&vertices.cast(), true);
    Ok(structure)
}
