// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on the sheet select geometry and make annotations, and undo removes them (#4399).

use super::{
    commands::GENERAL_DIMENSION,
    dimension::{Dimension, plan},
    pick::{Need, Shape, SheetPick, find},
};
use crate::runtime::tests::{
    call_wire,
    sheet_view_tests::{block_drawing, click_sheet, show},
    sketch_tool_input_tests::{Runtime, press},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{PlanarArc, PlanarCurve, SheetScene, SheetSketchShape};
use oblikovati_gui::{
    GuiDrawingSheetAction, GuiSheetDrag, GuiSheetTool, GuiShellAction, PropertyPanelEvent,
};
use oblikovati_viewport::ViewportPhysicalKey;
use serde_json::{Value, json};
use std::f64::consts::PI;

fn line(a: [f64; 2], b: [f64; 2]) -> SheetPick {
    let at = [0, 1].map(|k| 0.5 * (a[k] + b[k]));
    SheetPick {
        view: Some(0),
        at,
        shape: Shape::Line([a, b]),
    }
}

fn point(at: [f64; 2]) -> SheetPick {
    SheetPick {
        view: Some(0),
        at,
        shape: Shape::Point,
    }
}

fn length(picks: &[SheetPick], location: [f64; 2]) -> (&'static str, f64) {
    let Ok(Dimension::Linear { kind, ends: [a, b] }) = plan(picks, location, None) else {
        panic!(
            "a length of {picks:?}, got {:?}",
            plan(picks, location, None)
        );
    };
    let [dx, dy] = [0, 1].map(|k| (b[k] - a[k]).abs());
    let value = match kind {
        "horizontal" => dx,
        "vertical" => dy,
        _ => dx.hypot(dy),
    };
    (kind, value)
}

#[test]
fn the_location_selects_the_direction_of_a_length() {
    let slope = [line([0.0, 0.0], [40.0, 30.0])];
    assert_eq!(length(&slope, [20.0, 60.0]), ("horizontal", 40.0));
    assert_eq!(length(&slope, [80.0, 10.0]), ("vertical", 30.0));
    assert_eq!(length(&slope, [10.0, 20.0]), ("aligned", 50.0));
    let level = [line([0.0, 5.0], [40.0, 5.0])];
    assert_eq!(length(&level, [80.0, 5.0]), ("horizontal", 40.0));
}

#[test]
fn two_edges_give_a_distance_or_an_angle() {
    let low = line([0.0, 0.0], [40.0, 0.0]);
    let high = line([60.0, 25.0], [90.0, 25.0]);
    assert_eq!(length(&[low, high], [100.0, 10.0]), ("vertical", 25.0));
    assert_eq!(
        length(&[low, point([10.0, 7.0])], [20.0, 3.0]),
        ("vertical", 7.0)
    );

    let slope = line([0.0, 0.0], [30.0, 40.0]);
    let beside = line([8.0, -6.0], [38.0, 34.0]);
    let (kind, distance) = length(&[slope, beside], [0.0, 0.0]);
    // tol:metric — sums of a few products of coordinates below 100.
    assert!(
        kind == "aligned" && (distance - 10.0).abs() < 1e-12,
        "{kind} {distance}"
    );
    let angle = plan(&[low, slope], [20.0, 10.0], None);
    assert_eq!(
        angle,
        Ok(Dimension::Angular {
            ends: [low.at, slope.at]
        })
    );
}

#[test]
fn geometry_without_a_dimension_is_refused_by_name() {
    let low = line([0.0, 0.0], [40.0, 0.0]);
    let same_line = line([60.0, 0.0], [90.0, 0.0]);
    let slope = line([0.0, 0.0], [30.0, 40.0]);
    let far = line([80.0, 106.0], [110.0, 146.0]);
    let other_view = SheetPick {
        view: Some(1),
        ..low
    };
    for (picks, reason) in [
        (vec![low, same_line], "on one line"),
        (vec![slope, far], "opposite"),
        (vec![slope, other_view], "one view"),
        (vec![point([1.0, 1.0])], "second point"),
        (vec![point([1.0, 1.0]); 2], "different points"),
    ] {
        let refused = plan(&picks, [5.0, 5.0], None).unwrap_err();
        assert!(refused.contains(reason), "{refused}");
    }
}

#[test]
fn a_click_selects_the_end_the_curve_or_nothing() {
    let mut scene = SheetScene::empty("Sheet:1", [420.0, 297.0]);
    let (start, end) = ([10.0, 10.0], [50.0, 10.0]);
    scene.curves.push((0, PlanarCurve::Segment { start, end }));
    let half = PlanarArc {
        center: [100.0, 50.0],
        axis: [1.0, 0.0],
        radii: [20.0; 2],
        start: 0.0,
        sweep: PI,
    };
    scene.curves.push((0, PlanarCurve::Arc(half)));
    let shape = |at| find(&scene, Need::Geometry, at, 2.0).map(|pick| pick.shape);
    assert_eq!(shape([10.5, 10.5]), Some(Shape::Point));
    assert_eq!(shape([30.0, 11.0]), Some(Shape::Line([start, end])));
    let round = Shape::Round {
        center: [100.0, 50.0],
        closed: false,
    };
    assert_eq!(shape([100.0, 71.0]), Some(round));
    assert_eq!(
        shape([100.0, 30.0]),
        None,
        "the lower half is not on the sheet"
    );
    let centre = find(&scene, Need::Point, [100.0, 71.0], 2.0).unwrap();
    assert_eq!((centre.at, centre.shape), ([100.0, 50.0], Shape::Point));
}

pub(super) fn dimensions(rt: &mut Runtime) -> Vec<Value> {
    let listed = call_wire(rt, METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    listed["dimensions"].as_array().cloned().unwrap_or_default()
}

fn annotations(rt: &mut Runtime) -> usize {
    let listed = call_wire(rt, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    listed["annotations"].as_array().map_or(0, Vec::len)
}

pub(super) fn set_field(rt: &mut Runtime, field_id: &str, value: PanelValue) {
    let field_id = field_id.to_owned();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged { field_id, value });
}

/// The front view is 40 x 20 mm, with its middle at (100, 150).
#[test]
fn general_dimension_follows_the_model_and_undo_removes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command(GENERAL_DIMENSION).unwrap();
    assert_eq!(rt.status_message(), "Select model or sketch geometry");
    click_sheet(&mut rt, [100.0, 140.0]);
    let prompt = "Select additional geometry or a dimension location";
    assert_eq!(rt.status_message(), prompt);
    click_sheet(&mut rt, [100.0, 125.0]);
    let added = dimensions(&mut rt);
    assert_eq!(added.len(), 1);
    assert_eq!(
        (&added[0]["type"], &added[0]["valueMm"]),
        (&json!("horizontal"), &json!(40.0))
    );

    let title = |rt: &Runtime| {
        rt.shell()
            .property_panel()
            .active_spec()
            .map(|it| it.title.clone())
    };
    assert_eq!(title(&rt).as_deref(), Some("Edit Dimension"));
    set_field(&mut rt, "text", PanelValue::Text("<<>> TYP".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    show(&mut rt);
    assert_eq!(title(&rt), None);
    assert_eq!(dimensions(&mut rt)[0]["text"], "40.00 TYP");

    for left in [1, 0] {
        rt.start_command("Edit.Undo").unwrap();
        assert_eq!(dimensions(&mut rt).len(), left);
    }
}

#[test]
fn a_double_click_on_the_text_opens_the_dimension() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    let args = json!({"viewName": "Front", "type": "horizontal",
        "x1": 80.0, "y1": 140.0, "x2": 120.0, "y2": 140.0, "offsetMm": -15.0});
    call_wire(&mut rt, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, args);
    show(&mut rt);
    click_sheet(&mut rt, [100.0, 125.0]);
    click_sheet(&mut rt, [100.0, 125.0]);
    let panel = rt.shell().property_panel().active_spec();
    assert_eq!(
        panel.map(|spec| spec.title.as_str()),
        Some("Edit Dimension")
    );
}

/// The preview goes through the last pointer position that the window of the sheet reported.
#[test]
fn the_window_of_the_sheet_shows_the_dimension_at_the_pointer() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    rt.start_command(GENERAL_DIMENSION).unwrap();
    click_sheet(&mut rt, [100.0, 140.0]);
    let selected = rt.shown_sheet_tool().preview.len();
    let point = GuiShellAction::PointAtSheet(drawing, [100.0, 125.0]);
    rt.run_action(&point).unwrap();
    let shown = rt.shown_sheet_tool();
    assert!(shown.follows_pointer);
    let mut points = shown.preview.iter().flat_map(|(_, line)| line);
    assert!(
        points.any(|at| (at[1] - 125.0).abs() < 1e-6), // tol:test
        "{selected} lines before, now {:?}",
        shown.preview
    );
}

#[test]
fn a_command_does_not_go_to_another_drawing() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [part, drawing]) = block_drawing();
    rt.start_command(GENERAL_DIMENSION).unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    show(&mut rt);
    call_wire(&mut rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": drawing}));
    show(&mut rt);
    assert_eq!(rt.shown_sheet_tool(), GuiSheetTool::default());
}

