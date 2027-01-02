// SPDX-License-Identifier: GPL-2.0-only
//! The preview of a mesh tool gives the places of the problems beside its faces (#4405).

use crate::wave4_edit_commit_tests::{add_feature, new_part_ws};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::json;
use std::fmt::Write;

/// Three triangles that have the edge from 0 to 2 cm in common.
fn fan() -> String {
    let mut text = String::from("solid fan\n");
    for third in ["0 1 0", "0 -1 0", "0 0 1"] {
        let corners = format!("vertex 0 0 0\nvertex 2 0 0\nvertex {third}");
        writeln!(
            text,
            "facet normal 0 0 1\nouter loop\n{corners}\nendloop\nendfacet"
        )
        .unwrap();
    }
    text + "endsolid fan\n"
}

#[test]
fn a_preview_has_the_places_of_the_problems_and_the_document_does_not() {
    let (mut ws, mut guids) = new_part_ws("Scan");
    let mesh = json!({ "path": fan(), "solid": false });
    let mesh = add_feature(&mut ws, &mut guids, "mesh", mesh);
    ws.start_command_in_repl("Surface.EditMesh", ToolLaunchMode::Create)
        .unwrap();
    let body = PanelValue::Selection(vec![format!("body:{mesh}")]);
    for (field, value) in [
        ("operation", PanelValue::Choice("Repair".into())),
        ("surfaces", body),
    ] {
        let edit = ws.edit_active_tool_field(field, value);
        assert!(edit.error.is_empty(), "{edit:?}");
    }
    let preview = ws.feature_preview().unwrap().expect("a preview");
    let shown = preview.result_display.expect("the problems");
    let problem = Some("Non-manifold edge".to_owned());
    assert_eq!(shown.stations, [([1.0, 0.0, 0.0], problem)]);
    let document = ws.active_display_snapshot().unwrap().unwrap();
    assert_eq!(document.result_display, None);
}
