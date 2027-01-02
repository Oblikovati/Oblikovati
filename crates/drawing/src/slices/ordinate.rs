// SPDX-License-Identifier: GPL-2.0-only
//! Ordinate dimensions at the place that the user clicks, and the commands of their menu (#4434).

use super::{
    BaselineLayout, DrawingCommandSlice,
    baseline::NO_LENGTH_MM,
    followed_ordinates::{along, settle_ordinates, shown_ordinates},
    panel_commit::places_of,
    spec_table_annotations::PRECISIONS,
    wire::{find_view, wire_err},
    wire_dimensions::DimensionTarget,
};
use crate::{
    model::{
        DrawingDocument, DrawingEdgeAnchor, DrawingOrdinateAxis, DrawingOrdinateDimension,
        DrawingOrdinateOrigin, DrawingOrdinateSetOptions,
    },
    models::DrawingModels,
};
use oblikovati_foundation::DomainError;

const ORDINATES: &str = "ordinate dimensions";
/// The part of a leader from its knee to the label.
const KNEE_MM: f64 = 5.0;
const HIDE_ORIGIN: &str = "Hide Origin Indicator";

/// A point of the sheet and the edge of the model that it is on.
type OnEdge = ([f64; 2], Option<DrawingEdgeAnchor>);
/// Labels of the menu with their state.
type Checks = Vec<(&'static str, bool)>;

impl DrawingCommandSlice {
    /// Add a label for `origin` and for each point. All labels are in one line, and points with the
    /// same coordinate get one label. The result is the names of the new dimensions.
    /// Example: two points 10 mm and 25 mm to the right of `origin` in a view of 1:1 get the labels 10 and 25.
    pub fn place_ordinates(
        doc: &mut DrawingDocument,
        models: &DrawingModels<'_>,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Result<Vec<String>, DomainError> {
        // The clicks are on the sheet as it is now, and not where the points were before.
        settle_ordinates(doc, doc.active_sheet(), models);
        let joined = joined_member(doc, layout);
        let targets = new_targets(doc, layout, origin, points)?;
        let edges = DimensionTarget::find(doc, models, &layout.view)?;
        let on_edge = |at: [f64; 2]| (at, edges.anchor_at(at));
        let (origin_on, targets) = (on_edge(origin), targets.into_iter().map(on_edge));
        let targets: Vec<_> = targets.collect();
        let origin_name = origin_at(doc, &layout.view, origin_on)?;
        hide_new_origin(doc, layout, &origin_name)?;
        let like = joined.map_or_else(|| first_member(doc, layout, origin_name), Ok)?;
        add_members(doc, (layout, origin), &like, targets)
    }

    /// The labels that [`Self::place_ordinates`] would add: their leader and their text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{BaselineLayout, DrawingCommandSlice, DrawingDocument};
    /// let drawing = DrawingDocument::new();
    /// let layout = BaselineLayout::default();
    /// let labels = DrawingCommandSlice::ordinate_preview(&drawing, &layout, [0.0; 2], &[[9.0, 0.0]]);
    /// assert!(labels.is_empty(), "the sheet has no view");
    /// ```
    pub fn ordinate_preview(
        doc: &DrawingDocument,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Vec<(Vec<[f64; 2]>, String)> {
        let mut copy = doc.clone();
        // The labels do not need the model, thus the preview does not evaluate it.
        let models = DrawingModels::default();
        let added = Self::place_ordinates(&mut copy, &models, layout, origin, points);
        let names = added.unwrap_or_default();
        let (copy, _) = shown_ordinates(&copy, copy.active_sheet(), &models);
        let mut labels = copy.ordinate_dimensions_on_sheet(copy.active_sheet());
        labels.retain(|label| names.contains(&label.name));
        let labels = labels.into_iter().map(|label| {
            let style = copy.resolve_dimension_style(label.style_name.as_deref());
            (leader(label), label.format(&style))
        });
        labels.collect()
    }

    /// The view and the position of the origin indicator near a point of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingModels};
    /// let drawing = DrawingDocument::new();
    /// let models = DrawingModels::default();
    /// let near = DrawingCommandSlice::ordinate_origin_near(&drawing, &models, [50.0, 40.0], 3.0);
    /// assert!(near.is_none(), "the sheet has no ordinates");
    /// ```
    pub fn ordinate_origin_near(
        doc: &DrawingDocument,
        models: &DrawingModels<'_>,
        at: [f64; 2],
        reach_mm: f64,
    ) -> Option<(String, [f64; 2])> {
        let (doc, _) = shown_ordinates(doc, doc.active_sheet(), models);
        let gap = |[x, y]: [f64; 2]| (x - at[0]).hypot(y - at[1]);
        let origins = doc.ordinate_origins_on_sheet(doc.active_sheet());
        let shown = origins
            .into_iter()
            .filter(|origin| origin.indicator_visible);
        let near = shown.min_by(|a, b| gap(a.origin_mm).total_cmp(&gap(b.origin_mm)))?;
        (gap(near.origin_mm) <= reach_mm).then(|| (near.view_name.clone(), near.origin_mm))
    }

    /// The options and the precisions of the menu of an ordinate dimension.
    /// Example: the precision `"0.12"` has a check when the label shows two decimal places.
    pub fn ordinate_menu(doc: &DrawingDocument, name: &str) -> Option<(Checks, Checks)> {
        let own = ordinate(doc, name)?;
        let style = doc.resolve_dimension_style(own.style_name.as_deref());
        let places = own.effective_precision(&style);
        let hidden = origin_of(doc, own).is_some_and(|origin| !origin.indicator_visible);
        let rows = option_rows(own.set_options, hidden);
        let precisions = PRECISIONS.iter().enumerate();
        let precisions = precisions.map(|(index, label)| (*label, index == places));
        Some((rows, precisions.collect()))
    }

    /// The options of a set that is not on the sheet yet, with the rows that the user turned.
    ///
    /// # Example
    /// ```
    /// let rows = ["Reverse Direction".to_owned()];
    /// let options = oblikovati_drawing::DrawingCommandSlice::new_ordinate_options(&rows);
    /// assert!(options.contains(&("Reverse Direction", true)));
    /// ```
    pub fn new_ordinate_options(turned: &[String]) -> Checks {
        let mut rows = option_rows(DrawingOrdinateSetOptions::default(), false);
        for (label, checked) in &mut rows {
            *checked ^= turned.iter().any(|row| row == label);
        }
        rows
    }

    /// Choose a row of [`Self::ordinate_menu`] for a dimension and for all members of its set.
    /// Example: `DrawingCommandSlice::choose_for_ordinates(&mut drawing, &name, "Reverse Direction")?`.
    pub fn choose_for_ordinates(
        doc: &mut DrawingDocument,
        name: &str,
        row: &str,
    ) -> Result<(), DomainError> {
        let own = ordinate(doc, name)
            .ok_or_else(|| missing_ordinate_err(name))?
            .clone();
        let sheet = doc.active_sheet();
        if row == HIDE_ORIGIN {
            return toggle_origin_visibility(doc, sheet, &own, name);
        }
        let mut members = members_with(doc, &own);
        for member in &mut members {
            choose(member, row)?;
        }
        doc.update_ordinate_dimensions(sheet, members)
            .map_err(|e| wire_err(ORDINATES, e))
    }

    /// The layout and the origin that a new member of the set of `name` continues.
    /// Example: give the layout and the origin to [`Self::place_ordinates`] to add a point to the set.
    pub fn ordinate_layout(
        doc: &DrawingDocument,
        models: &DrawingModels<'_>,
        name: &str,
    ) -> Option<(BaselineLayout, [f64; 2])> {
        let (doc, _) = shown_ordinates(doc, doc.active_sheet(), models);
        let doc = &*doc;
        let own = ordinate(doc, name).filter(|own| own.ordinate_set_id.is_some())?;
        let members = members_with(doc, own).into_iter();
        let layout = BaselineLayout {
            view: own.view_name.clone(),
            vertical: own.axis == DrawingOrdinateAxis::Vertical,
            line_mm: own.text_position_mm,
            is_set: true,
            joins: members.map(|member| member.name).collect(),
            ..BaselineLayout::default()
        };
        Some((layout, origin_of(doc, own)?.origin_mm))
    }
}

fn missing_ordinate_err(name: &str) -> DomainError {
    wire_err(ORDINATES, format!("an ordinate dimension, got {name:?}"))
}

fn toggle_origin_visibility(
    doc: &mut DrawingDocument,
    sheet: usize,
    own: &DrawingOrdinateDimension,
    name: &str,
) -> Result<(), DomainError> {
    let origin = origin_of(doc, own).ok_or_else(|| missing_ordinate_err(name))?;
    let (origin_name, show) = (origin.name.clone(), !origin.indicator_visible);
    doc.set_ordinate_origin_visibility(sheet, &origin_name, show)
        .map_err(|e| wire_err(ORDINATES, e))
}

/// The menu can hide the origin of a new set. A set that is there keeps its own origin.
fn hide_new_origin(
    doc: &mut DrawingDocument,
    layout: &BaselineLayout,
    origin: &str,
) -> Result<(), DomainError> {
    let is_hidden = layout.turned.iter().any(|row| row == HIDE_ORIGIN);
    if !layout.joins.is_empty() || !is_hidden {
        return Ok(());
    }
    let hidden = doc.set_ordinate_origin_visibility(doc.active_sheet(), origin, false);
    hidden.map_err(|cause| wire_err(ORDINATES, cause))
}

/// Add one dimension like `like` for each point, with its distance from the origin.
fn add_members(
    doc: &mut DrawingDocument,
    (layout, origin): (&BaselineLayout, [f64; 2]),
    like: &DrawingOrdinateDimension,
    targets: Vec<OnEdge>,
) -> Result<Vec<String>, DomainError> {
    let sheet = doc.active_sheet();
    let scale = find_view(doc, sheet, &layout.view)?.scale;
    let along = usize::from(layout.vertical);
    let mut names = Vec::new();
    for target in targets {
        let delta = (target.0[along] - origin[along]) / scale;
        let member = member_at(target, delta, layout, like);
        let added = doc.add_ordinate_dimension(sheet, member);
        names.push(added.map_err(|cause| wire_err(ORDINATES, cause))?);
    }
    Ok(names)
}

/// A dimension like `like` for one point; its text is on the line of `layout`.
fn member_at(
    (target_mm, on): OnEdge,
    delta: f64,
    layout: &BaselineLayout,
    like: &DrawingOrdinateDimension,
) -> DrawingOrdinateDimension {
    let along = usize::from(layout.vertical);
    let mut text_position_mm = layout.line_mm;
    text_position_mm[along] = target_mm[along];
    DrawingOrdinateDimension {
        name: String::new(),
        on,
        target_mm,
        text_position_mm,
        model_value_mm: delta.abs(),
        signed_delta_mm: Some(delta),
        ..like.clone()
    }
}

/// The leaders of an ordinate dimension and of the members of its set.
pub(super) fn leaders(doc: &DrawingDocument, name: &str) -> Vec<Vec<[f64; 2]>> {
    let (doc, _) = shown_ordinates(doc, doc.active_sheet(), &DrawingModels::default());
    let members = ordinate(&doc, name).map(|own| members_with(&doc, own));
    members.unwrap_or_default().iter().map(leader).collect()
}

/// The line from the point to the label. When the label is not beside its point, the line is
/// straight until a knee near the label.
pub(super) fn leader(own: &DrawingOrdinateDimension) -> Vec<[f64; 2]> {
    let (target, text) = (own.target_mm, own.text_position_mm);
    let along = along(own);
    let across = 1 - along;
    let run = text[across] - target[across];
    let is_beside = (text[along] - target[along]).abs() <= NO_LENGTH_MM;
    if is_beside || run.abs() <= NO_LENGTH_MM {
        return vec![target, text];
    }
    let mut knee = target;
    knee[across] = text[across] - run.signum() * KNEE_MM.min(0.5 * run.abs());
    vec![target, knee, text]
}

fn ordinate<'a>(doc: &'a DrawingDocument, name: &str) -> Option<&'a DrawingOrdinateDimension> {
    let ordinates = doc.ordinate_dimensions_on_sheet(doc.active_sheet());
    ordinates.into_iter().find(|ordinate| ordinate.name == name)
}

