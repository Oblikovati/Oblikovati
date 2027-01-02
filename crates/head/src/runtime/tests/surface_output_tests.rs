// SPDX-License-Identifier: GPL-2.0-only
//! A click on an open curve is a profile when Extrude makes a surface (#4432).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, selection},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

#[test]
fn an_open_line_is_a_profile_only_for_a_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.172.0").unwrap();
    let part = json!({"type": "part", "name": "Open line"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0, 0.5], [2, 0.5]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    let view = json!({
        "eye": [1, 0.5, 20], "target": [1, 0.5, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    frame(&mut rt);
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    call_wire(
        &mut rt,
        METHOD_COMMANDS_EXECUTE,
        json!({"id": "Create.Extrude"}),
    );
    frame(&mut rt);
    click_at(&mut rt, [1.0, 0.5]);
    assert!(
        selection(&rt, "profiles").is_empty(),
        "a solid needs an area"
    );
    let surface = rt
        .workspace_mut()
        .edit_active_tool_field("surface", PanelValue::Toggle(true));
    assert_eq!(surface.error, "");
    rt.show_tool_panel();
    frame(&mut rt);
    click_at(&mut rt, [1.0, 0.5]);
    let items = selection(&rt, "profiles");
    assert!(
        items.len() == 1 && items[0].contains("/entity/"),
        "{items:?}: {}",
        rt.status_message()
    );
    rt.commit_part_panel(false).expect("the surface");
}
