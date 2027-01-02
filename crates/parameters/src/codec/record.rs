// SPDX-License-Identifier: GPL-2.0-only

use super::property::PropertyRecipe;
use super::{PackageCodecError, parameter_error};
use crate::parameter::{ParameterAnnotations, ParameterCollection};
use oblikovati_api::types::*;
use oblikovati_foundation::{Quantity, parse_category};
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ParameterRecipe {
    pub(super) name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) last_good: Option<super::diagnostics::NumericDiagnostic>,
    kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) expression_context: Option<crate::parameter::DimensionExpressionContext>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "restore_builtin_flag"
    )]
    pub(super) built_in: Option<bool>,
    value_type: String,
    expression: String,
    text: String,
    #[serde(rename = "bool")]
    boolean: bool,
    value: f64,
    unit: String,
    comment: String,
    key: bool,
    export: bool,
    precision: i64,
    hidden: bool,
    display_format: String,
    renamed: bool,
    disabled_actions: Vec<String>,
    expression_list: Vec<String>,
    allow_custom_value: bool,
    sorted_value_list: bool,
    custom_property: Option<PropertyRecipe>,
    pub(super) tolerance: Option<super::tolerance::ToleranceRecipe>,
    pub(super) model_value_type: String,
}

fn restore_builtin_flag<'de, D: serde::Deserializer<'de>>(
    source: D,
) -> Result<Option<bool>, D::Error> {
    bool::deserialize(source).map(Some)
}

impl ParameterRecipe {
    pub(super) fn restore(
        &self,
        id: u64,
        parameters: &mut ParameterCollection<u64>,
    ) -> Result<(), PackageCodecError> {
        self.validate_value_fields()?;
        self.restore_value(id, parameters)?;
        if self.built_in == Some(true) {
            parameters
                .restore_builtin_model(id)
                .map_err(parameter_error)?;
        }
        self.restore_annotations(id, parameters)?;
        self.restore_metadata(id, parameters)
    }

    fn restore_metadata(
        &self,
        id: u64,
        parameters: &mut ParameterCollection<u64>,
    ) -> Result<(), PackageCodecError> {
        if let Some(property) = &self.custom_property {
            parameters
                .set_custom_property_format(id, property.restore()?)
                .map_err(parameter_error)?;
        }
        parameters
            .set_renamed(id, self.renamed)
            .map_err(parameter_error)?;
        parameters
            .set_disabled_action_types(id, action_mask(&self.disabled_actions)?)
            .map_err(parameter_error)?;
        self.restore_choices(id, parameters)
    }

    fn restore_choices(
        &self,
        id: u64,
        parameters: &mut ParameterCollection<u64>,
    ) -> Result<(), PackageCodecError> {
        if self.expression_list.is_empty() {
            return Ok(());
        }
        parameters
            .set_expression_list(id, self.expression_list.clone(), self.allow_custom_value)
            .map_err(parameter_error)?;
        parameters
            .set_custom_order(id, !self.sorted_value_list)
            .map_err(parameter_error)
    }

    fn validate_value_fields(&self) -> Result<(), PackageCodecError> {
        self.validate_built_in()?;
        if !self.has_consistent_value_fields() {
            return Err(PackageCodecError(format!(
                "parameter {:?}: expected value fields consistent with kind {:?}, flavor {:?}, and populated choices for list flags",
                self.name, self.kind, self.value_type
            )));
        }
        Ok(())
    }

    fn validate_built_in(&self) -> Result<(), PackageCodecError> {
        if self.built_in == Some(false) {
            return Err(PackageCodecError(format!(
                "parameter {:?} builtIn false: expected true or an omitted field",
                self.name
            )));
        }
        if self.built_in == Some(true) && self.kind != "model" {
            return Err(PackageCodecError(format!(
                "parameter {:?} builtIn true with kind {:?}: expected a model parameter",
                self.name, self.kind
            )));
        }
        Ok(())
    }

