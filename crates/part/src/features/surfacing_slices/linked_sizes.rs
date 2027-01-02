// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of a surface tool follow their model parameters (#4405).

use super::{
    rolled_edge::size_field, surface_offset::corner_field, surface_repair::mesh_size_field,
};
use crate::{
    document::PartDocument,
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{linked_args::collect_texts, spec::InitialPanelValues},
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use serde_json::Value;
use std::collections::BTreeMap;

/// Link each size whose argument is the name of a parameter. A size in a row of a list has its place
/// as its name, for example `radiusStations/1/radius`.
pub(crate) fn link(
    doc: &PartDocument,
    args: &Value,
    definition: PartFeatureDefinition,
) -> PartFeatureDefinition {
    let PartFeatureDefinition::Surfacing(surface) = definition else {
        return definition;
    };
    let links = named_parameters(doc, args);
    if links.is_empty() {
        return PartFeatureDefinition::Surfacing(surface);
    }
    let linked = surface.with_parameter_links(links, doc.parameters());
    PartFeatureDefinition::Surfacing(Box::new(linked))
}

/// The place of each argument that is the name of a parameter, and the number of that parameter.
fn named_parameters(doc: &PartDocument, args: &Value) -> BTreeMap<String, u64> {
    let mut texts = Vec::new();
    collect_texts(args, String::new(), &mut texts);
    let links = texts.into_iter().filter_map(|(place, name)| {
        let id = doc.parameters().find(&name)?;
        Some((place.trim_start_matches('/').to_owned(), id))
    });
    links.collect()
}

/// The definition with the present values of its parameters.
pub(crate) fn current(
    definition: &PartFeatureDefinition,
    parameters: &ParameterSheet,
) -> PartFeatureDefinition {
    match definition {
        PartFeatureDefinition::Surfacing(surface) if !surface.parameter_links().is_empty() => {
            let current = surface.with_current_sizes(parameters);
            PartFeatureDefinition::Surfacing(Box::new(current))
        }
        _ => definition.clone(),
    }
}

/// Remove the link of each size that an edit gave a number.
pub(crate) fn keep_followed(
    doc: &PartDocument,
    edited: PartFeatureDefinition,
) -> PartFeatureDefinition {
    match edited {
        PartFeatureDefinition::Surfacing(surface) if !surface.parameter_links().is_empty() => {
            let links = surface.parameter_links().clone();
            let kept = surface.with_parameter_links(links, doc.parameters());
            PartFeatureDefinition::Surfacing(Box::new(kept))
        }
        other => other,
    }
}

/// Show the name of the parameter for each size that has one.
pub(crate) fn show(
    definition: &PartFeatureDefinition,
    parameters: &ParameterSheet,
    shown: &mut InitialPanelValues,
) {
    let PartFeatureDefinition::Surfacing(surface) = definition else {
        return;
    };
    for (size, id) in surface.parameter_links() {
        let field = panel_field(surface.operation(), size, shown);
        if let (Some(PanelValue::Expression(text)), Some(state)) =
            (shown.get_mut(field), parameters.get(*id))
        {
            text.clone_from(&state.name);
        }
    }
}

/// The panel field of an argument. Most panels name a field as its argument. A skin has one field for
/// each crown mode, and the height has the argument `crownValue`.
fn panel_field<'a>(
    operation: &SurfacingOperation,
    size: &'a str,
    shown: &InitialPanelValues,
) -> &'a str {
    if size == "crownValue" && shown.contains_key("crownHeight") {
        return "crownHeight";
    }
    if let SurfacingOperation::RolledEdge { .. } = operation {
        return size_field(size, shown).unwrap_or(size);
    }
    corner_field(size)
        .or_else(|| mesh_size_field(operation, size))
        .unwrap_or(size)
}

#[cfg(test)]
#[path = "linked_sizes_tests.rs"]
mod tests;
