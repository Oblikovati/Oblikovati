// SPDX-License-Identifier: GPL-2.0-only
//! Edits and texts of the Parameters editor. The API methods use the same rules (#4308).

use super::*;
use oblikovati_api::types::{ModelValueType, TOLERANCE_DEFAULT, Tolerance};
use oblikovati_foundation::{Dimension, Quantity};

impl<Id: Copy + Ord + Debug> ParameterCollection<Id> {
    /// Store what the user typed as a choice, a text, or an expression.
    /// Example: `parameters.set_source(depth_id, "2 * width")?`.
    pub fn set_source(&mut self, id: Id, source: &str) -> Result<(), ParameterError<Id>> {
        let state = &self.require_record(id)?.state;
        let choices = state.choices.expressions.as_ref();
        if choices.is_some_and(|choices| !choices.is_empty()) {
            return self.select_value(id, source);
        }
        let dimension = match &state.last_good_value {
            Some(ParameterValue::Text(_)) => return self.set_text(id, source),
            Some(ParameterValue::Numeric(quantity)) => quantity.dimension,
            _ => Dimension::Unitless,
        };
        self.set_authored_expression(id, source, dimension)
    }

    /// Store a tolerance, the value that the model uses, and the shown precision.
    /// Example: `parameters.edit_tolerance(id, band, MODEL_VALUE_UPPER, Some(3))?`.
    pub fn edit_tolerance(
        &mut self,
        id: Id,
        mut tolerance: Tolerance,
        selection: ModelValueType,
        precision: Option<i64>,
    ) -> Result<(), ParameterError<Id>> {
        if is_fit_tolerance(tolerance.type_) {
            self.set_fits(id, &tolerance.hole_tolerance, &tolerance.shaft_tolerance)?;
            let resolved = &self.require_record(id)?.state.tolerance;
            (tolerance.upper, tolerance.lower) = (resolved.upper, resolved.lower);
        }
        self.apply_tolerance_band(id, tolerance)?;
        if let Some(precision) = precision {
            self.edit_annotations(id, |notes| notes.precision = precision)?;
        }
        self.set_model_value_type(id, selection)?;
        self.model_value(id).map(|_| ())
    }

    fn apply_tolerance_band(
        &mut self,
        id: Id,
        tolerance: Tolerance,
    ) -> Result<(), ParameterError<Id>> {
        if tolerance.type_.0 == 0 || tolerance.type_ == TOLERANCE_DEFAULT {
            self.set_tolerance_default(id)
        } else {
            self.set_tolerance(id, tolerance)
        }
    }

    /// Change the comment, the key mark, or another note of a parameter.
    /// Example: `parameters.edit_annotations(id, |notes| notes.is_key = true)?`.
    pub fn edit_annotations(
        &mut self,
        id: Id,
        change: impl FnOnce(&mut ParameterAnnotations),
    ) -> Result<(), ParameterError<Id>> {
        let mut annotations = self.require_record(id)?.state.annotations.clone();
        change(&mut annotations);
        self.set_annotations(id, annotations)
    }

    /// Write the value that the model uses in document units; a text or a Boolean gives "".
    /// Example: `parameters.model_value_text(depth_id)?`.
    pub fn model_value_text(&self, id: Id) -> Result<String, String> {
        let value = self.inspection_value(id).map_err(|e| e.to_string())?;
        Ok(value.map_or_else(String::new, |quantity| self.table_text(quantity)))
    }

    /// Write the size without its tolerance; `None` for a text or a Boolean.
    /// Example: `parameters.nominal_value_text(depth_id)?`.
    pub fn nominal_value_text(&self, id: Id) -> Result<Option<String>, String> {
        let state = &self.require_record(id).map_err(|e| e.to_string())?.state;
        Ok(match &state.last_good_value {
            Some(ParameterValue::Numeric(quantity)) => Some(self.table_text(*quantity)),
            _ => None,
        })
    }

    /// Write a value for a table, with six decimals and the unit of the document.
    /// Example: `parameters.table_text(quantity)` is "3.000000 mm".
    pub fn table_text(&self, quantity: Quantity) -> String {
        let number = format!("{:.6}", self.units().to_preferred(quantity));
        let is_zero = number.parse::<f64>() == Ok(0.0);
        let number = if is_zero { "0.000000" } else { &number };
        let unit = self.units().preferred_name(quantity.dimension);
        format!("{number} {unit}").trim_end().to_owned()
    }

    /// Write the tolerance band as "upper / lower"; a default tolerance gives "".
    /// Example: `parameters.tolerance_text(depth_id)?`.
    pub fn tolerance_text(&self, id: Id) -> Result<String, String> {
        let state = &self.require_record(id).map_err(|e| e.to_string())?.state;
        let value = self.inspection_value(id).map_err(|e| e.to_string())?;
        let Some(quantity) = value.filter(|_| state.tolerance != Tolerance::default()) else {
            return Ok(String::new());
        };
        let text = |band: f64| self.precise_text(Quantity::new(band, quantity.dimension));
        let band = &state.tolerance;
        Ok(format!("{} / {}", text(band.upper)?, text(band.lower)?))
    }

    fn precise_text(&self, quantity: Quantity) -> Result<String, String> {
        self.units()
            .format_precise(quantity)
            .map_err(|cause| cause.to_string())
    }
}

impl ParameterCollection<u64> {
    /// Read the complete API view of one parameter; example: `parameters.detail(depth_id)?`.
    pub fn detail(
        &self,
        id: u64,
    ) -> Result<oblikovati_api::wire::ParameterDetail, oblikovati_api::Error> {
        crate::wire::ParameterWireService::parameter_detail(self, id)
    }
}
