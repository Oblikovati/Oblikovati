// SPDX-License-Identifier: GPL-2.0-only
//! Changes of a placed baseline dimension set: its origin, its members, and its lines (#4434).

use super::{
    BaselineLayout, DrawingCommandSlice,
    baseline::{NO_LENGTH_MM, STEP_MM},
    panel_commit::apply_display,
    wire::{find_view, wire_err},
    wire_dimensions_fmt::measure_linear_mm,
};
use crate::model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;

const CHANGE: &str = "baseline dimension set";

impl DrawingCommandSlice {
    /// The layout and the origin that a new member of the set of `name` continues; `None` when the
    /// dimension is not in a set.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let drawing = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::baseline_layout(&drawing, "no such dimension").is_none());
    /// ```
    pub fn baseline_layout(
        doc: &DrawingDocument,
        name: &str,
    ) -> Option<(BaselineLayout, [f64; 2])> {
        let members = members_with(doc, name).ok()?;
        let first = members.first()?;
        let layout = BaselineLayout {
            view: first.view_name.clone(),
            vertical: is_vertical(first),
            line_mm: first.line_point_mm(),
            is_set: true,
            joins: members.iter().map(|member| member.name.clone()).collect(),
            ..BaselineLayout::default()
        };
        Some((layout, first.anchor_start_mm))
    }

    /// Measure all members from the far end of the member `name`. That member keeps its length.
    /// Example: the lengths 10, 30, and 60 mm become 10, 20, and 50 mm when the first member is chosen.
    pub fn make_baseline_origin(doc: &mut DrawingDocument, name: &str) -> Result<(), DomainError> {
        let mut members = members_with(doc, name)?;
        let first_line = nearest_line(&members);
        let chosen = members.iter().find(|m| m.name == name).cloned();
        let chosen = chosen.ok_or_else(|| wire_err(CHANGE, format!("a member, got {name:?}")))?;
        let scale = find_view(doc, doc.active_sheet(), &chosen.view_name)?.scale;
        reanchor_baseline_members(&mut members, &chosen, name, scale)?;
        arrange(&mut members, first_line);
        replace(doc, members)
    }

    /// Put the lines of the set in equal steps, with the shortest one nearest to the view.
    /// Example: members of 30, 10, and 20 mm get their lines in the order 10, 20, 30.
    pub fn arrange_baseline_set(doc: &mut DrawingDocument, name: &str) -> Result<(), DomainError> {
        let mut members = members_with(doc, name)?;
        let first_line = nearest_line(&members);
        arrange(&mut members, first_line);
        replace(doc, members)
    }

    /// Take a dimension out of its set. The dimension stays on the sheet.
    /// Example: `DrawingCommandSlice::detach_baseline_member(&mut drawing, &name)?`.
    pub fn detach_baseline_member(
        doc: &mut DrawingDocument,
        name: &str,
    ) -> Result<(), DomainError> {
        let mut members = members_with(doc, name)?;
        members.retain(|member| member.name == name);
        for member in &mut members {
            member.baseline_set_id = None;
        }
        replace(doc, members)
    }

    /// Give fields of the dimension editor to all members of the set of `name`.
    /// Example: the field `("precision", PanelValue::Choice("0.1".into()))` shows one decimal place on all members.
    pub fn show_baseline_set(
        doc: &mut DrawingDocument,
        name: &str,
        fields: &[(&str, PanelValue)],
    ) -> Result<(), DomainError> {
        let mut members = members_with(doc, name)?;
        for member in &mut members {
            for (field, value) in fields {
                apply_display(member, field, value)?;
            }
        }
        replace(doc, members)
    }

    /// Move the text of a dimension to a point of the sheet. The line goes with it, but not when
    /// the dimension has a leader.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut drawing = DrawingDocument::new();
    /// let moved = DrawingCommandSlice::move_dimension(&mut drawing, "no such one", [50.0, 20.0]);
    /// assert!(moved.is_err());
    /// ```
    pub fn move_dimension(
        doc: &mut DrawingDocument,
        name: &str,
        text_mm: [f64; 2],
    ) -> Result<(), DomainError> {
        let own = doc.dimensions_on_sheet(doc.active_sheet());
        let own = own.into_iter().find(|dimension| dimension.name == name);
        let missing = || wire_err("move dimension", format!("a dimension, got {name:?}"));
        let mut moved = own.ok_or_else(missing)?.clone();
        moved.text_position_mm = text_mm;
        replace(doc, vec![moved])
    }

    /// The lines of a dimension, or of all members of its set: from an end to the line of the
    /// dimension, and to the other end.
    /// Example: a horizontal dimension gives one line with four points: an end, two corners, and the other end.
    pub fn dimension_outlines(doc: &DrawingDocument, name: &str) -> Vec<Vec<[f64; 2]>> {
        let shown = members_with(doc, name).unwrap_or_else(|_| {
            let mut own = doc.dimensions_on_sheet(doc.active_sheet());
            own.retain(|dimension| dimension.name == name);
            own.into_iter().cloned().collect()
        });
        if shown.is_empty() {
            return super::ordinate::leaders(doc, name);
        }
        shown.iter().map(outline).collect()
    }
}

