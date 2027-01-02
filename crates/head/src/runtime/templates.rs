// SPDX-License-Identifier: GPL-2.0-only
//! Templates: bodies that the view draws in the reference color and that a click does not
//! select (#4405). The document keeps the state as an attribute of the body.

use super::{DesktopRuntime, body_flags::BodyFlag, shell_actions::body_visibility::is_picked};
use oblikovati_api::wire::BodyInfo;
use oblikovati_workspace::DocumentFiles;

const TEMPLATE: &str = "View.Template";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_template_command(&mut self, command: &str) -> Result<bool, String> {
        if command != TEMPLATE {
            return Ok(false);
        }
        self.toggle_templates()?;
        Ok(true)
    }

    /// Make the picked bodies templates, or normal again when all of them are templates.
    fn toggle_templates(&mut self) -> Result<(), String> {
        let picked = self.picked_bodies()?;
        if picked.is_empty() {
            return Err("Template: expected a picked surface, solid or curve, got none".into());
        }
        let templates = self.flagged_bodies(BodyFlag::Template)?;
        let is_on = picked.iter().any(|body| !templates.contains(&body.key));
        let keys = picked.iter().map(|body| body.key.clone()).collect();
        self.in_one_step("Template", |rt| {
            rt.flag_bodies(BodyFlag::Template, &keys, is_on)
        })?;
        // The outline of a selected body hides the reference color.
        self.clear_picked_items()?;
        self.show_accepted_scene()?;
        let state = if is_on { "templates" } else { "normal" };
        self.status_message = format!("Template: {} objects are {state} now", picked.len());
        Ok(())
    }

    /// The bodies that are templates. Without one, the view does not list the bodies.
    pub(super) fn template_bodies(&mut self) -> Vec<BodyInfo> {
        let bodies = self.flagged_bodies(BodyFlag::Template).and_then(|keys| {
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
        let takes_templates = self.frame.pick_tools.takes_templates();
        let [item] = items;
        (is_template == takes_templates).then_some(item)
    }
}
