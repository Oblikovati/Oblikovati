// SPDX-License-Identifier: GPL-2.0-only
//! The text of the label of a measured value (#4405).

use super::{
    Locator, LocatorKind,
    measurement::{LocatorValue, ValueUnit},
    pick::amount_text,
};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

/// What an annotation shows until the user types its words.
const NEW_NOTE: &str = "Text";

impl LocatorValue {
    /// The value in the units of the document. A star tells that a different place is as near.
    pub(crate) fn text(&self, units: &UnitsOfMeasure, locator: &Locator) -> String {
        if locator.kind == LocatorKind::Annotation {
            let words = locator.options.text.as_str();
            return if words.is_empty() { NEW_NOTE } else { words }.to_owned();
        }
        if locator.options.show_prefix || locator.kind.has_named_values() {
            return self.named_text(units);
        }
        self.starred_number(units)
    }

    /// The text of the row in the browser, which always has the name of the value.
    pub(crate) fn row_text(&self, units: &UnitsOfMeasure, locator: &Locator) -> String {
        if locator.kind == LocatorKind::Annotation {
            return self.text(units, locator);
        }
        self.named_text(units)
    }

    fn named_text(&self, units: &UnitsOfMeasure) -> String {
        format!("{}: {}", self.name, self.starred_number(units))
    }

    fn starred_number(&self, units: &UnitsOfMeasure) -> String {
        let star = if self.is_tie { " *" } else { "" };
        format!("{}{star}", self.number_text(units))
    }

    fn number_text(&self, units: &UnitsOfMeasure) -> String {
        let Some(amount) = self.amount else {
            return "infinity".into();
        };
        match self.unit {
            ValueUnit::Length => amount_text(amount, Dimension::Length, units),
            ValueUnit::Angle => amount_text(amount, Dimension::Angle, units),
            ValueUnit::Percent => format!("{:.1} %", 100.0 * amount),
        }
    }
}