    fn has_consistent_value_fields(&self) -> bool {
        let literals_clear = self.text.is_empty() && !self.boolean;
        let measured_clear = self.value == 0.0 && self.unit.is_empty();
        let valid = match self.value_type.as_str() {
            "text" => !self.boolean && measured_clear && self.expression.is_empty(),
            "boolean" => self.text.is_empty() && measured_clear && self.expression.is_empty(),
            "" if matches!(self.kind.as_str(), "reference" | "derived") => {
                literals_clear && self.expression.is_empty()
            }
            "" => literals_clear && measured_clear,
            _ => false,
        };
        let bad_context = self.expression_context.is_some()
            && (!self.value_type.is_empty()
                || !matches!(self.kind.as_str(), "model" | "user" | "table"));
        let bad_list =
            self.expression_list.is_empty() && (self.allow_custom_value || self.sorted_value_list);
        valid && !bad_context && !bad_list
    }

    fn restore_value(
        &self,
        id: u64,
        parameters: &mut ParameterCollection<u64>,
    ) -> Result<(), PackageCodecError> {
        let kind = parameter_kind(&self.kind)?;
        if let Some(context) = &self.expression_context {
            return self.restore_context(id, parameters, kind, context.clone());
        }
        match self.value_type.as_str() {
            "text" if kind == USER_PARAM => parameters
                .insert_text(id, &self.name, &self.text)
                .map_err(parameter_error),
            "boolean" if kind == USER_PARAM => parameters
                .insert_boolean(id, &self.name, self.boolean)
                .map_err(parameter_error),
            "" => self.restore_numeric(id, parameters, kind),
            value_type => Err(self.invalid_value_type(value_type)),
        }
    }

    fn restore_numeric(
        &self,
        id: u64,
        parameters: &mut ParameterCollection<u64>,
        kind: ParameterKind,
    ) -> Result<(), PackageCodecError> {
        let result = if !matches!(kind, USER_PARAM | MODEL_PARAM | TABLE_PARAM) {
            parameters.insert_value(id, &self.name, kind, self.measured_value()?)
        } else {
            match super::measured::parse_saved_constant(&self.expression)? {
                Some(value) => parameters.insert_value(id, &self.name, kind, value),
                None => parameters.insert_expression(id, &self.name, kind, &self.expression),
            }
        };
        result.map_err(parameter_error)
    }

    fn invalid_value_type(&self, value_type: &str) -> PackageCodecError {
        PackageCodecError(format!(
            "parameter {:?} kind {:?}, valueType {value_type:?}: expected numeric or a text/boolean user parameter",
            self.name, self.kind
        ))
    }

    fn restore_context(
        &self,
        id: u64,
        parameters: &mut ParameterCollection<u64>,
        kind: ParameterKind,
        context: crate::parameter::DimensionExpressionContext,
    ) -> Result<(), PackageCodecError> {
        let result = match super::measured::parse_saved_constant(&self.expression)? {
            Some(value) => parameters.restore_context_value(id, &self.name, kind, value, context),
            None => parameters.restore_context_expression(
                id,
                &self.name,
                kind,
                &self.expression,
                context,
            ),
        };
        result.map_err(parameter_error)
    }

    fn measured_value(&self) -> Result<Quantity, PackageCodecError> {
        let dimension = parse_category(&self.unit).ok_or_else(|| {
            PackageCodecError(format!(
                "parameter {:?} unit {:?}: expected a known measured quantity category",
                self.name, self.unit
            ))
        })?;
        Ok(Quantity::new(self.value, dimension))
    }

    fn restore_annotations(
        &self,
        id: u64,
        parameters: &mut ParameterCollection<u64>,
    ) -> Result<(), PackageCodecError> {
        let annotations = ParameterAnnotations {
            comment: self.comment.clone(),
            is_key: self.key,
            exposed_as_property: self.export,
            precision: self.precision,
            visible: !self.hidden,
            display_format: display_format(&self.display_format)?,
        };
        parameters
            .set_annotations(id, annotations)
            .map_err(parameter_error)
    }
}

fn parameter_kind(name: &str) -> Result<ParameterKind, PackageCodecError> {
    match name {
        "user" => Ok(USER_PARAM),
        "model" => Ok(MODEL_PARAM),
        "table" => Ok(TABLE_PARAM),
        "reference" => Ok(REFERENCE_PARAM),
        "derived" => Ok(DERIVED_PARAM),
        _ => Err(PackageCodecError(format!(
            "parameter kind {name:?}: expected user, model, table, reference, or derived"
        ))),
    }
}