fn origin_of<'a>(
    doc: &'a DrawingDocument,
    own: &DrawingOrdinateDimension,
) -> Option<&'a DrawingOrdinateOrigin> {
    let origins = doc.ordinate_origins_on_sheet(doc.active_sheet());
    origins
        .into_iter()
        .find(|origin| origin.name == own.origin_name)
}

fn members_with(
    doc: &DrawingDocument,
    own: &DrawingOrdinateDimension,
) -> Vec<DrawingOrdinateDimension> {
    let ordinates = doc.ordinate_dimensions_on_sheet(doc.active_sheet());
    let is_member = |other: &&DrawingOrdinateDimension| match &own.ordinate_set_id {
        Some(_) => other.ordinate_set_id == own.ordinate_set_id,
        None => other.name == own.name,
    };
    ordinates.into_iter().filter(is_member).cloned().collect()
}

fn joined_member(
    doc: &DrawingDocument,
    layout: &BaselineLayout,
) -> Option<DrawingOrdinateDimension> {
    ordinate(doc, layout.joins.first()?).cloned()
}

/// The points that get a label: the origin first, and no point with the coordinate of a different one.
/// Without such a point there is nothing to add, and that is an error.
fn new_targets(
    doc: &DrawingDocument,
    layout: &BaselineLayout,
    origin: [f64; 2],
    points: &[[f64; 2]],
) -> Result<Vec<[f64; 2]>, DomainError> {
    let along = usize::from(layout.vertical);
    let joined = layout.joins.iter().filter_map(|name| ordinate(doc, name));
    let taken: Vec<f64> = joined.map(|own| own.target_mm[along]).collect();
    let targets = unique_targets(taken, origin, points, along);
    if targets.is_empty() {
        let expected = "at least one point with a coordinate that has no label";
        return Err(wire_err(ORDINATES, expected));
    }
    Ok(targets)
}

