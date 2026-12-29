// SPDX-License-Identifier: GPL-2.0-only

//! The desktop shows the reports of a sketch, takes typed positions, and changes a frame (#4395).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, entities, open_sketch},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::GuiShellAction;
use serde_json::{Value, json};

fn add_rectangle(rt: &mut Runtime) {
    let square = json!({"sketchIndex": 0, "kind": "rectangle", "points": [[0.0, 0.0], [2.0, 1.0]]});
    call_wire(rt, METHOD_SKETCH_ADD_ENTITY, square);
}

/// The Command Window text that enters each position.
fn enter(rt: &mut Runtime, points: &[&str]) {
    for point in points {
        if let Err(refused) = rt.enter_precise_point(point) {
            rt.status_message = refused;
        }
    }
}

#[test]
fn the_status_line_shows_the_report_of_a_sketch_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    add_rectangle(&mut rt);
    for (command, shown) in [
        ("Sketch.Doctor", "no problems found"),
        ("Sketch.RegionProperties", "area 200 mm^2"),
    ] {
        rt.handle_shell_action(&GuiShellAction::Command(command));
        assert!(rt.shell().property_panel().is_open(), "{command}");
        rt.finish_sketch_tool(false);
        let status = rt.status_message();
        assert!(status.contains(shown), "{command}: {status}");
    }
}

#[test]
fn typed_positions_draw_a_line_with_absolute_relative_and_polar_values() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    enter(&mut rt, &["10,20"]);
    let refused = rt.status_message();
    assert!(refused.contains("active sketch tool"), "{refused}");
    rt.start_command("Sketch.Line").unwrap();
    let window = json!({"id": "Sketch.PreciseInput"});
    call_wire(&mut rt, METHOD_COMMANDS_EXECUTE, window);
    enter(&mut rt, &["10,20", "@10,0", "@20<90"]);
    rt.finish_sketch_tool(false);
    let mut ends: Vec<Value> = entities(&mut rt, "line")
        .iter()
        .map(|line| json!([line["points"][0], line["points"][1]]))
        .collect();
    ends.sort_by_key(Value::to_string);
    assert_eq!(ends.len(), 2, "{ends:?}");
    let expected = [[1.0, 2.0, 2.0, 2.0], [2.0, 2.0, 2.0, 4.0]];
    for (line, expected) in ends.iter().zip(expected) {
        let found = line.as_array().unwrap().iter();
        let found = found.flat_map(|end| end.as_array().unwrap().iter());
        for (value, expected) in found.zip(expected) {
            assert!(
                (value.as_f64().unwrap() - expected).abs() < 1e-9,
                "{ends:?}"
            );
        }
    }
}

#[test]
fn a_finished_sketch_that_is_selected_in_the_browser_gets_the_new_frame() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({"sketchIndex": 0}));
    let refused = rt.start_command("Sketch.PreciseInput").unwrap_err();
    assert!(refused.contains("an open sketch"), "{refused}");
    let document = rt.workspace.active_document_id().unwrap().raw();
    let sketch = rt.build_frame_commands().browser.unwrap().sketches[0].id;
    let row = GuiShellAction::SelectBrowserSketch {
        document,
        sketch,
        toggle: false,
    };
    rt.handle_shell_action(&row);
    rt.start_command("Sketch.EditCoordinateSystem").unwrap();
    let origin = PanelValue::Text("10 mm, 0, 0".into());
    rt.workspace.edit_active_tool_field("origin", origin);
    rt.finish_sketch_tool(false);
    let body = json!({"sketchIndex": 0});
    let frame = call_wire(&mut rt, METHOD_SKETCH_GET_COORDINATE_FRAME, body);
    let status = rt.status_message();
    assert_eq!(frame["origin"], json!([1.0, 0.0, 0.0]), "{status}");
}

