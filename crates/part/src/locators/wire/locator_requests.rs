// SPDX-License-Identifier: GPL-2.0-only

//! The requests that list, add, change, and delete locators (#4405).

use super::{locator_report::label_word, option_entry::GivenOptions};
use crate::{
    PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    locators::{
        Locator, LocatorAnchor, LocatorKind, continuity::keep_limits, document::check_item_count,
        edit::keep_wanted_items,
    },
};
use oblikovati_api::wire::{
    LocatorResult, LocatorsAddArgs, LocatorsDeleteArgs, LocatorsDeleteResult, LocatorsEditArgs,
    LocatorsListArgs, LocatorsResult, METHOD_LOCATORS_ADD, METHOD_LOCATORS_DELETE,
    METHOD_LOCATORS_EDIT, METHOD_LOCATORS_LIST,
};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn list_locators(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let _: LocatorsListArgs = decode_json(METHOD_LOCATORS_LIST, json)?;
    let evaluated = eval.evaluate(doc)?;
    let locators = doc.extras.locators.iter();
    let locators = locators.map(|locator| evaluated.locator_info(doc, locator));
    encode_json(&LocatorsResult {
        locators: Some(locators.collect::<Result<_, _>>()?),
    })
}

/// As in the window, a locator without a value is not added.
pub(super) fn add_requested_locator(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: LocatorsAddArgs = decode_json(METHOD_LOCATORS_ADD, json)?;
    let evaluated = eval.evaluate(doc)?;
    let mut locator = doc.empty_locator(kind_named(&args.kind)?);
    locator.anchors = evaluated.kept_anchors(locator.kind, &args.anchors.unwrap_or_default())?;
    GivenOptions::new(args.options)?.apply(doc, &mut locator)?;
    check_item_count(locator.kind.tool(), &locator.options, locator.anchors.len())?;
    refuse_second_precision(doc, &locator)?;
    evaluated.refuse_without_value(doc, &locator)?;
    locator.hidden = !args.visible.is_none_or(|visible| *visible);
    let id = doc.keep_locator(locator);
    if !args.name.is_empty() {
        doc.rename_locator(id, &args.name)?;
    }
    one_locator(doc, &evaluated, id)
}

pub(super) fn edit_requested_locator(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let mut args: LocatorsEditArgs = decode_json(METHOD_LOCATORS_EDIT, json)?;
    let evaluated = eval.evaluate(doc)?;
    let present = doc.locator(args.id)?;
    let mut changed = evaluated.remeasured(doc, present, &mut args)?;
    evaluated.show_as_requested(doc, &mut changed, &args)?;
    *doc.locator_mut(args.id)? = changed;
    if let Some(name) = args.name {
        doc.rename_locator(args.id, &name)?;
    }
    doc.bump_generation();
    one_locator(doc, &evaluated, args.id)
}

/// An unknown locator is refused before the first one goes.
pub(super) fn delete_requested_locators(
    doc: &mut PartDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: LocatorsDeleteArgs = decode_json(METHOD_LOCATORS_DELETE, json)?;
    let ids = doomed_locators(doc, args)?;
    for id in &ids {
        doc.locator(*id)?;
    }
    for id in &ids {
        doc.delete_locator(*id)?;
    }
    let deleted = Some(ids.into_iter().collect());
    encode_json(&LocatorsDeleteResult { deleted })
}

fn doomed_locators(
    doc: &PartDocument,
    args: LocatorsDeleteArgs,
) -> Result<BTreeSet<u64>, DomainError> {
    let ids = args.i_ds.unwrap_or_default();
    match (args.all, ids.is_empty()) {
        (true, true) => Ok(doc.extras.locators.iter().map(|it| it.id).collect()),
        (true, false) => Err(wire_err(format!("ids {ids:?}"), "no ids with all")),
        (false, true) => Err(wire_err("ids []", "one or more ids, or all")),
        (false, false) => Ok(ids.into_iter().collect()),
    }
}

fn kind_named(word: &str) -> Result<LocatorKind, DomainError> {
    let found = LocatorKind::all().find(|kind| kind.word() == word);
    found.ok_or_else(|| {
        let known: Vec<_> = LocatorKind::all().map(LocatorKind::word).collect();
        wire_err(format!("kind {word:?}"), known.join(", "))
    })
}

fn one_locator(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: u64,
) -> Result<String, DomainError> {
    encode_json(&LocatorResult {
        locator: evaluated.locator_info(doc, doc.locator(id)?)?,
    })
}

