// SPDX-License-Identifier: GPL-2.0-only
//! The lists of the Format Text window for the value that the user can put into a text: the type,
//! the source, the name, and the number of decimal places (#4434, #4429).

use oblikovati_gui::GuiTextChoice;

const SHEET_KIND: &str = "Sheet Properties";
const KINDS: [&str; 9] = [
    "Parameters - Model",
    "Parameters - Finish",
    "Parameters - User",
    "Standard Properties",
    "Drawing Properties",
    SHEET_KIND,
    "Piping Style",
    "Physical Properties - Model",
    "Sheet Metal Properties",
];
const PARAMETER_KINDS: &str = "Parameters";
/// The names of the numbers of decimal places, from zero.
const PRECISIONS: [&str; 9] = [
    "0",
    "1.1",
    "2.12",
    "3.123",
    "4.1234",
    "5.12345",
    "6.123456",
    "7.1234567",
    "8.12345678",
];
const START_DIGITS: u8 = 3;

/// A name, its value as the list shows it, and what goes into the text.
pub(in crate::runtime::shell_actions) type TextValue = [String; 3];

/// The value that the user selected for the text.
pub(in crate::runtime::shell_actions) struct ValueSource {
    pub kind: &'static str,
    /// The name of the selected property or parameter; empty when none is selected.
    pub name: String,
    pub digits: u8,
}

impl Default for ValueSource {
    fn default() -> Self {
        Self {
            kind: KINDS[0],
            name: String::new(),
            digits: START_DIGITS,
        }
    }
}

impl ValueSource {
    pub(super) fn of_sheet() -> Self {
        Self {
            kind: SHEET_KIND,
            ..Self::default()
        }
    }

    /// Take an option of one of these lists; `false` for a list of a different part of the window.
    pub(in crate::runtime::shell_actions) fn choose(
        &mut self,
        id: &str,
        option: &str,
    ) -> Result<bool, String> {
        match id {
            "kind" => self.choose_kind(option)?,
            "source" => {}
            "name" => {
                let name = option.split(" = ").next();
                name.unwrap_or_default().clone_into(&mut self.name);
            }
            "precision" => self.choose_precision(option)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn choose_kind(&mut self, option: &str) -> Result<(), String> {
        let kind = KINDS.into_iter().find(|kind| *kind == option);
        self.kind =
            kind.ok_or_else(|| format!("Type: expected one of {KINDS:?}, got {option:?}"))?;
        self.name.clear();
        Ok(())
    }

    fn choose_precision(&mut self, option: &str) -> Result<(), String> {
        let digits = PRECISIONS.iter().position(|name| *name == option);
        let digits = digits
            .ok_or_else(|| format!("Precision: expected one of {PRECISIONS:?}, got {option:?}"))?;
        self.digits = digits as u8;
        Ok(())
    }

    fn is_parameter(&self) -> bool {
        self.kind.starts_with(PARAMETER_KINDS)
    }

    /// What Insert puts into the text; empty when no value is selected.
    pub(in crate::runtime::shell_actions) fn inserted(&self, values: &[TextValue]) -> String {
        let selected = values.iter().find(|[name, ..]| *name == self.name);
        selected.map_or_else(String::new, |[.., inserted]| inserted.clone())
    }

    pub(in crate::runtime::shell_actions) fn lists(
        &self,
        source: Option<String>,
        values: &[TextValue],
    ) -> Vec<GuiTextChoice> {
        let source = source.unwrap_or_default();
        let sources = [source.clone()].into_iter().filter(|name| !name.is_empty());
        let kinds = KINDS.map(str::to_owned).into();
        vec![
            text_choice("kind", "Type", kinds, self.kind.to_owned()),
            text_choice("source", "Source", sources.collect(), source.clone()),
            self.names(values),
            self.precisions(),
        ]
    }

    /// Only a parameter has decimal places.
    fn precisions(&self) -> GuiTextChoice {
        let (options, selected) = match self.is_parameter() {
            true => (
                PRECISIONS.map(str::to_owned).into(),
                PRECISIONS[usize::from(self.digits)],
            ),
            false => (Vec::new(), ""),
        };
        text_choice("precision", "Precision", options, selected.to_owned())
    }

    /// The names of the properties; the row of a parameter also tells its value.
    fn names(&self, values: &[TextValue]) -> GuiTextChoice {
        let is_parameter = self.is_parameter();
        let names = values.iter().map(|[name, value, _]| match is_parameter {
            true => format!("{name} = {value}"),
            false => name.clone(),
        });
        let names: Vec<String> = names.collect();
        let selected = values.iter().position(|[name, ..]| *name == self.name);
        let selected = selected.map_or_else(String::new, |index| names[index].clone());
        let label = ["Property", "Parameter"][usize::from(is_parameter)];
        text_choice("name", label, names, selected)
    }
}

pub(in crate::runtime::shell_actions) const fn text_choice(
    id: &'static str,
    label: &'static str,
    options: Vec<String>,
    selected: String,
) -> GuiTextChoice {
    GuiTextChoice {
        id,
        label,
        options,
        selected,
    }
}

#[cfg(test)]
#[path = "text_sources_tests.rs"]
mod tests;