fn display_format(name: &str) -> Result<ParameterDisplayFormat, PackageCodecError> {
    match name {
        "" | "decimal" => Ok(DISPLAY_FORMAT_DECIMAL),
        "fractional" => Ok(DISPLAY_FORMAT_FRACTIONAL),
        "architectural" => Ok(DISPLAY_FORMAT_ARCHITECTURAL),
        _ => Err(PackageCodecError(format!(
            "display format {name:?}: expected decimal, fractional, or architectural"
        ))),
    }
}

fn action_mask(names: &[String]) -> Result<ActionType, PackageCodecError> {
    let mut mask = ACTION_NONE;
    for name in names {
        mask.0 |= match name.as_str() {
            "edit" => ACTION_EDIT.0,
            "rename" => ACTION_RENAME.0,
            "delete" => ACTION_DELETE.0,
            _ => {
                return Err(PackageCodecError(format!(
                    "disabled action {name:?}: expected edit, rename, or delete"
                )));
            }
        };
    }
    Ok(mask)
}

impl ParameterRecipe {
    pub(super) fn capture(
        state: &crate::parameter::ParameterState<u64>,
    ) -> Result<Self, PackageCodecError> {
        let mut record = Self::capture_header(state)?;
        record.last_good = super::diagnostics::NumericDiagnostic::capture(state)?;
        record.capture_value(state)?;
        record.capture_behavior(state)?;
        Ok(record)
    }

    fn capture_header(
        state: &crate::parameter::ParameterState<u64>,
    ) -> Result<Self, PackageCodecError> {
        let format = super::export::display_name(state.annotations.display_format)?;
        Ok(Self {
            name: state.name.clone(),
            built_in: state.built_in.then_some(true),
            expression_context: state.expression_context.clone(),
            kind: super::export::kind_name(state.kind)?.into(),
            comment: state.annotations.comment.clone(),
            key: state.annotations.is_key,
            export: state.annotations.exposed_as_property,
            precision: state.annotations.precision,
            hidden: !state.annotations.visible,
            renamed: state.renamed,
            display_format: format.into(),
            custom_property: Some(PropertyRecipe::capture(&state.custom_property)?),
            ..Self::default()
        })
    }

    fn capture_value(
        &mut self,
        state: &crate::parameter::ParameterState<u64>,
    ) -> Result<(), PackageCodecError> {
        if state.current().is_none() && matches!(state.kind, USER_PARAM | MODEL_PARAM | TABLE_PARAM)
        {
            self.expression = state.source.clone();
            return Ok(());
        }
        let Some(value) = state.current().or(state.last_good_value.as_ref()) else {
            return Err(PackageCodecError(format!(
                "parameter {:?}: expected a healthy value for recipe export",
                state.name
            )));
        };
        self.store_captured_value(state, value);
        Ok(())
    }

    fn store_captured_value(
        &mut self,
        state: &crate::parameter::ParameterState<u64>,
        value: &crate::parameter::ParameterValue,
    ) {
        use crate::parameter::ParameterValue;
        match value {
            ParameterValue::Text(text) => {
                (self.value_type, self.text) = ("text".into(), text.clone())
            }
            ParameterValue::Boolean(b) => (self.value_type, self.boolean) = ("boolean".into(), *b),
            ParameterValue::Numeric(q) if matches!(state.kind, REFERENCE_PARAM | DERIVED_PARAM) => {
                self.value = q.value;
                self.unit = oblikovati_foundation::category_name(q.dimension).into();
            }
            ParameterValue::Numeric(_) => self.expression = state.source.clone(),
        }
    }

    fn capture_behavior(
        &mut self,
        state: &crate::parameter::ParameterState<u64>,
    ) -> Result<(), PackageCodecError> {
        if state.tolerance != Tolerance::default() {
            self.tolerance = Some(super::tolerance::ToleranceRecipe::capture(
                &state.tolerance,
            )?);
        }
        self.model_value_type = super::export::selection_name(state.model_value_type)?.into();
        self.disabled_actions = crate::parameter::vocabulary::action_names(state.disabled_actions);
        if let Some(choices) = &state.choices.expressions {
            self.expression_list = choices.clone();
            self.allow_custom_value = state.choices.allow_custom_values;
            self.sorted_value_list = !state.choices.custom_order;
        }
        Ok(())
    }
}
