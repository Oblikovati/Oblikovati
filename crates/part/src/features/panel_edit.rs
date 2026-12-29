// SPDX-License-Identifier: GPL-2.0-only
//! Change a feature from the values of its property panel.
//!
//! An edit makes the feature again at its place in the history, through the same request as a new
//! feature. So a panel has one meaning for each of its fields (#4308).
use super::{
    PartFeatureKind, PartFeatureSlice, body_name,
    field::FieldBlueprint,
    linked_args::{adopt_parameters, remove_parameters},
    list_field::change_sizes,
    spec::InitialPanelValues,
    spec_for,
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError, Quantity, UnitsOfMeasure};

/// The relative difference that a unit conversion of twelve digits can make.
const SAME_NUMBER: f64 = 1e-10; // tol:display digits of a panel value

impl PartFeatureSlice {
    /// Change the feature `id` to the values of its panel.
    ///
    /// Values that did not change keep the feature as it is, and the reply is `false`. The edit
    /// refuses a feature that has inputs which the panel cannot show, because it would lose them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let id = DatumFeatureId(7);
    /// let edit = PartFeatureSlice::edit_from_panel(&mut doc, &mut eval, id, &Default::default());
    /// assert!(edit.is_err(), "the part has no feature 7");
    /// ```
    pub fn edit_from_panel(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        id: FeatureId,
        values: &InitialPanelValues,
    ) -> Result<bool, DomainError> {
        let (slice, shown) = shown_values(doc, id)?;
        let command = spec_for(slice.kind()).meta.command_id;
        let named = with_shown(&shown, values);
        let mut merged = named.clone();
        merged.remove(body_name::FIELD);
        if merged == shown {
            return body_name::store(doc, eval, (command, id), &named);
        }
        slice.apply_panel_replacement(doc, eval, id, &shown, &merged)?;
        body_name::store(doc, eval, (command, id), &named)?;
        Ok(true)
    }

    fn apply_panel_replacement(
        &self,
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        id: FeatureId,
        shown: &InitialPanelValues,
        merged: &InitialPanelValues,
    ) -> Result<(), DomainError> {
        if require_result(doc, eval, id).is_ok() {
            self.require_complete(doc, eval, id, shown)?;
        }
        let (copy, changed) = self.rebuild(doc, eval, id, merged)?;
        replace_checked(doc, eval, id, &copy, changed)
    }

    /// Refuse a feature that is not the same after its panel values make it again.
    pub(crate) fn require_complete(
        &self,
        doc: &PartDocument,
        eval: &mut PartEvaluationService,
        id: FeatureId,
        shown: &InitialPanelValues,
    ) -> Result<(), DomainError> {
        let command = spec_for(self.kind()).meta.command_id;
        let subject = format!("{command} edit of feature {}", id.0);
        let expected = "a feature whose inputs are all in its panel; use the API for this one";
        let again = self.rebuild(doc, eval, id, shown);
        let again = again.map_err(|cause| wire_err(&subject, format!("{expected} ({cause})")))?;
        let (_, again) = again;
        let current = definition(doc, id)?;
        match same_definition(current, &again) {
            true => Ok(()),
            false => Err(wire_err(subject, expected)),
        }
    }

    /// Make the feature again in a copy of the part that stops before it, and give both.
    pub(super) fn rebuild(
        &self,
        doc: &PartDocument,
        eval: &mut PartEvaluationService,
        id: FeatureId,
        values: &InitialPanelValues,
    ) -> Result<(PartDocument, PartFeatureDefinition), DomainError> {
        let mut before = part_before(doc, id)?;
        self.create_from_panel(&mut before, eval, values)?;
        let mut made = before.features().features().iter();
        let made = made.find(|feature| doc.features().get(feature.id()).is_err());
        let made = made.ok_or_else(|| wire_err("panel edit", "a request that makes a feature"))?;
        let definition = made.definition().clone();
        Ok((before, definition))
    }
}

fn authored_suppressed(def: &PartFeatureDefinition) -> Option<bool> {
    match def {
        PartFeatureDefinition::IMate(imate) => Some(imate.suppressed()),
        _ => None,
    }
}