#[test]
fn enter_finishes_a_dimension_set() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.ChainDimension").unwrap();
    click_sheet(&mut rt, [80.0, 140.0]);
    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    assert!(
        rt.status_message().contains("at least 2 points, got 1"),
        "{}",
        rt.status_message()
    );
    click_sheet(&mut rt, [120.0, 140.0]);
    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    let added = dimensions(&mut rt);
    assert_eq!((added.len(), &added[0]["valueMm"]), (1, &json!(40.0)));
}

#[test]
fn general_table_is_placed_by_a_click_and_undo_removes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.GeneralTable").unwrap();
    set_field(&mut rt, "columns", PanelValue::Expression("2".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert_eq!(
        rt.status_message(),
        "Click a location on the sheet to place table"
    );
    assert_eq!(annotations(&mut rt), 0);
    click_sheet(&mut rt, [200.0, 250.0]);
    assert_eq!(annotations(&mut rt), 1, "{}", rt.status_message());
    assert!(!rt.shell().property_panel().is_open());
    let sheet = rt.active_sheet().expect("a sheet");
    assert!(sheet.texts.iter().any(|text| text.text == "Column 2"));
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(annotations(&mut rt), 0);
}

#[test]
fn a_double_click_on_a_table_changes_its_cells() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.GeneralTable").unwrap();
    click_sheet(&mut rt, [200.0, 250.0]);
    let on_table = [210.0, 238.0];
    click_sheet(&mut rt, on_table);
    click_sheet(&mut rt, on_table);
    set_field(&mut rt, "row", PanelValue::Expression("2".into()));
    set_field(&mut rt, "cell:1:0", PanelValue::Text("BOLT".into()));
    click_sheet(&mut rt, on_table);
    assert!(rt.status_message().contains("press OK or Cancel"));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    show(&mut rt);
    let sheet = rt.active_sheet().expect("a sheet");
    assert!(sheet.texts.iter().any(|text| text.text == "BOLT"));
    assert_eq!(annotations(&mut rt), 1);
}

