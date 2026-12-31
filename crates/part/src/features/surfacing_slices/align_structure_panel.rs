// SPDX-License-Identifier: GPL-2.0-only
//! Explicit Control in the panel of Align Surface (#4405).
use super::panel_parts::{number, quantity, toggle};
use crate::{
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::align_rebuild::AlignStructure,
};
use serde_json::{Value, json};

const EXPLICIT: &str = "explicitControl";
const DEGREE: &str = "explicitDegree";
const SPANS: &str = "explicitSpans";

pub(super) const EXPLICIT_CONTROL: FieldBlueprint = toggle(EXPLICIT, "Explicit Control", false);
pub(super) const DEGREE_ROW: FieldBlueprint = quantity(DEGREE, "Degree", Dimension::Unitless, "3");
pub(super) const SPANS_ROW: FieldBlueprint = quantity(SPANS, "Spans", Dimension::Unitless, "1");

/// `None` for a field of another part of the panel.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> Option<bool> {
    let is_explicit = || values.get(EXPLICIT) == Some(&PanelValue::Toggle(true));
    [DEGREE, SPANS].contains(&field).then(is_explicit)
}

pub(super) fn add_structure(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<(), DomainError> {
    if !input.toggle(EXPLICIT)? {
        input.not_applicable(&[DEGREE, SPANS]);
        return Ok(());
    }
    for field in [DEGREE, SPANS] {
        args[field] = json!(input.count(field)?);
    }
    Ok(())
}

/// A value that a script did not give shows as 0, which is automatic.
pub(super) fn shown(structure: AlignStructure) -> InitialPanelValues {
    if structure.is_automatic() {
        return panel_map([(EXPLICIT, PanelValue::Toggle(false))]);
    }
    let count = |value: Option<usize>| number(value.unwrap_or(0) as f64);
    panel_map([
        (EXPLICIT, PanelValue::Toggle(true)),
        (DEGREE, count(structure.degree)),
        (SPANS, count(structure.spans)),
    ])
}

#[cfg(test)]
#[path = "align_structure_panel_tests.rs"]
mod tests;
