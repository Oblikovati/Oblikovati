// SPDX-License-Identifier: GPL-2.0-only
//! The options of the menu of the running dimension command (#4434).
//!
//! The front view is 40 x 20 mm, with its middle at (100, 150).

use crate::runtime::shell_actions::sheet_tools::tests::{dimensions, set_field};
use crate::runtime::tests::{
    sheet_view_tests::{block_drawing, click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiSheetDimensionChange, GuiShellAction,
    GuiViewportMenuRow as Row, PropertyPanelEvent,
};

const COMMAND: &str = "Drawing.GeneralDimension";
const LOW_EDGE: [f64; 2] = [90.0, 140.0];
const RIGHT_EDGE: [f64; 2] = [120.0, 146.0];

/// The command runs without its editor.
fn started() -> (Runtime, u64) {
    let (mut rt, [_, drawing]) = block_drawing();
    rt.start_command(COMMAND).unwrap();
    rt.frame.places_dimension_only = true;
    (rt, drawing)
}

fn choose(rt: &mut Runtime, drawing: u64, row: &'static str) -> Result<(), String> {
    let action = Sheet::ChooseForDimension { drawing, row };
    rt.run_action(&GuiShellAction::DrawingSheet(action))
        .map(drop)
}

/// The labels of the rows and of the rows below them, with a mark for each checked one.
fn labels(rows: &[Row]) -> Vec<String> {
    let label = |row: &Row| format!("{}{}", row.label, if row.checked { "*" } else { "" });
    let below = |row: &Row| {
        let mut own = vec![label(row)];
        own.extend(labels(&row.rows));
        own
    };
    rows.iter().flat_map(below).collect()
}

fn kind_and_value(rt: &mut Runtime) -> (String, f64) {
    let added = dimensions(rt).pop().expect("a dimension");
    let kind = added["type"].as_str().unwrap().to_owned();
    (kind, added["valueMm"].as_f64().unwrap())
}

#[test]
fn two_edges_offer_the_types_and_the_chosen_one_wins_over_the_location() {
    let _lease = crate::test_context::acquire();
    let (mut rt, drawing) = started();
    let empty = labels(&rt.dimension_type_rows(drawing));
    assert!(
        !empty
            .iter()
            .any(|label| label.starts_with("Dimension Type"))
    );
    click_sheet(&mut rt, LOW_EDGE);
    let shown = labels(&rt.dimension_type_rows(drawing));
    for label in [
        "Arrowheads Inside*",
        "Parallel*",
        "Horizontal",
        "Linear Sum",
    ] {
        assert!(shown.iter().any(|own| own == label), "{label}: {shown:?}");
    }
    click_sheet(&mut rt, RIGHT_EDGE);
    choose(&mut rt, drawing, "Vertical").unwrap();
    // The location is above the view, thus Parallel would measure the horizontal distance.
    click_sheet(&mut rt, [100.0, 175.0]);
    assert_eq!(kind_and_value(&mut rt), ("vertical".into(), 20.0));
}

#[test]
fn rotated_takes_its_direction_from_the_first_edge() {
    let _lease = crate::test_context::acquire();
    let (mut rt, drawing) = started();
    click_sheet(&mut rt, LOW_EDGE);
    choose(&mut rt, drawing, "Rotated").unwrap();
    assert_eq!(rt.status_message(), "Select linear geometry");
    assert!(rt.frame.sheet_tool.picks.is_empty());
    click_sheet(&mut rt, LOW_EDGE);
    click_sheet(&mut rt, RIGHT_EDGE);
    click_sheet(&mut rt, [140.0, 150.0]);
    assert_eq!(kind_and_value(&mut rt), ("horizontal".into(), 40.0));
}

#[test]
fn linear_sum_refuses_what_is_not_a_spacing_dimension() {
    let _lease = crate::test_context::acquire();
    let (mut rt, drawing) = started();
    click_sheet(&mut rt, LOW_EDGE);
    choose(&mut rt, drawing, "Linear Sum").unwrap();
    assert_eq!(rt.status_message(), "Select a spacing dimension");
    click_sheet(&mut rt, LOW_EDGE);
    let refusal = "expected a dimension with equal spaces, got no dimension";
    assert!(rt.status_message().contains(refusal));
    assert!(dimensions(&mut rt).is_empty());
}

#[test]
fn an_unknown_type_and_a_missing_crossing_are_refused_by_name() {
    let _lease = crate::test_context::acquire();
    let (mut rt, drawing) = started();
    let refused = choose(&mut rt, drawing, "Diagonal").unwrap_err();
    assert!(refused.contains("Diagonal"), "{refused}");
    let refused = choose(&mut rt, drawing, "Intersection").unwrap_err();
    assert!(refused.contains("not parallel"), "{refused}");
}

#[test]
fn a_new_dimension_gets_the_arrowheads_of_the_menu() {
    let _lease = crate::test_context::acquire();
    let (mut rt, drawing) = started();
    click_sheet(&mut rt, LOW_EDGE);
    choose(&mut rt, drawing, "Arrowheads Inside").unwrap();
    click_sheet(&mut rt, [100.0, 125.0]);
    let name = dimensions(&mut rt)[0]["name"].as_str().unwrap().to_owned();
    let panel = rt.workspace.drawing_dimension_panel(&name).unwrap();
    let shown = format!("{panel:?}");
    let inside = shown.matches("Arrowhead Inside\", checked: true").count();
    assert_eq!(inside, 0, "{shown}");
}

#[test]
fn the_answer_for_new_dimensions_stays_after_cancel() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = started();
    rt.frame.places_dimension_only = false;
    click_sheet(&mut rt, LOW_EDGE);
    click_sheet(&mut rt, [100.0, 125.0]);
    assert!(rt.shell.property_panel().is_open());
    set_field(&mut rt, "when_created", PanelValue::Toggle(false));
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    assert!(rt.frame.places_dimension_only);
}

#[test]
fn the_menu_opens_the_window_of_one_arrowhead() {
    let _lease = crate::test_context::acquire();
    let (mut rt, drawing) = started();
    click_sheet(&mut rt, LOW_EDGE);
    click_sheet(&mut rt, [100.0, 125.0]);
    let dimension = dimensions(&mut rt)[0]["name"].as_str().unwrap().to_owned();
    let change = GuiSheetDimensionChange::FirstArrowhead;
    let edit = Sheet::ChangeDimension {
        drawing,
        dimension,
        change,
    };
    rt.run_action(&GuiShellAction::DrawingSheet(edit)).unwrap();
    assert_eq!(rt.status_message(), "Change Arrowhead");
    set_field(&mut rt, "arrowhead", PanelValue::Choice("Open".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    show(&mut rt);
    assert!(!rt.shell.property_panel().is_open());
}