fn unique_targets(
    mut taken: Vec<f64>,
    origin: [f64; 2],
    points: &[[f64; 2]],
    along: usize,
) -> Vec<[f64; 2]> {
    let first = taken.is_empty().then_some(origin);
    let mut targets = Vec::new();
    for point in first.into_iter().chain(points.iter().copied()) {
        if taken
            .iter()
            .all(|other| (other - point[along]).abs() > NO_LENGTH_MM)
        {
            taken.push(point[along]);
            targets.push(point);
        }
    }
    targets
}

/// The name of the origin of a view at a point; a new one when the view has none there.
fn origin_at(
    doc: &mut DrawingDocument,
    view: &str,
    (at, on): OnEdge,
) -> Result<String, DomainError> {
    let sheet = doc.active_sheet();
    if let Some(name) = find_origin_at(doc, sheet, view, at) {
        return Ok(name);
    }
    let mut origin = DrawingOrdinateOrigin::new("", view, at);
    origin.on = on;
    doc.add_ordinate_origin(sheet, origin)
        .map_err(|cause| wire_err(ORDINATES, cause))
}

fn find_origin_at(doc: &DrawingDocument, sheet: usize, view: &str, at: [f64; 2]) -> Option<String> {
    doc.ordinate_origins_on_sheet(sheet)
        .into_iter()
        .find(|o| {
            o.view_name == view
                && (o.origin_mm[0] - at[0]).hypot(o.origin_mm[1] - at[1]) <= NO_LENGTH_MM
        })
        .map(|o| o.name.clone())
}

