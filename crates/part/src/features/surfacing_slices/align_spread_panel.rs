// SPDX-License-Identifier: GPL-2.0-only
//! Blending, Partial, and the tangent scales of the two ends in the panel of Align Surface (#4405).
use super::panel_parts::{number, quantity, toggle};
use crate::{
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::align_rebuild::AlignSurfaceOptions,
};
use serde_json::{Value, json};

const BLENDING: &str = "blending";
const ROWS: &str = "blendRows";
const PARTIAL: &str = "partial";
const RANGE: [&str; 2] = ["partialStart", "partialEnd"];
const ENDS: &str = "differentEndScales";
const SCALE: &str = "tangentScale";
/// The tangent scale at the start and at the end of the aligned part.
pub(super) const END_SCALES: [&str; 2] = ["tangentScaleStart", "tangentScaleEnd"];

pub(super) const BLENDING_ROW: FieldBlueprint = toggle(BLENDING, "Blending", false);
pub(super) const EXTRA_ROWS: FieldBlueprint =
    quantity(ROWS, "Extra CV Rows", Dimension::Unitless, "1");
pub(super) const PARTIAL_ROW: FieldBlueprint = toggle(PARTIAL, "Partial", false);
pub(super) const START_ROW: FieldBlueprint =
    quantity(RANGE[0], "Partial Start", Dimension::Unitless, "0");
pub(super) const END_ROW: FieldBlueprint =
    quantity(RANGE[1], "Partial End", Dimension::Unitless, "1");
pub(super) const ENDS_ROW: FieldBlueprint = toggle(ENDS, "Different End Scales", false);
pub(super) const START_SCALE: FieldBlueprint =
    quantity(END_SCALES[0], "Start Scale", Dimension::Unitless, "1.0");
pub(super) const END_SCALE: FieldBlueprint =
    quantity(END_SCALES[1], "End Scale", Dimension::Unitless, "1.0");

fn is_on(field: &str, values: &InitialPanelValues) -> bool {
    values.get(field) == Some(&PanelValue::Toggle(true))
}

/// `None` for a field of another part of the panel.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> Option<bool> {
    match field {
        ROWS => Some(is_on(BLENDING, values)),
        SCALE => Some(!is_on(ENDS, values)),
        _ if RANGE.contains(&field) => Some(is_on(PARTIAL, values)),
        _ if END_SCALES.contains(&field) => Some(is_on(ENDS, values)),
        _ => None,
    }
}

pub(super) fn add_spread(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    match input.toggle(BLENDING)? {
        true => args[ROWS] = json!(input.count(ROWS)?),
        false => input.not_applicable(&[ROWS]),
    }
    if input.toggle(PARTIAL)? {
        args["partialMode"] = json!("general");
        for end in RANGE {
            args[end] = json!(input.number(end)?);
        }
    } else {
        input.not_applicable(&RANGE);
    }
    add_scales(input, args)
}

fn add_scales(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    if !input.toggle(ENDS)? {
        input.not_applicable(&END_SCALES);
        args[SCALE] = json!(input.expression(SCALE)?);
        return Ok(());
    }
    input.not_applicable(&[SCALE]);
    for end in END_SCALES {
        args[end] = json!(input.expression(end)?);
    }
    Ok(())
}

/// The two ends start with the scale of the complete edge. A drag of the tangent at one end thus
/// keeps the other end.
pub(super) fn follow_edit(field: &str, values: &mut InitialPanelValues) {
    let is_dragged = END_SCALES.contains(&field) && !is_on(ENDS, values);
    if !is_dragged && (field != ENDS || !is_on(ENDS, values)) {
        return;
    }
    let scale = values.get(SCALE).cloned();
    let scale = scale.unwrap_or_else(|| number(1.0));
    for end in END_SCALES.into_iter().filter(|end| *end != field) {
        values.insert(end.into(), scale.clone());
    }
    values.insert(ENDS.into(), PanelValue::Toggle(true));
}

pub(super) fn shown(options: AlignSurfaceOptions) -> InitialPanelValues {
    let spread = options.spread;
    let has_ends = options.tangent_scale_ends.is_some();
    let mut values = panel_map([
        (BLENDING, PanelValue::Toggle(spread.extra_rows > 0)),
        (PARTIAL, PanelValue::Toggle(spread.range.is_some())),
        (ENDS, PanelValue::Toggle(has_ends)),
        (SCALE, number(options.tangent_scale)),
    ]);
    if spread.extra_rows > 0 {
        values.extend(panel_map([(ROWS, number(spread.extra_rows as f64))]));
    }
    values.extend(shown_ends(RANGE, spread.range));
    values.extend(shown_ends(END_SCALES, options.tangent_scale_ends));
    values
}

fn shown_ends(fields: [&'static str; 2], ends: Option<[f64; 2]>) -> InitialPanelValues {
    let fields = fields.into_iter().zip(ends.into_iter().flatten());
    let shown = fields.map(|(field, value)| (field.to_owned(), number(value)));
    shown.collect()
}

#[cfg(test)]
#[path = "align_spread_panel_tests.rs"]
mod tests;
