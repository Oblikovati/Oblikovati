// SPDX-License-Identifier: GPL-2.0-only
//! Baseline dimensions with the mouse on a view of a block: 40 mm wide and 20 mm high (#4434).

use super::tests::dimensions;
use crate::runtime::tests::{
    sheet_view_tests::{block_drawing, click_sheet, show},
    sketch_tool_input_tests::Runtime,
};

const LEFT_EDGE: [f64; 2] = [80.0, 150.0];
const RIGHT_EDGE: [f64; 2] = [120.0, 150.0];

fn lengths(rt: &mut Runtime) -> Vec<f64> {
    let dims = dimensions(rt);
    let values = dims.iter().map(|dim| dim["valueMm"].as_f64());
    values.map(|value| value.expect("a length")).collect()
}

/// Start the command and select geometry; the command then waits for the place.
fn select(rt: &mut Runtime, command: &str, geometry: &[[f64; 2]]) {
    rt.start_command(command).unwrap();
    assert_eq!(rt.status_message(), "Select model or sketch geometry");
    for at in geometry {
        click_sheet(rt, *at);
    }
    assert!(rt.finish_sheet_points());
    assert_eq!(rt.status_message(), "Select a dimension location");
}

#[test]
fn a_place_beside_the_view_measures_heights_and_takes_more_geometry() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    select(&mut rt, "Drawing.BaselineDimension", &[LEFT_EDGE]);
    rt.frame.sheet_tool.point_at([150.0, 150.0]);
    let command = rt.shown_sheet_tool().command;
    assert_eq!(command, Some("Drawing.BaselineDimension"));
    let previews = rt.shown_sheet_tool().marks;
    let previews = previews.iter().filter(|it| it.name == "Dimension Preview");
    assert_eq!(previews.count(), 1);
    click_sheet(&mut rt, [150.0, 150.0]);
    assert_eq!(lengths(&mut rt), [20.0], "{}", rt.status_message());
    let more = "Select additional model or sketch geometry";
    assert_eq!(rt.status_message(), more);
    click_sheet(&mut rt, [120.0, 160.0]);
    assert_eq!(lengths(&mut rt), [20.0, 20.0], "{}", rt.status_message());
    assert_eq!(rt.status_message(), more);
    show(&mut rt);
    assert!(rt.finish_sheet_points());
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn a_place_below_the_view_measures_widths() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    let edges = [LEFT_EDGE, RIGHT_EDGE];
    select(&mut rt, "Drawing.BaselineSet", &edges);
    click_sheet(&mut rt, [100.0, 110.0]);
    assert_eq!(lengths(&mut rt), [40.0], "{}", rt.status_message());
    rt.start_command("Edit.Undo").unwrap();
    assert!(lengths(&mut rt).is_empty(), "one step of the undo");
}

#[test]
fn a_place_without_a_length_is_refused_and_the_command_stays() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    select(&mut rt, "Drawing.BaselineDimension", &[LEFT_EDGE]);
    click_sheet(&mut rt, [100.0, 110.0]);
    let status = rt.status_message();
    assert!(status.contains("away from the origin"), "{status}");
    click_sheet(&mut rt, [60.0, 150.0]);
    assert_eq!(lengths(&mut rt), [20.0], "{}", rt.status_message());
}
