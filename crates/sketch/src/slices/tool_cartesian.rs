// SPDX-License-Identifier: GPL-2.0-only
//! Dimension Input in Cartesian Coordinates (#4430): the user types the horizontal and the vertical
//! distance to the next point, and not its length and its angle.

use super::{
    SketchToolKind as Kind,
    tool_recipe::{SketchToolRecipe, TANGENT_ARC, ToolPoint},
    tool_sizes::dimension,
    tool_steps::aimed_share,
    transform_policy::takes_base_policy,
    transform_stage::{is_on, switch},
};
use crate::sketch::{PlacedShape, SketchEntityId, SketchPlacementBinding, SketchPlacementRecipe};
use oblikovati_api::{types::DIM_CONSTRAINT_DISTANCE, wire::AddDimensionArgs};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// The switch of the tool that follows the choice in the HUD Settings.
const MODE: &str = "cartesian";
/// The fields of the two distances, and the fields that they replace.
pub(super) const DISTANCES: [&str; 2] = ["dx", "dy"];
const POLAR: [&str; 2] = ["primary", "angle"];
const ORIENTATIONS: [&str; 2] = ["horizontal", "vertical"];
/// Separates a picked line end from the two distances that the user typed for it. A distance that
/// is not typed is empty.
const TYPED_DISTANCES: char = '|';

type TypedPair<'a> = [Option<&'a str>; 2];

pub(super) fn is_cartesian(recipe: &SketchToolRecipe) -> bool {
    is_on(recipe, MODE)
}

/// An arc about its center has a radius and a start angle, thus it has no distances.
fn has_distances(kind: Kind) -> bool {
    let is_about_center = matches!(kind, Kind::CenterPointArc | Kind::SlotCenterPointArc);
    kind == Kind::Line || (aimed_share(kind).is_some() && !is_about_center)
}

/// Give the tool its mode; false for each other field. A typed size of the other mode goes away.
pub(super) fn takes_mode(recipe: &mut SketchToolRecipe, field: &str, value: &PanelValue) -> bool {
    let (MODE, PanelValue::Toggle(on)) = (field, value) else {
        return false;
    };
    let on = *on && has_distances(recipe.kind);
    if on != is_cartesian(recipe) {
        let hidden = if on { POLAR } else { DISTANCES };
        clear(recipe, hidden);
        switch(recipe, MODE, on);
    }
    true
}

/// Keep a setting of the tool that is no field of its panel; false for each field.
pub(super) fn takes_setting(
    recipe: &mut SketchToolRecipe,
    field: &str,
    value: &PanelValue,
) -> bool {
    takes_base_policy(recipe, field, value) || takes_mode(recipe, field, value)
}

fn clear(recipe: &mut SketchToolRecipe, fields: [&str; 2]) {
    for id in fields {
        recipe.fields.insert(id.into(), String::new());
    }
}

/// True when the mode of the tool shows this field.
pub(super) fn is_in_mode(is_cartesian: bool, field: &str) -> bool {
    let hidden = if is_cartesian { POLAR } else { DISTANCES };
    !hidden.contains(&field)
}

