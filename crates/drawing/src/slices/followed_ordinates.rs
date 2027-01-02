// SPDX-License-Identifier: GPL-2.0-only
//! Ordinate dimensions that follow the model, with labels that do not cover each other (#4434).
//!
//! As for the other dimensions, the document keeps the anchors and the last known values, and each
//! reader asks here.

use super::{
    baseline::NO_LENGTH_MM,
    followed_dimensions::{edges_of, move_end},
    sheet_drawing::{LINE_PITCH, TEXT_HEIGHT_MM, estimated_width_mm},
};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDocument, DrawingEdgeAnchor, DrawingOrdinateAxis,
        DrawingOrdinateDimension, DrawingOrdinateOrigin,
    },
    models::DrawingModels,
    presentation::ModelEdges,
};
use std::{borrow::Cow, collections::BTreeMap};

type Point = [f64; 2];
/// The names of the ordinates that show their last known value, and why.
pub(super) type LostOrdinates = BTreeMap<String, String>;
/// The point of an origin on the view plane, or why it has none.
type Datum = Result<Option<Point>, String>;

/// Millimetres of the model for one unit of the view plane, which is in centimetres.
const MM_PER_CM: f64 = 10.0;

/// The document with the ordinates of a sheet as the sheet shows them now.
pub(super) fn shown_ordinates<'a>(
    doc: &'a DrawingDocument,
    sheet: usize,
    models: &DrawingModels<'_>,
) -> (Cow<'a, DrawingDocument>, LostOrdinates) {
    let has_none = doc.ordinate_dimensions_on_sheet(sheet).is_empty()
        && doc.ordinate_origins_on_sheet(sheet).is_empty();
    if has_none {
        return (Cow::Borrowed(doc), LostOrdinates::new());
    }
    let mut now = doc.clone();
    let mut lost = settle_ordinates(&mut now, sheet, models);
    let spread = spread_labels(&now, sheet);
    write_back(&mut now, sheet, (Vec::new(), spread), &mut lost);
    (Cow::Owned(now), lost)
}

/// Put the origins and the points of the ordinates where the model has them now. A command does
/// this before it compares its clicks with them.
pub(super) fn settle_ordinates(
    doc: &mut DrawingDocument,
    sheet: usize,
    models: &DrawingModels<'_>,
) -> LostOrdinates {
    let (mut origins, mut ordinates) = cloned_sheet_ordinates(doc, sheet);
    let mut lost = LostOrdinates::new();
    let views = doc.sheets().get(sheet).map_or(&[][..], |own| &own.views);
    let mut edges = SheetEdges::new(views, models);
    let data = settle_origins(&mut origins, &mut edges);
    follow_ordinate_list(&mut ordinates, &data, &mut edges, &mut lost);
    drop(edges);
    write_back(doc, sheet, (origins, ordinates), &mut lost);
    lost
}

fn cloned_sheet_ordinates(
    doc: &DrawingDocument,
    sheet: usize,
) -> (Vec<DrawingOrdinateOrigin>, Vec<DrawingOrdinateDimension>) {
    let origins = doc
        .ordinate_origins_on_sheet(sheet)
        .into_iter()
        .cloned()
        .collect();
    let ordinates = doc
        .ordinate_dimensions_on_sheet(sheet)
        .into_iter()
        .cloned()
        .collect();
    (origins, ordinates)
}

fn follow_ordinate_list(
    ordinates: &mut [DrawingOrdinateDimension],
    data: &BTreeMap<String, (DrawingOrdinateOrigin, Datum)>,
    edges: &mut SheetEdges<'_, '_>,
    lost: &mut LostOrdinates,
) {
    for own in ordinates {
        if let Some(Err(cause)) = data.get(&own.origin_name).map(|d| follow(own, d, edges)) {
            lost.insert(own.name.clone(), cause);
        }
    }
}

