// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of a surface tool follow their model parameters (#4405).

use crate::{
    document::PartDocument, feature::part::PartFeatureDefinition,
    features::spec::InitialPanelValues,
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use serde_json::Value;
use std::collections::BTreeMap;

/// Link each size whose argument is the name of a parameter.
pub(crate) fn link(
    doc: &PartDocument,
    args: &Value,
    definition: PartFeatureDefinition,
) -> PartFeatureDefinition {
    let PartFeatureDefinition::Surfacing(surface) = definition else {
        return definition;
    };
    let named = args.as_object().into_iter().flatten();
    let links = named.filter_map(|(size, name)| {
        let id = doc.parameters().find(name.as_str()?.trim())?;
        Some((size.clone(), id))
    });
    let links = links.collect::<BTreeMap<_, _>>();
    if links.is_empty() {
        return PartFeatureDefinition::Surfacing(surface);
    }
    let linked = surface.with_parameter_links(links, doc.parameters());
    PartFeatureDefinition::Surfacing(Box::new(linked))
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
        if let (Some(PanelValue::Expression(text)), Some(state)) =
            (shown.get_mut(size), parameters.get(*id))
        {
            text.clone_from(&state.name);
        }
    }
}

#[cfg(test)]
#[path = "linked_sizes_tests.rs"]
mod tests;
