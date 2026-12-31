// SPDX-License-Identifier: GPL-2.0-only
//! The text of the label of a measured value (#4405).

use super::{Locator, measurement::LocatorValue};
use oblikovati_foundation::{Quantity, UnitsOfMeasure};

impl LocatorValue {
    /// The value in the units of the document. A star tells that a different place is as near.
    pub(crate) fn text(&self, units: &UnitsOfMeasure, locator: &Locator) -> String {
        let number = self.number_text(units);
        let star = if self.is_tie { " *" } else { "" };
        if locator.options.show_prefix {
            return format!("{}: {number}{star}", self.name);
        }
        format!("{number}{star}")
    }

    fn number_text(&self, units: &UnitsOfMeasure) -> String {
        let Some(amount) = self.amount else {
            return "infinity".into();
        };
        let quantity = Quantity::new(amount, self.dimension);
        let shown = units.display_rounded_expression(quantity);
        shown.unwrap_or_else(|cause| cause.to_string())
    }
}
