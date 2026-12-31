// SPDX-License-Identifier: GPL-2.0-only
//! The texts of the open sketch, and the live values that a text can show (#4429).

use super::super::sheet_tools::text_sources::{TextValue, ValueSource};
use super::content::{TextContent, digits_of, file_name_source, parameter_source};
use crate::runtime::DesktopRuntime;
use oblikovati_api::types::{SKETCH_TEXT_FIELD_FILE_NAME, SketchTextField, USER_PARAM};
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};
use oblikovati_workspace::{DocumentFiles, OpenDocument, ParameterSheet};
use std::path::Path;

const MODEL: &str = "Parameters - Model";
const USER: &str = "Parameters - User";
const STANDARD: &str = "Standard Properties";
const FILE_NAME: &str = "FILENAME";
/// The digits of a length in a field of the window.
const LENGTH_DIGITS: u8 = 2;

pub(super) fn shown_length(value: f64, units: &UnitsOfMeasure) -> String {
    shown_fixed((value, Dimension::Length), LENGTH_DIGITS, units)
}

/// A value with a fixed number of digits, in the unit of the document.
pub(super) fn shown_fixed(
    (value, dimension): (f64, Dimension),
    digits: u8,
    units: &UnitsOfMeasure,
) -> String {
    let number = units.format_fixed_value(Quantity { value, dimension }, digits);
    let number = number.unwrap_or_else(|_| value.to_string());
    format!("{number} {}", units.preferred_name(dimension))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn text_units(&self) -> UnitsOfMeasure {
        let sheet = self.text_parameters();
        sheet.map_or_else(UnitsOfMeasure::default, |sheet| sheet.units().clone())
    }

    fn text_parameters(&self) -> Option<&ParameterSheet> {
        self.workspace.active_document()?.parameters()
    }

    /// The first text among these entities; the point at the place of a text stands for it.
    pub(super) fn text_of_entities(&self, mut entities: impl Iterator<Item = u64>) -> Option<u64> {
        let part = self.workspace.active_document()?.as_part()?;
        let sketch = part.document().sketches().get(self.active_sketch()?).ok()?;
        // A text on a curve shares its anchor with the curve, thus a click there is for the curve.
        let texts = sketch.geometry().texts().iter();
        let texts: Vec<_> = texts.filter(|text| text.geometry_path.is_none()).collect();
        entities.find_map(|entity| {
            let mut texts = texts.iter();
            let text = texts.find(|text| [text.id.0, text.anchor.0].contains(&entity));
            text.map(|text| text.id.0)
        })
    }

    pub(super) fn stored_text(&self, text: u64) -> Result<TextContent, String> {
        let missing = || format!("text {text}: expected a text of the open sketch");
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches());
        let sketch = sketches.zip(self.active_sketch());
        let sketch = sketch.and_then(|(all, id)| all.get(id).ok());
        let mut texts = sketch.ok_or_else(missing)?.geometry().texts().iter();
        let found = texts.find(|it| it.id.0 == text).ok_or_else(missing)?;
        let mut style = found.style.clone();
        for field in style.linked_fields.iter_mut().flatten() {
            let mut bindings = found.parameter_bindings.iter();
            let binding = bindings.find(|binding| binding.at == field.at);
            let name = binding.and_then(|it| self.parameter_name(it.parameter_id));
            field.parameter = name.unwrap_or_else(|| std::mem::take(&mut field.parameter));
        }
        Ok(TextContent::read(&style, |field| self.shown_field(field)))
    }

    /// A parameter can have a new name since a text got it.
    fn parameter_name(&self, id: u64) -> Option<String> {
        let state = self.text_parameters()?.get(id)?;
        Some(state.name.clone())
    }

    /// The letters that a live value shows now.
    fn shown_field(&self, field: &SketchTextField) -> String {
        if field.kind == SKETCH_TEXT_FIELD_FILE_NAME {
            return self.shown_file_name();
        }
        let sheet = self.text_parameters();
        let value = sheet.and_then(|sheet| {
            let quantity = sheet.get(sheet.find(&field.parameter)?)?.current_value()?;
            let units = sheet.units();
            units.format_fixed_value(quantity, digits_of(field)).ok()
        });
        value.unwrap_or_else(|| format!("<{}>", field.parameter))
    }

    fn shown_file_name(&self) -> String {
        let document = self.workspace.active_document();
        document.map(file_name).unwrap_or_default()
    }

    /// The source and the values of the selected type; no source when the document has none.
    pub(super) fn sketch_text_values(
        &self,
        source: &ValueSource,
    ) -> (Option<String>, Vec<TextValue>) {
        let model = self.workspace.active_document();
        let model = model.map(|document| document.display_name().to_owned());
        match source.kind {
            MODEL => (model, self.parameter_values(false, source.digits)),
            USER => (model, self.parameter_values(true, source.digits)),
            STANDARD => {
                let name = self.shown_file_name();
                (model, vec![[FILE_NAME.to_owned(), name.clone(), name]])
            }
            _ => (None, Vec::new()),
        }
    }

    fn parameter_values(&self, wants_user: bool, digits: u8) -> Vec<TextValue> {
        let Some(sheet) = self.text_parameters() else {
            return Vec::new();
        };
        let states = sheet.ids().iter().filter_map(|id| sheet.get(*id));
        let wanted = states.filter(|state| (state.kind == USER_PARAM) == wants_user);
        // A parameter without a number has no letters for a text.
        let values = wanted.filter_map(|state| {
            let (units, quantity) = (sheet.units(), state.current_value()?);
            let shown = units.format_value(quantity).ok()?;
            let inserted = units.format_fixed_value(quantity, digits).ok()?;
            Some([state.name.clone(), shown, inserted])
        });
        values.collect()
    }

    /// The text by which the window keeps the source of the value that Insert puts in.
    pub(super) fn inserted_source(&self, source: &ValueSource) -> String {
        match (source.name.as_str(), source.kind) {
            ("", _) => String::new(),
            (_, STANDARD) => file_name_source(),
            (name, _) => parameter_source(name, source.digits),
        }
    }
}

fn file_name(document: &OpenDocument) -> String {
    let path = document.path().and_then(Path::file_name);
    let name = path.map(|name| name.to_string_lossy().into_owned());
    name.unwrap_or_else(|| document.display_name().to_owned())
}