/// The `given` new items must be the correct number, and old ones can be more than the options need.
fn fit_items(locator: &mut Locator, given: usize) -> Result<(), DomainError> {
    match given {
        0 => keep_wanted_items(locator),
        count => check_item_count(locator.kind.tool(), &locator.options, count),
    }
}

/// The document keeps one set of curves for each surface.
fn refuse_second_precision(doc: &PartDocument, new: &Locator) -> Result<(), DomainError> {
    let is_same = |it: &&Locator| it.kind == new.kind && it.anchors == new.anchors;
    let present = doc.extras.locators.iter().find(is_same);
    match present.filter(|_| new.kind == LocatorKind::PatchPrecision) {
        Some(present) => Err(wire_err(
            format!("kind \"patchPrecision\" on {}", new.anchors[0]),
            format!("a change of locator {}, which has this surface", present.id),
        )),
        None => Ok(()),
    }
}

impl PartDocument {
    /// A locator without items and with the usual options, which the document does not have yet.
    fn empty_locator(&self, kind: LocatorKind) -> Locator {
        let mut options = super::LocatorOptions::default();
        if kind.is_continuity() {
            keep_limits(&mut options);
        }
        Locator {
            id: self.next_locator_id(),
            name: self.free_locator_name(kind.tool().name),
            kind,
            anchors: Vec::new(),
            options,
            hidden: false,
            label_offsets: BTreeMap::new(),
        }
    }
}

impl EvaluatedPart {
    /// The items of a request. The document keeps a marker as a part of the length of its curve.
    fn kept_anchors(
        &self,
        kind: LocatorKind,
        given: &[String],
    ) -> Result<Vec<LocatorAnchor>, DomainError> {
        let anchor = |text: &String| {
            let anchor: LocatorAnchor = text.parse()?;
            match kind {
                LocatorKind::ArcLength => self
                    .along_curve(anchor)
                    .map_err(|cause| wire_err(format!("anchor {text:?}"), cause)),
                _ => Ok(anchor),
            }
        };
        given.iter().map(anchor).collect()
    }

    fn refuse_without_value(
        &self,
        doc: &PartDocument,
        locator: &Locator,
    ) -> Result<(), DomainError> {
        let reading = self.requested_reading(doc, locator);
        let items = locator.anchors.iter().map(ToString::to_string);
        let items = items.collect::<Vec<_>>().join(", ");
        let subject = || format!("a {:?} on [{items}]", locator.kind.word());
        reading
            .map(|_| ())
            .map_err(|cause| wire_err(subject(), cause))
    }

    /// The locator with the new items and options. Only such a change needs a value.
    fn remeasured(
        &self,
        doc: &PartDocument,
        present: &Locator,
        args: &mut LocatorsEditArgs,
    ) -> Result<Locator, DomainError> {
        let mut changed = present.clone();
        let given = args.anchors.as_deref().unwrap_or_default();
        if !given.is_empty() {
            changed.anchors = self.kept_anchors(present.kind, given)?;
        }
        GivenOptions::new(args.options.take())?.apply(doc, &mut changed)?;
        fit_items(&mut changed, given.len())?;
        if changed != *present {
            self.refuse_without_value(doc, &changed)?;
        }
        Ok(changed)
    }

    fn show_as_requested(
        &self,
        doc: &PartDocument,
        locator: &mut Locator,
        args: &LocatorsEditArgs,
    ) -> Result<(), DomainError> {
        if let Some(visible) = &args.visible {
            locator.hidden = !**visible;
        }
        match &args.label_offsets {
            Some(offsets) => self.move_labels(doc, locator, offsets),
            None => Ok(()),
        }
    }

    /// Put the labels of the named values at their distance from the usual place.
    fn move_labels(
        &self,
        doc: &PartDocument,
        locator: &mut Locator,
        offsets: &BTreeMap<String, [f64; 3]>,
    ) -> Result<(), DomainError> {
        let reading = self.requested_reading(doc, locator);
        let values = reading.map(|reading| reading.values).unwrap_or_default();
        for (word, by) in offsets {
            let named = values.iter().find(|value| label_word(value.name) == *word);
            let name = named.map(|value| value.name).ok_or_else(|| {
                let known: Vec<_> = values.iter().map(|it| label_word(it.name)).collect();
                let expected = format!("the name of a value: {}", known.join(", "));
                wire_err(format!("labelOffsets {word:?}"), expected)
            })?;
            locator.label_offsets.insert(name.to_owned(), *by);
        }
        Ok(())
    }
}