/// The members of the set that contains the dimension `name`.
fn members_with(
    doc: &DrawingDocument,
    name: &str,
) -> Result<Vec<DrawingDimensionDefinition>, DomainError> {
    let mut members = doc.dimensions_on_sheet(doc.active_sheet());
    let own = members.iter().find(|dimension| dimension.name == name);
    let set = own.and_then(|dimension| dimension.baseline_set_id.clone());
    let set = set.ok_or_else(|| wire_err(CHANGE, format!("a member of a set, got {name:?}")))?;
    members.retain(|dimension| dimension.baseline_set_id.as_ref() == Some(&set));
    Ok(members.into_iter().cloned().collect())
}

fn is_vertical(member: &DrawingDimensionDefinition) -> bool {
    member.kind == DrawingDimensionKind::LinearVertical
}

/// The coordinate that is the same for all points of the line of a dimension.
fn across(member: &DrawingDimensionDefinition) -> usize {
    usize::from(!is_vertical(member))
}

/// The place of the line that is nearest to the origin, and the direction away from the view.
fn nearest_line(members: &[DrawingDimensionDefinition]) -> (f64, f64) {
    let gap = |member: &DrawingDimensionDefinition| {
        let k = across(member);
        member.line_point_mm()[k] - member.anchor_start_mm[k]
    };
    let near = members
        .iter()
        .min_by(|a, b| gap(a).abs().total_cmp(&gap(b).abs()));
    near.map_or((0.0, 1.0), |member| {
        (member.line_point_mm()[across(member)], gap(member).signum())
    })
}

fn turn_around(member: &mut DrawingDimensionDefinition) {
    std::mem::swap(&mut member.anchor_start_mm, &mut member.anchor_end_mm);
    std::mem::swap(&mut member.start_on, &mut member.end_on);
}

fn arrange(members: &mut [DrawingDimensionDefinition], (line, side): (f64, f64)) {
    members.sort_by(|a, b| a.model_value_mm.total_cmp(&b.model_value_mm));
    for (row, member) in (0_u32..).zip(members) {
        // A text beside its line goes back to it.
        member.set_leader(false);
        let k = across(member);
        let along = 1 - k;
        let ends = member.anchor_start_mm[along] + member.anchor_end_mm[along];
        member.text_position_mm[along] = 0.5 * ends;
        member.text_position_mm[k] = line + side * STEP_MM * f64::from(row);
    }
}

fn reanchor_baseline_members(
    members: &mut [DrawingDimensionDefinition],
    chosen: &DrawingDimensionDefinition,
    name: &str,
    scale: f64,
) -> Result<(), DomainError> {
    for member in members {
        reanchor_member(member, chosen, name, scale)?;
    }
    Ok(())
}

fn reanchor_member(
    member: &mut DrawingDimensionDefinition,
    chosen: &DrawingDimensionDefinition,
    name: &str,
    scale: f64,
) -> Result<(), DomainError> {
    reanchor_member_start(member, chosen, name);
    let (from, to) = (member.anchor_start_mm, member.anchor_end_mm);
    member.model_value_mm = measure_linear_mm(member.kind, from, to, scale);
    if member.model_value_mm <= NO_LENGTH_MM {
        let msg = format!("{:?} away from the new origin", member.name);
        return Err(wire_err(CHANGE, msg));
    }
    Ok(())
}

fn reanchor_member_start(
    member: &mut DrawingDimensionDefinition,
    chosen: &DrawingDimensionDefinition,
    name: &str,
) {
    if member.name == name {
        turn_around(member);
    } else {
        member.anchor_start_mm = chosen.anchor_end_mm;
        member.start_on.clone_from(&chosen.end_on);
    }
}

fn replace(
    doc: &mut DrawingDocument,
    members: Vec<DrawingDimensionDefinition>,
) -> Result<(), DomainError> {
    let done = doc.update_drawing_dimensions(doc.active_sheet(), members);
    done.map_err(|cause| wire_err(CHANGE, cause))
}

fn outline(dimension: &DrawingDimensionDefinition) -> Vec<[f64; 2]> {
    let (a, b) = (dimension.anchor_start_mm, dimension.anchor_end_mm);
    let text = dimension.line_point_mm();
    match dimension.kind {
        DrawingDimensionKind::LinearVertical => vec![a, [text[0], a[1]], [text[0], b[1]], b],
        DrawingDimensionKind::LinearHorizontal => vec![a, [a[0], text[1]], [b[0], text[1]], b],
        _ => vec![a, text, b],
    }
}

#[cfg(test)]
#[path = "baseline_set_tests.rs"]
mod tests;