#[test]
fn placed_commands_add_one_annotation() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    for (index, command) in ["Drawing.RevisionTable", "Drawing.PartsList"]
        .into_iter()
        .enumerate()
    {
        rt.start_command(command).unwrap();
        click_sheet(&mut rt, [200.0, 200.0]);
        assert_eq!(
            annotations(&mut rt),
            index + 1,
            "{command}: {}",
            rt.status_message()
        );
    }
}

#[test]
fn a_chamfer_note_measures_along_the_reference_edge() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    // Clicks have the resolution of a pixel, thus the exact chamfer does not come from clicks.
    let sketch = rt.workspace.start_view_sketch("Front").unwrap();
    let chamfer = [[88.0, 145.0], [98.0, 155.0]];
    rt.workspace
        .draw_in_view_sketch(("Front", &sketch), SheetSketchShape::Line, chamfer)
        .unwrap();
    rt.start_command("Drawing.ChamferNote").unwrap();
    for at in [[94.0, 151.0], [104.0, 140.0]] {
        click_sheet(&mut rt, at);
    }
    let listed = call_wire(&mut rt, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    let tag = &listed["annotations"][0]["tag"];
    assert_eq!(tag, "10.00 x 45.0°", "{}", rt.status_message());
}

#[test]
fn zoom_all_asks_for_the_full_sheet() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    let before = rt.shown_sheet_tool().fits;
    rt.start_command("View.ZoomAll").unwrap();
    assert_eq!(rt.shown_sheet_tool().fits, before + 1);
}

