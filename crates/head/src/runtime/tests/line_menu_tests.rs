// SPDX-License-Identifier: GPL-2.0-only

//! The Line command draws each segment at once, and its menu ends, restarts, or closes the chain
//! (#4430).

use super::{
    sketch_marks_tests::push_button,
    sketch_tool_input_tests::{
        Runtime, active_tool, click, entities, frame, hover, open_sketch, pixel, press,
    },
    viewport_menu_tests::right_click,
};
use oblikovati_gui::GuiViewportMenuRow;
use oblikovati_viewport::{ViewportButton, ViewportPhysicalKey as Key};

const START: &str = "Select start of line or enter coordinates";

/// An open sketch with the active Line command after clicks at `corners`.
fn chain(corners: &[[f64; 2]]) -> Runtime {
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    for corner in corners {
        click(&mut rt, *corner);
    }
    frame(&mut rt);
    rt
}

fn line_count(rt: &mut Runtime) -> usize {
    entities(rt, "line").len()
}

/// Open the menu and return its row or its sector `label`.
fn menu_row(rt: &mut Runtime, label: &str) -> GuiViewportMenuRow {
    let free = pixel(rt, [-3.0, -3.0]);
    right_click(rt, free);
    let menu = rt.viewport_menu().expect("menu of the active Line command");
    let sectors = menu.sectors.into_iter().map(|sector| sector.row);
    let mut rows = sectors.chain(menu.rows);
    let row = rows.find(|row| row.label == label);
    row.unwrap_or_else(|| panic!("menu row {label:?}: expected it"))
}

fn choose(rt: &mut Runtime, label: &str) {
    let row = menu_row(rt, label);
    // The window asks the row and its action.
    let state = rt.build_frame_commands();
    assert!(row.enabled && row.action.enabled(&state), "{label} is gray");
    rt.handle_shell_action(&row.action);
    // The window closes the menu with the choice, and reports it for two frames more.
    rt.close_viewport_menu();
    frame(rt);
    frame(rt);
    frame(rt);
}

#[test]
fn each_segment_is_in_the_sketch_at_once_and_is_one_step_of_undo() {
    let _lease = crate::test_context::acquire();
    let mut rt = chain(&[[0.0, 0.0], [3.0, 0.0]]);
    assert_eq!(line_count(&mut rt), 1);
    click(&mut rt, [3.0, 2.0]);
    assert_eq!(line_count(&mut rt), 2);
    assert_eq!(
        rt.status_message(),
        "Select end of line, or press Enter to finish"
    );
    choose(&mut rt, "OK");
    assert_eq!(active_tool(&rt), None);
    for left in [1, 0] {
        rt.start_command("edit.undo").expect("undo");
        assert_eq!(line_count(&mut rt), left);
    }
}

#[test]
fn close_draws_the_last_side_and_restart_keeps_the_segments() {
    let _lease = crate::test_context::acquire();
    let mut rt = chain(&[[0.0, 0.0], [3.0, 0.0]]);
    assert!(!menu_row(&mut rt, "Close").enabled, "one segment");
    rt.close_viewport_menu();
    click(&mut rt, [3.0, 2.0]);
    choose(&mut rt, "Close");
    assert_eq!(line_count(&mut rt), 3);
    assert_eq!(rt.status_message(), START);

    click(&mut rt, [1.0, -1.0]);
    click(&mut rt, [2.0, -1.5]);
    assert_eq!(line_count(&mut rt), 4, "{}", rt.status_message());
    choose(&mut rt, "Restart");
    assert_eq!(line_count(&mut rt), 4);
    assert_eq!(rt.status_message(), START);
}

#[test]
fn a_second_click_at_the_last_corner_ends_the_chain() {
    let _lease = crate::test_context::acquire();
    let mut rt = chain(&[[0.0, 0.0], [3.0, 1.0], [3.0, 1.0]]);
    assert_eq!(line_count(&mut rt), 1);
    assert_eq!(rt.status_message(), START);
}

