// SPDX-License-Identifier: GPL-2.0-only
//! The Extrude panel turns a cut to the side that has the solid (#4424).

use super::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn choose(rt: &mut Runtime, field: &str, choice: &str) {
    change(rt, field, PanelValue::Choice(choice.into()));
}

fn direction(rt: &Runtime) -> String {
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    match tool.commit_values().get("direction") {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        _ => "Default".into(),
    }
}

/// The first sketch is below its box. The second one gets a box below it.
pub(super) fn open_on_sketch_with_solid_behind() -> Runtime {
    let mut rt = runtime_over_box();
    let sketch = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let index = sketch["sketchIndex"].as_i64().unwrap();
    let circle = json!({
        "sketchIndex": index, "kind": "circle", "points": [[6.0, 0.0]], "radius": "5 mm",
    });
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    let args = json!({"sketchIndex": index, "distance": "5 mm", "direction": "negative"});
    let request = json!({"kind": "extrude", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, request);
    rt.start_command("Create.Extrude").expect("extrude");
    frame(&mut rt);
    rt
}

pub(super) fn choose_profile(rt: &mut Runtime, sketch: usize) {
    let document = rt.workspace().active_document().unwrap();
    let part = document.as_part().unwrap().document();
    let id = part.sketches().sketches()[sketch].id().0;
    let profile = vec![format!("sketch:{id}/profile/0")];
    change(rt, "profiles", PanelValue::Selection(profile));
}

#[test]
fn a_cut_from_a_face_goes_into_the_solid_and_a_join_goes_away_from_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_on_sketch_with_solid_behind();
    choose_profile(&mut rt, 1);
    assert_eq!(direction(&rt), "Default");
    for (operation, side) in [
        ("Cut", "Flipped"),
        ("Join", "Default"),
        ("Intersect", "Flipped"),
        ("New Solid", "Default"),
    ] {
        choose(&mut rt, "boolean", operation);
        assert_eq!(direction(&rt), side, "{operation}");
    }
    choose(&mut rt, "direction", "Symmetric");
    choose(&mut rt, "boolean", "Cut");
    assert_eq!(direction(&rt), "Symmetric", "the user chose it");
}

#[test]
fn a_revolution_joins_the_solid_that_the_part_has() {
    let _lease = crate::test_context::acquire();
    let operation = |rt: &Runtime| {
        let tool = rt.workspace().repl().active_tool().expect("the panel");
        tool.commit_values().get("boolean").cloned()
    };
    let mut rt = open_on_sketch_with_solid_behind();
    for command in ["Create.Revolve", "Create.Sweep"] {
        rt.start_command(command).expect("the command");
        frame(&mut rt);
        let join = PanelValue::Choice("Join".into());
        assert_eq!(operation(&rt), Some(join), "{command}");
    }
}

#[test]
fn an_extrusion_through_all_material_is_a_cut() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_on_sketch_with_solid_behind();
    choose_profile(&mut rt, 1);
    choose(&mut rt, "extent", "Through All");
    assert_eq!(direction(&rt), "Flipped");
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    let cut = PanelValue::Choice("Cut".into());
    assert_eq!(tool.commit_values().get("boolean"), Some(&cut));
    let panel = tool.panel_spec();
    let controls = panel.sections.iter().flat_map(|it| &it.controls);
    let options = controls.filter_map(|control| match control {
        PanelControlSpec::EnumChoice { id, options, .. } if id == "boolean" => Some(options),
        _ => None,
    });
    let options: Vec<_> = options.flatten().map(String::as_str).collect();
    assert_eq!(options, ["Cut", "Intersect", "New Solid"]);
}

#[test]
fn a_change_of_the_extent_keeps_the_direction_of_the_user() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_on_sketch_with_solid_behind();
    choose_profile(&mut rt, 1);
    for (operation, side) in [("Join", "Flipped"), ("Cut", "Default")] {
        choose(&mut rt, "boolean", operation);
        choose(&mut rt, "direction", side);
        choose(&mut rt, "extent", "To Next");
        assert_eq!(direction(&rt), side, "{operation}");
    }
}

#[test]
fn a_cut_from_the_lower_face_keeps_its_direction() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_on_sketch_with_solid_behind();
    choose_profile(&mut rt, 0);
    choose(&mut rt, "boolean", "Cut");
    assert_eq!(direction(&rt), "Default");
}