/// The two distances for a length and an angle at the pointer. Other sizes stay.
pub(super) fn sizes_in_mode(
    recipe: &SketchToolRecipe,
    sizes: Vec<(&'static str, f64)>,
) -> Vec<(&'static str, f64)> {
    match sizes[..] {
        [("primary", length), ("angle", angle)] if is_cartesian(recipe) => {
            let along = [angle.cos(), angle.sin()].map(|part| (length * part).abs());
            DISTANCES.into_iter().zip(along).collect()
        }
        _ => sizes,
    }
}

/// Put the typed distances into the pick of a line end. They belong to this line only.
pub(super) fn mark_distances(recipe: &mut SketchToolRecipe, point: String) -> String {
    let typed = DISTANCES.map(|id| recipe.text(id).to_owned());
    if typed.iter().all(String::is_empty) {
        return point;
    }
    clear(recipe, DISTANCES);
    let [dx, dy] = typed;
    format!("{point}{TYPED_DISTANCES}{dx}{TYPED_DISTANCES}{dy}")
}

/// The pick of a line end, and its typed distances; `None` when it has none.
pub(super) fn marked_distances(raw: &str) -> Option<(&str, TypedPair<'_>)> {
    let (pick, typed) = raw.split_once(TYPED_DISTANCES)?;
    let (dx, dy) = typed.split_once(TYPED_DISTANCES)?;
    Some((
        pick,
        [dx, dy].map(|text| (!text.is_empty()).then_some(text)),
    ))
}

/// The end of a line with the marked distances.
pub(super) fn end_at_marks(
    recipe: &SketchToolRecipe,
    [start, picked]: [[f64; 2]; 2],
    typed: TypedPair<'_>,
    sheet: &ParameterSheet,
) -> Result<ToolPoint, DomainError> {
    let [dx, dy] = typed.map(|raw| raw.map(|raw| recipe.length(raw, sheet)).transpose());
    Ok(ToolPoint::exact(end_at([start, picked], [dx?, dy?])))
}

/// The typed distances replace what the pointer gives for the point after the first one, or for
/// the end of the last line.
pub(super) fn aim_by_distances(
    recipe: &SketchToolRecipe,
    points: &mut [ToolPoint],
    sheet: &ParameterSheet,
) -> Result<(), DomainError> {
    let [dx, dy] = DISTANCES.map(|id| recipe.optional(id, sheet));
    let typed = [dx?, dy?];
    let Some([start, end]) = aimed_ends(recipe.kind, points) else {
        return Ok(());
    };
    if typed != [None, None] {
        let share = aimed_share(recipe.kind).unwrap_or(1.0);
        let typed = typed.map(|size| size.map(|full| full * share));
        *end = ToolPoint::exact(end_at([start.at, end.at], typed));
    }
    Ok(())
}

fn aimed_ends(kind: Kind, points: &mut [ToolPoint]) -> Option<&mut [ToolPoint; 2]> {
    if kind == Kind::Line {
        return points.last_chunk_mut();
    }
    points.first_chunk_mut()
}

/// A distance has no sign: the pointer gives its side, as for the width of a rectangle.
fn end_at([start, picked]: [[f64; 2]; 2], typed: [Option<f64>; 2]) -> [f64; 2] {
    [0, 1].map(|axis| {
        let side = picked[axis] - start[axis];
        typed[axis].map_or(picked[axis], |size| start[axis] + size.copysign(side))
    })
}

/// The dimensions for the typed distances.
pub(super) fn distance_sizes(
    recipe: &SketchToolRecipe,
    shape: &SketchPlacementRecipe,
    placed: &PlacedShape,
) -> Vec<AddDimensionArgs> {
    let own = DISTANCES.map(|id| Some(recipe.text(id)).filter(|text| !text.is_empty()));
    if recipe.kind == Kind::Line {
        return line_distances(recipe, placed, own);
    }
    let pair = aimed_pair(recipe.kind, shape, placed);
    pair.map_or_else(Vec::new, |pair| dimensions(pair, own))
}

/// Each line has the distances of its own end; the fields are for the last one.
fn line_distances(
    recipe: &SketchToolRecipe,
    placed: &PlacedShape,
    own: TypedPair<'_>,
) -> Vec<AddDimensionArgs> {
    let arcs = recipe.points.iter();
    let arcs = arcs.filter(|end| end.starts_with(TANGENT_ARC)).count();
    let corners = placed.points.len() - arcs;
    let last = recipe.points.len() - 1;
    let ends = recipe.points.iter().enumerate().skip(1);
    let typed = ends.map(|(end, raw)| match marked_distances(raw) {
        Some((_, typed)) => (end, typed),
        None if end == last => (end, own),
        None => (end, [None; 2]),
    });
    let pair = |end: usize| [placed.points[end - 1], placed.points[end % corners]];
    typed
        .flat_map(|(end, typed)| dimensions(pair(end), typed))
        .collect()
}

/// The two points between which the length of the shape is.
fn aimed_pair(
    kind: Kind,
    shape: &SketchPlacementRecipe,
    placed: &PlacedShape,
) -> Option<[SketchEntityId; 2]> {
    let last = placed.points.len().checked_sub(1)?;
    let pair = match kind {
        Kind::ThreePointArc => [1, 2],
        Kind::ArcSlot => [last - 1, last],
        _ => {
            let mut fields = shape.fields.iter();
            let length = fields.find(|field| field.label == "Length")?;
            let SketchPlacementBinding::Distance(pair) = length.binding else {
                return None;
            };
            pair
        }
    };
    Some(pair.map(|index| placed.points[index]))
}

fn dimensions(pair: [SketchEntityId; 2], typed: TypedPair<'_>) -> Vec<AddDimensionArgs> {
    let sizes = ORIENTATIONS.into_iter().zip(typed);
    let sizes = sizes.filter_map(|(along, typed)| Some((along, typed?)));
    sizes
        .map(|(along, typed)| dimension(&DIM_CONSTRAINT_DISTANCE, &pair, along, typed))
        .collect()
}
