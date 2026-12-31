// SPDX-License-Identifier: GPL-2.0-only
//! Tools without options: they change the selected bodies at once, or each body that the user
//! clicks (#4405).

use super::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, featureargs::KIND_ZERO_TRANSFORMS};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};

/// What a tool does with a body.
#[derive(Debug, PartialEq, Eq)]
enum BodyChange {
    /// Add a feature of this kind, which gets the bodies as its `targets`.
    Feature(&'static str),
    /// Turn the normal toward the camera. The side is known only at a clicked point.
    TowardCamera,
}

/// One row for each tool.
#[derive(Debug, PartialEq, Eq)]
struct DirectBodyTool {
    command: &'static str,
    name: &'static str,
    change: BodyChange,
}

const TOOLS: [DirectBodyTool; 2] = [
    DirectBodyTool {
        command: "Surface.ZeroTransforms",
        name: "Zero Transforms",
        change: BodyChange::Feature(KIND_ZERO_TRANSFORMS),
    },
    DirectBodyTool {
        command: "Surface.GeometricOrientation",
        name: "Geometric Orientation",
        change: BodyChange::TowardCamera,
    },
];
const PROMPT: &str = "Select a surface or a solid";

/// The tool that waits for a click, and its document.
#[derive(Default)]
pub(super) struct DirectBodyPick(Option<(&'static DirectBodyTool, DocumentId)>);

impl DirectBodyPick {
    pub(super) fn stop(&mut self) {
        self.0 = None;
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command, or when the front
    /// document is no part.
    pub(super) fn try_direct_body_command(&mut self, command: &str) -> Result<bool, String> {
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let part = part.map(|document| document.id());
        let tool = TOOLS.iter().find(|tool| tool.command == command);
        let (Some(tool), Some(document)) = (tool, part) else {
            return Ok(false);
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        if !self.apply_to_selection(tool)? {
            self.frame.direct_body_pick.0 = Some((tool, document));
            self.status_message = format!("{}: {PROMPT}", tool.name);
        }
        Ok(true)
    }

    /// Change the selected bodies; `false` when the tool must wait for a click.
    fn apply_to_selection(&mut self, tool: &DirectBodyTool) -> Result<bool, String> {
        let BodyChange::Feature(kind) = tool.change else {
            return Ok(false);
        };
        let picked = self.picked_bodies()?.into_iter().map(|body| body.key);
        let picked: Vec<String> = picked.collect();
        if picked.is_empty() {
            return Ok(false);
        }
        self.apply_to_bodies((tool, kind), &picked)?;
        Ok(true)
    }

    fn apply_to_bodies(
        &mut self,
        (tool, kind): (&DirectBodyTool, &str),
        keys: &[String],
    ) -> Result<(), String> {
        let targets = keys.iter().map(|key| json!({ "bodyKey": key }));
        let targets: Vec<Value> = targets.collect();
        let request = json!({ "kind": kind, "args": { "targets": targets } });
        self.run_request(&WireRequest::new(METHOD_FEATURES_ADD, &request)?)?;
        let end = if keys.len() == 1 { "body" } else { "bodies" };
        self.status_message = format!("{}: {} {end}", tool.name, keys.len());
        Ok(())
    }

    /// Give a click to the tool; `false` when no tool runs here or a panel is at the cursor.
    pub(super) fn try_route_direct_body_click(&mut self, position: [i32; 2]) -> bool {
        let front = self.workspace.active_document_id();
        let Some((tool, document)) = self.frame.direct_body_pick.0 else {
            return false;
        };
        if Some(document) != front || self.view_is_covered(position) {
            return false;
        }
        if let Err(reason) = self.apply_to_body_at(tool, position) {
            self.status_message = reason;
        }
        true
    }

    /// The tool stays for the next body.
    fn apply_to_body_at(
        &mut self,
        tool: &DirectBodyTool,
        position: [i32; 2],
    ) -> Result<(), String> {
        let BodyChange::Feature(kind) = tool.change else {
            return self.orient_surface_at(position);
        };
        match self.pick_surface_at(position)? {
            Some(hit) => self.apply_to_bodies((tool, kind), &[hit.body_key]),
            None => Err(format!("{}: {PROMPT}", tool.name)),
        }
    }

    pub(super) fn end_direct_body_tool(&mut self) -> bool {
        let runs = self.frame.direct_body_pick.0.take().is_some();
        if runs {
            self.status_message = "Ready".into();
        }
        runs
    }
}

#[cfg(test)]
#[path = "direct_body_tools_tests.rs"]
mod tests;
