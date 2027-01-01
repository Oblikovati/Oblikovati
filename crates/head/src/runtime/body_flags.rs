// SPDX-License-Identifier: GPL-2.0-only
//! How the view shows a body, which the document keeps as attributes of the body (#4405).

use super::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::{
    types::{Variant, VariantValue},
    wire::{
        DeleteAttributeArgs, FindByAttributeArgs, FindByAttributeResult, METHOD_ATTRIBUTES_DELETE,
        METHOD_ATTRIBUTES_FIND, METHOD_ATTRIBUTES_SET, SetAttributeArgs,
    },
};
use oblikovati_workspace::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

const ATTRIBUTE_SET: &str = "oblikovati.display";

/// The set and the name of an attribute of a body.
pub(super) type BodyAttribute = [&'static str; 2];

fn set_request(
    document: u64,
    [set, name]: BodyAttribute,
    target: String,
    value: VariantValue,
) -> Result<WireRequest, String> {
    let args = SetAttributeArgs {
        document,
        set: set.into(),
        name: name.into(),
        value: Variant {
            value,
            unit: String::new(),
        },
        target,
    };
    WireRequest::new(METHOD_ATTRIBUTES_SET, &args)
}

fn delete_request(
    document: u64,
    [set, name]: BodyAttribute,
    target: String,
) -> Result<WireRequest, String> {
    let args = DeleteAttributeArgs {
        document,
        set: set.into(),
        name: name.into(),
        target,
    };
    WireRequest::new(METHOD_ATTRIBUTES_DELETE, &args)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BodyFlag {
    /// The body has the reference color, and a click does not select it.
    Template,
    /// The view shows the control vertices.
    ControlVertices,
    /// The view shows the lines between the control vertices.
    Hulls,
}

impl BodyFlag {
    const fn attribute(self) -> BodyAttribute {
        let name = match self {
            Self::Template => "template",
            Self::ControlVertices => "cvs",
            Self::Hulls => "hulls",
        };
        [ATTRIBUTE_SET, name]
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the bodies `keys` the flag, or take it away. A body that is in this state stays as it is.
    pub(super) fn flag_bodies(
        &mut self,
        flag: BodyFlag,
        keys: &BTreeSet<String>,
        is_on: bool,
    ) -> Result<(), String> {
        let flagged = self.flagged_bodies(flag)?;
        for key in keys.iter().filter(|key| flagged.contains(*key) != is_on) {
            let value = is_on.then_some(VariantValue::Boolean(true));
            self.write_body_attribute(flag.attribute(), key, value)?;
        }
        Ok(())
    }

    /// Give the body `key` a value of the attribute, or delete it with `None`.
    pub(super) fn write_body_attribute(
        &mut self,
        attribute: BodyAttribute,
        key: &str,
        value: Option<VariantValue>,
    ) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("attribute of a body: expected an open part")?;
        let request = match value {
            Some(value) => set_request(document.raw(), attribute, key.into(), value),
            None => delete_request(document.raw(), attribute, key.into()),
        };
        self.request_reply(&request?).map(|_| ())
    }

    /// The keys of the bodies of the active document that have the flag.
    pub(super) fn flagged_bodies(&mut self, flag: BodyFlag) -> Result<BTreeSet<String>, String> {
        Ok(self
            .body_attributes(flag.attribute())?
            .into_keys()
            .collect())
    }

    /// The value of the attribute for each body of the active document that has it.
    pub(super) fn body_attributes(
        &mut self,
        [set, name]: BodyAttribute,
    ) -> Result<BTreeMap<String, VariantValue>, String> {
        let Some(document) = self.workspace.active_document_id() else {
            return Ok(BTreeMap::new());
        };
        let method = METHOD_ATTRIBUTES_FIND;
        let args = FindByAttributeArgs {
            set: set.into(),
            name: name.into(),
        };
        let reply = self.request_reply(&WireRequest::new(method, &args)?)?;
        let reply: FindByAttributeResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        let matches = reply.matches.unwrap_or_default().into_iter();
        let own = matches.filter(|found| found.document == document.raw());
        let own = own.map(|found| (found.attribute.target, found.attribute.value.value));
        Ok(own.collect())
    }
}