fn replace_checked(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    copy: &PartDocument,
    changed: PartFeatureDefinition,
) -> Result<(), DomainError> {
    let before = definition(doc, id)?.clone();
    let added = adopt_parameters(doc, copy, &changed)?;
    let suppressed = authored_suppressed(&changed);
    doc.replace_feature(id, changed)?;
    if let Err(cause) = require_result(doc, eval, id) {
        doc.replace_feature(id, before)?;
        remove_parameters(doc, &added)?;
        return Err(cause);
    }
    suppressed.map_or(Ok(()), |flag| doc.set_suppressed(id, flag))
}

/// A copy of the part that stops before the feature.
pub(crate) fn part_before(doc: &PartDocument, id: FeatureId) -> Result<PartDocument, DomainError> {
    let features = doc.features().features();
    let position = features.iter().position(|feature| feature.id() == id);
    let mut before = doc.clone();
    before.set_end_of_part(position)?;
    Ok(before)
}

/// The slice of a feature, and the values that its panel shows before the user changes them.
pub(crate) fn shown_values(
    doc: &PartDocument,
    id: FeatureId,
) -> Result<(PartFeatureSlice, InitialPanelValues), DomainError> {
    let definition = definition(doc, id)?;
    let kind = PartFeatureKind::from_definition(definition);
    let kind = kind.ok_or_else(|| {
        wire_err(
            format!("edit of feature {}", id.0),
            "a feature with a panel",
        )
    })?;
    let mut shown = (spec_for(kind).hydrate_edit)(definition, doc);
    use_document_lengths(kind, &mut shown, doc.parameters().units());
    Ok((PartFeatureSlice::new(kind), shown))
}

fn format_cm_in_units(text: &str, units: &UnitsOfMeasure) -> Option<String> {
    let length = text.strip_suffix(" cm")?.parse().ok()?;
    units
        .format_precise(Quantity::new(length, Dimension::Length))
        .ok()
}

fn is_list_field(field: &FieldBlueprint) -> bool {
    matches!(
        field,
        FieldBlueprint::Rows { .. } | FieldBlueprint::Steps { .. }
    )
}

/// The features keep their lengths in centimeters. The user reads them in the unit of the part, as
/// the panel of a new feature shows them.
fn use_document_lengths(
    kind: PartFeatureKind,
    shown: &mut InitialPanelValues,
    units: &UnitsOfMeasure,
) {
    let convert = |text: &str| format_cm_in_units(text, units);
    for value in shown.values_mut() {
        if let PanelValue::Expression(text) = value {
            *text = convert(text).unwrap_or_else(|| text.clone());
        }
    }
    for field in spec_for(kind).sections.iter().flat_map(|it| it.fields) {
        if let Some(value) = shown.get_mut(field.id()).filter(|_| is_list_field(field)) {
            change_sizes(value, &convert);
        }
    }
}

fn definition(doc: &PartDocument, id: FeatureId) -> Result<&PartFeatureDefinition, DomainError> {
    let feature = doc.features().get(id);
    let feature = feature.map_err(|cause| wire_err(format!("edit of feature {}", id.0), cause))?;
    Ok(feature.definition())
}

/// A panel can send only the fields that the user changed.
fn with_shown(shown: &InitialPanelValues, values: &InitialPanelValues) -> InitialPanelValues {
    let mut merged = shown.clone();
    merged.extend(values.iter().map(|(id, value)| (id.clone(), value.clone())));
    merged
}

fn require_result(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
) -> Result<(), DomainError> {
    let failure = eval.evaluate(doc)?.feature_health_summary(id);
    match failure.is_empty() {
        true => Ok(()),
        false => Err(wire_err(format!("edit of feature {}", id.0), failure)),
    }
}

/// Compare two definitions, but accept the last digits of a number.
///
/// The debug text has each input of each kind of feature, so a new input cannot be forgotten here.
pub(crate) fn same_definition(left: &PartFeatureDefinition, right: &PartFeatureDefinition) -> bool {
    left == right || same_text(&format!("{left:?}"), &format!("{right:?}"))
}

fn same_text(left: &str, right: &str) -> bool {
    let is_separator = |c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '+' | '_'));
    let (left, right) = (left.split(is_separator), right.split(is_separator));
    left.clone().count() == right.clone().count() && left.zip(right).all(|(a, b)| same_word(a, b))
}

fn same_word(left: &str, right: &str) -> bool {
    match (left.parse::<f64>(), right.parse::<f64>()) {
        (Ok(a), Ok(b)) => (a - b).abs() <= SAME_NUMBER * a.abs().max(b.abs()).max(1.0),
        _ => left == right,
    }
}
