// SPDX-License-Identifier: GPL-2.0-only
//! The one table of the kinds that `features.add` can make.
//!
//! `features.add` selects from it, `features.list` publishes it, and the error for an unknown
//! kind names its entries. Thus the three cannot disagree (#4213, #4308).
use super::{
    arg_schema::ArgTable,
    extrude,
    linked_args::{SizeLinks, define_with_sizes},
    source_files,
    surfacing_slices::linked_sizes,
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument, eval::PartEvaluationService, feature::part::PartFeatureDefinition,
};
use oblikovati_api::{
    json::JsonValue,
    wire::{FeatureKindInfo, featureargs::KIND_EXTRUDE},
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

mod solids;
mod surfaces;

/// The name of a new feature, or its prefix, and the definition.
pub(crate) type AddedFeature = Result<(String, PartFeatureDefinition), DomainError>;

type AddFeature = fn(&mut PartDocument, &mut PartEvaluationService, &Value) -> AddedFeature;

struct AddKind {
    kind: &'static str,
    summary: &'static str,
    args: &'static ArgTable,
    add: AddFeature,
}

const fn kind(
    kind: &'static str,
    summary: &'static str,
    args: &'static ArgTable,
    add: AddFeature,
) -> AddKind {
    AddKind {
        kind,
        summary,
        args,
        add,
    }
}

/// The features that copy the bodies of other files.
const FILE_KINDS: &[AddKind] = &[
    kind(
        source_files::KIND_IMPORT,
        "Copy the bodies of a STEP or STL file.",
        &source_files::import::ARGS,
        source_files::import::wire_add,
    ),
    kind(
        source_files::KIND_DERIVE,
        "Derive the solid body of another Part, with a scale and a mirror.",
        &source_files::derive::ARGS,
        source_files::derive::wire_add,
    ),
];

fn kinds() -> impl Iterator<Item = &'static AddKind> {
    let groups = [solids::KINDS, surfaces::KINDS, FILE_KINDS];
    groups.into_iter().flatten()
}

/// A kind of the previous host that this host cannot make, and the reason.
const REFUSED_KINDS: &[(&str, &str)] = &[];

/// Make the definition of one new feature, with a model parameter for each of its sizes.
pub(crate) fn add_feature_definition(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    args: &Value,
    links: SizeLinks,
) -> AddedFeature {
    let entry = kinds().find(|entry| entry.kind == kind);
    let entry = entry.ok_or_else(|| unknown_kind(kind))?;
    entry.args.require_known(kind, args)?;
    let mut args = args.clone();
    if (kind, links) == (KIND_EXTRUDE, SizeLinks::Make) {
        extrude::default_tapers(doc, &mut args);
    }
    define_with_sizes(doc, &args, links, |part, args| {
        let (name, definition) = (entry.add)(part, eval, args)?;
        Ok((name, linked_sizes::link(part, args, definition)))
    })
}

fn unknown_kind(kind: &str) -> DomainError {
    let subject = format!("features.add kind {kind:?}");
    let mut refused = REFUSED_KINDS.iter();
    if let Some((_, reason)) = refused.find(|(name, _)| *name == kind) {
        return wire_err(subject, reason);
    }
    let known: Vec<_> = kinds().map(|entry| entry.kind).collect();
    wire_err(subject, format!("one of {}", known.join(", ")))
}

/// Describe each kind for `features.list`.
pub(crate) fn feature_kinds() -> Vec<FeatureKindInfo> {
    let describe = |entry: &AddKind| FeatureKindInfo {
        kind: entry.kind.to_owned(),
        summary: entry.summary.to_owned(),
        schema: JsonValue(Some(entry.args.schema())),
    };
    kinds().map(describe).collect()
}
