// SPDX-License-Identifier: GPL-2.0-only

//! The options of a request become the fields that the user changes in the panel (#4405).

use super::{
    fields::RequestFields,
    option_report::option_value,
    option_table::{OptionForm, ReadFields, rows_of},
};
use crate::{
    PartDocument,
    features::wire_helpers::wire_err,
    locators::{
        Locator, LocatorKind, LocatorOptions,
        comb_options::{INVERT, is_on},
        continuity::PERSISTENCE,
        list_field::ISO_CURVATURE,
        number_field::{CURVATURE_VALUE, NumberField},
        panel::{PREFIX, TEXT},
        surface_curve_panel::curvature_per_mm,
    },
    tolerances::SINGULARITY_TOL,
    vec3::normalize,
};
use oblikovati_api::wire;
use oblikovati_foundation::DomainError;
use serde_json::{Map, Value};

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// The options that a request gives, by their names.
pub(super) struct GivenOptions(Map<String, Value>);

impl GivenOptions {
    pub(super) fn new(options: Option<Box<wire::LocatorOptions>>) -> Result<Self, DomainError> {
        let Some(options) = options else {
            return Ok(Self(Map::new()));
        };
        match serde_json::to_value(options) {
            Ok(Value::Object(given)) => Ok(Self(given)),
            other => Err(wire_err(format!("options {other:?}"), "an object")),
        }
    }

    /// Change the options of `locator`. An option without an effect on this locator is refused.
    pub(super) fn apply(
        mut self,
        doc: &PartDocument,
        locator: &mut Locator,
    ) -> Result<(), DomainError> {
        self.keep_curvature_value(locator);
        let mut view = DOWN;
        for (name, form) in rows_of(locator.kind) {
            let Some(value) = self.0.get(*name) else {
                continue;
            };
            let entry = OptionEntry { name, value };
            if let OptionForm::Projection = form {
                view = entry.direction()?;
            }
            locator.options = entry.changed(doc, form, (&locator.options, view))?;
        }
        self.refuse_unread(doc, locator)
    }

    /// The unit of the value depends on the type, thus a new type alone must not change the value.
    fn keep_curvature_value(&mut self, locator: &Locator) {
        let has_new_type = self.0.contains_key("curvatureType");
        if locator.kind == LocatorKind::CurvatureCurves && has_new_type {
            let present = option_value(&OptionForm::Curvature, locator);
            if let Some(present) = present {
                self.0.entry("curvatureValue").or_insert(present);
            }
        }
    }

    fn refuse_unread(&self, doc: &PartDocument, locator: &Locator) -> Result<(), DomainError> {
        let read = ReadFields::of(locator, doc.parameters().units());
        let known: Vec<_> = rows_of(locator.kind)
            .filter(|(_, form)| read.has(form))
            .map(|(name, _)| *name)
            .collect();
        let unread = self
            .0
            .iter()
            .find(|(name, _)| !known.contains(&name.as_str()));
        let Some((name, value)) = unread else {
            return Ok(());
        };
        let subject = format!("options.{name} {value} of a {:?}", locator.kind.word());
        let expected = format!("an option that it reads now: {}", known.join(", "));
        Err(wire_err(subject, expected))
    }
}

/// One option of a request.
struct OptionEntry<'a> {
    name: &'a str,
    value: &'a Value,
}

