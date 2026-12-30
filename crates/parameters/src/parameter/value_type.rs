// SPDX-License-Identifier: GPL-2.0-only
//! Give a user parameter a different type of value: a unit type, a text, or true and false (#4430).

use super::{literal::quote_text, *};
use oblikovati_foundation::{Dimension, category_name};

/// The type of the value that a user parameter can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ParameterValueType {
    Numeric(Dimension),
    Text,
    Boolean,
}

impl ParameterCollection<u64> {
    /// Give the value the unit type `dimension`. The written number stays: 20 mm becomes 20 deg,
    /// and the text "20" becomes 20 mm. A value that is no number is refused, and so is a change
    /// that a different equation cannot use. Drop the collection after a refusal.
    /// Example: `sheet.change_to_number(id, Dimension::Angle)?`.
    pub fn change_to_number(&mut self, id: u64, dimension: Dimension) -> Result<(), String> {
        self.change_value_type(id, ParameterValueType::Numeric(dimension))
    }

    /// The equation becomes a text, as the user wrote it. Drop the collection after a refusal.
    /// Example: `sheet.change_to_text(id)?`.
    pub fn change_to_text(&mut self, id: u64) -> Result<(), String> {
        self.change_value_type(id, ParameterValueType::Text)
    }

    /// Only true and false become a true or false value. Drop the collection after a refusal.
    /// Example: `sheet.change_to_boolean(id)?`.
    pub fn change_to_boolean(&mut self, id: u64) -> Result<(), String> {
        self.change_value_type(id, ParameterValueType::Boolean)
    }

    fn change_value_type(&mut self, id: u64, target: ParameterValueType) -> Result<(), String> {
        self.require_convertible(id)?;
        if self.value_type(id) == Some(target) {
            return Ok(());
        }
        let record = match target {
            ParameterValueType::Numeric(dimension) => self.numeric_record(id, dimension)?,
            ParameterValueType::Text => self.text_record(id),
            ParameterValueType::Boolean => self.boolean_record(id)?,
        };
        self.edit_healthy(|sheet| {
            let stored = sheet.replace_record(id, record);
            stored.map_err(|cause| cause.to_string())
        })?;
        self.require_type(id, target)
    }

    fn value_type(&self, id: u64) -> Option<ParameterValueType> {
        Some(match self.get(id)?.current()? {
            ParameterValue::Numeric(value) => ParameterValueType::Numeric(value.dimension),
            ParameterValue::Text(_) => ParameterValueType::Text,
            ParameterValue::Boolean(_) => ParameterValueType::Boolean,
        })
    }

    fn require_convertible(&self, id: u64) -> Result<(), String> {
        let state = self.require_record(id).map_err(|cause| cause.to_string())?;
        let state = &state.state;
        let name = &state.name;
        if state.kind != USER_PARAM || state.built_in {
            return Err(format!(
                "{name}: only a user parameter can have a different type of value"
            ));
        }
        let choices = state.choices.expressions.as_ref();
        if choices.is_some_and(|choices| !choices.is_empty()) {
            return Err(format!(
                "{name} has a list of values; clear the list before you change the type"
            ));
        }
        Ok(())
    }

    /// The value as the user writes it, without the quotes of a text.
    fn written_value(&self, id: u64) -> String {
        let state = &self.records[&id].state;
        match &state.last_good_value {
            Some(ParameterValue::Text(text)) => text.clone(),
            _ => state.source.clone(),
        }
    }

    /// A constant keeps its number and gets the unit of the new type. An equation stays as it is.
    fn numeric_record(
        &self,
        id: u64,
        dimension: Dimension,
    ) -> Result<ParameterRecord<u64>, String> {
        let source = self.written_value(id);
        let refuse = |cause: &dyn Display| {
            let name = &self.records[&id].state.name;
            format!("{name}: {source:?} is not a number or an equation: {cause}")
        };
        let written = Expression::parse(&source, &self.units).map_err(|cause| refuse(&cause))?;
        let source = self.qualify_authored(&self.without_unit(id, &source, &written), dimension);
        let expression = Expression::parse(&source, &self.units).map_err(|cause| refuse(&cause))?;
        let name = &self.records[&id].state.name;
        Ok(self.build_formula_record(name, USER_PARAM, expression, None))
    }

    /// The number of a constant in the unit of the document; an equation or a text stays.
    fn without_unit(&self, id: u64, source: &str, written: &Expression) -> String {
        let constant = written.evaluate().ok();
        let number = constant.filter(|_| self.records[&id].formula.is_some());
        match number {
            Some(value) => plain_number(self.units.to_preferred(value)),
            None => source.to_owned(),
        }
    }

    fn text_record(&self, id: u64) -> ParameterRecord<u64> {
        let text = self.written_value(id);
        self.literal_record(id, quote_text(&text), ParameterValue::Text(text))
    }

    fn boolean_record(&self, id: u64) -> Result<ParameterRecord<u64>, String> {
        let written = self.written_value(id);
        let value = written.trim().to_lowercase().parse::<bool>().map_err(|_| {
            let name = &self.records[&id].state.name;
            format!("{name}: {written:?} is not a true or false value; expected true or false")
        })?;
        Ok(self.literal_record(id, value.to_string(), ParameterValue::Boolean(value)))
    }

    fn literal_record(
        &self,
        id: u64,
        source: String,
        value: ParameterValue,
    ) -> ParameterRecord<u64> {
        let name = &self.records[&id].state.name;
        let mut record = ParameterRecord::new(name, USER_PARAM, source);
        record.state.last_good_value = Some(value);
        record
    }

    /// The notes stay. A tolerance does not, because it is a size in the old unit.
    fn replace_record(
        &mut self,
        id: u64,
        mut record: ParameterRecord<u64>,
    ) -> Result<(), ParameterError<u64>> {
        let old = &self.records[&id].state;
        record.state.annotations = old.annotations.clone();
        record.state.renamed = old.renamed;
        record.state.disabled_actions = old.disabled_actions;
        self.records.insert(id, record);
        self.graph.replace_drivers(id, &[])?;
        self.changed.insert(id);
        self.rebind(id)
    }

    fn require_type(&self, id: u64, target: ParameterValueType) -> Result<(), String> {
        let ParameterValueType::Numeric(expected) = target else {
            return Ok(());
        };
        let state = &self.records[&id].state;
        match state.current_value().map(|value| value.dimension) {
            Some(found) if found != expected => Err(format!(
                "{} = {}: the equation has the unit type {}; expected {}",
                state.name,
                state.source,
                category_name(found),
                category_name(expected)
            )),
            _ => Ok(()),
        }
    }
}

/// A conversion of units changes the last bits of a number, and the user must not see them.
fn plain_number(value: f64) -> String {
    let text = format!("{value:.10}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
#[path = "value_type_tests.rs"]
mod tests;
