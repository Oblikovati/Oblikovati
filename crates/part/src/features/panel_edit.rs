// SPDX-License-Identifier: GPL-2.0-only
//! Change a feature from the values of its property panel.
//!
//! An edit makes the feature again at its place in the history, through the same request as a new
//! feature. So a panel has one meaning for each of its fields (#4308).
use super::{
    PartFeatureKind, PartFeatureSlice, body_name,
    field::FieldBlueprint,
    linked_args::{SizeLinks, adopt_parameters, remove_parameters},
    list_field::change_sizes,
    own_sizes::OwnSizes,
    spec::InitialPanelValues,
    spec_for,
    surfacing_slices::{achieved, keypoint_curve, linked_sizes},
    ucs::own_items,
    wire_helpers::wire_err,
    work_plane::direction,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError, Quantity, UnitsOfMeasure};
use std::collections::BTreeSet;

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
        let values = &own_items(doc, values)?;
        let (slice, linked) = linked_values(doc, id)?;
        let shown = OwnSizes::of(doc, id).shown(&linked);
        let command = spec_for(slice.kind()).meta.command_id;
        let named = edited_values(slice.kind(), &shown, values);
        let mut merged = named.clone();
        merged.remove(body_name::FIELD);
        if merged == shown {
            return body_name::store(doc, eval, (command, id), &named);
        }
        slice.apply_panel_replacement(doc, eval, id, &linked, merged)?;
        body_name::store(doc, eval, (command, id), &named)?;
        Ok(true)
    }

    /// As [`Self::panel_refusal`], for the panel that changes the feature `id`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let id = DatumFeatureId(7);
    /// let refusal = PartFeatureSlice::edit_refusal(&mut doc, &mut eval, id, &Default::default());
    /// assert!(refusal.is_some(), "the part has no feature 7");
    /// ```
    pub fn edit_refusal(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        id: FeatureId,
        values: &InitialPanelValues,
    ) -> Option<DomainError> {
        let input = own_items(doc, values).and_then(|own| values_before(doc, id, &own));
        match input {
            Ok((slice, mut before, edited)) => slice.panel_refusal(&mut before, eval, &edited),
            Err(cause) => Some(cause),
        }
    }

    /// The parameter that the field `field` of the feature `id` reads; `None` for a plain value.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartFeatureSlice};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let parameter = PartFeatureSlice::field_parameter(&doc, DatumFeatureId(7), "distance");
    /// assert_eq!(parameter, None, "the part has no feature 7");
    /// ```
    pub fn field_parameter(doc: &PartDocument, id: FeatureId, field: &str) -> Option<u64> {
        let (_, linked) = linked_values(doc, id).ok()?;
        match linked.get(field)? {
            PanelValue::Expression(name) => doc.parameters().find(name),
            _ => None,
        }
    }

    /// Give each plain size of the feature `id` a parameter of its own, as a new feature has. A
    /// file from an older version has only the numbers, and a number has no tolerance.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let given = PartFeatureSlice::give_parameters(&mut doc, &mut eval, DatumFeatureId(7));
    /// assert!(given.is_err(), "the part has no feature 7");
    /// ```
    pub fn give_parameters(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        id: FeatureId,
    ) -> Result<(), DomainError> {
        let (slice, linked) = linked_values(doc, id)?;
        let mut shown = OwnSizes::of(doc, id).shown(&linked);
        shown.remove(body_name::FIELD);
        slice.apply_panel_replacement(doc, eval, id, &linked, shown)
    }

    fn apply_panel_replacement(
        &self,
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        id: FeatureId,
        linked: &InitialPanelValues,
        mut edited: InitialPanelValues,
    ) -> Result<(), DomainError> {
        if require_result(doc, eval, id).is_ok() {
            self.require_complete(doc, eval, id, linked)?;
        }
        let sizes = OwnSizes::of(doc, id);
        let mut copy = part_before(doc, id)?;
        sizes.take_values(&mut copy, self.kind(), linked, &mut edited)?;
        let changed = self.rebuild(&mut copy, eval, &edited, SizeLinks::Make)?;
        let changed = changed.with_curve_key_type_of(definition(doc, id)?);
        replace_checked(doc, eval, id, (&copy, &sizes), changed)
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
        let mut before = part_before(doc, id)?;
        let again = self.rebuild(&mut before, eval, shown, SizeLinks::Keep);
        let again = again.map_err(|cause| wire_err(&subject, format!("{expected} ({cause})")))?;
        let current = definition(doc, id)?;
        match same_definition(current, &again.with_curve_key_type_of(current)) {
            true => Ok(()),
            false => Err(wire_err(subject, expected)),
        }
    }

    /// Make the feature again in `before`, a copy of the part that stops before it.
    pub(super) fn rebuild(
        &self,
        before: &mut PartDocument,
        eval: &mut PartEvaluationService,
        values: &InitialPanelValues,
        links: SizeLinks,
    ) -> Result<PartFeatureDefinition, DomainError> {
        let known = |part: &PartDocument| -> BTreeSet<FeatureId> {
            let features = part.features().features().iter();
            features.map(|feature| feature.id()).collect()
        };
        let old = known(before);
        self.make_from_panel(before, eval, values, links)?;
        let mut made = before.features().features().iter();
        let made = made.find(|feature| !old.contains(&feature.id()));
        let made = made.ok_or_else(|| wire_err("panel edit", "a request that makes a feature"))?;
        Ok(made.definition().clone())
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
    (copy, sizes): (&PartDocument, &OwnSizes),
    changed: PartFeatureDefinition,
) -> Result<(), DomainError> {
    let before = definition(doc, id)?.clone();
    let added = adopt_parameters(doc, copy, &changed)?;
    let suppressed = authored_suppressed(&changed);
    if let Err(cause) = replace_with_sizes(doc, eval, id, (copy, sizes), changed) {
        doc.replace_feature(id, before)?;
        sizes.restore(doc)?;
        remove_parameters(doc, &added)?;
        return Err(cause);
    }
    finish_replacement(doc, id, sizes, suppressed)
}