#[test]
fn a_typed_length_and_angle_make_two_dimensions() {
    let _lease = crate::test_context::acquire();
    let mut rt = chain(&[[0.0, 0.0]]);
    hover(&mut rt, [2.0, 0.5]);
    press(&mut rt, &[Key::Alpha1, Key::Alpha0, Key::Tab]);
    press(&mut rt, &[Key::Alpha3, Key::Alpha0, Key::Enter]);
    let line = &entities(&mut rt, "line")[0]["points"];
    let ends: Vec<[f64; 2]> = serde_json::from_value(line.clone()).expect("ends");
    let [x, y] = [ends[1][0] - ends[0][0], ends[1][1] - ends[0][1]];
    assert!((x.hypot(y) - 1.0).abs() < 1.0e-9, "{ends:?}"); // tol:test
    assert!((y.atan2(x).to_degrees() - 30.0).abs() < 1.0e-6, "{ends:?}"); // tol:test
    press(&mut rt, &[Key::Escape]);
    frame(&mut rt);
    let labels = rt.build_frame_commands().dimension_labels;
    let texts: Vec<_> = labels.into_iter().map(|label| label.text).collect();
    assert_eq!(texts, ["10", "30.00"]);
}

/// The next segment needs the end of the last one, thus Undo waits for the end of the command.
#[test]
fn undo_keeps_the_segments_of_an_open_chain() {
    let _lease = crate::test_context::acquire();
    let mut rt = chain(&[[0.0, 0.0], [3.0, 0.0], [3.0, 2.0]]);
    rt.start_command("Edit.Undo").expect("undo in Line");
    assert_eq!(line_count(&mut rt), 2);
    assert_eq!(active_tool(&rt).as_deref(), Some("Sketch.Line"));
    choose(&mut rt, "OK");
    rt.start_command("Edit.Undo").expect("undo at Ready");
    assert_eq!(line_count(&mut rt), 1);
}

/// A drag starts at the last corner, thus only its release tells that it is not a click.
#[test]
fn a_drag_from_the_last_corner_keeps_the_chain() {
    let _lease = crate::test_context::acquire();
    for (release, start_again) in [([2.0, 2.0], false), ([3.0, 0.0], true)] {
        let mut rt = chain(&[[0.0, 0.0], [3.0, 0.0]]);
        let [from, to] = [[3.0, 0.0], release].map(|at| pixel(&rt, at));
        push_button(&mut rt, ViewportButton::Left, from, true);
        assert_ne!(rt.status_message(), START, "a press alone ends nothing");
        push_button(&mut rt, ViewportButton::Left, to, false);
        assert_eq!(rt.status_message() == START, start_again, "{release:?}");
        assert_eq!(line_count(&mut rt), 1);
    }
}

#[test]
fn trim_context_menu_offers_extend_trim_split_with_trim_checked_and_escape_cancels() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Trim").expect("trim tool");
    let free = pixel(&rt, [-3.0, -3.0]);
    right_click(&mut rt, free);
    let menu = rt.viewport_menu().expect("active Trim context menu");
    let labels: Vec<(&str, bool)> = menu
        .rows
        .iter()
        .map(|r| (r.label.as_str(), r.checked))
        .collect();
    assert_eq!(
        labels,
        [
            ("Extend", false),
            ("Trim", true),
            ("Split", false),
            ("Cancel", false),
        ]
    );
    press(&mut rt, &[Key::Escape]);
    assert!(rt.viewport_menu().is_none());
    assert_eq!(active_tool(&rt), None);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn stretch_select_all_updates_status_to_click_to_continue() {
    let _lease = crate::test_context::acquire();
    let mut rt = chain(&[[0.0, 0.0], [3.0, 0.0]]);
    choose(&mut rt, "OK");
    let line_id = entities(&mut rt, "line")[0]["id"]
        .as_u64()
        .expect("line id");
    let identity = rt.workspace().sketch_at_wire_index(0).expect("sketch");
    rt.start_command("Sketch.Stretch").expect("stretch tool");
    super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_MODEL_SELECT,
        serde_json::json!({"refs": [format!("sketch:{identity}/entity/{line_id}")]}),
    );
    assert_eq!(rt.status_message(), "Click to continue");
}

#[test]
fn the_cancel_row_ends_trim_extend_and_split() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    for tool in ["Sketch.Trim", "Sketch.Extend", "Sketch.Split"] {
        rt.start_command(tool).expect("a tool that changes a curve");
        let free = pixel(&rt, [-3.0, -3.0]);
        right_click(&mut rt, free);
        choose(&mut rt, "Cancel");
        assert_eq!(active_tool(&rt), None, "{tool}");
        assert_eq!(rt.status_message(), "Ready", "{tool}");
    }
}
