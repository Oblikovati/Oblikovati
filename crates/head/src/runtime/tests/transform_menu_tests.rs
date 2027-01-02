// SPDX-License-Identifier: GPL-2.0-only
//! The menu of Copy, Rotate, Scale, and Stretch, and Escape in their Precise Input window (#4430).

use super::super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, entities, frame, pixel, press},
    sketch_transform_tests::{shows_precise_input, started, switch},
    viewport_menu_tests::{choose, right_click, rows},
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_CONSTRAINT;
use oblikovati_gui::{GuiShellAction, GuiTriadStep};
use oblikovati_viewport::ViewportPhysicalKey as Key;
use serde_json::json;

const TOOLS: [&str; 4] = [
    "Sketch.Copy",
    "Sketch.Rotate",
    "Sketch.Scale",
    "Sketch.Stretch",
];
/// Beside the lines and not behind the panel of the command.
const FREE: [f64; 2] = [2.0, -1.0];

fn open_menu(rt: &mut Runtime) {
    let free = pixel(rt, FREE);
    right_click(rt, free);
    frame(rt);
}

/// Choose Select All, and wait until the window has closed the menu: it reports a menu for two
/// frames more.
fn select_all(rt: &mut Runtime) {
    open_menu(rt);
    choose(rt, "Select All");
    assert_eq!(rt.status_message(), "Click to continue");
    rt.close_viewport_menu();
    (0..3).for_each(|_| frame(rt));
}

/// The tool at its base point, with an open Precise Input window.
fn at_precise_base(tool: &str) -> Runtime {
    let mut rt = started(tool);
    switch(&mut rt, "optimize", true);
    switch(&mut rt, "precise", true);
    click(&mut rt, [1.5, 1.0]);
    assert!(shows_precise_input(&mut rt), "{tool}");
    rt
}

/// Stretch-56: Select All gives all curves to the tool, and Escape releases them.
#[test]
fn select_all_in_the_menu_selects_for_the_tool() {
    let _lease = crate::test_context::acquire();
    for tool in TOOLS {
        let mut rt = started(tool);
        select_all(&mut rt);
        assert_eq!(rt.workspace.selected_sketch_entities().len(), 2, "{tool}");
        assert_eq!(rt.sketch_picks("entities").len(), 2, "{tool}");
        press(&mut rt, &[Key::Escape]);
        assert!(rt.active_sketch_tool().is_none(), "{tool}");
        assert!(rt.workspace.selected_sketch_entities().is_empty(), "{tool}");
    }
}

/// The fixed origin is not a source, but Ctrl+A without a tool selects it.
#[test]
fn select_all_leaves_the_fixed_origin() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Stretch");
    let line = |rt: &mut Runtime| entities(rt, "line")[0]["id"].as_u64().expect("an id");
    let first = line(&mut rt);
    let fix = json!({"sketchIndex": 0, "kind": "ground", "entities": [first]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, fix);
    select_all(&mut rt);
    let sources = rt.sketch_picks("entities");
    assert_eq!(sources.len(), 1, "{sources:?}");
    assert!(!sources.contains(&first.to_string()));
}

/// The click after Select All is the base point.
#[test]
fn a_click_continues_after_select_all() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Stretch");
    select_all(&mut rt);
    click(&mut rt, FREE);
    assert_eq!(rt.status_message(), "Specify the endpoint");
}

#[test]
fn select_all_is_gray_after_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Stretch");
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    open_menu(&mut rt);
    let all = rows(&rt).into_iter().find(|row| row.label == "Select All");
    assert!(!all.expect("the row Select All").enabled);
}

/// Stretch-52: the key ends the movement of the triad and also the tool.
#[test]
fn escape_ends_the_tool_while_the_triad_moves() {
    let _lease = crate::test_context::acquire();
    for tool in TOOLS {
        let mut rt = at_precise_base(tool);
        let step = GuiShellAction::PreciseTriad(GuiTriadStep::Reposition);
        rt.handle_shell_action(&step);
        assert_eq!(rt.status_message(), "Select the triad", "{tool}");
        press(&mut rt, &[Key::Escape]);
        assert!(rt.active_sketch_tool().is_none(), "{tool}");
        assert_eq!(rt.status_message(), "Ready", "{tool}");
    }
}

/// Stretch-38: the key in the open settings of the window ends the tool.
#[test]
fn escape_in_the_settings_of_precise_input_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = at_precise_base("Sketch.Stretch");
    assert!(!rt.cancel_transform_from_settings(), "no open settings");
    let mut setting = rt.frame.accessible_widgets[0].clone();
    setting.label = "Pin Mini-Toolbar Position".into();
    rt.frame.accessible_widgets.push(setting);
    rt.frame.popup_open = true;
    press(&mut rt, &[Key::Escape]);
    assert!(rt.active_sketch_tool().is_none());
    assert!(!shows_precise_input(&mut rt));
}
