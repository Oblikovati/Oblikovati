// SPDX-License-Identifier: GPL-2.0-only
//! Ordinate dimensions with the mouse on a view of a block: 40 mm wide, 20 mm high (#4434).

use crate::runtime::{
    shell_actions::sheet_tools::tests::dimensions,
    tests::{
        sheet_view_tests::{block_drawing, click_sheet, show},
        sketch_tool_input_tests::Runtime,
    },
};
use oblikovati_gui::{GuiDrawingSheetAction as Sheet, GuiSheetPick, GuiShellAction};

const CORNER: [f64; 2] = [80.0, 140.0];
const PLACE: [f64; 2] = [150.0, 150.0];

fn values(rt: &mut Runtime) -> Vec<f64> {
    let dims = dimensions(rt);
    let values = dims.iter().map(|dim| dim["valueMm"].as_f64());
    values.map(|value| value.expect("a coordinate")).collect()
}

fn marks(rt: &Runtime, name: &str) -> usize {
    let marks = rt.shown_sheet_tool().marks;
    marks.iter().filter(|mark| mark.name == name).count()
}

/// Labels at 0 and 20 mm from the lower left corner of the view.
fn placed_ordinates(rt: &mut Runtime) {
    rt.start_command("Drawing.OrdinateDimension").unwrap();
    assert_eq!(rt.status_message(), "Select a view");
    click_sheet(rt, [100.0, 150.0]);
    assert_eq!(rt.status_message(), "Select origin location");
    rt.frame.sheet_tool.point_at(CORNER);
    assert_eq!(marks(rt, "Origin Indicator"), 1);
    click_sheet(rt, CORNER);
    assert_eq!(rt.status_message(), "Select model or sketch geometry");
    click_sheet(rt, [100.0, 160.0]);
    assert!(rt.finish_sheet_points());
    rt.frame.sheet_tool.point_at(PLACE);
    assert_eq!((marks(rt, "Ordinate Leader"), marks(rt, "20.00")), (2, 1));
    click_sheet(rt, PLACE);
    assert_eq!(values(rt), [0.0, 20.0], "{}", rt.status_message());
    assert!(rt.finish_sheet_points());
    assert_eq!(rt.status_message(), "Ready");
    show(rt);
}

#[test]
fn ordinates_start_at_a_corner_of_the_view() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    placed_ordinates(&mut rt);
}

#[test]
fn a_set_starts_at_an_indicator_and_its_menu_turns_the_signs() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    placed_ordinates(&mut rt);
    rt.start_command("Drawing.OrdinateSet").unwrap();
    assert_eq!(rt.status_message(), "Select origin point");
    click_sheet(&mut rt, CORNER);
    click_sheet(&mut rt, [100.0, 160.0]);
    rt.finish_sheet_points();
    click_sheet(&mut rt, [170.0, 150.0]);
    assert_eq!(values(&mut rt).len(), 4, "{}", rt.status_message());
    assert!(rt.end_sheet_command());
    show(&mut rt);
    let click = GuiSheetPick {
        drawing,
        sheet_mm: [170.0, 160.0],
        mm_per_pixel: 0.2,
        double_click: false,
        from_mm: None,
        text: None,
    };
    let (_, rows) = rt.ordinate_menu_at(&click).expect("the menu of a label");
    let rows: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    let expected = [
        "Continuous Running",
        "Reverse Direction",
        "Options",
        "Precision",
        "Edit",
        "Text",
        "Add Member",
    ];
    assert_eq!(rows, expected);
    assert_eq!(marks(&rt, "Selected Dimension"), 2);
    let dimension = rt.dimension_at(click.sheet_mm).expect("a label");
    for row in ["Positive Both Directions", "Reverse Direction"] {
        let dimension = dimension.clone();
        let action = Sheet::ChooseForOrdinates {
            drawing,
            dimension,
            row,
        };
        rt.run_action(&GuiShellAction::DrawingSheet(action))
            .unwrap();
    }
    assert_eq!(values(&mut rt), [0.0, 20.0, 0.0, -20.0]);
}

#[test]
fn a_new_set_takes_the_options_that_the_menu_turned_before() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    rt.start_command("Drawing.OrdinateSet").unwrap();
    // The origin is at the upper corner, thus the lower corner is below it.
    click_sheet(&mut rt, [80.0, 160.0]);
    let rows = rt.new_ordinate_rows(drawing);
    let rows: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(rows, ["Continuous Running", "Reverse Direction", "Options"]);
    let action = Sheet::ChooseForOrdinates {
        drawing,
        dimension: String::new(),
        row: "Positive Both Directions",
    };
    rt.run_action(&GuiShellAction::DrawingSheet(action))
        .unwrap();
    click_sheet(&mut rt, CORNER);
    rt.finish_sheet_points();
    click_sheet(&mut rt, PLACE);
    assert_eq!(values(&mut rt), [0.0, -20.0], "{}", rt.status_message());
    assert!(
        rt.new_ordinate_rows(drawing).is_empty(),
        "the set is on the sheet"
    );
}

#[test]
fn edit_opens_the_editor_of_a_label() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    placed_ordinates(&mut rt);
    let name = rt.dimension_at([150.0, 160.0]).expect("a label");
    rt.edit_sheet_dimension(&name).unwrap();
    let panel = rt.shell().property_panel().active_spec();
    assert_eq!(
        panel.map(|spec| spec.title.as_str()),
        Some("Edit Dimension")
    );
}