#[test]
fn pan_and_previous_view_leave_the_running_command() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.GeneralDimension").unwrap();
    let asked = rt.status_message().to_owned();
    rt.start_command("View.Pan").unwrap();
    assert_eq!(rt.shown_sheet_tool().drag, Some(GuiSheetDrag::Pan));
    rt.escape_active_interaction();
    assert_eq!(rt.shown_sheet_tool().drag, None);
    assert_eq!(
        rt.status_message(),
        asked,
        "the command waits for its click"
    );
    let before = rt.shown_sheet_tool().returns;
    rt.start_command("View.Previous").unwrap();
    assert_eq!(rt.shown_sheet_tool().returns, before + 1);
}

#[test]
fn a_sheet_command_needs_a_drawing_and_escape_ends_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [part, drawing]) = block_drawing();
    call_wire(&mut rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    show(&mut rt);
    let refused = rt.start_command(GENERAL_DIMENSION).unwrap_err();
    assert!(refused.contains("expected a drawing"), "{refused}");
    call_wire(&mut rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": drawing}));
    show(&mut rt);
    rt.start_command(GENERAL_DIMENSION).unwrap();
    click_sheet(&mut rt, [100.0, 140.0]);
    rt.escape_active_interaction();
    click_sheet(&mut rt, [100.0, 125.0]);
    assert_eq!(dimensions(&mut rt).len(), 0);
}

#[test]
fn crop_and_align_change_the_selected_view() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    let second = json!({"name": "Second", "orientation": "front", "scale": 1.0,
        "centerXmm": 200.0, "centerYmm": 165.0});
    call_wire(&mut rt, METHOD_DRAWING_VIEWS_ADD_BASE, second);
    show(&mut rt);
    rt.start_command("Drawing.AlignView").unwrap();
    click_sheet(&mut rt, [200.0, 165.0]);
    click_sheet(&mut rt, [100.0, 150.0]);
    rt.start_command("Drawing.CropView").unwrap();
    click_sheet(&mut rt, [100.0, 150.0]);
    click_sheet(&mut rt, [110.0, 145.0]);
    click_sheet(&mut rt, [90.0, 155.0]);
    let status = rt.status_message().to_owned();
    let listed = call_wire(&mut rt, METHOD_DRAWING_VIEWS_LIST, json!({}));
    assert_eq!(listed["views"][1]["centerYmm"], json!(150.0), "{status}");
    assert_eq!(listed["views"][0]["cropCount"], json!(1), "{status}");
}

#[test]
fn a_break_is_made_with_clicks_and_the_browser_edits_and_deletes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    rt.start_command("Drawing.BreakView").unwrap();
    assert!(!rt.shell.property_panel().spec().is_some(), "no view yet");
    for at in [[100.0, 150.0], [95.0, 150.0], [105.0, 150.0]] {
        click_sheet(&mut rt, at);
    }
    assert!(
        !rt.shell.property_panel().spec().is_some(),
        "{}",
        rt.status_message()
    );
    let items = |rt: &Runtime| rt.active_sheet().unwrap().items.clone();
    let [item] = <[_; 1]>::try_from(items(&rt)).expect("one break");
    let (view, item) = (item.view, item.name);
    let act = |rt: &mut Runtime, action| rt.run_sheet_action(&action);
    let key = || (view.clone(), item.clone());
    let (view, item) = key();
    act(
        &mut rt,
        GuiDrawingSheetAction::SelectItem {
            drawing,
            view,
            item,
        },
    )
    .unwrap();
    assert_eq!(rt.selected_item_lines().len(), 2);
    let (view, item) = key();
    act(
        &mut rt,
        GuiDrawingSheetAction::EditItem {
            drawing,
            view,
            item,
        },
    )
    .unwrap();
    assert!(rt.shell.property_panel().spec().is_some());
    rt.escape_active_interaction();
    let (view, item) = key();
    act(
        &mut rt,
        GuiDrawingSheetAction::DeleteItem {
            drawing,
            view,
            item,
        },
    )
    .unwrap();
    show(&mut rt);
    assert!(items(&rt).is_empty() && rt.selected_item_lines().is_empty());
}
