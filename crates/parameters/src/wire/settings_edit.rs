// SPDX-License-Identifier: GPL-2.0-only

use crate::parameter::{ParameterCollection, parse_dimension_display};
use oblikovati_api::{
    Error,
    wire::{ParameterSettingsInfo, ParameterSettingsUpdateArgs},
};

impl ParameterCollection<u64> {
    /// Read the dimension settings of the document in the form of the API.
    ///
    /// # Example
    /// ```
    /// use oblikovati_parameters::ParameterSheet;
    /// let sheet = ParameterSheet::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// let settings = sheet.settings_info().unwrap();
    /// assert_eq!(settings.dimension_display_type, "value");
    /// ```
    pub fn settings_info(&self) -> Result<ParameterSettingsInfo, String> {
        super::collection::settings(self).map_err(|cause| cause.0)
    }

    /// Replace all dimension settings of the document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_parameters::ParameterSheet;
    /// let mut sheet = ParameterSheet::new(oblikovati_foundation::UnitsOfMeasure::default());
    /// let mut settings = sheet.settings_info().unwrap();
    /// settings.dimension_display_type = "name".into();
    /// sheet.replace_settings(&settings).unwrap();
    /// assert_eq!(sheet.settings_info().unwrap(), settings);
    /// ```
    pub fn replace_settings(&mut self, settings: &ParameterSettingsInfo) -> Result<(), String> {
        apply(self, every_setting(settings.clone())).map_err(|cause| cause.0)
    }
}

fn every_setting(settings: ParameterSettingsInfo) -> ParameterSettingsUpdateArgs {
    let text = |value| Some(Box::new(value));
    ParameterSettingsUpdateArgs {
        linear_standard_tolerance: text(settings.linear_standard_tolerance),
        angular_standard_tolerance: text(settings.angular_standard_tolerance),
        use_standard_tolerances: Some(Box::new(settings.use_standard_tolerances)),
        export_standard_tolerances: Some(Box::new(settings.export_standard_tolerances)),
        linear_dimension_precision: Some(Box::new(settings.linear_dimension_precision)),
        angular_dimension_precision: Some(Box::new(settings.angular_dimension_precision)),
        dimension_display_type: text(settings.dimension_display_type),
        display_parameter_as_expression: Some(Box::new(settings.display_parameter_as_expression)),
    }
}

pub(super) fn apply(
    parameters: &mut ParameterCollection<u64>,
    request: ParameterSettingsUpdateArgs,
) -> Result<(), Error> {
    let mut s = parameters.settings().clone();
    assign_tolerance_settings(&mut s, &request);
    assign_display_settings(&mut s, &request);
    if let Some(name) = request.dimension_display_type {
        s.dimension_display_type = parse_dimension_display(&name).ok_or_else(|| {
            Error(format!(
                "dimension display {name:?}: expected value, name, expression, tolerance, or preciseValue"
            ))
        })?;
    }
    parameters.set_settings(s).map_err(|e| Error(e.to_string()))
}

fn assign_tolerance_settings(
    s: &mut crate::parameter::CollectionSettings,
    r: &ParameterSettingsUpdateArgs,
) {
    assign_ref(
        &mut s.linear_standard_tolerance,
        &r.linear_standard_tolerance,
    );
    assign_ref(
        &mut s.angular_standard_tolerance,
        &r.angular_standard_tolerance,
    );
    assign_ref(&mut s.use_standard_tolerances, &r.use_standard_tolerances);
    assign_ref(
        &mut s.export_standard_tolerances,
        &r.export_standard_tolerances,
    );
}

fn assign_display_settings(
    s: &mut crate::parameter::CollectionSettings,
    r: &ParameterSettingsUpdateArgs,
) {
    assign_ref(
        &mut s.display_parameter_as_expression,
        &r.display_parameter_as_expression,
    );
    assign_ref(
        &mut s.linear_dimension_precision,
        &r.linear_dimension_precision,
    );
    assign_ref(
        &mut s.angular_dimension_precision,
        &r.angular_dimension_precision,
    );
}

fn assign_ref<T: Clone>(target: &mut T, value: &Option<Box<T>>) {
    if let Some(value) = value {
        *target = (**value).clone();
    }
}

pub(super) fn assign<T>(target: &mut T, value: Option<Box<T>>) {
    if let Some(value) = value {
        *target = *value;
    }
}