fn settle_origins(
    origins: &mut [DrawingOrdinateOrigin],
    edges: &mut SheetEdges<'_, '_>,
) -> BTreeMap<String, (DrawingOrdinateOrigin, Datum)> {
    origins
        .iter_mut()
        .map(|origin| {
            let point = edges.follow(&origin.view_name, origin.on.as_ref(), &mut origin.origin_mm);
            (origin.name.clone(), (origin.clone(), point))
        })
        .collect()
}

fn write_back(
    doc: &mut DrawingDocument,
    sheet: usize,
    (origins, ordinates): (Vec<DrawingOrdinateOrigin>, Vec<DrawingOrdinateDimension>),
    lost: &mut LostOrdinates,
) {
    for origin in origins {
        let name = origin.name.clone();
        if let Err(cause) = doc.update_ordinate_origin(sheet, origin) {
            lost.insert(name, cause.to_string());
        }
    }
    for own in ordinates {
        let name = own.name.clone();
        if let Err(cause) = doc.update_ordinate_dimension(sheet, own) {
            lost.insert(name, cause.to_string());
        }
    }
}

/// The model edges of the views of a sheet; each view is projected one time.
struct SheetEdges<'a, 'm> {
    views: &'a [DrawingBaseViewDefinition],
    models: &'a DrawingModels<'m>,
    by_view: BTreeMap<String, Result<ModelEdges<'a>, String>>,
}

impl<'a, 'm> SheetEdges<'a, 'm> {
    fn new(views: &'a [DrawingBaseViewDefinition], models: &'a DrawingModels<'m>) -> Self {
        Self {
            views,
            models,
            by_view: BTreeMap::new(),
        }
    }

    fn of_view(&mut self, view: &str) -> Result<&ModelEdges<'a>, String> {
        let (views, models) = (self.views, self.models);
        let edges = self.by_view.entry(view.to_owned());
        let edges = edges.or_insert_with(|| edges_of(views, view, models));
        edges.as_ref().map_err(Clone::clone)
    }

    /// Move a place of the sheet to its anchor. The result is the point on the view plane.
    fn follow(&mut self, view: &str, on: Option<&DrawingEdgeAnchor>, at: &mut Point) -> Datum {
        if on.is_none() {
            return Ok(None);
        }
        move_end(at, on, self.of_view(view)?)
    }
}

/// The value is a length of the model when both points are on it, else a distance on the sheet.
fn follow(
    own: &mut DrawingOrdinateDimension,
    (origin, datum): &(DrawingOrdinateOrigin, Datum),
    edges: &mut SheetEdges<'_, '_>,
) -> Result<(), String> {
    if own.on.is_none() && origin.on.is_none() {
        return Ok(());
    }
    let start = datum.clone()?;
    let mut target = own.target_mm;
    let end = edges.follow(&own.view_name, own.on.as_ref(), &mut target)?;
    let along = along(own);
    let delta = ordinate_delta(own, origin, (start, end), target[along], edges)?;
    own.text_position_mm[along] += target[along] - own.target_mm[along];
    own.target_mm = target;
    own.model_value_mm = delta.abs();
    own.signed_delta_mm = Some(delta);
    Ok(())
}

fn ordinate_delta(
    own: &DrawingOrdinateDimension,
    origin: &DrawingOrdinateOrigin,
    (start, end): (Option<Point>, Option<Point>),
    target_coord: f64,
    edges: &mut SheetEdges<'_, '_>,
) -> Result<f64, String> {
    let along = along(own);
    match (start, end) {
        (Some(start), Some(end)) => Ok((end[along] - start[along]) * MM_PER_CM),
        _ => {
            let scale = edges.of_view(&own.view_name)?.scale();
            Ok((target_coord - origin.origin_mm[along]) / scale)
        }
    }
}

/// The coordinate that an ordinate measures.
pub(super) fn along(own: &DrawingOrdinateDimension) -> usize {
    usize::from(own.axis == DrawingOrdinateAxis::Vertical)
}