impl OptionEntry<'_> {
    fn subject(&self) -> String {
        format!("options.{} {}", self.name, self.value)
    }

    fn refused(&self, expected: impl std::fmt::Display) -> DomainError {
        wire_err(self.subject(), expected)
    }

    /// The `present` options with this one.
    fn changed(
        &self,
        doc: &PartDocument,
        form: &OptionForm,
        (present, view): (&LocatorOptions, [f64; 3]),
    ) -> Result<LocatorOptions, DomainError> {
        let mut fields = RequestFields::new(doc);
        self.fill(&mut fields, form, present)?;
        let units = doc.parameters().units();
        let next = present.clone().with(&fields.into_fields(), view, units);
        next.map_err(|cause| self.refused(cause))
    }

    fn fill(
        &self,
        fields: &mut RequestFields<'_>,
        form: &OptionForm,
        present: &LocatorOptions,
    ) -> Result<(), DomainError> {
        match form {
            OptionForm::Projection => fields.project(),
            OptionForm::Switch(id) => fields.switch(id, self.switch(id)?),
            OptionForm::Prefix => fields.switch(PREFIX, self.toggle()?),
            OptionForm::Turn => self.turn(fields, present)?,
            OptionForm::Text => fields.words(TEXT, self.text()?),
            OptionForm::Word(list, words) => fields.choose(list, list.options[self.word(words)?]),
            OptionForm::Number(field) => self.number(fields, field)?,
            OptionForm::Curvature => self.curvature(fields, present)?,
            OptionForm::Range => fields.range(self.amounts()?),
            OptionForm::Triple(parts) => self.triple(fields, parts)?,
        }
        Ok(())
    }

    fn curvature(
        &self,
        fields: &mut RequestFields<'_>,
        present: &LocatorOptions,
    ) -> Result<(), DomainError> {
        let scale = curvature_per_mm(ISO_CURVATURE.of(present));
        fields.number(&CURVATURE_VALUE, (&self.subject(), self.amount()? * scale))
    }

    /// No tool ends after a request, thus the locator of a request always stays.
    fn switch(&self, id: &str) -> Result<bool, DomainError> {
        match self.toggle()? {
            false if id == PERSISTENCE => Err(self.refused("true: a request keeps its locator")),
            is_on => Ok(is_on),
        }
    }

    fn turn(
        &self,
        fields: &mut RequestFields<'_>,
        present: &LocatorOptions,
    ) -> Result<(), DomainError> {
        if self.toggle()? != is_on(present, INVERT) {
            fields.press(INVERT);
        }
        Ok(())
    }

    /// Text is an expression, and a number is in the working units.
    fn number(
        &self,
        fields: &mut RequestFields<'_>,
        field: &NumberField,
    ) -> Result<(), DomainError> {
        let name = format!("options.{}", self.name);
        match self.value.as_str() {
            Some(typed) if typed.trim().is_empty() => Err(self.refused("an expression")),
            Some(typed) => fields.measure(field, (&name, typed)),
            None => fields.number(field, (&self.subject(), self.amount()?)),
        }
    }

    fn triple(
        &self,
        fields: &mut RequestFields<'_>,
        parts: &[&NumberField; 3],
    ) -> Result<(), DomainError> {
        for (field, amount) in parts.iter().zip(self.amounts::<3>()?) {
            fields.number(field, (&self.subject(), amount))?;
        }
        Ok(())
    }

    fn direction(&self) -> Result<[f64; 3], DomainError> {
        let found = normalize(self.amounts()?, SINGULARITY_TOL);
        found.ok_or_else(|| self.refused("a direction with a length"))
    }

    fn toggle(&self) -> Result<bool, DomainError> {
        let found = self.value.as_bool();
        found.ok_or_else(|| self.refused("true or false"))
    }

    fn text(&self) -> Result<&str, DomainError> {
        self.value.as_str().ok_or_else(|| self.refused("a text"))
    }

    fn word(&self, words: &[&str]) -> Result<usize, DomainError> {
        let found = words.iter().position(|word| self.value == *word);
        found.ok_or_else(|| self.refused(words.join(", ")))
    }

    fn amount(&self) -> Result<f64, DomainError> {
        self.value.as_f64().ok_or_else(|| self.refused("a number"))
    }

    fn amounts<const N: usize>(&self) -> Result<[f64; N], DomainError> {
        let all = self.value.as_array().into_iter().flatten();
        let amounts: Option<Vec<f64>> = all.map(Value::as_f64).collect();
        let amounts = amounts.and_then(|amounts| amounts.try_into().ok());
        amounts.ok_or_else(|| self.refused(format!("{N} numbers")))
    }
}
