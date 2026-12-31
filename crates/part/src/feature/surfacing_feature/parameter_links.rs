// SPDX-License-Identifier: GPL-2.0-only
//! The model parameters that give a surfacing feature its sizes (#4405).
//!
//! The operation stores numbers. A link tells which parameter each number follows.

use super::{
    SurfacingFeatureDefinition, SurfacingOperation, inputs::ParameterId,
    resolve_params::apply_single_parameter,
};
use crate::parameter::ParameterCollection;
use std::{collections::BTreeMap, sync::Arc};

type Links = BTreeMap<String, ParameterId>;
type Parameters = ParameterCollection<u64>;

/// Give each linked size the present value of its parameter.
pub(super) fn apply_parameter_links(
    op: &mut SurfacingOperation,
    links: &Links,
    parameters: &Parameters,
) -> Result<(), String> {
    for (size, id) in links {
        if !apply_link(op, size, *id, parameters) {
            return Err(format!(
                "size {size:?}: expected parameter {id} with a value, found none"
            ));
        }
    }
    Ok(())
}

/// `false` when the parameter has no value, or the operation has no such size.
fn apply_link(
    op: &mut SurfacingOperation,
    size: &str,
    id: ParameterId,
    parameters: &Parameters,
) -> bool {
    let value = parameters.get(id).and_then(|state| state.current_value());
    let scale = parameters.units().working_scale();
    value.is_some_and(|value| apply_single_parameter(op, size, value, scale))
}

impl SurfacingFeatureDefinition {
    pub(crate) fn parameter_links(&self) -> &Links {
        &self.recipe.input_refs.parameter_links
    }

    /// Keep each link that gives the size that the operation has now. An edit to a number thus
    /// removes the link of that size, and an argument with a different meaning makes none.
    pub(crate) fn with_parameter_links(self, mut links: Links, parameters: &Parameters) -> Self {
        links.retain(|size, id| {
            let mut linked = self.recipe.operation.clone();
            apply_link(&mut linked, size, *id, parameters) && linked == self.recipe.operation
        });
        let mut recipe = (*self.recipe).clone();
        recipe.input_refs.parameter_links = links;
        Self {
            recipe: Arc::new(recipe),
        }
    }

    /// The definition with the present values of its parameters, for a reader of its numbers.
    pub(crate) fn with_current_sizes(&self, parameters: &Parameters) -> Self {
        let mut recipe = (*self.recipe).clone();
        // A size without a parameter keeps its last value; the evaluation reports the problem.
        let links = &self.recipe.input_refs.parameter_links;
        let _ = apply_parameter_links(&mut recipe.operation, links, parameters);
        Self {
            recipe: Arc::new(recipe),
        }
    }
}