/// The labels that move because they would cover a label of their row. Each group of close labels
/// keeps its middle, thus a label is as near to its point as the others permit.
fn spread_labels(doc: &DrawingDocument, sheet: usize) -> Vec<DrawingOrdinateDimension> {
    let ordinates: Vec<_> = doc
        .ordinate_dimensions_on_sheet(sheet)
        .into_iter()
        .filter(|own| own.set_options.allow_broken_leaders)
        .collect();
    let mut moved = Vec::new();
    for row in rows(ordinates) {
        spread_row(doc, row, &mut moved);
    }
    moved
}

fn spread_row(
    doc: &DrawingDocument,
    row: Vec<&DrawingOrdinateDimension>,
    moved: &mut Vec<DrawingOrdinateDimension>,
) {
    let wanted: Vec<f64> = row.iter().map(|o| o.text_position_mm[along(o)]).collect();
    let sizes: Vec<f64> = row.iter().map(|o| size_along(doc, o)).collect();
    let places = apart(&wanted, &sizes);
    for ((own, wanted), place) in row.into_iter().zip(wanted).zip(places) {
        if (place - wanted).abs() > NO_LENGTH_MM {
            let mut own = own.clone();
            let axis = along(&own);
            own.text_position_mm[axis] = place;
            moved.push(own);
        }
    }
}

/// The labels of one view that are in one line, each row in the order of its places.
fn rows(mut ordinates: Vec<&DrawingOrdinateDimension>) -> Vec<Vec<&DrawingOrdinateDimension>> {
    let across = |own: &DrawingOrdinateDimension| own.text_position_mm[1 - along(own)];
    let place = |own: &DrawingOrdinateDimension| own.text_position_mm[along(own)];
    ordinates.sort_by(|a, b| {
        let line = (&a.view_name, along(a)).cmp(&(&b.view_name, along(b)));
        line.then(across(a).total_cmp(&across(b)))
    });
    let is_one_row = |a: &&DrawingOrdinateDimension, b: &&DrawingOrdinateDimension| {
        (&a.view_name, along(a)) == (&b.view_name, along(b))
            && across(b) - across(a) < 0.5 * TEXT_HEIGHT_MM
    };
    let rows = ordinates.chunk_by(is_one_row).map(<[_]>::to_vec);
    let mut rows: Vec<Vec<_>> = rows.collect();
    for row in &mut rows {
        row.sort_by(|a, b| place(a).total_cmp(&place(b)));
    }
    rows
}

/// The length of the row that a label needs. The text is horizontal.
fn size_along(doc: &DrawingDocument, own: &DrawingOrdinateDimension) -> f64 {
    if own.axis == DrawingOrdinateAxis::Vertical {
        return LINE_PITCH * TEXT_HEIGHT_MM;
    }
    let style = doc.resolve_dimension_style(own.style_name.as_deref());
    estimated_width_mm(&own.format(&style), TEXT_HEIGHT_MM) + 0.5 * TEXT_HEIGHT_MM
}

/// The places nearest to the `wanted` ones, in the same order, with at least `sizes[k]` between
/// the label `k` and the next one: a regression with a fixed order, by joining of groups.
fn apart(wanted: &[f64], sizes: &[f64]) -> Vec<f64> {
    let mut before = 0.0;
    let mut groups: Vec<(f64, usize)> = Vec::new();
    let mut offsets = Vec::with_capacity(wanted.len());
    for (place, size) in wanted.iter().zip(sizes) {
        offsets.push(before);
        push_monotonic_group(&mut groups, place - before);
        before += size;
    }
    groups
        .into_iter()
        .flat_map(|(level, count)| std::iter::repeat_n(level, count))
        .zip(offsets)
        .map(|(level, offset)| level + offset)
        .collect()
}

fn push_monotonic_group(groups: &mut Vec<(f64, usize)>, value: f64) {
    let mut group = (value, 1);
    while let Some((level, count)) = groups.pop_if(|last| last.0 > group.0) {
        let total = level * count as f64 + group.0 * group.1 as f64;
        group = (total / (count + group.1) as f64, count + group.1);
    }
    groups.push(group);
}

#[cfg(test)]
#[path = "followed_ordinates_tests.rs"]
mod tests;
