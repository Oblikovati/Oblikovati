// SPDX-License-Identifier: GPL-2.0-only
//! Ordinate dimensions at the place that the user clicks, and the commands of their menu (#4434).

use super::{
    BaselineLayout, DrawingCommandSlice,
    baseline::NO_LENGTH_MM,
    panel_commit::places_of,
    spec_table_annotations::PRECISIONS,
    wire::{find_view, wire_err},
};
use crate::model::{
    DrawingDocument, DrawingOrdinateAxis, DrawingOrdinateDimension, DrawingOrdinateOrigin,
};
use oblikovati_foundation::DomainError;

const ORDINATES: &str = "ordinate dimensions";
const HIDE_ORIGIN: &str = "Hide Origin Indicator";

/// Labels of the menu with their state.
type Checks = Vec<(&'static str, bool)>;

impl DrawingCommandSlice {
    /// Add a label for `origin` and for each point. All labels are in one line, and points with the
    /// same coordinate get one label. The result is the names of the new dimensions.
    pub fn place_ordinates(
        doc: &mut DrawingDocument,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Result<Vec<String>, DomainError> {
        let scale = find_view(doc, doc.active_sheet(), &layout.view)?.scale;
        let joined = joined_member(doc, layout);
        let along = usize::from(layout.vertical);
        let targets = new_targets(doc, layout, origin, points);
        if targets.is_empty() {
            let expected = "at least one point with a coordinate that has no label";
            return Err(wire_err(ORDINATES, expected));
        }
        let origin_name = origin_at(doc, &layout.view, origin)?;
        let mut first = joined.unwrap_or_else(|| first_member(doc, layout, origin_name));
        let mut names = Vec::new();
        for target in targets {
            let delta = (target[along] - origin[along]) / scale;
            first.target_mm = target;
            first.text_position_mm = layout.line_mm;
            first.text_position_mm[along] = target[along];
            first.model_value_mm = delta.abs();
            first.signed_delta_mm = Some(delta);
            first.name.clear();
            let added = doc.add_ordinate_dimension(doc.active_sheet(), first.clone());
            names.push(added.map_err(|cause| wire_err(ORDINATES, cause))?);
        }
        Ok(names)
    }

    /// The view and the position of the origin indicator near a point of the active sheet.
    pub fn ordinate_origin_near(
        doc: &DrawingDocument,
        at: [f64; 2],
        reach_mm: f64,
    ) -> Option<(String, [f64; 2])> {
        let gap = |[x, y]: [f64; 2]| (x - at[0]).hypot(y - at[1]);
        let origins = doc.ordinate_origins_on_sheet(doc.active_sheet());
        let shown = origins
            .into_iter()
            .filter(|origin| origin.indicator_visible);
        let near = shown.min_by(|a, b| gap(a.origin_mm).total_cmp(&gap(b.origin_mm)))?;
        (gap(near.origin_mm) <= reach_mm).then(|| (near.view_name.clone(), near.origin_mm))
    }

    /// The options and the precisions of the menu of an ordinate dimension.
    pub fn ordinate_menu(doc: &DrawingDocument, name: &str) -> Option<(Checks, Checks)> {
        let own = ordinate(doc, name)?;
        let style = doc.resolve_dimension_style(own.style_name.as_deref());
        let places = own.effective_precision(&style);
        let hidden = origin_of(doc, own).is_some_and(|origin| !origin.indicator_visible);
        let options = own.set_options;
        let rows = vec![
            ("Continuous Running", options.continuous_running),
            ("Reverse Direction", options.reverse_direction),
            ("Positive Both Directions", options.positive_both_directions),
            (HIDE_ORIGIN, hidden),
        ];
        let precisions = PRECISIONS.iter().enumerate();
        let precisions = precisions.map(|(index, label)| (*label, index == places));
        Some((rows, precisions.collect()))
    }

    /// Choose a row of [`Self::ordinate_menu`] for a dimension and for all members of its set.
    pub fn choose_for_ordinates(
        doc: &mut DrawingDocument,
        name: &str,
        row: &str,
    ) -> Result<(), DomainError> {
        let missing = || wire_err(ORDINATES, format!("an ordinate dimension, got {name:?}"));
        let own = ordinate(doc, name).ok_or_else(missing)?.clone();
        let sheet = doc.active_sheet();
        if row == HIDE_ORIGIN {
            let origin = origin_of(doc, &own).ok_or_else(missing)?;
            let (origin, show) = (origin.name.clone(), !origin.indicator_visible);
            let changed = doc.set_ordinate_origin_visibility(sheet, &origin, show);
            return changed.map_err(|cause| wire_err(ORDINATES, cause));
        }
        let mut members = members_with(doc, &own);
        for member in &mut members {
            choose(member, row)?;
        }
        let changed = doc.update_ordinate_dimensions(sheet, members);
        changed.map_err(|cause| wire_err(ORDINATES, cause))
    }

    /// The layout and the origin that a new member of the set of `name` continues.
    pub fn ordinate_layout(
        doc: &DrawingDocument,
        name: &str,
    ) -> Option<(BaselineLayout, [f64; 2])> {
        let own = ordinate(doc, name).filter(|own| own.ordinate_set_id.is_some())?;
        let members = members_with(doc, own).into_iter();
        let layout = BaselineLayout {
            view: own.view_name.clone(),
            vertical: own.axis == DrawingOrdinateAxis::Vertical,
            line_mm: own.text_position_mm,
            is_set: true,
            joins: members.map(|member| member.name).collect(),
        };
        Some((layout, origin_of(doc, own)?.origin_mm))
    }
}

/// The leaders of an ordinate dimension and of the members of its set.
pub(super) fn leaders(doc: &DrawingDocument, name: &str) -> Vec<Vec<[f64; 2]>> {
    let members = ordinate(doc, name).map(|own| members_with(doc, own));
    let members = members.unwrap_or_default().into_iter();
    members
        .map(|member| vec![member.target_mm, member.text_position_mm])
        .collect()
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
fn new_targets(
    doc: &DrawingDocument,
    layout: &BaselineLayout,
    origin: [f64; 2],
    points: &[[f64; 2]],
) -> Vec<[f64; 2]> {
    let along = usize::from(layout.vertical);
    let joined = layout.joins.iter().filter_map(|name| ordinate(doc, name));
    let mut taken: Vec<f64> = joined.map(|own| own.target_mm[along]).collect();
    let origin = taken.is_empty().then_some(origin);
    let mut targets = Vec::new();
    for point in origin.into_iter().chain(points.iter().copied()) {
        let is_new = |other: &f64| (other - point[along]).abs() > NO_LENGTH_MM;
        if taken.iter().all(is_new) {
            taken.push(point[along]);
            targets.push(point);
        }
    }
    targets
}

/// The name of the origin of a view at a point; a new one when the view has none there.
fn origin_at(doc: &mut DrawingDocument, view: &str, at: [f64; 2]) -> Result<String, DomainError> {
    let sheet = doc.active_sheet();
    let is_here = |origin: &&DrawingOrdinateOrigin| {
        let gap = (origin.origin_mm[0] - at[0]).hypot(origin.origin_mm[1] - at[1]);
        origin.view_name == view && gap <= NO_LENGTH_MM
    };
    if let Some(found) = doc
        .ordinate_origins_on_sheet(sheet)
        .into_iter()
        .find(is_here)
    {
        return Ok(found.name.clone());
    }
    let added = doc.add_ordinate_origin(sheet, DrawingOrdinateOrigin::new("", view, at));
    added.map_err(|cause| wire_err(ORDINATES, cause))
}

fn first_member(
    doc: &DrawingDocument,
    layout: &BaselineLayout,
    origin_name: String,
) -> DrawingOrdinateDimension {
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
    member
}

fn choose(member: &mut DrawingOrdinateDimension, row: &str) -> Result<(), DomainError> {
    let options = &mut member.set_options;
    let option = match row {
        "Continuous Running" => &mut options.continuous_running,
        "Reverse Direction" => &mut options.reverse_direction,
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
mod tests;
