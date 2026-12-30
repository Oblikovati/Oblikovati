// SPDX-License-Identifier: GPL-2.0-only
//! Templates: bodies that the view draws in the reference color and that a click does not
//! select (#4405). The document keeps the state as an attribute of the body.

use super::{
    DesktopRuntime,
    shell_actions::{body_visibility::is_picked, requests::WireRequest},
};
use oblikovati_api::{
    types::{Variant, VariantValue},
    wire::{
        BodyInfo, DeleteAttributeArgs, FindByAttributeArgs, FindByAttributeResult,
        METHOD_ATTRIBUTES_DELETE, METHOD_ATTRIBUTES_FIND, METHOD_ATTRIBUTES_SET, SetAttributeArgs,
    },
};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

const TEMPLATE: &str = "View.Template";
const PICK_TEMPLATE: &str = "Select.PickTemplate";
const PICK_OBJECT: &str = "Select.PickObject";
const ATTRIBUTE_SET: &str = "oblikovati.display";
const ATTRIBUTE: &str = "template";

/// What a click in the view can select.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PickTarget {
    #[default]
    Objects,
    Templates,
}

fn set_request(document: u64, target: String) -> Result<WireRequest, String> {
    let value = Variant {
        value: VariantValue::Boolean(true),
        unit: String::new(),
    };
    let args = SetAttributeArgs {
        document,
        set: ATTRIBUTE_SET.into(),
        name: ATTRIBUTE.into(),
        value,
        target,
    };
    WireRequest::new(METHOD_ATTRIBUTES_SET, &args)
}

fn delete_request(document: u64, target: String) -> Result<WireRequest, String> {
    let args = DeleteAttributeArgs {
        document,
        set: ATTRIBUTE_SET.into(),
        name: ATTRIBUTE.into(),
        target,
    };
    WireRequest::new(METHOD_ATTRIBUTES_DELETE, &args)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_template_command(&mut self, command: &str) -> Result<bool, String> {
        let (target, prompt) = match command {
            TEMPLATE => return self.toggle_templates().map(|()| true),
            PICK_TEMPLATE => (
                PickTarget::Templates,
                "Pick Template: click a templated object",
            ),
            PICK_OBJECT => (PickTarget::Objects, "Pick Object: click an object"),
            _ => return Ok(false),
        };
        self.dismiss_all_domain_panels(true);
        self.frame.pick_target = target;
        self.status_message = prompt.into();
        Ok(true)
    }

    /// Make the picked bodies templates, or normal again when all of them are templates.
    fn toggle_templates(&mut self) -> Result<(), String> {
        let picked = self.picked_bodies()?;
        let document = self.workspace.active_document_id();
        let Some(document) = document.filter(|_| !picked.is_empty()) else {
            return Err("Template: expected a picked surface, solid or curve, got none".into());
        };
        let templates = self.template_keys()?;
        let is_on = picked.iter().any(|body| !templates.contains(&body.key));
        let keys = picked.iter().map(|body| body.key.clone());
        let changed = keys.filter(|key| templates.contains(key) != is_on);
        self.change_templates(document.raw(), changed.collect(), is_on)?;
        // The outline of a selected body hides the reference color.
        self.clear_picked_items()?;
        self.show_accepted_scene()?;
        let state = if is_on { "templates" } else { "normal" };
        self.status_message = format!("Template: {} objects are {state} now", picked.len());
        Ok(())
    }

    /// One undo takes back all changes.
    fn change_templates(
        &mut self,
        document: u64,
        keys: Vec<String>,
        is_on: bool,
    ) -> Result<(), String> {
        let request = if is_on { set_request } else { delete_request };
        self.in_one_step("Template", |rt| {
            let mut keys = keys.into_iter();
            keys.try_for_each(|key| rt.request_reply(&request(document, key)?).map(drop))
        })
    }

    /// The keys of the bodies of the active document that are templates.
    fn template_keys(&mut self) -> Result<BTreeSet<String>, String> {
        let Some(document) = self.workspace.active_document_id() else {
            return Ok(BTreeSet::new());
        };
        let method = METHOD_ATTRIBUTES_FIND;
        let args = FindByAttributeArgs {
            set: ATTRIBUTE_SET.into(),
            name: ATTRIBUTE.into(),
        };
        let reply = self.request_reply(&WireRequest::new(method, &args)?)?;
        let reply: FindByAttributeResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        let matches = reply.matches.unwrap_or_default().into_iter();
        let own = matches.filter(|found| found.document == document.raw());
        Ok(own.map(|found| found.attribute.target).collect())
    }

    /// The bodies that are templates. Without one, the view does not list the bodies.
    pub(super) fn template_bodies(&mut self) -> Vec<BodyInfo> {
        let bodies = self.template_keys().and_then(|keys| {
            if keys.is_empty() {
                return Ok(Vec::new());
            }
            let bodies = self.listed_bodies()?.into_iter();
            Ok(bodies.filter(|body| keys.contains(&body.key)).collect())
        });
        bodies.unwrap_or_else(|cause| {
            self.status_message = format!("Template: {cause}");
            Vec::new()
        })
    }

    /// The item when the active pick command takes it.
    pub(super) fn taken_item(&mut self, item: Option<String>) -> Option<String> {
        let items = [item?];
        let mut templates = self.template_bodies().into_iter();
        let is_template = templates.any(|body| is_picked(&body, &items));
        let takes_templates = self.frame.pick_target == PickTarget::Templates;
        let [item] = items;
        (is_template == takes_templates).then_some(item)
    }
}
