// SPDX-License-Identifier: GPL-2.0-only
//! The feature kinds that read another file: an exchange file or another Part (#4308).
//!
//! An edit takes the present arguments from the definition itself. An import has no panel.
pub(crate) mod derive;
pub(crate) mod derive_panel;
pub(crate) mod import;

use super::{
    PartFeatureSlice, add_registry::add_feature_definition, arg_edit::replace_args,
    linked_args::SizeLinks, wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition},
};
use oblikovati_api::wire::{EditFeatureArgs, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

/// The contract has no name for these kinds; the names are those of the previous host.
pub(crate) const KIND_DERIVE: &str = "derive";
pub(crate) const KIND_IMPORT: &str = "import";
pub(crate) const SOURCE_PATH: &str = "sourcePath";
const SOURCE_NAME: &str = "sourceName";

/// The kind and the arguments that make a feature with a source file.
fn args_of(definition: &PartFeatureDefinition) -> Option<(&'static str, Value)> {
    match definition {
        PartFeatureDefinition::DerivedPart(derived) => {
            Some((KIND_DERIVE, derive::args(&derived.recipe())))
        }
        PartFeatureDefinition::ImportedModel(model) => {
            Some((KIND_IMPORT, import::args(&model.recipe())))
        }
        _ => None,
    }
}

/// Edit a feature with a source file; `None` is for all other features.
pub(crate) fn edit(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Option<Result<PartFeatureDefinition, DomainError>> {
    let (kind, args) = args_of(current)?;
    Some(edited(doc, eval, current, (kind, args), request))
}

fn reject_scalars_and_repicks(kind: &str, request: &EditFeatureArgs) -> Result<(), DomainError> {
    let scalars = request.scalars.iter().flatten().count();
    let repicks = request.repick.iter().flatten().count();
    if scalars + repicks > 0 {
        let subject = format!("edit {kind} with {scalars} scalars and {repicks} repicks");
        return Err(wire_err(
            subject,
            "only args; the feature has no scalars and no picks",
        ));
    }
    Ok(())
}

fn edited(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    (kind, mut args): (&str, Value),
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    reject_scalars_and_repicks(kind, request)?;
    let changes = request.args.0.as_ref();
    replace_args(&mut args, changes)?;
    if let PartFeatureDefinition::ImportedModel(model) = current {
        let has_new_path = changes.is_some_and(|c| !c[SOURCE_PATH].is_null());
        return import::edited(doc, model, &args, has_new_path);
    }
    let mut copy = doc.clone();
    // The parameters of the copy are not in the part.
    add_feature_definition(&mut copy, eval, kind, &args, SizeLinks::Keep).map(|(_, def)| def)
}

fn is_derive_request(doc: &PartDocument, method: &str, request: &Value) -> Option<bool> {
    match method {
        METHOD_FEATURES_ADD => Some(request["kind"] == KIND_DERIVE),
        METHOD_FEATURES_EDIT => {
            let feature = doc
                .features()
                .get(FeatureId(request["id"].as_u64()?))
                .ok()?;
            Some(matches!(
                feature.definition(),
                PartFeatureDefinition::DerivedPart(_)
            ))
        }
        _ => Some(false),
    }
}

impl PartFeatureSlice {
    /// The Part file that a `features.add` or `features.edit` request derives from.
    ///
    /// The workspace loads that file before the dispatch, because a Part has no access to files.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartFeatureSlice};
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let request = r#"{"kind":"derive","args":{"sourcePath":"/base.opd"}}"#;
    /// let path = PartFeatureSlice::derived_source_request(&part, "features.add", request);
    /// assert_eq!(path.as_deref(), Some("/base.opd"));
    /// ```
    pub fn derived_source_request(
        doc: &PartDocument,
        method: &str,
        request_json: &str,
    ) -> Option<String> {
        let request: Value = serde_json::from_str(request_json).ok()?;
        if !is_derive_request(doc, method, &request)? {
            return None;
        }
        request["args"][SOURCE_PATH]
            .as_str()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
    }

    /// The Part file that the panel `command` derives from.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_part::PartFeatureSlice;
    /// let values = [("source".to_owned(), PanelValue::Text("/base.opd".into()))].into();
    /// let path = PartFeatureSlice::derived_source_in_panel("Create.Derive", &values);
    /// assert_eq!(path, Some("/base.opd"));
    /// assert_eq!(PartFeatureSlice::derived_source_in_panel("Create.Loft", &values), None);
    /// ```
    pub fn derived_source_in_panel<'a>(
        command: &str,
        values: &'a BTreeMap<String, PanelValue>,
    ) -> Option<&'a str> {
        let is_derive = command == derive_panel::SPEC.meta.command_id;
        match values.get(derive_panel::SOURCE) {
            Some(PanelValue::Text(path)) if is_derive => {
                Some(path.trim()).filter(|p| !p.is_empty())
            }
            _ => None,
        }
    }
}

/// The text of an argument without the spaces around it; an absent argument is empty.
fn text<'a>(args: &'a Value, key: &str, kind: &str) -> Result<&'a str, DomainError> {
    match args.get(key).filter(|value| !value.is_null()) {
        None => Ok(""),
        Some(value) => {
            let refusal = || wire_err(format!("{kind} {key} {value}"), "a text");
            value.as_str().map(str::trim).ok_or_else(refusal)
        }
    }
}

fn source_path<'a>(args: &'a Value, kind: &str) -> Result<&'a str, DomainError> {
    match text(args, SOURCE_PATH, kind)? {
        "" => Err(wire_err(
            format!("{kind} {SOURCE_PATH} {}", args[SOURCE_PATH]),
            "the path of a file",
        )),
        path => Ok(path),
    }
}

/// The name that the feature shows for its file.
fn source_name(args: &Value, path: &str, kind: &str) -> Result<String, DomainError> {
    let given = text(args, SOURCE_NAME, kind)?;
    let file_name = Path::new(path).file_name().unwrap_or_default();
    Ok(match given {
        "" => file_name.to_string_lossy().into_owned(),
        given => given.to_owned(),
    })
}
