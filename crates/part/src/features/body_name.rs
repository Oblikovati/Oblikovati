// SPDX-License-Identifier: GPL-2.0-only
//! The name of the body that a feature makes, as a field of the panel of the feature (#4424, #4425).
use super::{
    PartFeatureSlice, field::NEW_SOLID, panel_edit::shown_values, shown_fields::is_shown,
    spec::InitialPanelValues,
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::FeatureId,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;

/// The body name is not an input of the feature: the part keeps it with the key of the body.
pub(crate) const FIELD: &str = "body_name";

fn is_surface_output(command: &str, values: &InitialPanelValues) -> bool {
    values.get("surface") == Some(&PanelValue::Toggle(true))
        || (command == super::thicken_offset::COMMAND
            && values.get(super::thicken_offset::OUTPUT)
                == Some(&PanelValue::Choice(super::thicken_offset::SURFACE.into())))
}

/// True when the values of a panel ask for a body that no other body takes in.
pub(crate) fn makes_body(command: &str, values: &InitialPanelValues) -> bool {
    if is_surface_output(command, values) {
        return true;
    }
    if command == super::thicken_offset::COMMAND {
        return values.get(super::thicken_offset::OUTPUT)
            == Some(&PanelValue::Choice(NEW_SOLID.into()));
    }
    match values.get("boolean") {
        Some(PanelValue::Choice(operation)) => operation == NEW_SOLID,
        // The Extrude panel starts with "Join"; the other panels start with a new body.
        _ => command != super::extrude::COMMAND,
    }
}

/// The name of a body that the user did not name. A surface is not a solid (#4377), and thus the
/// solids and the surfaces have their own numbers (#4401). `index` is the place of the body in the
/// part, or the number of its bodies for the next one.
fn numbered(part: &EvaluatedPart, index: i64, is_solid: bool) -> String {
    let before = usize::try_from(index).unwrap_or(0);
    let bodies = part.evaluation().ordered_bodies().take(before);
    let same = bodies.filter(|body| body.is_surface() != is_solid).count();
    let kind = if is_solid { "Solid" } else { "Srf" };
    format!("{kind}{}", same + 1)
}

/// The name of a body that the user did not name: the one in its file, else a number. `key` is the
/// reference key of the body, and `index` is its place in the part.
pub(super) fn default_name(part: &EvaluatedPart, key: &str, index: i64, is_solid: bool) -> String {
    let in_file = part.evaluation().file_body_name(key).map(str::to_owned);
    in_file.unwrap_or_else(|| numbered(part, index, is_solid))
}

fn is_numbered(name: &str) -> bool {
    let number = name
        .strip_prefix("Solid")
        .or_else(|| name.strip_prefix("Srf"));
    number.is_some_and(|number| number.parse::<usize>().is_ok())
}

impl PartFeatureSlice {
    /// The panel field with the name of the body that a feature makes.
    pub const BODY_NAME: &'static str = FIELD;

    /// The name that the panel of `command` must show now, or nothing when it shows the correct
    /// one. `target` is the feature that the panel edits. A name that the user typed stays.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let panel = ("Create.Revolve", None);
    /// let name = PartFeatureSlice::shown_body_name(&doc, &part, panel, &Default::default());
    /// assert_eq!(name.as_deref(), Some("Solid1"));
    /// ```
    pub fn shown_body_name(
        doc: &PartDocument,
        part: &EvaluatedPart,
        (command, target): (&str, Option<FeatureId>),
        values: &InitialPanelValues,
    ) -> Option<String> {
        if !is_shown(command, FIELD, values) {
            return None;
        }
        let shown = shown_name_text(values);
        let own = target.and_then(|id| own_body_name(doc, part, command, id));
        let is_surface = is_surface_output(command, values);
        let name = resolve_shown_name(part, is_surface, own, shown)?;
        (name != shown).then_some(name)
    }
}

fn shown_name_text(values: &InitialPanelValues) -> &str {
    match values.get(FIELD) {
        Some(PanelValue::Text(name)) => name.trim(),
        _ => "",
    }
}

fn resolve_shown_name(
    part: &EvaluatedPart,
    is_surface: bool,
    own: Option<String>,
    shown: &str,
) -> Option<String> {
    match own {
        Some(own) if shown.is_empty() => Some(own),
        _ if !shown.is_empty() && !is_numbered(shown) => None,
        Some(own) => Some(own),
        None => {
            let next = part.evaluation().ordered_bodies().count() as i64;
            Some(numbered(part, next, !is_surface))
        }
    }
}

/// The name of the body that the feature has now. A feature that changes a different body has none.
fn own_body_name(
    doc: &PartDocument,
    part: &EvaluatedPart,
    command: &str,
    id: FeatureId,
) -> Option<String> {
    let (_, before) = shown_values(doc, id).ok()?;
    if !makes_body(command, &before) {
        return None;
    }
    let rows = PartFeatureSlice::body_rows(doc, part).ok()?;
    let row = rows.into_iter().find(|row| row.feature_id == id.0);
    row.map(|row| row.name)
}

/// Give the body of the feature `id` the name in the panel. The reply is `true` for a new name.
pub(super) fn store(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (command, id): (&str, FeatureId),
    values: &InitialPanelValues,
) -> Result<bool, DomainError> {
    let name = shown_name_text(values);
    if name.is_empty() || !is_shown(command, FIELD, values) {
        return Ok(false);
    }
    let part = eval.evaluate(doc)?;
    let mut rows = PartFeatureSlice::body_rows(doc, &part)?.into_iter();
    let Some(row) = rows.find(|row| row.feature_id == id.0 && row.name != name) else {
        return Ok(false);
    };
    doc.set_body_name(row.key, name);
    Ok(true)
}

#[cfg(test)]
#[path = "body_name_tests.rs"]
mod tests;
