// SPDX-License-Identifier: GPL-2.0-only
//! The sketch of a cutting line: its points on the sheet, and one more line at one of its ends
//! (#4434).

use super::{
    DrawingCommandSlice,
    wire::{find_view, wire_err},
};
use crate::model::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingSectionPropertiesEdit, DrawingSectionSpec,
};
use oblikovati_foundation::DomainError;

type Point = [f64; 2];

impl DrawingCommandSlice {
    /// The parent view, the name of the sketch, and the points on the sheet of the cutting line of
    /// a section on the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::section_line_sketch(&DrawingDocument::new(), "A").is_err());
    /// ```
    pub fn section_line_sketch(
        doc: &DrawingDocument,
        section: &str,
    ) -> Result<(String, String, Vec<Point>), DomainError> {
        let (parent, line) = line_of(doc, section)?;
        let center = [parent.center_x_mm, parent.center_y_mm];
        let points = line.line_points_mm.iter();
        let points = points.map(|at| [0, 1].map(|k| at[k] + center[k]));
        let name = line.sketch_name.clone();
        Ok((parent.name.clone(), name, points.collect()))
    }

    /// Make a cutting line longer with a line that starts or stops at one of its ends. The points
    /// are positions on the sheet, and `reach_mm` is the largest gap to that end.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut drawing = DrawingDocument::new();
    /// let line = [[0.0, 0.0], [5.0, 0.0]];
    /// let refused = DrawingCommandSlice::extend_section_line(&mut drawing, "A", line, 1.0);
    /// assert!(refused.is_err(), "the sheet has no section");
    /// ```
    pub fn extend_section_line(
        doc: &mut DrawingDocument,
        section: &str,
        line: [Point; 2],
        reach_mm: f64,
    ) -> Result<(), DomainError> {
        let (parent, own) = line_of(doc, section)?;
        let center = [parent.center_x_mm, parent.center_y_mm];
        let line = line.map(|at| [0, 1].map(|k| at[k] - center[k]));
        let points = extended(&own.line_points_mm, line, reach_mm)?;
        let edit = DrawingSectionPropertiesEdit {
            line_points_mm: Some(points),
            ..DrawingSectionPropertiesEdit::default()
        };
        let changed = doc.edit_section_properties(doc.active_sheet(), section, edit);
        changed.map_err(|cause| wire_err("section", cause))
    }
}

fn line_of<'a>(
    doc: &'a DrawingDocument,
    section: &str,
) -> Result<(&'a DrawingBaseViewDefinition, &'a DrawingSectionSpec), DomainError> {
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, section)?;
    let refusal = || wire_err("section", format!("a section view, got {section:?}"));
    let line = view.section.as_ref().ok_or_else(refusal)?;
    let parent = find_view(doc, sheet, view.parent_view.as_deref().unwrap_or(""))?;
    Ok((parent, line))
}

/// The points with one more point, at the end that is nearest to an end of `line`.
fn extended(points: &[Point], line: [Point; 2], reach_mm: f64) -> Result<Vec<Point>, DomainError> {
    let [Some(first), Some(last)] = [points.first(), points.last()] else {
        return Err(wire_err(
            "section",
            "a cutting line with two points, got none",
        ));
    };
    let (index, added) = nearest_extension_join(points.len(), [*first, *last], line, reach_mm)?;
    let mut longer = points.to_vec();
    longer.insert(index, added);
    Ok(longer)
}

fn nearest_extension_join(
    len: usize,
    ends: [Point; 2],
    line: [Point; 2],
    reach_mm: f64,
) -> Result<(usize, Point), DomainError> {
    extension_joins(len, ends, line)
        .into_iter()
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .filter(|it| it.0 <= reach_mm)
        .map(|(_, i, p)| (i, p))
        .ok_or_else(|| extension_join_err(ends, line))
}

fn extension_join_err([first, last]: [Point; 2], [a, b]: [Point; 2]) -> DomainError {
    let expected = format!("a line from an end of the cutting line, {first:?} or {last:?}");
    wire_err("section", format!("{expected}, got {a:?} to {b:?}"))
}

fn extension_joins(
    len: usize,
    [first, last]: [Point; 2],
    [a, b]: [Point; 2],
) -> [(f64, usize, Point); 4] {
    let gap = |end: Point, at: Point| (end[0] - at[0]).hypot(end[1] - at[1]);
    [
        (gap(last, a), len, b),
        (gap(last, b), len, a),
        (gap(first, a), 0, b),
        (gap(first, b), 0, a),
    ]
}

#[cfg(test)]
#[path = "section_line_sketch_tests.rs"]
mod tests;
