// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows beside the preview of a mesh tool, and when it goes away (#4405).

use crate::runtime::{
    DesktopRuntime,
    tests::{
        call_wire,
        feature_preview_tests::settle,
        part_panel_picks_tests::{change, click_at, frame, runtime_over_rectangle},
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;
use std::fmt::Write;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Start the tool `command` and select a mesh of three triangles with one common edge.
fn with_tool(command: &str) -> Runtime {
    let mut rt = runtime_over_rectangle();
    let mut text = String::from("solid fan\n");
    for third in ["1 1 0", "1 -1 0", "1 0 1"] {
        let corners = format!("vertex 0 0 0\nvertex 2 0 0\nvertex {third}");
        let facet = format!("facet normal 0 0 1\nouter loop\n{corners}\nendloop\nendfacet");
        writeln!(text, "{facet}").unwrap();
    }
    let args = json!({ "path": text + "endsolid fan\n", "solid": false });
    let add = json!({ "kind": "mesh", "args": args });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    rt.start_command(command).unwrap();
    click_at(&mut rt, [1.0, 0.5]);
    settle(&mut rt);
    rt
}

fn badges(rt: &Runtime) -> usize {
    let commands = rt.build_frame_commands();
    let badges = commands.backed_labels.iter();
    badges
        .filter(|(_, _, text)| text.contains("Non-manifold"))
        .count()
}

#[test]
fn the_problems_are_in_the_view_while_the_panel_is_open() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_tool("Surface.MeshRepair");
    assert_eq!(badges(&rt), 1, "{}", rt.status_message);
    let told = &rt.shell.property_panel().active_spec().unwrap().diagnostics;
    let has = |text: &str| told.iter().any(|it| it.message.contains(text));
    assert!(has("Non-manifold edges: 1"), "{told:?}");
    change(&mut rt, "showProblems", PanelValue::Toggle(false));
    settle(&mut rt);
    assert_eq!(badges(&rt), 0);
    change(&mut rt, "showProblems", PanelValue::Toggle(true));
    settle(&mut rt);
    assert_eq!(badges(&rt), 1);
    let cancel = oblikovati_gui::PropertyPanelEvent::Cancel;
    rt.handle_property_panel_event(&cancel);
    settle(&mut rt);
    assert_eq!(badges(&rt), 0, "the panel is closed");
}

#[test]
fn the_deviation_map_of_a_mesh_tool_has_its_legend() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_tool("Surface.MeshSmooth");
    assert_eq!(rt.locator_graphics().count(), 0);
    let revision = rt.locator_revision();
    change(&mut rt, "showDeviationMap", PanelValue::Toggle(true));
    settle(&mut rt);
    assert_eq!(rt.locator_graphics().count(), 2, "{}", rt.status_message);
    assert_eq!(rt.locator_legends().count(), 1);
    assert!(rt.locator_revision() > revision);
}
