// SPDX-License-Identifier: GPL-2.0-only

//! The options of a locator that are not the usual ones, for the reply to a request (#4405).

use super::option_table::{OptionForm, ReadFields, rows_of};
use crate::{
    features::wire_helpers::wire_err,
    locators::{
        Locator, LocatorOptions,
        comb_options::INVERT,
        list_field::ISO_CURVATURE,
        number_field::{CURVATURE_VALUE, NumberField},
        surface_curve_panel::curvature_per_mm,
    },
};
use oblikovati_api::wire;
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};
use serde_json::{Map, Value, json};

/// The options that have an effect now. A request with them gives the same locator again.
pub(super) fn reported_options(
    locator: &Locator,
    units: &UnitsOfMeasure,
) -> Result<wire::LocatorOptions, DomainError> {
    let read = ReadFields::of(locator, units);
    let rows = rows_of(locator.kind).filter(|(_, form)| read.has(form));
    let values =
        rows.filter_map(|(name, form)| Some(((*name).to_owned(), option_value(form, locator)?)));
    let options: Map<String, Value> = values.collect();
    let subject = format!("the options of locator {}", locator.id);
    serde_json::from_value(Value::Object(options)).map_err(|cause| wire_err(subject, cause))
}

/// The value of an option in the form of a request; `None` for the usual one.
pub(super) fn option_value(form: &OptionForm, locator: &Locator) -> Option<Value> {
    let options = &locator.options;
    match form {
        OptionForm::Switch(id) => changed_switch(locator, id),
        OptionForm::Turn => changed_switch(locator, INVERT),
        OptionForm::Number(field) => changed_number(field, options),
        OptionForm::Curvature => changed_curvature(options),
        OptionForm::Word(list, words) => {
            let chosen = list.of(options);
            (chosen != list.usual).then(|| json!(words[chosen]))
        }
        OptionForm::Triple(parts) => changed_triple(*parts, options),
        OptionForm::Projection => options.projected_along.map(|along| json!(along)),
        OptionForm::Prefix => options.show_prefix.then_some(Value::Bool(true)),
        OptionForm::Text => (!options.text.is_empty()).then(|| json!(options.text)),
        OptionForm::Range => options.range.map(|range| json!(range)),
    }
}

fn changed_curvature(options: &LocatorOptions) -> Option<Value> {
    let typed = CURVATURE_VALUE.of(options);
    let scale = curvature_per_mm(ISO_CURVATURE.of(options));
    (typed != CURVATURE_VALUE.usual).then(|| json!(typed / scale))
}

fn changed_triple(parts: [&'static NumberField; 3], options: &LocatorOptions) -> Option<Value> {
    let is_changed = |field: &&NumberField| field.of(options) != field.usual;
    let is_changed = parts.iter().any(is_changed);
    is_changed.then(|| json!(options.vector(parts)))
}

fn changed_switch(locator: &Locator, id: &str) -> Option<Value> {
    let is_on = locator.kind.shows(&locator.options, id);
    let usual = locator.kind.shows(&LocatorOptions::default(), id);
    (is_on != usual).then(|| json!(is_on))
}

/// An expression has all digits, thus the same locator comes from the reply.
fn changed_number(field: &NumberField, options: &LocatorOptions) -> Option<Value> {
    let value = field.of(options);
    if value == field.usual {
        return None;
    }
    Some(match field.dimension {
        Dimension::Length => json!(format!("{value} cm")),
        Dimension::Angle => json!(format!("{value} rad")),
        _ if field.is_count => json!(value as i64),
        _ => json!(value),
    })
}
