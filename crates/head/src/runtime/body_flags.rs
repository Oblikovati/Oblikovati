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
use std::collections::BTreeSet;

const ATTRIBUTE_SET: &str = "oblikovati.display";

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
    const fn attribute(self) -> &'static str {
        match self {
            Self::Template => "template",
            Self::ControlVertices => "cvs",
            Self::Hulls => "hulls",
        }
    }

    fn set_request(self, document: u64, target: String) -> Result<WireRequest, String> {
        let value = Variant {
            value: VariantValue::Boolean(true),
            unit: String::new(),
        };
        let args = SetAttributeArgs {
            document,
            set: ATTRIBUTE_SET.into(),
            name: self.attribute().into(),
            value,
            target,
        };
        WireRequest::new(METHOD_ATTRIBUTES_SET, &args)
    }

    fn delete_request(self, document: u64, target: String) -> Result<WireRequest, String> {
        let args = DeleteAttributeArgs {
            document,
            set: ATTRIBUTE_SET.into(),
            name: self.attribute().into(),
            target,
        };
        WireRequest::new(METHOD_ATTRIBUTES_DELETE, &args)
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
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Display of a body: expected an open part")?;
        let flagged = self.flagged_bodies(flag)?;
        for key in keys.iter().filter(|key| flagged.contains(*key) != is_on) {
            let request = if is_on {
                flag.set_request(document.raw(), key.clone())
            } else {
                flag.delete_request(document.raw(), key.clone())
            };
            self.request_reply(&request?)?;
        }
        Ok(())
    }

    /// The keys of the bodies of the active document that have the flag.
    pub(super) fn flagged_bodies(&mut self, flag: BodyFlag) -> Result<BTreeSet<String>, String> {
        let Some(document) = self.workspace.active_document_id() else {
            return Ok(BTreeSet::new());
        };
        let method = METHOD_ATTRIBUTES_FIND;
        let args = FindByAttributeArgs {
            set: ATTRIBUTE_SET.into(),
            name: flag.attribute().into(),
        };
        let reply = self.request_reply(&WireRequest::new(method, &args)?)?;
        let reply: FindByAttributeResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        let matches = reply.matches.unwrap_or_default().into_iter();
        let own = matches.filter(|found| found.document == document.raw());
        Ok(own.map(|found| found.attribute.target).collect())
    }
}
