// SPDX-License-Identifier: GPL-2.0-only
//! Edits of the Parameters editor that change more than one value or that need a clear refusal.

use super::*;
use crate::wire::ParameterWireService;
use oblikovati_api::{
    Error,
    wire::{
        CustomPropertyFormatInfo, ParameterImportArgs, ParameterImportResult, ParameterUpdateArgs,
    },
};
use oblikovati_foundation::{Dimension, category_name};

impl ParameterCollection<u64> {
    /// Do an edit, and refuse it when a parameter that had a value then has none: an unknown
    /// name, a cycle, or units that do not go together. Drop the collection after a refusal.
    /// Example: `sheet.edit_healthy(|sheet| sheet.insert_quantity(id, "w", "2 * h", length))?`.
    pub fn edit_healthy<T>(
        &mut self,
        edit: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        let before: BTreeSet<u64> = self.failures().into_iter().map(|(id, _)| id).collect();
        let done = edit(self)?;
        let mut new = self.failures().into_iter();
        let failed = new.find(|(id, _)| !before.contains(id));
        failed.map_or(Ok(done), |(_, cause)| Err(cause))
    }

    /// Change an equation, a text, or a choice; the refusal names the parameters of a cycle.
    /// Example: `sheet.edit_source(id, "2 * width")?`.
    pub fn edit_source(&mut self, id: u64, source: &str) -> Result<(), String> {
        self.edit_healthy(|sheet| {
            sheet
                .set_source(id, source)
                .map_err(|cause| sheet.explain_cycle(&cause, source))
        })
    }

    fn explain_cycle(&self, cause: &ParameterError<u64>, source: &str) -> String {
        let ParameterError::Dependency(DependencyError::Cycle { id, driver }) = cause else {
            return cause.to_string();
        };
        let name = |id: &u64| self.get(*id).map_or_else(String::new, |it| it.name.clone());
        let (own, driver) = (name(id), name(driver));
        format!("{own} = {source}: {driver} already uses {own}, thus {own} cannot use {driver}")
    }

    fn failures(&self) -> Vec<(u64, String)> {
        let states = self.order.iter().map(|id| (*id, &self.records[id].state));
        let failed = states.filter_map(|(id, state)| match &state.health {
            ParameterHealth::Healthy => None,
            ParameterHealth::Failed(cause) => {
                Some((id, format!("{} = {}: {cause}", state.name, state.source)))
            }
        });
        failed.collect()
    }

    /// Add a user parameter whose value must have the unit type `dimension`.
    /// Example: `sheet.insert_quantity(id, "width", "20", Dimension::Length)?` is 20 mm.
    pub fn insert_quantity(
        &mut self,
        id: u64,
        name: &str,
        source: &str,
        dimension: Dimension,
    ) -> Result<(), String> {
        self.insert_authored_expression(id, name, USER_PARAM, source, dimension)
            .map_err(|cause| cause.to_string())?;
        let found = self.get(id).and_then(ParameterState::current_value);
        match found.map(|quantity| quantity.dimension) {
            Some(found) if found != dimension => Err(format!(
                "{name}: the value {source:?} has the unit type {}; expected {}",
                category_name(found),
                category_name(dimension)
            )),
            _ => Ok(()),
        }
    }

    /// Delete a parameter that nothing reads. The refusal names the readers.
    /// Example: `sheet.delete_unused(width)?`.
    pub fn delete_unused(&mut self, id: u64) -> Result<(), String> {
        let name = self.get(id).map(|state| state.name.clone());
        self.remove(id).map_err(|cause| match (cause, name) {
            (ParameterError::InUse { readers, .. }, Some(name)) => {
                format!(
                    "{name} is not deleted: it is used by {}",
                    readers.join(", ")
                )
            }
            (cause, _) => cause.to_string(),
        })
    }

    /// Set how an exported parameter is written as a custom property.
    /// Example: `sheet.edit_property_format(id, format)?`.
    pub fn edit_property_format(
        &mut self,
        id: u64,
        format: CustomPropertyFormatInfo,
    ) -> Result<(), Error> {
        let request = ParameterUpdateArgs {
            name: ParameterWireService::state(self, id)?.name.clone(),
            custom_property_format: Some(Box::new(format)),
            ..Default::default()
        };
        ParameterWireService::update(self, request).map(|_| ())
    }

    /// Write the parameters as an XML file; example: `sheet.to_xml(true)?` for the key ones.
    pub fn to_xml(&self, key_only: bool) -> Result<String, Error> {
        ParameterWireService::export_file(self, key_only)
    }

    /// Add and change the parameters of an XML file. `last_id` is the last used identity.
    /// Example: `sheet.read_xml(&mut last_id, xml)?.added`.
    pub fn read_xml(
        &mut self,
        last_id: &mut u64,
        xml: String,
    ) -> Result<ParameterImportResult, Error> {
        let mut allocate = || {
            *last_id += 1;
            Ok(*last_id)
        };
        ParameterWireService::import(self, &mut allocate, ParameterImportArgs { xml })
    }
}

#[cfg(test)]
#[path = "editor_edits_tests.rs"]
mod tests;
