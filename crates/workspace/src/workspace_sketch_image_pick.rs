// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on the sides and the corners of an image in the open sketch, and the frame that the view
//! shows for a picked image (#4430).

use crate::{
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, edited_sketch, tool_of},
    workspace_sketch_image_change::{add_picks, picked_images, split_images},
    workspace_sketch_selection::entity_prefix,
};
use oblikovati_command_core::ToolPick;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchToolKind};
use oblikovati_storage::DocumentFiles;
use std::borrow::Cow;

impl<F: DocumentFiles> Workspace<F> {
    /// The image of the open sketch with a side at most `radius` from `point`, in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_image_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn sketch_image_near(&self, point: [f64; 2], radius: f64) -> Option<u64> {
        let near = self.edited_placed_sketch()?.image_near(point, radius);
        near.map(|image| image.id.0)
    }

    /// The corner of an image of the open sketch at most `radius` from `point`, in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_image_corner_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn sketch_image_corner_near(&self, point: [f64; 2], radius: f64) -> Option<[f64; 2]> {
        self.edited_placed_sketch()?
            .image_corner_near(point, radius)
    }

    /// The open sketch has an entity or an image with this number.
    pub(crate) fn open_sketch_has(&self, id: u64) -> bool {
        let id = SketchEntityId(id);
        let placed = self.edited_placed_sketch();
        placed.is_some_and(|it| it.geometry().entity_kind(id).is_ok() || it.image(id).is_some())
    }

    /// True when the selection has the block or the image `id` of the open sketch.
    pub(crate) fn is_selected_in_sketch(&self, id: u64) -> bool {
        self.open_sketch().is_some_and(|(document, sketch)| {
            let key = format!("{}{id}", entity_prefix(sketch));
            let mut items = self.state.selection.items().iter();
            items.any(|item| item.document == document && item.reference_key == key)
        })
    }

    /// The selected images of the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_open_images().is_empty());
    /// ```
    pub fn selected_open_images(&self) -> Vec<u64> {
        let images = self
            .edited_placed_sketch()
            .map_or(&[][..], |it| it.images());
        let ids = images.iter().map(|image| image.id.0);
        ids.filter(|id| self.is_selected_in_sketch(*id)).collect()
    }

    /// Scale takes an image at one of its sides, and then a corner as its base point.
    pub(crate) fn image_pick(&self, point: [f64; 2], radius: f64) -> Option<ToolPick> {
        let active = self.state.repl.active_tool()?;
        let tool = tool_of(active.command_id())?;
        if tool.kind() != SketchToolKind::Scale {
            return None;
        }
        if tool.takes_positions(&active.commit_values()) {
            let corner = self.sketch_image_corner_near(point, radius);
            return corner.map(ToolPick::Point2D);
        }
        let image = self.sketch_image_near(point, radius)?;
        let [x, y] = point;
        Some(ToolPick::Entity {
            id: format!("{image}@{x} cm,{y} cm"),
            role: "curve".into(),
        })
    }

    /// True when Scale has an image and the factor zero. Curves of the size zero go away, but an image
    /// always has a size, thus the user cannot apply this factor.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.scales_image_to_zero());
    /// ```
    pub fn scales_image_to_zero(&self) -> bool {
        let is_zero = self.with_active_tool(|tool, values, (sketch, sheet)| {
            let placed = self.edited_placed_sketch();
            let images = placed.map(|placed| picked_images(placed, values).0);
            let factor = tool.scale_values(values, sketch, sheet);
            tool.kind() == SketchToolKind::Scale
                && images.is_some_and(|images| !images.is_empty())
                && factor.is_ok_and(|(_, factor)| factor == 0.0)
        });
        is_zero.unwrap_or_default()
    }

    /// The geometry with the frame of each image in `ids`, and the numbers of the geometry that
    /// stands for `ids`.
    pub(crate) fn with_image_frames(&self, ids: &[u64]) -> Option<(Cow<'_, Sketch2D>, Vec<u64>)> {
        let placed = self.edited_placed_sketch()?;
        let all: Vec<_> = ids.iter().copied().map(SketchEntityId).collect();
        let (images, entities) = split_images(placed, &all);
        let mut shown: Vec<u64> = entities.into_iter().map(|id| id.0).collect();
        let (sketch, sides) = self.image_sides(&images)?;
        shown.extend(sides);
        Some((sketch, shown))
    }

    /// The geometry and the values of the active tool with the sides of each picked image in its
    /// place. Thus the preview of the tool also shows the image.
    pub(crate) fn with_picked_images<'a>(
        &'a self,
        sketch: Cow<'a, Sketch2D>,
        values: PanelValues,
    ) -> (Cow<'a, Sketch2D>, PanelValues) {
        let picked = self.edited_placed_sketch();
        let picked = picked.map(|placed| picked_images(placed, &values));
        let Some((images, mut others)) = picked.filter(|(images, _)| !images.is_empty()) else {
            return (sketch, values);
        };
        let Some((framed, sides)) = self.image_sides(&images) else {
            return (sketch, values);
        };
        add_picks(&mut others, sides);
        (framed, others)
    }

    fn image_sides(&self, images: &[SketchEntityId]) -> Option<(Cow<'_, Sketch2D>, Vec<u64>)> {
        if images.is_empty() {
            return Some((Cow::Borrowed(self.edited_geometry()?), Vec::new()));
        }
        let document = self.state.active_document_id()?;
        let edited = edited_sketch(&self.state, document).ok()?;
        let ids: Vec<u64> = images.iter().map(|image| image.0).collect();
        let sketches = self.state.sketches_of(document)?;
        let (framed, mut copies) = sketches.geometry_with_blocks(edited, &ids).ok()?;
        copies.retain(|copy| framed.line(SketchEntityId(*copy)).is_ok());
        Some((Cow::Owned(framed), copies))
    }
}
