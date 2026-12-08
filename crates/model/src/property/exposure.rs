// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::parameter::{CollectionSettings, ParameterCollection, ParameterValue};
use oblikovati_api::types::VariantValue;
use std::{collections::BTreeSet, fmt};

/// Parameter-backed property exposure operations on [`DocumentProperties`].
pub trait DocumentPropertyExposure {
    /// Copy a parameter's typed value into its user-defined property.
    /// Example: `properties.expose_parameter(&parameters, width_id)?;`.
    fn expose_parameter<Id: Copy + Ord + fmt::Debug>(
        &mut self,
        parameters: &ParameterCollection<Id>,
        id: Id,
    ) -> Result<(), PropertyError>;

    /// Refresh exported parameters and remove obsolete owned projections atomically.
    /// Example: `properties.sync_exposed_parameters(&parameters)?;`.
    fn sync_exposed_parameters<Id: Copy + Ord + fmt::Debug>(
        &mut self,
        parameters: &ParameterCollection<Id>,
    ) -> Result<(), PropertyError>;

    /// Synchronize exported standard-tolerance custom text properties (`PartLinTol*`, `PartAngTol*`).
    /// Example: `properties.sync_standard_tolerance_properties(parameters.settings())?;`.
    fn sync_standard_tolerance_properties(
        &mut self,
        settings: &CollectionSettings,
    ) -> Result<(), PropertyError>;
}

impl DocumentPropertyExposure for DocumentProperties {
    fn expose_parameter<Id: Copy + Ord + fmt::Debug>(
        &mut self,
        parameters: &ParameterCollection<Id>,
        id: Id,
    ) -> Result<(), PropertyError> {
        let parameter = parameters.get(id).ok_or_else(|| {
            PropertyError::new(format!("parameter {id:?}: expected an existing parameter"))
        })?;
        let value = match parameter.current() {
            Some(ParameterValue::Text(value)) => VariantValue::String(value.clone()),
            Some(ParameterValue::Boolean(value)) => VariantValue::Boolean(*value),
            _ => parameter
                .custom_property
                .format_numeric(
                    parameters
                        .model_value(id)
                        .map_err(|error| PropertyError::new(error.to_string()))?,
                    parameters.units(),
                )
                .map_err(|error| {
                    PropertyError::new(format!("parameter {:?}: {error}", parameter.name))
                })?,
        };
        self.put(USER_DEFINED, &parameter.name, value)?;
        let _ = self.set_from_parameter(USER_DEFINED, &parameter.name, parameter.name.clone());
        Ok(())
    }

    fn sync_exposed_parameters<Id: Copy + Ord + fmt::Debug>(
        &mut self,
        parameters: &ParameterCollection<Id>,
    ) -> Result<(), PropertyError> {
        let selected: Vec<Id> = parameters
            .ids()
            .iter()
            .copied()
            .filter(|id| {
                parameters
                    .get(*id)
                    .expect("owned parameter")
                    .annotations
                    .exposed_as_property
            })
            .collect();
        let names: BTreeSet<&str> = selected
            .iter()
            .map(|id| {
                parameters
                    .get(*id)
                    .expect("selected parameter")
                    .name
                    .as_str()
            })
            .collect();
        let mut candidate = self.clone();
        candidate.retain_parameter_properties(&names);
        for id in selected {
            let parameter = parameters.get(id).expect("selected parameter");
            if parameter.current().is_none() {
                // #3659: a stale property must not block publication of failed parameter health.
                candidate.remove(USER_DEFINED, &parameter.name);
                continue;
            }
            candidate.expose_parameter(parameters, id)?;
        }
        *self = candidate;
        Ok(())
    }

    fn sync_standard_tolerance_properties(
        &mut self,
        settings: &CollectionSettings,
    ) -> Result<(), PropertyError> {
        let mut candidate = self.clone();
        candidate.retain_in_set(USER_DEFINED, |property| {
            !property.name.starts_with("PartLinTol") && !property.name.starts_with("PartAngTol")
        });
        if settings.export_standard_tolerances {
            for row in
                crate::parameter::parse_standard_tolerance_rows(&settings.linear_standard_tolerance)
            {
                let name = format!("PartLinTol{}", row.precision);
                candidate.put(USER_DEFINED, &name, VariantValue::String(row.tolerance))?;
            }
            for row in crate::parameter::parse_standard_tolerance_rows(
                &settings.angular_standard_tolerance,
            ) {
                let name = format!("PartAngTol{}", row.precision);
                candidate.put(USER_DEFINED, &name, VariantValue::String(row.tolerance))?;
            }
        }
        *self = candidate;
        Ok(())
    }
}
