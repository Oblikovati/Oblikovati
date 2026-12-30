// SPDX-License-Identifier: GPL-2.0-only
//! The document properties of the active model state (#4432).
//!
//! The document holds the values of the active member only. The table holds the values of all
//! members, thus each change of the active member reads the document first.

use super::{PartDocument, model_states::selected_member_ids, validation_err};
use crate::model_state::{
    ModelStateMembers, ModelStatePropertyBase, ModelStatePropertyTable, ModelStatePropertyValue,
};
use oblikovati_api::types::{ModelStatePropertyKey, Variant};
use oblikovati_foundation::{DocumentProperties, DomainError, FeatureReadKey, same_metadata_value};
use std::collections::BTreeMap;

impl PartDocument {
    /// The value of a document property, or nothing when the part does not have it.
    pub(crate) fn property_variant(&self, key: &ModelStatePropertyKey) -> Option<Variant> {
        changed_value(&self.base.metadata().properties, key, None)
    }

    /// The members, with the property values that the user typed for the active one.
    pub(crate) fn members_with_live_properties(&self) -> Result<ModelStateMembers, DomainError> {
        let mut members = self.extras.model_states.clone();
        let table = live_table(&members, &self.base.metadata().properties);
        members.set_property_table(table).map_err(refused)?;
        Ok(members)
    }

    /// Keep the property values of the active member before a different member becomes active.
    pub(crate) fn keep_live_properties(&mut self) -> Result<(), DomainError> {
        if !self.extras.model_states.property_table().bases().is_empty() {
            self.extras.model_states = self.members_with_live_properties()?;
        }
        Ok(())
    }

    /// Write the property values of the active member into the document.
    pub(super) fn project_active_properties(&mut self) -> Result<(), DomainError> {
        let members = &self.extras.model_states;
        let active = members.active().map_or(1, |member| member.id);
        let table = members.property_table();
        let properties = &mut self.base.metadata_mut().properties;
        for key in table.bases().iter().map(|base| &base.property) {
            let Some(value) = table.effective_value(active, key) else {
                properties.remove(&key.set, &key.name);
                continue;
            };
            let written = properties.put(&key.set, &key.name, value.value.clone());
            written.map_err(refused)?;
        }
        Ok(())
    }

    /// The feature of each model parameter: the first one that reads it.
    pub(crate) fn parameter_features(&self) -> BTreeMap<u64, u64> {
        let mut owners = BTreeMap::new();
        for feature in self.features.features() {
            for key in feature.definition().reads().keys() {
                if let FeatureReadKey::Parameter(parameter) = key {
                    owners.entry(*parameter).or_insert(feature.id().0);
                }
            }
        }
        owners
    }
}

fn refused(cause: impl std::fmt::Display) -> DomainError {
    validation_err("model-state property", cause)
}

/// The value in the document, if it is not the one that the table has.
fn changed_value(
    properties: &DocumentProperties,
    key: &ModelStatePropertyKey,
    stored: Option<&Variant>,
) -> Option<Variant> {
    let property = properties.get(&key.set, &key.name)?;
    if stored.is_some_and(|stored| same_metadata_value(&stored.value, &property.value)) {
        return None;
    }
    Some(Variant {
        value: property.value.clone(),
        unit: String::new(),
    })
}

/// The table with a new value for each property that differs from the value of the active member.
fn live_table(
    members: &ModelStateMembers,
    properties: &DocumentProperties,
) -> ModelStatePropertyTable {
    let (table, bases) = (members.property_table(), members.property_table().bases());
    let active = members.active().map_or(1, |member| member.id);
    let selected = selected_member_ids(members, active);
    let mut values = table.values().to_vec();
    for ModelStatePropertyBase { property: key, .. } in bases {
        if let Some(live) = changed_value(properties, key, table.effective_value(active, key)) {
            values.retain(|value| value.property != *key || !selected.contains(&value.member));
            values.extend(
                selected
                    .iter()
                    .map(|&member| property_value(member, key, &live)),
            );
        }
    }
    ModelStatePropertyTable::new(Vec::new(), values).with_bases(bases.to_vec())
}

fn property_value(
    member: u64,
    key: &ModelStatePropertyKey,
    value: &Variant,
) -> ModelStatePropertyValue {
    ModelStatePropertyValue {
        member,
        property: key.clone(),
        value: value.clone(),
    }
}
