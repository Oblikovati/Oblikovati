// SPDX-License-Identifier: GPL-2.0-only

//! Geometry Text: a text of the open sketch that follows a line or an arc (#4430).

use crate::{types::WorkspaceError, workspace::Workspace, workspace_sketch_commit::sketch_error};
use oblikovati_api::types::SketchTextStyle;
use oblikovati_foundation::{DocumentSketchId, DomainError, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketches, Sketch2D, SketchEntityId, SketchKernelService};
use oblikovati_storage::DocumentFiles;

/// How a text follows its curve. The lengths are in centimeters, and the angle is in radians.
///
/// # Example
/// ```
/// use oblikovati_workspace::PathTextLayout;
/// assert_eq!(PathTextLayout::on(4).stretch_percent, 100.0);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct PathTextLayout {
    /// The line or the arc.
    pub path: u64,
    /// The text goes from the end of the curve to its start.
    pub second_direction: bool,
    /// The text is above a level line, or inside an arc.
    pub second_position: bool,
    pub fits_text: bool,
    pub offset: f64,
    pub stretch_percent: f64,
    /// Only for an arc.
    pub start_angle: f64,
}

impl PathTextLayout {
    /// The layout of a new text on `path`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::PathTextLayout;
    /// assert!(!PathTextLayout::on(4).second_position);
    /// ```
    pub fn on(path: u64) -> Self {
        Self {
            path,
            second_direction: false,
            second_position: false,
            fits_text: false,
            offset: 0.0,
            stretch_percent: 100.0,
            start_angle: 0.0,
        }
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// How the text of the open sketch follows its curve; `None` for a text that has no curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.text_path_layout(4).is_none());
    /// ```
    pub fn text_path_layout(&self, text: u64) -> Option<PathTextLayout> {
        let text = self.edited_geometry()?.text(SketchEntityId(text)).ok()?;
        let stored = text.geometry_path.as_ref()?;
        let [second_direction, second_position] = stored.second_sides();
        Some(PathTextLayout {
            path: stored.path.0,
            second_direction,
            second_position,
            fits_text: stored.fit_to_path,
            offset: stored.offset_cm,
            stretch_percent: stored.stretch_percent,
            start_angle: stored.start_angle_rad,
        })
    }

    /// The text on a curve whose letters are at most `radius` from `point`, in centimeters, and
    /// nearer than each line and each arc.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.path_text_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn path_text_near(&self, point: [f64; 2], radius: f64) -> Option<u64> {
        let sketch = self.edited_geometry()?;
        let (text, distance) = SketchKernelService::path_text_near(sketch, point, radius)?;
        let curve = nearest_path(sketch, point, radius);
        let is_behind = curve.is_some_and(|(_, to_curve)| to_curve < distance);
        (!is_behind).then_some(text.0)
    }

    /// The nearest line or arc of the open sketch at most `radius` from `point`, in centimeters. A
    /// text can follow only these curves. A letter in front of the curve takes the click.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.text_path_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn text_path_near(&self, point: [f64; 2], radius: f64) -> Option<u64> {
        if self.path_text_near(point, radius).is_some() {
            return None;
        }
        nearest_path(self.edited_geometry()?, point, radius).map(|(curve, _)| curve)
    }

    /// Whether `curve` is an arc of the open sketch. Only a text on an arc has a start angle.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.text_path_is_arc(4));
    /// ```
    pub fn text_path_is_arc(&self, curve: u64) -> bool {
        let sketch = self.edited_geometry();
        sketch.is_some_and(|sketch| sketch.arc(SketchEntityId(curve)).is_ok())
    }

    /// Write a text along the curve of `layout` as one undo step: a new text, or the existing
    /// `text`. Returns the identity of the text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, PathTextLayout, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let written = ws.write_path_text(None, Default::default(), &PathTextLayout::on(4));
    /// assert!(written.is_err());
    /// ```
    pub fn write_path_text(
        &mut self,
        text: Option<u64>,
        style: SketchTextStyle,
        layout: &PathTextLayout,
    ) -> Result<u64, WorkspaceError> {
        let open = self.open_sketch();
        let (document, sketch) = open.ok_or_else(|| {
            WorkspaceError::Invalid("geometry text: expected an open sketch, got none".into())
        })?;
        let text = (sketch, text.map(SketchEntityId));
        let edited = self
            .state
            .edit_sketch_owner(document, "Geometry Text", |part| {
                part.edit_sketches_and_parameters(|sketches, parameters, ids, _| {
                    write_in_sketch(sketches, text, (style, layout), (parameters, ids))
                })
            });
        edited.map(|text| text.0)
    }
}

fn write_in_sketch(
    sketches: &mut DocumentSketches,
    text: (DocumentSketchId, Option<SketchEntityId>),
    (style, layout): (SketchTextStyle, &PathTextLayout),
    owners: (&ParameterSheet, &mut RecipeIdAllocator),
) -> Result<SketchEntityId, DomainError> {
    let curve = SketchEntityId(layout.path);
    let written = sketches.write_path_text(text, (style, curve), owners, |stored| {
        stored.choose_sides([layout.second_direction, layout.second_position]);
        stored.fit_to_path = layout.fits_text;
        stored.offset_cm = layout.offset;
        stored.stretch_percent = layout.stretch_percent;
        stored.start_angle_rad = layout.start_angle;
    });
    written.map_err(sketch_error)
}

/// The nearest line or arc, and its distance.
fn nearest_path(sketch: &Sketch2D, point: [f64; 2], radius: f64) -> Option<(u64, f64)> {
    let near = SketchKernelService::pick_all_near(sketch, point, radius).into_iter();
    let mut paths = near.filter(|found| {
        let id = found.entity;
        sketch.line(id).is_ok() || sketch.arc(id).is_ok()
    });
    paths.next().map(|found| (found.entity.0, found.distance))
}
