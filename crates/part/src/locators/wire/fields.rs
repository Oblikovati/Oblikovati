// SPDX-License-Identifier: GPL-2.0-only
//! The options of a request as the fields of a panel (#4405).
//!
//! Thus a request has the same limits as the window. A value that the window does not take is refused
//! with its name.

use crate::{
    PartDocument,
    features::wire_helpers::wire_err,
    locators::{
        LocatorOptions,
        list_field::ListField,
        number_field::NumberField,
        panel::{END, MODE, PROJECTED, START},
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError, Quantity};

/// The fields that a request fills.
pub(super) struct RequestFields<'a> {
    doc: &'a PartDocument,
    fields: Vec<(String, PanelValue)>,
}

/// The `meaning` of a `given` word; an empty word has the first one.
pub(super) fn word_of<T: Copy>(
    name: &str,
    given: &str,
    words: &[(&str, T)],
) -> Result<T, DomainError> {
    if given.is_empty() {
        return Ok(words[0].1);
    }
    let found = words.iter().find(|(word, _)| *word == given);
    found.map(|(_, meaning)| *meaning).ok_or_else(|| {
        let known: Vec<&str> = words.iter().map(|(word, _)| *word).collect();
        wire_err(format!("{name} {given:?}"), known.join(", "))
    })
}

impl<'a> RequestFields<'a> {
    pub(super) fn new(doc: &'a PartDocument) -> Self {
        Self {
            doc,
            fields: Vec::new(),
        }
    }

    pub(super) fn switch(&mut self, id: &str, is_on: bool) {
        self.fields.push((id.to_owned(), PanelValue::Toggle(is_on)));
    }

    pub(super) fn choose(&mut self, list: &ListField, option: &str) {
        let option = PanelValue::Choice(option.to_owned());
        self.fields.push((list.id.to_owned(), option));
    }

    /// The expression `typed` of the option `name`. An empty one keeps the usual value, and a number
    /// without a unit has the unit of the document.
    pub(super) fn measure(
        &mut self,
        field: &NumberField,
        (name, typed): (&str, &str),
    ) -> Result<(), DomainError> {
        if typed.trim().is_empty() {
            return Ok(());
        }
        let subject = format!("{name} {typed:?}");
        let value = self.evaluated(field.dimension, (&subject, typed.trim()))?;
        self.number(field, (&subject, value))
    }

    /// A `value` in the working units: cm, radians, or a number.
    pub(super) fn number(
        &mut self,
        field: &NumberField,
        (subject, value): (&str, f64),
    ) -> Result<(), DomainError> {
        let value = PanelValue::Quantity(Quantity::new(value, field.dimension));
        let read = field.read(&value, self.doc.parameters().units());
        read.map_err(|cause| match cause {
            DomainError::Validation { expected, .. } => wire_err(subject, expected),
            other => other,
        })?;
        self.fields.push((field.id.to_owned(), value));
        Ok(())
    }

    fn evaluated(
        &self,
        wanted: Dimension,
        (subject, typed): (&str, &str),
    ) -> Result<f64, DomainError> {
        let found = self.doc.parameters().evaluate_expression(typed);
        let found = found.map_err(|cause| wire_err(subject, cause))?;
        match found.dimension {
            own if own == wanted => Ok(found.value),
            Dimension::Unitless => {
                let units = self.doc.parameters().units();
                Ok(units.from_preferred(found.value, wanted).value)
            }
            other => Err(wire_err(subject, format!("{wanted:?}, got {other:?}"))),
        }
    }

    /// A press of a button changes the switch that it has.
    pub(super) fn press(&mut self, id: &str) {
        self.fields.push((id.to_owned(), PanelValue::Toggle(true)));
    }

    /// The direction on which a value is projected is the view that the options get.
    pub(super) fn project(&mut self) {
        let mode = PanelValue::Choice(PROJECTED.to_owned());
        self.fields.push((MODE.to_owned(), mode));
    }

    /// The part from `start` to `end`. A range must be correct after each field, thus it opens first.
    pub(super) fn range(&mut self, [start, end]: [f64; 2]) {
        for (id, part) in [(START, 0.0), (END, end), (START, start)] {
            let part = Quantity::new(part, Dimension::Unitless);
            self.fields
                .push((id.to_owned(), PanelValue::Quantity(part)));
        }
    }

    pub(super) fn words(&mut self, id: &str, words: &str) {
        self.fields
            .push((id.to_owned(), PanelValue::Text(words.to_owned())));
    }

    pub(super) fn into_fields(self) -> Vec<(String, PanelValue)> {
        self.fields
    }

    pub(super) fn options(&self) -> Result<LocatorOptions, DomainError> {
        // Only the options of a measured value read the view.
        let view = [0.0, 0.0, -1.0];
        LocatorOptions::chosen(&self.fields, view, self.doc.parameters().units())
    }
}
