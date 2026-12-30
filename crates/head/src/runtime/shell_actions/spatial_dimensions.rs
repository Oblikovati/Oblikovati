// SPDX-License-Identifier: GPL-2.0-only
//! The dimensions of the open 3D sketch at the cursor, and the selected ones (#4430).

use crate::runtime::{DesktopRuntime, sketch_dimension_menu::is_near};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_workspace::DocumentFiles;

/// How the model selection names a dimension of a 3D sketch.
pub(super) const SPATIAL_DIMENSION: &str = "occurrence:dim:";

type Line = [[i32; 2]; 2];

/// The dimensions at one pixel. The text is in front of the geometry; the lines are behind it.
#[derive(Debug, Default, PartialEq)]
pub(super) struct SpatialDimensionHits {
    pub(super) texts: Vec<u64>,
    pub(super) lines: Vec<u64>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn spatial_dimensions_at(&self, pixel: [i32; 2]) -> SpatialDimensionHits {
        let marks = self.marks_at(pixel).into_iter();
        let texts = marks.filter(|mark| mark.dimension);
        let texts: Vec<u64> = texts.map(|mark| mark.constraint).collect();
        let labels = self.open_spatial_dimensions();
        let has_line = |label: &&SketchDimensionLabel| {
            let mut lines = self.lines_of_dimension(label).into_iter();
            lines.any(|line| is_near(line, pixel))
        };
        let lines = labels.filter(has_line).map(|label| label.constraint);
        SpatialDimensionHits {
            lines: lines.filter(|id| !texts.contains(id)).collect(),
            texts,
        }
    }

    fn open_spatial_dimensions(&self) -> impl Iterator<Item = &SketchDimensionLabel> {
        let open = self.edited_spatial_sketch().map(|sketch| sketch.0);
        let rows = self.frame.annotations.iter();
        rows.filter_map(move |row| match row {
            SketchAnnotation::Dimension(label) if Some(label.sketch) == open => Some(&**label),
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

    /// The selected dimensions of the open 3D sketch, each with its sketch.
    pub(in crate::runtime) fn selected_spatial_dimensions(&self) -> Vec<(u64, u64)> {
        let Some(sketch) = self.edited_spatial_sketch() else {
            return Vec::new();
        };
        let items = self.selected_model_items().iter();
        let ids = items.filter_map(|item| item.strip_prefix(SPATIAL_DIMENSION)?.parse().ok());
        ids.map(|id| (sketch.0, id)).collect()
    }
}
