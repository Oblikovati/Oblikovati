// SPDX-License-Identifier: GPL-2.0-only
//! The place of a view on its sheet, and the views that stay in line with it (#4399).

use super::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingError, DrawingSheetRecipe,
    break_view::view_index,
};
use crate::{
    tolerances::NORM_EPS,
    view_frame::{ViewFrame, dot},
};
use oblikovati_api::types::BASE_VIEW_ISO;

impl DrawingDocument {
    /// Put the centre of a view at a point of the sheet, in millimetres. A view that is in line
    /// with its parent stays in line, and the views that are in line with this view follow it.
    ///
    /// # Example
    /// ```
    /// let mut drawing = oblikovati_drawing::DrawingDocument::new();
    /// assert!(drawing.place_view(0, "Front", [100.0, 80.0]).is_err(), "there is no such view");
    /// ```
    pub fn place_view(
        &mut self,
        sheet: usize,
        name: &str,
        center_mm: [f64; 2],
    ) -> Result<(), DrawingError> {
        if !center_mm.iter().all(|value| value.is_finite()) {
            return Err(DrawingError(format!(
                "view {name:?} location {center_mm:?}: expected finite millimetres"
            )));
        }
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let before = center(&target.views[index]);
        let after = in_line_with_parent(target, index, center_mm)?;
        move_with_followers(target, index, [0, 1].map(|k| after[k] - before[k]))
    }
}

fn center(view: &DrawingBaseViewDefinition) -> [f64; 2] {
    [view.center_x_mm, view.center_y_mm]
}

/// The nearest location that keeps the view in line with its parent.
fn in_line_with_parent(
    sheet: &DrawingSheetRecipe,
    index: usize,
    wanted: [f64; 2],
) -> Result<[f64; 2], DrawingError> {
    let view = &sheet.views[index];
    let parent = view.parent_view.as_deref();
    let Some(parent) = parent.and_then(|name| sheet.views.iter().find(|own| own.name == name))
    else {
        return Ok(wanted);
    };
    let Some(line) = shared_line(parent, view)? else {
        return Ok(wanted);
    };
    let from = center(parent);
    let along = (wanted[0] - from[0]) * line[0] + (wanted[1] - from[1]) * line[1];
    Ok([0, 1].map(|k| from[k] + along * line[k]))
}

/// The direction on the sheet from a parent to a view that shows it from the side. A detail, an
/// isometric view, and a view with a broken alignment are free.
fn shared_line(
    parent: &DrawingBaseViewDefinition,
    view: &DrawingBaseViewDefinition,
) -> Result<Option<[f64; 2]>, DrawingError> {
    if view.alignment_broken {
        return Ok(None);
    }
    side_of_viewer(parent, view)
}

/// The side of the parent, on the sheet, from which a view looks at the model.
pub(crate) fn side_of_viewer(
    parent: &DrawingBaseViewDefinition,
    view: &DrawingBaseViewDefinition,
) -> Result<Option<[f64; 2]>, DrawingError> {
    let is_iso = view.orientation == BASE_VIEW_ISO && view.auxiliary_frame.is_none();
    if view.detail.is_some() || is_iso {
        return Ok(None);
    }
    let [parent, side] = [ViewFrame::of_view(parent), ViewFrame::of_view(view)];
    let [parent, side] = [parent.map_err(DrawingError)?, side.map_err(DrawingError)?];
    let line = [parent.right, parent.up].map(|axis| dot(side.toward_viewer, axis));
    let length = line[0].hypot(line[1]);
    Ok((length > NORM_EPS).then(|| line.map(|value| value / length)))
}

/// A follower moves only across its line: its distance from the moved view is free.
fn move_with_followers(
    sheet: &mut DrawingSheetRecipe,
    first: usize,
    shift: [f64; 2],
) -> Result<(), DrawingError> {
    let mut moves = vec![(first, shift)];
    // Each view moves one time, thus parents that form a circle in a damaged file end here.
    let mut moved = vec![false; sheet.views.len()];
    while let Some((index, shift)) = moves.pop() {
        if std::mem::replace(&mut moved[index], true) {
            continue;
        }
        queue_follower_moves(&sheet.views, index, shift, &mut moves)?;
        sheet.views[index].center_x_mm += shift[0];
        sheet.views[index].center_y_mm += shift[1];
    }
    Ok(())
}

fn queue_follower_moves(
    views: &[DrawingBaseViewDefinition],
    parent_idx: usize,
    shift: [f64; 2],
    moves: &mut Vec<(usize, [f64; 2])>,
) -> Result<(), DrawingError> {
    let parent = &views[parent_idx];
    for (child, view) in views.iter().enumerate() {
        if view.parent_view.as_deref() != Some(parent.name.as_str()) {
            continue;
        }
        if let Some(line) = shared_line(parent, view)? {
            let along = shift[0] * line[0] + shift[1] * line[1];
            moves.push((child, [0, 1].map(|k| shift[k] - along * line[k])));
        }
    }
    Ok(())
}