fn first_member(
    doc: &DrawingDocument,
    layout: &BaselineLayout,
    origin_name: String,
) -> Result<DrawingOrdinateDimension, DomainError> {
    let axis = if layout.vertical {
        DrawingOrdinateAxis::Vertical
    } else {
        DrawingOrdinateAxis::Horizontal
    };
    let at = layout.line_mm;
    let mut member =
        DrawingOrdinateDimension::new("", layout.view.clone(), origin_name, axis, at, at, 0.0);
    let sheet = doc.active_sheet();
    member.ordinate_set_id = layout.is_set.then(|| doc.next_ordinate_set_id(sheet));
    for row in layout.turned.iter().filter(|row| *row != HIDE_ORIGIN) {
        choose(&mut member, row)?;
    }
    Ok(member)
}

fn option_rows(options: DrawingOrdinateSetOptions, hidden: bool) -> Checks {
    vec![
        ("Continuous Running", options.continuous_running),
        ("Reverse Direction", options.reverse_direction),
        ("Allow Broken Leaders", options.allow_broken_leaders),
        ("Positive Both Directions", options.positive_both_directions),
        (HIDE_ORIGIN, hidden),
    ]
}

fn choose(member: &mut DrawingOrdinateDimension, row: &str) -> Result<(), DomainError> {
    let options = &mut member.set_options;
    let option = match row {
        "Continuous Running" => &mut options.continuous_running,
        "Reverse Direction" => &mut options.reverse_direction,
        "Allow Broken Leaders" => &mut options.allow_broken_leaders,
        "Positive Both Directions" => &mut options.positive_both_directions,
        _ => {
            member.precision = Some(places_of(row)?);
            return Ok(());
        }
    };
    *option = !*option;
    Ok(())
}

#[cfg(test)]
#[path = "ordinate_tests.rs"]
pub(super) mod tests;
