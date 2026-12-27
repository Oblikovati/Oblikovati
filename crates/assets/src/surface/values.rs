// SPDX-License-Identifier: GPL-2.0-only
//! The values that a user gave to the fields of one description.

use super::schema::{CUSTOM, Field, Kind, Range, Rule, Section, Switch};
use oblikovati_command_core::SurfaceValue;
use std::collections::BTreeMap;

/// One saved value. The order of the variants is the order in which a reader tries them.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(untagged)]
pub(super) enum Stored {
    Flag(bool),
    Number(f64),
    Color([u8; 3]),
    Text(String),
}

/// Values by field; a field that the user did not change is absent.
pub(super) type StoredValues = BTreeMap<String, Stored>;

/// A description together with the values of the user.
#[derive(Clone, Copy)]
pub(super) struct Values<'a> {
    pub(super) sections: &'static [Section],
    pub(super) stored: &'a StoredValues,
}

pub(super) fn find_field(sections: &'static [Section], id: &str) -> Option<&'static Field> {
    let mut fields = sections.iter().flat_map(|section| section.fields);
    fields.find(|field| field.id == id)
}

pub(super) fn preset_name(id: &str) -> String {
    format!("{id}/name")
}

impl Values<'_> {
    fn kind(&self, id: &str) -> Option<Kind> {
        find_field(self.sections, id).map(|field| field.kind)
    }

    /// The number of a field; `None` when this description has no such field.
    pub(super) fn number(&self, id: &str) -> Option<f64> {
        let (Kind::Number(range) | Kind::Preset(_, _, range)) = self.kind(id)? else {
            return None;
        };
        match self.stored.get(id) {
            Some(Stored::Number(value)) => Some(*value),
            _ => Some(range.first),
        }
    }

    pub(super) fn color(&self, id: &str) -> Option<[u8; 3]> {
        let Kind::Color(first) = self.kind(id)? else {
            return None;
        };
        match self.stored.get(id) {
            Some(Stored::Color(value)) => Some(*value),
            _ => Some(first),
        }
    }

    /// The choice of a list, or the name of a preset number.
    pub(super) fn choice(&self, id: &str) -> Option<&str> {
        let (key, first) = match self.kind(id)? {
            Kind::Choice(_, first) => (id.to_owned(), first),
            Kind::Preset(_, first, _) => (preset_name(id), first),
            _ => return None,
        };
        match self.stored.get(&key) {
            Some(Stored::Text(value)) => Some(value),
            _ => Some(first),
        }
    }

    pub(super) fn flag(&self, id: &str) -> bool {
        match (self.stored.get(id), self.kind(id)) {
            (Some(Stored::Flag(value)), _) => *value,
            (None, Some(Kind::Flag(first))) => first,
            _ => false,
        }
    }

    /// The state of a check box in a header; `None` when the header has none.
    pub(super) fn switch(&self, section: &Section) -> Option<bool> {
        match (section.switch, self.stored.get(section.id)) {
            (Switch::Absent, _) => None,
            (_, Some(Stored::Flag(value))) => Some(*value),
            (first, _) => Some(first == Switch::On),
        }
    }

    /// Does the section with this identity have an effect?
    pub(super) fn is_on(&self, id: &str) -> bool {
        let mut sections = self.sections.iter();
        let found = sections.find(|section| section.id == id);
        found.is_some_and(|section| self.switch(section) != Some(false))
    }

    pub(super) fn shows(&self, field: &Field) -> bool {
        match field.rule {
            Rule::ShownFor(id, wanted) => self.choice(id).is_some_and(|it| wanted.contains(&it)),
            Rule::ShownWhen(id) => self.flag(id),
            Rule::Always | Rule::GrayFor(..) | Rule::NeedsImage(_) => true,
        }
    }
}

/// Check a value against its field and give the entries to save.
pub(super) fn accept(field: &Field, value: SurfaceValue) -> Result<StoredValues, String> {
    if let Kind::Preset(names, _, range) = field.kind {
        return accept_preset(field, names, range, value);
    }
    let stored = match (field.kind, value) {
        (Kind::Choice(options, _), SurfaceValue::Choice(name)) => {
            require_option(field, &name, options.contains(&name.as_str()))?;
            Stored::Text(name)
        }
        (Kind::Color(_), SurfaceValue::Color(color)) => Stored::Color(color),
        (Kind::Flag(_), SurfaceValue::Flag(flag)) => Stored::Flag(flag),
        (Kind::Number(range), SurfaceValue::Number(n)) => Stored::Number(inside(field, range, n)?),
        (_, value) => return Err(wrong_value(field, &value)),
    };
    Ok(StoredValues::from([(field.id.into(), stored)]))
}

fn accept_preset(
    field: &Field,
    names: &[(&str, f64)],
    range: Range,
    value: SurfaceValue,
) -> Result<StoredValues, String> {
    let name = preset_name(field.id);
    match value {
        // The number stays when the user selects Custom.
        SurfaceValue::Choice(chosen) if chosen == CUSTOM => {
            Ok(StoredValues::from([(name, Stored::Text(chosen))]))
        }
        SurfaceValue::Choice(chosen) => accept_preset_choice(field, names, range, name, chosen),
        SurfaceValue::Number(number) => accept_preset_number(field, range, name, number),
        value => Err(wrong_value(field, &value)),
    }
}

fn accept_preset_number(
    field: &Field,
    range: Range,
    name: String,
    number: f64,
) -> Result<StoredValues, String> {
    let number = Stored::Number(inside(field, range, number)?);
    Ok(StoredValues::from([
        (field.id.to_owned(), number),
        (name, Stored::Text(CUSTOM.into())),
    ]))
}

fn accept_preset_choice(
    field: &Field,
    names: &[(&str, f64)],
    range: Range,
    name: String,
    chosen: String,
) -> Result<StoredValues, String> {
    let known = names.iter().find(|(preset, _)| *preset == chosen);
    require_option(field, &chosen, known.is_some())?;
    let number = known.map_or(range.first, |(_, number)| *number);
    Ok(StoredValues::from([
        (field.id.to_owned(), Stored::Number(number)),
        (name, Stored::Text(chosen)),
    ]))
}

fn require_option(field: &Field, name: &str, is_known: bool) -> Result<(), String> {
    if is_known {
        return Ok(());
    }
    Err(format!(
        "appearance field {:?} got {name:?}: expected one of its options",
        field.id
    ))
}

fn inside(field: &Field, range: Range, number: f64) -> Result<f64, String> {
    if !number.is_finite() {
        return Err(format!(
            "appearance field {:?} got {number}: expected a finite number",
            field.id
        ));
    }
    Ok(number.clamp(range.least, range.most))
}

pub(super) fn wrong_value(field: &Field, value: &SurfaceValue) -> String {
    let kind = match field.kind {
        Kind::Choice(..) => "an option",
        Kind::Color(_) => "a color",
        Kind::Number(_) => "a number",
        Kind::Preset(..) => "a preset name or a number",
        Kind::Flag(_) => "a flag",
        Kind::Ramp => "no value, because it only shows the colors",
        Kind::Image(_) => "a picture or the name of a texture",
    };
    let id = field.id;
    format!("appearance field {id:?} got {value:?}: expected {kind}")
}
