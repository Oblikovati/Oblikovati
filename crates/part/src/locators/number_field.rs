// SPDX-License-Identifier: GPL-2.0-only
//! The numbers that a user types in the panel of a locator (#4405).

use super::{LocatorOptions, document::refused, pick::length_text};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};

/// A number with its usual value and its limits. A length is in centimeters.
pub(super) struct NumberField {
    pub(super) id: &'static str,
    label: &'static str,
    dimension: Dimension,
    usual: f64,
    limits: [f64; 2],
}

pub(super) const RADIUS: NumberField = NumberField {
    id: "checkRadius",
    label: "Check Radius",
    dimension: Dimension::Length,
    usual: 1.0,
    limits: [0.000_1, 1000.0], // tol:input-range — 0.001 mm to 10 m
};
pub(super) const SAMPLES: NumberField = NumberField {
    id: "samples",
    label: "Samples",
    dimension: Dimension::Unitless,
    usual: 10.0,
    limits: [2.0, 1000.0],
};

const FIELDS: [&NumberField; 2] = [&RADIUS, &SAMPLES];

/// The field with this identity in a panel; `None` for a field that has no number.
pub(super) fn number_field(id: &str) -> Option<&'static NumberField> {
    FIELDS.into_iter().find(|field| field.id == id)
}

impl NumberField {
    pub(super) fn of(&self, options: &LocatorOptions) -> f64 {
        options.numbers.get(self.id).copied().unwrap_or(self.usual)
    }

    pub(super) fn control(
        &self,
        options: &LocatorOptions,
        units: &UnitsOfMeasure,
    ) -> PanelControlSpec {
        PanelControlSpec::QuantityInput {
            id: self.id.into(),
            label: self.label.into(),
            dimension: self.dimension,
            expression: self.shown(self.of(options), units),
            parameter_menu: false,
        }
    }

    /// The row of the browser, such as "Check Radius: 10 mm".
    pub(super) fn row(&self, options: &LocatorOptions, units: &UnitsOfMeasure) -> String {
        format!("{}: {}", self.label, self.shown(self.of(options), units))
    }

    fn shown(&self, value: f64, units: &UnitsOfMeasure) -> String {
        match self.dimension {
            Dimension::Length => length_text(value, units),
            _ => value.to_string(),
        }
    }

    /// A number without a unit is in the unit of the document. A count is a whole number.
    pub(super) fn read(
        &self,
        typed: &PanelValue,
        units: &UnitsOfMeasure,
    ) -> Result<f64, DomainError> {
        let read = |text: &str| units.parse(text, self.dimension).ok().map(|it| it.value);
        let value = match typed {
            PanelValue::Expression(text) | PanelValue::Text(text) => read(text),
            PanelValue::Quantity(typed) => Some(typed.value),
            _ => None,
        };
        let [low, high] = self.limits;
        let is_whole = |it: &f64| self.dimension != Dimension::Unitless || it.fract() == 0.0;
        let value = value.filter(|it| (low..=high).contains(it) && is_whole(it));
        value.ok_or_else(|| {
            let limits = self.limits.map(|limit| self.shown(limit, units));
            let subject = format!("{} with {typed:?}", self.label);
            refused(subject, &format!("{} to {}", limits[0], limits[1]))
        })
    }
}
