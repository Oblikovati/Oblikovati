// SPDX-License-Identifier: GPL-2.0-only
//! A loft through open curves and edges is a skin: a surface with its own options (#4405).
//!
//! One command and one panel make both of them, and the sections tell which one it is. The contract
//! has the name `networkSurface` for a surface through open curves.
use crate::{
    feature::part::PartFeatureDefinition,
    features::{
        panel_input::{PanelInput, PanelRequest},
        shown_fields::selected_count,
        spec::InitialPanelValues,
        surfacing_slices::skin,
    },
};
use oblikovati_api::wire::featureargs::KIND_NETWORK_SURFACE;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(super) const SECTIONS: &str = "sections";
const ONE_TYPE: &str = "only closed profiles, or only open curves and edges";

fn is_open(item: Option<&String>) -> bool {
    item.is_some_and(|item| SelectorKind::is_open_section(item))
}

/// True when the first section of the panel is an open curve or an edge.
fn starts_open(values: &InitialPanelValues) -> bool {
    match values.get(SECTIONS) {
        Some(PanelValue::Selection(items)) => is_open(items.first()),
        _ => false,
    }
}

/// True when the sections give `field` an effect: the guides, the output, and the conditions are
/// for closed profiles, and the options of a skin for open curves.
pub(crate) fn permits(field: &str, values: &InitialPanelValues) -> bool {
    match (starts_open(values), skin::FIELDS.contains(&field)) {
        (true, true) => skin::is_shown(field, selected_count(SECTIONS, values), values),
        (true, false) => field == SECTIONS,
        (false, is_skin) => !is_skin,
    }
}

/// True when the request is for a skin. Two types of section have no surface between them.
pub(super) fn are_open(input: &mut PanelInput<'_>) -> Result<bool, DomainError> {
    let items = input.picks(SECTIONS)?;
    match items.iter().filter(|item| is_open(Some(item))).count() {
        0 => Ok(false),
        count if count == items.len() => Ok(true),
        _ => Err(input.refuse(SECTIONS, ONE_TYPE)),
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let sections = input.curves(SECTIONS)?;
    let count = sections.len();
    let mut args = json!({ "uCurves": null, "vCurves": null, "uCurveRefs": sections });
    skin::add_options(input, &mut args, count)?;
    let fields = super::panel::CURVES.iter().chain(super::panel::CONDITIONS);
    let others: Vec<_> = fields.map(|field| field.id()).collect();
    input.not_applicable(&others);
    Ok(PanelRequest::feature(KIND_NETWORK_SURFACE, args))
}

/// The values that show the inputs of an existing skin.
pub(super) fn shown_values(def: &PartFeatureDefinition) -> InitialPanelValues {
    skin::shown_values(def, SECTIONS)
}

#[cfg(test)]
#[path = "open_sections_tests.rs"]
mod tests;
