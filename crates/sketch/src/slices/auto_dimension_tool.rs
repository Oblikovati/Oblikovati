// SPDX-License-Identifier: GPL-2.0-only
//! The tool Automatic Dimensions and Constraints (#4430): optional curves, two switches, and the
//! additions that take the freedom from the sketch.

use super::{
    SketchToolKind,
    curve_picks::new_relation_id,
    tool_eval::{SketchEvalContext, ToolEdit},
    tool_panel::toggle,
    tool_recipe::SketchToolRecipe,
};
use crate::sketch::{
    AutoDimensionEntry, AutoDimensionOptions, MeasuredDimensionOperands,
    SketchDimensionalConstraintCreation, SketchEntityId, SketchError, plan_auto_dimension,
};
use oblikovati_api::{
    types::{
        DIM_CONSTRAINT_DIAMETER, DIM_CONSTRAINT_DISTANCE, DIM_CONSTRAINT_RADIUS,
        DimensionConstraintKind,
    },
    wire::AddDimensionArgs,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

const DIMENSIONS: &str = "dimensions";
const CONSTRAINTS: &str = "constraints";
/// The button that deletes the dimensions that the tool made.
const REMOVE: &str = "remove";
/// Both switches are on when the tool starts, thus only the other state has a text.
const OFF: &str = "off";

/// The tool has a switch with this name.
pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    kind == SketchToolKind::AutoDimension && [DIMENSIONS, CONSTRAINTS].contains(&id)
}

/// Give a switch its state.
pub(super) fn switch(recipe: &mut SketchToolRecipe, id: &str, on: bool) {
    let state = if on { "" } else { OFF };
    recipe.fields.insert(id.into(), state.into());
}

fn is_on(recipe: &SketchToolRecipe, id: &str) -> bool {
    recipe.text(id) != OFF
}

/// The list of the curves, the switches, and Remove. The window adds the number of dimensions that
/// the sketch needs, because the tool does not know the document.
pub(super) fn auto_dimension_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::Selector {
            id: "entities".into(),
            label: "Curves".into(),
            kind: SelectorKind::SketchEntity,
            min_count: 0,
            max_count: None,
            selected_count: recipe.entities.len(),
        },
        toggle(DIMENSIONS, "Dimensions", is_on(recipe, DIMENSIONS)),
        toggle(CONSTRAINTS, "Constraints", is_on(recipe, CONSTRAINTS)),
        PanelControlSpec::Button {
            id: REMOVE.into(),
            label: "Remove".into(),
            enabled: true,
        },
    ]
}

/// The panel stays open after Apply, thus it has Done in place of OK and Cancel.
pub(super) fn finish_auto_dimension_panel(recipe: &SketchToolRecipe, spec: &mut PropertyPanelSpec) {
    if recipe.kind == SketchToolKind::AutoDimension {
        spec.actions.can_ok = false;
        spec.actions.can_apply = true;
        spec.actions.cancel_label = "Done";
    }
}

/// Add the constraints to the sketch, and return the dimensions as sizes. The document gives each
/// size a parameter in the same step of Undo.
pub(super) fn add_automatic(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let err = SketchError::into_domain_error;
    let options = options_of(recipe, ctx.parameters)?;
    let units = ctx.parameters.units();
    let plan = plan_auto_dimension(ctx.sketch, &options, units, ctx.parameters).map_err(err)?;
    for constraint in &plan.constraints {
        let id = new_relation_id(ctx.ids).map_err(err)?;
        constraint.append(ctx.sketch, id).map_err(err)?;
    }
    Ok(ToolEdit {
        entities: Vec::new(),
        sizes: plan.dimensions.iter().filter_map(size_of).collect(),
    })
}

fn options_of(
    recipe: &SketchToolRecipe,
    parameters: &ParameterSheet,
) -> Result<AutoDimensionOptions, DomainError> {
    let curves = recipe.resolve_entities(parameters)?;
    Ok(AutoDimensionOptions {
        curves: curves.into_iter().map(|curve| curve.id).collect(),
        dimensions: is_on(recipe, DIMENSIONS),
        constraints: is_on(recipe, CONSTRAINTS),
    })
}

/// The kind, the measured items, and the orientation; the planner makes only these three kinds.
fn measured(
    operands: &MeasuredDimensionOperands,
) -> Option<(
    &'static DimensionConstraintKind,
    Vec<SketchEntityId>,
    &'static str,
)> {
    use MeasuredDimensionOperands as M;
    match operands {
        M::Distance { points, .. } => Some((&DIM_CONSTRAINT_DISTANCE, points.to_vec(), "aligned")),
        M::Diameter { curve } => Some((&DIM_CONSTRAINT_DIAMETER, vec![*curve], "")),
        M::Radius { curve } => Some((&DIM_CONSTRAINT_RADIUS, vec![*curve], "")),
        _ => None,
    }
}

/// The request for a planned dimension.
fn size_of(entry: &AutoDimensionEntry) -> Option<AddDimensionArgs> {
    let SketchDimensionalConstraintCreation::Measured(operands) = &entry.operands else {
        return None;
    };
    let (kind, entities, orientation) = measured(operands)?;
    let id = |entity: SketchEntityId| entity.0;
    Some(AddDimensionArgs {
        kind: kind.0.clone().into_owned(),
        entities: Some(entities.into_iter().map(id).collect()),
        orientation: orientation.into(),
        expression: entry.expression.clone(),
        text_point: Some(entry.text_point.to_vec()),
        ..Default::default()
    })
}

#[cfg(test)]
#[path = "auto_dimension_tool_tests.rs"]
mod tests;
