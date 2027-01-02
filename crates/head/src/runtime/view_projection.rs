// SPDX-License-Identifier: GPL-2.0-only
//! The direction of the camera for a surface tool that projects along the view (#4405).

mod vector_buttons;

use super::DesktopRuntime;
use oblikovati_command_core::{InteractiveTool, PanelValue};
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
}

const TOOLS: [ViewTool; 6] = [
    ViewTool {
        command: "Surface.FilletFlange",
        choice: "draftVector",
        view: "View",
        is_default: true,
    },
    ViewTool {
        command: "Surface.TubeFlange",
        choice: "draftVector",
        view: "View",
        is_default: true,
    },
    ViewTool {
        command: "Surface.PlanarizeCurve",
        choice: "projection",
        view: "View",
        is_default: false,
    },
    ViewTool {
        command: "Surface.ProjectCos",
        choice: "vectorOptions",
        view: "View",
        is_default: true,
    },
    ViewTool {
        command: "Surface.EditSubdiv",
        choice: "planeType",
        view: "View Based",
        is_default: true,
    },
    ViewTool {
        command: "Surface.EditSubdiv",
        choice: "curveProjection",
        view: "View",
        is_default: false,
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
        let tool = self.workspace.repl().active_tool();
        if !tool.is_some_and(|tool| needs_direction(tool, field)) {
            return;
        }
        let camera = self.workspace.camera();
        let direction: [f64; 3] =
            std::array::from_fn(|axis| camera.eye[axis] - camera.target[axis]);
        let text = direction.map(|part| part.to_string()).join(",");
        self.workspace
            .edit_active_tool_field(DIRECTION, PanelValue::Text(text));
    }
}

fn needs_direction(tool: &dyn InteractiveTool, field: &str) -> bool {
    let values = tool.commit_values();
    let mut kinds = TOOLS
        .iter()
        .filter(|kind| kind.command == tool.command_id());
    kinds.any(|kind| reads_camera(kind, &values, field))
}

fn reads_camera(kind: &ViewTool, values: &BTreeMap<String, PanelValue>, field: &str) -> bool {
    let is_view = values.get(kind.choice).map_or(
        kind.is_default,
        |value| matches!(value, PanelValue::Choice(choice) if choice == kind.view),
    );
    // Reset removes the direction, and the tool goes back to its first choice.
    is_view && (field == kind.choice || field == REFRESH || !values.contains_key(DIRECTION))
}
