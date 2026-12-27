// SPDX-License-Identifier: GPL-2.0-only
//! The document properties that show the value of a parameter (#4423).
//!
//! Such a property is not stored: it is read from its parameter each time, thus it can never have
//! an old value, and an undo step changes the two together.

use super::{ParameterCollection, ParameterState, ParameterValue};
use oblikovati_api::types::VariantValue;
use oblikovati_foundation::{DocumentProperties, PropertyError, USER_DEFINED};
use std::fmt::Debug;

impl<Id: Copy + Debug + Ord> ParameterCollection<Id> {
    /// The properties of `own` and one user-defined property for each exposed parameter. The
    /// parameter wins over an own property with its name. A parameter without a value gives none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentProperties, UnitsOfMeasure};
    /// use oblikovati_parameters::ParameterSheet;
    /// let sheet = ParameterSheet::new(UnitsOfMeasure::default());
    /// let own = DocumentProperties::default();
    /// assert_eq!(sheet.with_exposed_properties(&own).unwrap(), own);
    /// ```
    pub fn with_exposed_properties(
        &self,
        own: &DocumentProperties,
    ) -> Result<DocumentProperties, PropertyError> {
        let mut shown = own.clone();
        self.remove_exposed_properties(&mut shown);
        for (id, state) in self.exposed_parameters() {
            if state.current().is_none() {
                continue;
            }
            let value = self.property_value(id, state)?;
            shown.put(USER_DEFINED, &state.name, value)?;
            shown.set_from_parameter(USER_DEFINED, &state.name, state.name.clone());
        }
        Ok(shown)
    }

    /// Remove the copies of parameter values that a saved file has for its other readers.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentProperties, UnitsOfMeasure};
    /// use oblikovati_parameters::ParameterSheet;
    /// let mut read = DocumentProperties::default();
    /// ParameterSheet::new(UnitsOfMeasure::default()).remove_exposed_properties(&mut read);
    /// ```
    pub fn remove_exposed_properties(&self, properties: &mut DocumentProperties) {
        for (_, state) in self.exposed_parameters() {
            properties.remove(USER_DEFINED, &state.name);
        }
    }

    fn exposed_parameters(&self) -> impl Iterator<Item = (Id, &ParameterState<Id>)> {
        let all = self
            .ids()
            .iter()
            .filter_map(|id| Some((*id, self.get(*id)?)));
        all.filter(|(_, state)| state.annotations.exposed_as_property)
    }

    fn property_value(
        &self,
        id: Id,
        state: &ParameterState<Id>,
    ) -> Result<VariantValue, PropertyError> {
        match state.current() {
            Some(ParameterValue::Text(text)) => return Ok(VariantValue::String(text.clone())),
            Some(ParameterValue::Boolean(on)) => return Ok(VariantValue::Boolean(*on)),
            _ => {}
        }
        let refused = |cause: String| {
            let name = &state.name;
            PropertyError::new(format!("property of parameter {name:?}: {cause}"))
        };
        let value = self.model_value(id);
        let value = value.map_err(|cause| refused(cause.to_string()))?;
        let text = state.custom_property.format_numeric(value, self.units());
        text.map_err(|cause| refused(cause.to_string()))
    }
}
