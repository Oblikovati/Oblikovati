// SPDX-License-Identifier: GPL-2.0-only

use super::*;

#[derive(Clone, Debug)]
pub(super) struct ParameterFormula<Id> {
    pub expression: Expression,
    pub binding: BoundExpression<Id>,
}

#[derive(Clone, Debug)]
pub(super) struct ParameterRecord<Id> {
    pub state: ParameterState<Id>,
    pub formula: Option<ParameterFormula<Id>>,
}

impl<Id> ParameterRecord<Id> {
    /// Construct a new parameter record with default metadata and no compiled formula.
    pub fn new(name: &str, kind: ParameterKind, source: String) -> Self {
        Self {
            state: default_state(name, kind, source),
            formula: None,
        }
    }

    /// Return the parameter names referenced by this record's formula, if any.
    pub fn references(&self) -> &[String] {
        self.formula
            .as_ref()
            .map_or(&[], |formula| formula.expression.references())
    }
}

fn default_state<Id>(name: &str, kind: ParameterKind, source: String) -> ParameterState<Id> {
    ParameterState {
        name: name.into(),
        annotations: ParameterAnnotations::default(),
        kind,
        source,
        expression_context: None,
        last_good_value: None,
        renamed: false,
        built_in: false,
        disabled_actions: oblikovati_api::types::ACTION_NONE,
        custom_property: super::CustomPropertyFormat::default(),
        tolerance: oblikovati_api::types::Tolerance::default(),
        choices: oblikovati_api::wire::ExpressionListInfo::default(),
        model_value_type: oblikovati_api::types::MODEL_VALUE_NOMINAL,
        health: ParameterHealth::Healthy,
    }
}
