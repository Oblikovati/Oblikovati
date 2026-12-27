// SPDX-License-Identifier: GPL-2.0-only
//! Dimensions that all start at one origin, at the place that the user clicks (#4434).

use super::{
    DrawingCommandSlice,
    wire::wire_err,
    wire_dimensions::{DimensionTarget, add_dimension},
    wire_dimensions_fmt::measure_linear_mm,
};
use crate::{
    DrawingModels,
    model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument},
};
use oblikovati_foundation::DomainError;

/// The distance between the lines of two members.
pub(super) const STEP_MM: f64 = 8.0;
/// tol:metric — a length on the sheet that no printer can show.
pub(super) const NO_LENGTH_MM: f64 = 1e-6;

/// How the members of a group of dimensions measure and belong together.
///
/// # Example
/// ```
/// use oblikovati_drawing::BaselineLayout;
/// let below = BaselineLayout { line_mm: [50.0, 20.0], ..BaselineLayout::default() };
/// assert!(!below.vertical, "a line below the view measures the width");
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BaselineLayout {
    pub view: String,
    /// The members measure up and down; if not, they measure from left to right.
    pub vertical: bool,
    /// The line of the first member goes through this point of the sheet.
    pub line_mm: [f64; 2],
    /// The members belong together, thus the user can change them as one.
    pub is_set: bool,
    /// The dimensions that the new members continue; they give the set and the place of the line.
    pub joins: Vec<String>,
    /// The rows of the menu of ordinates that the user turned before the set was on the sheet.
    pub turned: Vec<String>,
}

impl DrawingCommandSlice {
    /// Add a dimension from `origin` to each point that is away from it. The short members are
    /// near the view, thus no line crosses another one. The result is the names of the members.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{BaselineLayout, DrawingCommandSlice, DrawingDocument, DrawingModels};
    /// let mut drawing = DrawingDocument::new();
    /// let layout = BaselineLayout { view: "VIEW1".into(), ..BaselineLayout::default() };
    /// let points = [[10.0, 40.0]];
    /// let models = DrawingModels::default();
    /// let added =
    ///     DrawingCommandSlice::place_baseline(&mut drawing, &models, &layout, [10.0, 0.0], &points);
    /// assert!(added.is_err(), "the sheet has no view");
    /// ```
    pub fn place_baseline(
        doc: &mut DrawingDocument,
        models: &DrawingModels<'_>,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Result<Vec<String>, DomainError> {
        let sheet = doc.active_sheet();
        let (set, line_mm) = continued(doc, layout, origin)?;
        let layout = BaselineLayout {
            line_mm,
            ..layout.clone()
        };
        let mut members = collect_baseline_members(doc, models, &layout, origin, points)?;
        store_baseline_members(doc, models, sheet, &set, &mut members)?;
        Ok(members.into_iter().map(|m| m.name).collect())
    }
}

fn collect_baseline_members(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    layout: &BaselineLayout,
    origin: [f64; 2],
    points: &[[f64; 2]],
) -> Result<Vec<DrawingDimensionDefinition>, DomainError> {
    let target = DimensionTarget::find(doc, models, &layout.view)?;
    let found = members(&target, layout, origin, points);
    if found.is_empty() {
        return Err(wire_err(
            "baseline dimensions",
            "at least one point away from the origin",
        ));
    }
    Ok(found)
}

fn store_baseline_members(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    sheet: usize,
    set: &Option<String>,
    members: &mut [DrawingDimensionDefinition],
) -> Result<(), DomainError> {
    for member in members {
        member.name = doc.next_dimension_name(sheet);
        member.baseline_set_id.clone_from(set);
        add_dimension(doc, models, member.clone())?;
    }
    Ok(())
}

/// The set of new members, and the place of their first line: after the last line that they join.
fn continued(
    doc: &DrawingDocument,
    layout: &BaselineLayout,
    origin: [f64; 2],
) -> Result<(Option<String>, [f64; 2]), DomainError> {
    let sheet = doc.active_sheet();
    let Some(first) = layout.joins.first() else {
        let set = layout.is_set.then(|| doc.next_baseline_set_id(sheet));
        return Ok((set, layout.line_mm));
    };
    let across = usize::from(!layout.vertical);
    let last = farthest_joined(doc, sheet, layout, origin, across)
        .ok_or_else(|| missing_joined_err(first))?;
    let mut line_mm = last.text_position_mm;
    line_mm[across] += STEP_MM * (line_mm[across] - origin[across]).signum();
    Ok((last.baseline_set_id.clone(), line_mm))
}

fn missing_joined_err(first: &str) -> DomainError {
    wire_err(
        "baseline dimensions",
        format!("the dimension {first:?} on the sheet"),
    )
}

fn farthest_joined<'a>(
    doc: &'a DrawingDocument,
    sheet: usize,
    layout: &BaselineLayout,
    origin: [f64; 2],
    across: usize,
) -> Option<&'a DrawingDimensionDefinition> {
    let far = |d: &&DrawingDimensionDefinition| (d.text_position_mm[across] - origin[across]).abs();
    doc.dimensions_on_sheet(sheet)
        .into_iter()
        .filter(|dim| layout.joins.contains(&dim.name))
        .max_by(|a, b| far(a).total_cmp(&far(b)))
}

fn members(
    target: &DimensionTarget<'_>,
    layout: &BaselineLayout,
    origin: [f64; 2],
    points: &[[f64; 2]],
) -> Vec<DrawingDimensionDefinition> {
    let along = usize::from(layout.vertical);
    let length = |point: &[f64; 2]| (point[along] - origin[along]).abs();
    let away = points.iter().copied();
    let mut away: Vec<_> = away.filter(|at| length(at) > NO_LENGTH_MM).collect();
    away.sort_by(|a, b| length(a).total_cmp(&length(b)));
    let places = (0_u32..).zip(away);
    let members = places.map(|(row, end)| {
        let text = text_place(layout, [origin, end], row);
        member(target, layout, [origin, end], text)
    });
    members.collect()
}

/// The middle of the line of a member. Each line is one step farther from the view.
fn text_place(layout: &BaselineLayout, [a, b]: [[f64; 2]; 2], row: u32) -> [f64; 2] {
    let (along, across) = if layout.vertical { (1, 0) } else { (0, 1) };
    let side = (layout.line_mm[across] - a[across]).signum();
    let mut text = [0.0; 2];
    text[along] = 0.5 * (a[along] + b[along]);
    text[across] = layout.line_mm[across] + side * STEP_MM * f64::from(row);
    text
}

fn member(
    target: &DimensionTarget<'_>,
    layout: &BaselineLayout,
    [a, b]: [[f64; 2]; 2],
    text: [f64; 2],
) -> DrawingDimensionDefinition {
    let kind = if layout.vertical {
        DrawingDimensionKind::LinearVertical
    } else {
        DrawingDimensionKind::LinearHorizontal
    };
    let view = target.view;
    let value = measure_linear_mm(kind, a, b, view.scale);
    let mut dim = DrawingDimensionDefinition::new("", view.name.clone(), kind, a, b, text, value);
    target.tie_ends(&mut dim);
    dim
}

#[cfg(test)]
#[path = "baseline_tests.rs"]
pub(super) mod tests;
