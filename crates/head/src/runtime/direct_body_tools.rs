// SPDX-License-Identifier: GPL-2.0-only
//! Tools without options: they change the selected bodies at once, or each body that the user
//! clicks (#4405).

pub(super) mod construction_tools;
pub(super) mod construction_vector;
pub(super) mod curve_tools;
pub(super) mod cv_moves;
pub(super) mod cv_transform;
pub(super) mod object_move;
pub(super) mod object_pivot;

use super::{DesktopRuntime, shell_actions::requests::WireRequest, view_tools::TypedNumbers};
use oblikovati_api::wire::{
    METHOD_FEATURES_ADD, ViewportPickedEvent, featureargs::KIND_ZERO_TRANSFORMS,
};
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
    /// Give the clicked component of a mesh the opposite orientation. A point is necessary, because
    /// a body can have more than one component.
    ReverseMesh,
    /// Change the size by the factors that the user types. A click selects as usual.
    Scales(ScaleEntry),
}

/// What the numbers of a typed line are for a scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScaleEntry {
    /// One number for all axes.
    Uniform,
    /// One number for each of X, Y and Z.
    EachAxis,
}

impl ScaleEntry {
    const fn prompt(self) -> &'static str {
        match self {
            Self::Uniform => "Enter SCALE (ABS)",
            Self::EachAxis => "Enter SCALES (x, y, z) (ABS)",
        }
    }

    fn factors(self, typed: &TypedNumbers) -> Result<[String; 3], String> {
        match self {
            Self::Uniform => typed.uniform_factor(),
            Self::EachAxis => typed.factors(),
        }
    }
}

/// The contract has no names for these kinds.
const KIND_SCALE: &str = "scaleNonProportional";
const KIND_EDIT_MESH: &str = "editMesh";

/// One row for each tool.
#[derive(Debug, PartialEq, Eq)]
struct DirectBodyTool {
    command: &'static str,
    name: &'static str,
    change: BodyChange,
}

impl DirectBodyTool {
    fn request(&self) -> String {
        let prompt = match self.change {
            BodyChange::Scales(entry) => entry.prompt(),
            BodyChange::ReverseMesh => "Click on a component of a mesh",
            _ => PROMPT,
        };
        format!("{}: {prompt}", self.name)
    }
}

const TOOLS: [DirectBodyTool; 5] = [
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
    DirectBodyTool {
        command: "Surface.MeshReverse",
        name: "Reverse Mesh Orientation",
        change: BodyChange::ReverseMesh,
    },
    DirectBodyTool {
        command: "Surface.ScaleNonProportional",
        name: "Non-p Scale",
        change: BodyChange::Scales(ScaleEntry::EachAxis),
    },
    DirectBodyTool {
        command: "Surface.Scale",
        name: "Scale",
        change: BodyChange::Scales(ScaleEntry::Uniform),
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

    pub(super) fn is_running(&self) -> bool {
        self.0.is_some()
    }

    /// The numbers of a line for a tool that reads them; `None` when the line is a command.
    pub(super) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        let (tool, _) = self.0?;
        matches!(tool.change, BodyChange::Scales(_)).then(|| TypedNumbers::read(line))?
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
            self.status_message = tool.request();
        }
        Ok(true)
    }

    /// Change the selected bodies; `false` when the tool must wait for a click.
    fn apply_to_selection(&mut self, tool: &DirectBodyTool) -> Result<bool, String> {
        let BodyChange::Feature(kind) = tool.change else {
            return Ok(false);
        };
        let picked = self.picked_keys()?;
        if picked.is_empty() {
            return Ok(false);
        }
        self.apply_to_bodies((tool, kind), &picked)?;
        Ok(true)
    }

    pub(super) fn picked_keys(&mut self) -> Result<Vec<String>, String> {
        let picked = self.picked_bodies()?.into_iter();
        Ok(picked.map(|body| body.key).collect())
    }

    /// Change the size of the selected objects by the typed factors, as one undo step. The tool
    /// stays for the next factors.
    pub(super) fn type_in_body_tool(&mut self, typed: &TypedNumbers) -> Result<(), String> {
        let Some((tool, _)) = self.frame.direct_body_pick.0 else {
            return Err("expected a running tool, got none".into());
        };
        let BodyChange::Scales(entry) = tool.change else {
            return Err(format!("{}: expected no numbers", tool.name));
        };
        let scales = entry.factors(typed)?;
        let plane = self.working_plane_reference();
        let picked = self.picked_keys()?;
        if picked.is_empty() {
            return Err(format!("{}: select surfaces or curves first", tool.name));
        }
        self.in_one_step(tool.name, |rt| {
            let mut picked = picked.iter();
            picked.try_for_each(|key| rt.scale_body(key, &scales, plane.as_deref()))
        })?;
        self.status_message = tool.request();
        Ok(())
    }

    /// The factors are along the axes of the construction plane when one is active.
    fn scale_body(
        &mut self,
        key: &str,
        scales: &[String; 3],
        plane: Option<&str>,
    ) -> Result<(), String> {
        let source = json!({ "referenceKey": key });
        let args = json!({ "source": source, "scale": scales, "axisPlane": plane });
        let request = json!({ "kind": KIND_SCALE, "args": args });
        self.run_request(&WireRequest::new(METHOD_FEATURES_ADD, &request)?)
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
        let selects = matches!(tool.change, BodyChange::Scales(_));
        if selects || Some(document) != front || self.view_is_covered(position) {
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
        if tool.change == BodyChange::TowardCamera {
            return self.orient_surface_at(position);
        }
        let hit = self.pick_surface_at(position)?;
        let hit = hit.ok_or_else(|| tool.request())?;
        match tool.change {
            BodyChange::Feature(kind) => self.apply_to_bodies((tool, kind), &[hit.body_key]),
            _ => self.reverse_mesh(tool, &hit),
        }
    }

    fn reverse_mesh(
        &mut self,
        tool: &DirectBodyTool,
        hit: &ViewportPickedEvent,
    ) -> Result<(), String> {
        let args = json!({
            "operation": "reverse", "surface": hit.body_key, "near": hit.point,
        });
        let request = json!({ "kind": KIND_EDIT_MESH, "args": args });
        self.run_request(&WireRequest::new(METHOD_FEATURES_ADD, &request)?)?;
        self.status_message = format!("{}: 1 component", tool.name);
        Ok(())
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

#[cfg(test)]
#[path = "mesh_bodies_tests.rs"]
mod mesh_bodies_tests;