fn replace_with_sizes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    (copy, sizes): (&PartDocument, &OwnSizes),
    changed: PartFeatureDefinition,
) -> Result<(), DomainError> {
    sizes.follow(doc, copy)?;
    doc.replace_feature(id, changed)?;
    require_result(doc, eval, id)
}

fn finish_replacement(
    doc: &mut PartDocument,
    id: FeatureId,
    sizes: &OwnSizes,
    suppressed: Option<bool>,
) -> Result<(), DomainError> {
    doc.remove_unread_parameters(&sizes.identities())?;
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

/// The slice of a feature, a copy of the part that stops before it, and the edited values there.
fn values_before(
    doc: &PartDocument,
    id: FeatureId,
    values: &InitialPanelValues,
) -> Result<(PartFeatureSlice, PartDocument, InitialPanelValues), DomainError> {
    let (slice, linked) = linked_values(doc, id)?;
    let sizes = OwnSizes::of(doc, id);
    let mut edited = edited_values(slice.kind(), &sizes.shown(&linked), values);
    edited.remove(body_name::FIELD);
    let mut before = part_before(doc, id)?;
    sizes.take_values(&mut before, slice.kind(), &linked, &mut edited)?;
    Ok((slice, before, edited))
}

/// The slice of a feature, and the values that its panel shows before the user changes them.
pub(crate) fn shown_values(
    doc: &PartDocument,
    id: FeatureId,
) -> Result<(PartFeatureSlice, InitialPanelValues), DomainError> {
    let (slice, linked) = linked_values(doc, id)?;
    let mut shown = OwnSizes::of(doc, id).shown(&linked);
    direction::show(slice.kind(), &mut shown);
    keypoint_curve::show_used_spans(doc, id, &mut shown);
    achieved::show(doc, id, &mut shown);
    Ok((slice, shown))
}

/// The slice of a feature, and the values that make it. A size with a parameter has its name.
pub(crate) fn linked_values(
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
    let current = linked_sizes::current(definition, doc.parameters());
    let mut shown = (spec_for(kind).hydrate_edit)(&current, doc);
    use_document_lengths(kind, &mut shown, doc.parameters().units());
    linked_sizes::show(definition, doc.parameters(), &mut shown);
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

pub(super) fn definition(
    doc: &PartDocument,
    id: FeatureId,
) -> Result<&PartFeatureDefinition, DomainError> {
    let feature = doc.features().get(id);
    let feature = feature.map_err(|cause| wire_err(format!("edit of feature {}", id.0), cause))?;
    Ok(feature.definition())
}

/// The stored values with the changes of the panel, which can send only the changed fields. The
/// panel has the direction of a plane in a field of its own.
fn edited_values(
    kind: PartFeatureKind,
    stored: &InitialPanelValues,
    values: &InitialPanelValues,
) -> InitialPanelValues {
    let mut merged = stored.clone();
    direction::show(kind, &mut merged);
    merged.extend(values.iter().map(|(id, value)| (id.clone(), value.clone())));
    direction::store(kind, &mut merged);
    // A result is not an input: with it, a panel without a change would replace the feature.
    achieved::forget(&mut merged);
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

/// Two numbers that differ only in the last digits of a unit conversion.
pub(crate) fn same_number(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME_NUMBER * a.abs().max(b.abs()).max(1.0)
}

fn same_word(left: &str, right: &str) -> bool {
    match (left.parse::<f64>(), right.parse::<f64>()) {
        (Ok(a), Ok(b)) => same_number(a, b),
        _ => left == right,
    }
}
