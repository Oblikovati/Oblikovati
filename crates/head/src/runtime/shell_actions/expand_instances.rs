// SPDX-License-Identifier: GPL-2.0-only
//! Expand Instances: the picked instances get geometry of their own (#4405).

use super::{WireRequest, body_visibility::is_picked};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_FEATURES_EDIT, METHOD_MODEL_TREE, ModelTreeResult};
use oblikovati_gui::{EXPAND_INSTANCES_TITLE, notice_command};
use oblikovati_workspace::DocumentFiles;
use serde_json::json;

const COMMAND: &str = "Edit.ExpandInstances";
/// The kind of an instance in `model.tree`.
const INSTANCE: &str = "instance";
const NONE: &str = "No instances to expand";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_expand_instances_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            COMMAND => self.expand_or_ask()?,
            _ if Some(command) == notice_command(EXPAND_INSTANCES_TITLE) => {
                let all = self.instances()?;
                self.expand(&all)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Without a pick the command is for all instances, and it asks first.
    fn expand_or_ask(&mut self) -> Result<(), String> {
        let items = self.picked_items()?;
        let mut instances = self.instances()?;
        if items.is_empty() && !instances.is_empty() {
            self.ask_deletion(EXPAND_INSTANCES_TITLE, "Expand all instances in the scene?");
            return Ok(());
        }
        let mut bodies = self.listed_bodies()?;
        bodies.retain(|body| is_picked(body, &items));
        instances.retain(|id| bodies.iter().any(|body| body.feature_id == *id));
        self.expand(&instances)
    }

    fn instances(&mut self) -> Result<Vec<u64>, String> {
        if !self.is_active_part() {
            return Ok(Vec::new());
        }
        let reply: ModelTreeResult = self.listed(METHOD_MODEL_TREE)?;
        let features = reply.features.unwrap_or_default().into_iter();
        let instances = features.filter(|feature| feature.kind == INSTANCE);
        Ok(instances.map(|feature| feature.id).collect())
    }

    /// The same change as the Geometry Type Copy in the panel of each instance.
    fn expand(&mut self, instances: &[u64]) -> Result<(), String> {
        if instances.is_empty() {
            self.status_message = NONE.into();
            return Ok(());
        }
        let edits = instances.iter().map(|id| {
            let args = json!({"id": id, "args": {"geometry": "copy"}});
            WireRequest::new(METHOD_FEATURES_EDIT, &args)
        });
        let edits = edits.collect::<Result<Vec<_>, _>>()?;
        self.run_as_one_step(EXPAND_INSTANCES_TITLE, &edits)?;
        self.status_message = format!("{} instances expanded", instances.len());
        Ok(())
    }
}

#[cfg(test)]
#[path = "expand_instances_tests.rs"]
mod tests;
