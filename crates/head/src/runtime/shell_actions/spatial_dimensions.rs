// SPDX-License-Identifier: GPL-2.0-only
//! The dimensions at the cursor while a 3D sketch is open, and the selected ones (#4430).
//!
//! The dimensions of the visible 2D sketches can be selected also. The number of a dimension is
//! only unique in its sketch, thus their reference has the sketch.

use crate::runtime::{DesktopRuntime, sketch_dimension_menu::is_near};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_workspace::DocumentFiles;

/// How the model selection names a dimension of a 3D sketch.
pub(super) const SPATIAL_DIMENSION: &str = "occurrence:dim:";
/// How the model selection names a dimension of a 2D sketch: `occurrence:sketch-dim:2/7`.
pub(super) const PLANAR_DIMENSION: &str = "occurrence:sketch-dim:";

type Line = [[i32; 2]; 2];

/// The references of the dimensions at one pixel. The text is in front of the geometry; the lines are behind it.
#[derive(Debug, Default, PartialEq)]
pub(super) struct SpatialDimensionHits {
    pub(super) texts: Vec<String>,
    pub(super) lines: Vec<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn spatial_dimensions_at(&self, pixel: [i32; 2]) -> SpatialDimensionHits {
        let open = self.edited_spatial_sketch().map(|sketch| sketch.0);
        let item = |sketch, id| match Some(sketch) == open {
            true => format!("{SPATIAL_DIMENSION}{id}"),
            false => format!("{PLANAR_DIMENSION}{sketch}/{id}"),
        };
        let marks = self.marks_at(pixel).into_iter();
        let texts = marks.filter(|mark| mark.dimension);
        let texts: Vec<_> = texts.map(|it| item(it.sketch, it.constraint)).collect();
        let has_line = |label: &&SketchDimensionLabel| {
            let mut lines = self.lines_of_dimension(label).into_iter();
            lines.any(|line| is_near(line, pixel))
        };
        let labels = self.shown_dimensions().filter(has_line);
        let lines = labels.map(|label| item(label.sketch, label.constraint));
        SpatialDimensionHits {
            lines: lines.filter(|item| !texts.contains(item)).collect(),
            texts,
        }
    }

    fn shown_dimensions(&self) -> impl Iterator<Item = &SketchDimensionLabel> {
        let rows = self.frame.annotations.iter();
        rows.filter_map(|row| match row {
            SketchAnnotation::Dimension(label) => Some(&**label),
            _ => None,
        })
    }

    /// The dimension line and the two extension lines in the view.
    fn lines_of_dimension(&self, label: &SketchDimensionLabel) -> Vec<Line> {
        let Some([from, to]) = label.line else {
            return Vec::new();
        };
        let bend = label.bend.iter().copied();
        let path: Vec<[f64; 3]> = [from].into_iter().chain(bend).chain([to]).collect();
        let parts = path.windows(2).map(|pair| [pair[0], pair[1]]);
        let extensions = label.witnesses.map(|[a, b]| [[a, from], [b, to]]);
        let lines = parts.chain(extensions.into_iter().flatten());
        lines.filter_map(|line| self.line_in_view(line)).collect()
    }

    fn line_in_view(&self, [from, to]: [[f64; 3]; 2]) -> Option<Line> {
        Some([self.view_pixel(from)?, self.view_pixel(to)?])
    }

    /// The selected dimensions while a 3D sketch is open, each with its sketch.
    pub(in crate::runtime) fn selected_spatial_dimensions(&self) -> Vec<(u64, u64)> {
        let Some(sketch) = self.edited_spatial_sketch() else {
            return Vec::new();
        };
        let items = self.selected_model_items().iter();
        items
            .filter_map(|item| dimension_of(item, sketch.0))
            .collect()
    }
}

/// The sketch and the number of a dimension; `open` is the open 3D sketch.
fn dimension_of(item: &str, open: u64) -> Option<(u64, u64)> {
    if let Some(id) = item.strip_prefix(SPATIAL_DIMENSION) {
        return Some((open, id.parse().ok()?));
    }
    let (sketch, id) = item.strip_prefix(PLANAR_DIMENSION)?.split_once('/')?;
    Some((sketch.parse().ok()?, id.parse().ok()?))
}
