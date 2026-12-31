// SPDX-License-Identifier: GPL-2.0-only
//! The edge sets of a fillet: each set has its edges and one radius (#4432).
use crate::{
    document::PartDocument,
    feature::{
        fillet::FilletRecipe,
        fillet_options::{FilletEdgeSet, FilletOptions},
        work_geometry::DatumLength,
    },
    features::{
        list_field::{StepSpec, Steps},
        panel_input::PanelInput,
        panel_values::{edge_values, length_value, value_text},
        spec::{InitialPanelValues, panel_map},
        wire_helpers::{scalar, scalar_f64_at, wire_err},
    },
};
use oblikovati_api::wire::{EditFeatureArgs, FeatureScalar};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use serde_json::{Value, json};

pub(super) const FIELD: &str = "sets";
/// The radius of a set that the user did not change.
pub(super) const FIRST_RADIUS: &str = "2 mm";

pub(super) const EDGE_SETS: StepSpec = StepSpec {
    add_label: "Add Edge Set",
    fields: &["edges", "radius"],
    titles: ["Edge Set", "Radius"],
    summary: set_summary,
    is_optional: false,
    lists_one: false,
};

fn set_summary(values: &InitialPanelValues) -> [String; 2] {
    let count = match values.get("edges") {
        Some(PanelValue::Selection(edges)) => edges.len(),
        _ => 0,
    };
    let noun = if count == 1 { "Edge" } else { "Edges" };
    let radius = values.get("radius").map(value_text);
    let radius = radius.unwrap_or_else(|| FIRST_RADIUS.to_owned());
    [format!("{count} {noun}"), radius]
}

/// The `edgeSets` argument, or nothing when the panel has only one set.
pub(super) fn several(
    input: &mut PanelInput<'_>,
    kind: &str,
) -> Result<Option<Value>, DomainError> {
    let steps = input.steps(FIELD, &EDGE_SETS);
    if steps.len() < 2 {
        return Ok(None);
    }
    if kind != super::CONSTANT {
        return Err(input.refuse("type", "Constant for more than one edge set"));
    }
    let sets = steps.iter().map(|step| {
        let mut set = input.with_values(step);
        let edges = set.edges("edges")?;
        Ok(json!({ "edgeRefs": edges, "radius": set.expression("radius")? }))
    });
    sets.collect::<Result<_, DomainError>>().map(Some)
}

/// Put the sets of an existing fillet into its panel, with the first set in the fields.
pub(super) fn show(values: &mut InitialPanelValues, options: &FilletOptions, doc: &PartDocument) {
    if options.edge_sets.is_empty() {
        return;
    }
    let step = |set: &FilletEdgeSet| {
        panel_map([
            ("edges", edge_values(&set.edges)),
            ("radius", length_value(&set.radius, doc)),
        ])
    };
    let steps = options.edge_sets.iter().map(step).collect();
    EDGE_SETS.show(FIELD, values, &Steps { active: 0, steps });
}

/// One radius for each set, or the one radius of a fillet without sets.
pub(super) fn scalars(recipe: &FilletRecipe, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let value = |radius: &DatumLength| radius.resolve(params).unwrap_or(0.0);
    let sets = recipe.options.edge_sets.iter().skip(1);
    let others = sets.zip(1..).map(|(set, index)| {
        let label = format!("Radius {}", index + 1);
        scalar(index, &label, "cm", value(&set.radius))
    });
    let first = scalar(0, "Radius", "cm", value(&recipe.radius));
    std::iter::once(first).chain(others).collect()
}

/// Change the radii that the request has. A fillet with sets reads the radius of each set.
pub(super) fn edit_radii(
    recipe: &mut FilletRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let given = |index: i64| scalar_f64_at(req, index).map(DatumLength::Constant);
    let count = recipe.options.edge_sets.len().max(1);
    let changes: Vec<_> = (0..).take(count).map(given).collect();
    if changes.iter().all(Option::is_none) {
        let expected = format!("a radius for one of the {count} edge sets");
        return Err(wire_err("edit fillet scalars", expected));
    }
    recipe.radius = changes[0].unwrap_or(recipe.radius);
    for (set, radius) in recipe.options.edge_sets.iter_mut().zip(changes) {
        set.radius = radius.unwrap_or(set.radius);
    }
    Ok(())
}
