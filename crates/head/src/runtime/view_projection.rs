// SPDX-License-Identifier: GPL-2.0-only
//! The direction of the camera for a surface tool that projects along the view (#4405).

#[cfg(test)]
mod mesh_rays_tests;
mod vector_buttons;

use super::DesktopRuntime;
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;
pub(super) use vector_buttons::RetainedVector;

/// A tool that can project along the view.
struct ViewTool {
    command: &'static str,
    /// The field with the choice `view`.
    choice: &'static str,
    view: &'static str,
    /// The tool projects along the view before the user makes a choice.
    is_default: bool,
    /// The tool projects along the view at OK, and in perspective along the rays from the eye.
    is_at_accept: bool,
}

const MESH_CURVES: &str = "Surface.MeshCurves";

const TOOLS: [ViewTool; 7] = [
    ViewTool {
        command: "Surface.FilletFlange",
        choice: "draftVector",
        view: "View",
        is_default: true,
        is_at_accept: false,
    },
    ViewTool {
        command: "Surface.TubeFlange",
        choice: "draftVector",
        view: "View",
        is_default: true,
        is_at_accept: false,
    },
    ViewTool {
        command: "Surface.PlanarizeCurve",
        choice: "projection",
        view: "View",
        is_default: false,
        is_at_accept: false,
    },
    ViewTool {
        command: "Surface.ProjectCos",
        choice: "vectorOptions",
        view: "View",
        is_default: true,
        is_at_accept: false,
    },
    ViewTool {
        command: "Surface.EditSubdiv",
        choice: "planeType",
        view: "View Based",
        is_default: true,
        is_at_accept: false,
    },
    ViewTool {
        command: "Surface.EditSubdiv",
        choice: "curveProjection",
        view: "View",
        is_default: false,
        is_at_accept: false,
    },
    ViewTool {
        command: MESH_CURVES,
        choice: "vectorOptions",
        view: "View",
        is_default: true,
        is_at_accept: true,
    },
];
/// The hidden field that takes the direction.
const DIRECTION: &str = "viewDirection";
/// The button that reads the camera again.
const REFRESH: &str = "refreshVector";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The tool keeps the direction that the camera has when the user chooses the view. `field` is
    /// the field that changed, or an empty text at the start of the tool.
    pub(super) fn follow_view_projection(&mut self, field: &str) {
        if field.is_empty() {
            self.use_retained_vector();
        }
        // The preview shows the direction that OK would use now.
        self.follow_current_view();
        let tool = self.workspace.repl().active_tool();
        if !tool.is_some_and(|tool| needs_direction(tool, field)) {
            return;
        }
        self.give_view_to_tool();
    }

    /// A new feature of some tools uses the view that the camera has at OK.
    pub(super) fn follow_current_view(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let follows = tool.is_some_and(|tool| {
            let values = tool.commit_values();
            let is_new = tool.launch_mode() == ToolLaunchMode::Create;
            is_new && kinds_of(tool).any(|kind| kind.is_at_accept && is_along_view(kind, &values))
        });
        if follows {
            self.give_view_to_tool();
        }
    }

    fn give_view_to_tool(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let has_rays = tool.is_some_and(|tool| kinds_of(tool).any(|kind| kind.is_at_accept));
        let camera = self.workspace.camera();
        let text = |place: [f64; 3]| place.map(|part| part.to_string()).join(",");
        let view = match has_rays && !camera.orthographic {
            true => format!("eye {}", text(camera.eye)),
            false => text(std::array::from_fn(|axis| {
                camera.eye[axis] - camera.target[axis]
            })),
        };
        self.workspace
            .edit_active_tool_field(DIRECTION, PanelValue::Text(view));
    }
}

fn needs_direction(tool: &dyn InteractiveTool, field: &str) -> bool {
    let values = tool.commit_values();
    kinds_of(tool).any(|kind| reads_camera(kind, &values, field))
}

fn kinds_of(tool: &dyn InteractiveTool) -> impl Iterator<Item = &'static ViewTool> {
    let command = tool.command_id();
    TOOLS.iter().filter(move |kind| kind.command == command)
}

fn is_along_view(kind: &ViewTool, values: &BTreeMap<String, PanelValue>) -> bool {
    values.get(kind.choice).map_or(
        kind.is_default,
        |value| matches!(value, PanelValue::Choice(choice) if choice == kind.view),
    )
}

fn reads_camera(kind: &ViewTool, values: &BTreeMap<String, PanelValue>, field: &str) -> bool {
    // Reset removes the direction, and the tool goes back to its first choice.
    is_along_view(kind, values)
        && (field == kind.choice || field == REFRESH || !values.contains_key(DIRECTION))
}
