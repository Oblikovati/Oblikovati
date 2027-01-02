// SPDX-License-Identifier: GPL-2.0-only
//! The model parameters that a feature made for its own sizes (#4432).
//!
//! A new feature stores `1 in` as a parameter, for example `d0`. A panel shows the expression of
//! that parameter, and an edit of the size changes the expression. Thus `d0` keeps its name and all
//! that reads it, also the columns of a model-state table.
use super::{
    PartFeatureKind, list_field::change_sizes, panel_edit::same_number,
    pattern_occurrences::step_lists, spec::InitialPanelValues, wire_helpers::wire_err,
};
use crate::{document::PartDocument, feature::FeatureId};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

struct OwnSize {
    id: u64,
    source: String,
    dimension: Dimension,
}

/// The parameters by name, with the expressions that they had when this value was made.
pub(crate) struct OwnSizes(BTreeMap<String, OwnSize>);

impl OwnSizes {
    pub(crate) fn of(doc: &PartDocument, feature: FeatureId) -> Self {
        let sizes = doc.size_parameters(feature).into_iter();
        let sizes = sizes.filter_map(|id| {
            let state = doc.parameters().get(id)?;
            let size = OwnSize {
                id,
                source: state.source.clone(),
                dimension: state.current_value()?.dimension,
            };
            Some((state.name.clone(), size))
        });
        Self(sizes.collect())
    }

    pub(crate) fn identities(&self) -> BTreeSet<u64> {
        self.0.values().map(|size| size.id).collect()
    }

    fn source(&self, name: &str) -> Option<String> {
        self.0.get(name).map(|size| size.source.clone())
    }

    /// The values that the user sees: the expression of a size, and not the name `d0`.
    pub(crate) fn shown(&self, linked: &InitialPanelValues) -> InitialPanelValues {
        let mut shown = linked.clone();
        for value in shown.values_mut() {
            match value {
                PanelValue::Expression(text) => {
                    *text = self.source(text).unwrap_or_else(|| text.clone());
                }
                PanelValue::Text(text) if is_list(text) => {
                    change_sizes(value, &|name| self.source(name));
                }
                _ => {}
            }
        }
        shown
    }

    /// Give the sizes that the user changed to their parameters, and put the names back.
    pub(crate) fn take_values(
        &self,
        doc: &mut PartDocument,
        kind: PartFeatureKind,
        linked: &InitialPanelValues,
        edited: &mut InitialPanelValues,
    ) -> Result<(), DomainError> {
        let (steps, mut linked) = (step_lists(kind).collect::<Vec<_>>(), linked.clone());
        // The panel shows the fields of one step; the list has the sizes of all steps.
        for (id, spec) in &steps {
            spec.store_active(id, &mut linked);
            spec.store_active(id, edited);
            linked.retain(|field, _| !spec.fields.contains(&field.as_str()));
        }
        self.take_fields(doc, &linked, edited)?;
        for (id, spec) in steps {
            spec.show_stored(id, edited);
        }
        Ok(())
    }

