// SPDX-License-Identifier: GPL-2.0-only
//! A panel that makes material starts with New Solid in a part without a solid (#4405).

use super::{host_caller::call, seq_guids::SeqGuids};
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

type Parts = Workspace<MemoryDocumentFiles>;

/// A part with a square of 20 mm x 20 mm in one sketch.
fn square() -> Parts {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "P"}),
    );
    call(&host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let square = json!({"sketchIndex": 0, "kind": "rectangle", "points": [[-1, -1], [1, 1]]});
    call(&host, METHOD_SKETCH_ADD_ENTITY, square);
    call(&host, METHOD_SKETCH_EXIT_EDIT, json!({}));
    ws
}

fn start(ws: &mut Parts, command: &str) {
    ws.start_command_in_repl(command, ToolLaunchMode::Create)
        .unwrap();
}

fn operation(ws: &Parts) -> PanelValue {
    let tool = ws.repl().active_tool().expect("an open panel");
    tool.commit_values()["boolean"].clone()
}

#[test]
fn the_panel_that_makes_the_first_solid_joins_the_next_material() {
    let mut ws = square();
    let [new_solid, join] = ["New Solid", "Join"].map(|name| PanelValue::Choice(name.into()));
    for command in ["Modify.ThickenOffset", "Create.Revolve", "Create.Extrude"] {
        start(&mut ws, command);
        assert_eq!(operation(&ws), new_solid, "{command} without a solid");
    }
    let sketch = ws.sketch_at_wire_index(0).unwrap();
    let profile = PanelValue::Selection(vec![format!("sketch:{sketch}/profile/0")]);
    let picked = ws.edit_active_tool_field("profiles", profile);
    assert_eq!(picked.error, "");
    ws.commit_active_tool(true).unwrap();
    assert_eq!(operation(&ws), join, "after Apply");
    for command in ["Modify.ThickenOffset", "Create.Revolve", "Create.Extrude"] {
        start(&mut ws, command);
        assert_eq!(operation(&ws), join, "{command} with a solid");
    }
}