#[test]
fn line_context_menu_checks_line_and_autoproject_and_toggles_autoproject() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("start Line");
    let rows = rt.line_rows();
    let line = rows.iter().find(|r| r.label == "Line").expect("Line row");
    assert!(line.checked);
    let auto = rows
        .iter()
        .find(|r| r.label == "AutoProject")
        .expect("AutoProject row");
    assert!(auto.checked);
    let close = rows.iter().find(|r| r.label == "Close").expect("Close row");
    assert!(!close.enabled);

    rt.handle_shell_action(&GuiShellAction::Command("Sketch.ToggleAutoProject"));
    let rows = rt.line_rows();
    let auto = rows
        .iter()
        .find(|r| r.label == "AutoProject")
        .expect("AutoProject row");
    assert!(!auto.checked);
}

#[test]
fn region_properties_picks_loop_and_calculates_area() {
    use super::sketch_tool_input_tests::click;
    use oblikovati_command_core::PanelControlSpec;
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    for pts in [
        [[0.0, 0.0], [0.4, 0.0]],
        [[0.4, 0.0], [0.4, 0.40565]],
        [[0.4, 0.40565], [0.0, 0.0]],
    ] {
        let line = json!({"sketchIndex": 0, "kind": "line", "points": pts});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    rt.handle_shell_action(&GuiShellAction::Command("Sketch.RegionProperties"));
    click(&mut rt, [0.3, 0.1]);
    let spec = rt.active_tool_panel_spec().expect("region panel");
    let controls: Vec<&PanelControlSpec> = spec.sections.iter().flat_map(|s| &s.controls).collect();
    assert!(
        controls
            .iter()
            .any(|c| matches!(c, PanelControlSpec::Note { text, .. } if text == "Sketch Loop1")),
        "expected Sketch Loop1 note in {controls:?}"
    );
    assert!(
        controls.iter().any(|c| matches!(
            c,
            PanelControlSpec::Button {
                id,
                label,
                enabled: true
            } if id == "calculate" && label == "Calculate"
        )),
        "expected enabled Calculate button in {controls:?}"
    );
    rt.apply_panel_field_change("calculate", PanelValue::Toggle(true));
    assert!(
        rt.status_message().contains("8.113"),
        "expected 8.113 in {}",
        rt.status_message()
    );
}

#[test]
fn sketch_triad_is_available_during_sketch_move_session() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    assert!(rt.sketch_triad().is_none());
    rt.handle_shell_action(&GuiShellAction::Command("Sketch.Move"));
    assert!(
        rt.sketch_triad().is_some(),
        "expected coordinate triad during Sketch.Move"
    );
}

#[test]
fn triad_reset_during_sketch_move_preserves_move_prompt() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.handle_shell_action(&GuiShellAction::Command("Sketch.Move"));
    assert_eq!(rt.status_message(), "Select sketch geometry to move");
    rt.handle_shell_action(&GuiShellAction::PreciseTriad(
        oblikovati_gui::GuiTriadStep::Reset,
    ));
    assert_eq!(rt.status_message(), "Select sketch geometry to move");
    assert!(rt.sketch_triad().is_some());
}

#[test]
fn placed_sketch_block_instances_appear_as_browser_rows() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let line = json!({
        "sketchIndex": 0,
        "kind": "line",
        "points": [[0.0, 0.0], [10.0, 0.0]]
    });
    let added: serde_json::Value =
        serde_json::from_slice(&rt.call_wire("sketch.addEntity", &line.to_string()).unwrap())
            .unwrap();
    let eid = added["id"].as_u64().unwrap();
    let def = json!({
        "name": "Block1",
        "sourceSketchIndex": 0,
        "entityRefs": [eid.to_string()]
    });
    rt.call_wire("sketch.createBlockDefinition", &def.to_string())
        .unwrap();
    for x in [0.0, 5.0] {
        let place = json!({
            "sketchIndex": 0,
            "definition": "Block1",
            "position": [x, 0.0]
        });
        rt.call_wire("sketch.addBlockInstance", &place.to_string())
            .unwrap();
    }
    rt.sync_display_from_workspace().unwrap();
    let names: Vec<String> = rt
        .build_frame_commands()
        .browser
        .expect("browser")
        .sketches
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert!(
        names.iter().any(|n| n == "Block1:1") && names.iter().any(|n| n == "Block1:2"),
        "expected Block1:1 and Block1:2 in browser sketch rows, got {names:?}"
    );
}