    fn take_fields(
        &self,
        doc: &mut PartDocument,
        linked: &InitialPanelValues,
        edited: &mut InitialPanelValues,
    ) -> Result<(), DomainError> {
        for (id, value) in edited {
            match (linked.get(id), &mut *value) {
                (Some(PanelValue::Expression(name)), PanelValue::Expression(text)) => {
                    self.take_text(doc, name, text)?;
                }
                (Some(PanelValue::Text(names)), PanelValue::Text(text)) if is_list(names) => {
                    self.take_list(doc, names, text)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn take_text(
        &self,
        doc: &mut PartDocument,
        name: &str,
        text: &mut String,
    ) -> Result<(), DomainError> {
        let mut size = json!(text);
        self.take_size(doc, name, &mut size)?;
        size.as_str().unwrap_or_default().clone_into(text);
        Ok(())
    }

    fn take_list(
        &self,
        doc: &mut PartDocument,
        names: &str,
        text: &mut String,
    ) -> Result<(), DomainError> {
        let read = |text: &str| serde_json::from_str::<Value>(text);
        if let (Ok(names), Ok(mut sizes)) = (read(names), read(text)) {
            self.take_arguments(doc, &names, &mut sizes)?;
            *text = sizes.to_string();
        }
        Ok(())
    }

    /// As [`Self::take_values`], for the arguments of a request.
    pub(crate) fn take_arguments(
        &self,
        doc: &mut PartDocument,
        linked: &Value,
        edited: &mut Value,
    ) -> Result<(), DomainError> {
        match (linked, edited) {
            (Value::String(name), edited) => self.take_size(doc, name, edited),
            (Value::Array(before), Value::Array(after)) => {
                let mut rows = before.iter().zip(after);
                rows.try_for_each(|(before, after)| self.take_arguments(doc, before, after))
            }
            (Value::Object(before), Value::Object(after)) => {
                let both = after.iter_mut();
                let mut both = both.filter_map(|(key, after)| Some((before.get(key)?, after)));
                both.try_for_each(|(before, after)| self.take_arguments(doc, before, after))
            }
            _ => Ok(()),
        }
    }

    fn take_size(
        &self,
        doc: &mut PartDocument,
        name: &str,
        edited: &mut Value,
    ) -> Result<(), DomainError> {
        let Some(size) = self.0.get(name) else {
            return Ok(());
        };
        let Some(text) = size.text(doc, edited) else {
            return Ok(());
        };
        if text != name && text != size.source {
            doc.set_parameter_expression(name, &text)?;
        }
        *edited = json!(name);
        Ok(())
    }

    pub(crate) fn expression(&self, name: &str) -> Option<(u64, &str)> {
        self.0.get(name).map(|size| (size.id, size.source.as_str()))
    }

    /// Change the parameter `name` to a value of `features.edit`.
    pub(crate) fn set_scalar(
        &self,
        doc: &mut PartDocument,
        name: &str,
        value: &str,
    ) -> Result<(), DomainError> {
        let given = value
            .parse::<f64>()
            .map_or_else(|_| json!(value), |number| json!(number));
        let size = self.0.get(name);
        let text = size.and_then(|size| size.text(doc, &given));
        let text = text.ok_or_else(|| {
            let expected = "an expression with the unit of this size, for example \"40 mm\"";
            wire_err(format!("scalar edit of {name}: {value:?}"), expected)
        })?;
        doc.set_parameter_expression(name, &text).map(drop)
    }

    /// Give `doc` the expressions that an edit set in `copy`.
    pub(crate) fn follow(
        &self,
        doc: &mut PartDocument,
        copy: &PartDocument,
    ) -> Result<(), DomainError> {
        for (name, size) in &self.0 {
            if let Some(state) = copy.parameters().get(size.id) {
                set_source(doc, name, size.id, &state.source)?;
            }
        }
        Ok(())
    }

    /// Give the parameters the expressions that they had before an edit.
    pub(crate) fn restore(&self, doc: &mut PartDocument) -> Result<(), DomainError> {
        let mut sizes = self.0.iter();
        sizes.try_for_each(|(name, size)| set_source(doc, name, size.id, &size.source))
    }

    /// The own parameter that gives scalar `index` of `features.get` its value, with no change.
    ///
    /// The value of the scalar must be that of the parameter, before and after a trial change.
    pub(crate) fn driver_of(
        &self,
        doc: &PartDocument,
        read: &dyn Fn(&ParameterSheet) -> Option<f64>,
    ) -> Option<&str> {
        let mut sizes = self.0.iter();
        let found = sizes.find(|(_, size)| size.drives(doc, read) == Some(true));
        found.map(|(name, _)| name.as_str())
    }
}

impl OwnSize {
    fn drives(
        &self,
        doc: &PartDocument,
        read: &dyn Fn(&ParameterSheet) -> Option<f64>,
    ) -> Option<bool> {
        let mut trial = doc.parameters().clone();
        let value = self.number(&trial)?;
        if !same_number(read(&trial)?, value) {
            return Some(false);
        }
        let other = self.dimension_text(2.0 * value + 1.0);
        trial.set_expression(self.id, &other).ok()?;
        Some(same_number(read(&trial)?, self.number(&trial)?))
    }

    /// The expression in an edited argument; nothing when it is not a size of this kind.
    fn text(&self, doc: &PartDocument, edited: &Value) -> Option<String> {
        if let Some(number) = edited.as_f64() {
            return Some(self.dimension_text(number));
        }
        let text = edited.as_str()?.trim();
        if doc.parameters().find(text).is_some() {
            return Some(text.to_owned());
        }
        let text = doc.parameters().qualify_authored(text, self.dimension);
        let value = doc.parameters().evaluate_expression(&text).ok()?;
        (value.dimension == self.dimension).then_some(text)
    }

    /// A number of the API is in centimeters or in degrees.
    fn dimension_text(&self, number: f64) -> String {
        let unit = if self.dimension == Dimension::Angle {
            "deg"
        } else {
            "cm"
        };
        format!("{number} {unit}")
    }

    /// The value in the unit of [`Self::dimension_text`].
    fn number(&self, sheet: &ParameterSheet) -> Option<f64> {
        let value = sheet.get(self.id)?.current_value()?;
        Some(match value.dimension {
            Dimension::Angle => value.value.to_degrees(),
            _ => value.value,
        })
    }
}

fn set_source(
    doc: &mut PartDocument,
    name: &str,
    id: u64,
    source: &str,
) -> Result<(), DomainError> {
    let current = doc.parameters().get(id);
    if current.is_none_or(|state| state.source == source) {
        return Ok(());
    }
    doc.set_parameter_expression(name, source).map(drop)
}

/// The value of a table or of a list of steps is a JSON text.
fn is_list(text: &str) -> bool {
    text.starts_with(['[', '{'])
}

#[cfg(test)]
#[path = "own_sizes_tests.rs"]
mod tests;
