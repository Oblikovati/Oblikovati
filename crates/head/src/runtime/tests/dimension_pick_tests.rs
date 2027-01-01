// SPDX-License-Identifier: GPL-2.0-only
//! Measure, Select Feature Dimension, and Tolerance in the menu of a size (#4432).

use super::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
    sketch_tool_input_tests::{click, entities},
    sketch_transform_tests::{started, switch},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_SKETCH_ADD_DIMENSION;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{PropertyPanelEvent, declarative::QuantityTool};
use oblikovati_viewport::ViewportPhysicalKey;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A box whose sketch has the width 20 mm as a dimension beside the box.
fn box_with_a_width() -> Runtime {
    let mut rt = runtime_over_box();
    let line = &entities(&mut rt, "line")[0]["id"];
    let width = json!({"sketchIndex": 0, "kind": "distance", "entities": [line],
        "expression": "20 mm", "textPoint": [1.0, -0.4]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, width);
    rt.sync_display_from_workspace().unwrap();
    frame(&mut rt);
    rt
}

fn start(rt: &mut Runtime, tool: QuantityTool) {
    let field_id = "distance".into();
    rt.handle_property_panel_event(&PropertyPanelEvent::QuantityTool { field_id, tool });
    frame(rt);
}

fn click_the_width(rt: &mut Runtime) -> String {
    let texts = rt.dimension_texts();
    let width = texts.iter().find(|it| it.text == "20");
    let width = width.expect("the width is in the view");
    let parameter = width.parameter.clone();
    super::ribbon_area_tests::click_on(rt, "20");
    parameter
}

fn distance(rt: &Runtime) -> PanelValue {
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    let mut values = tool.commit_values();
    let shown = values.remove("distance");
    shown.unwrap_or_else(|| panic!("no distance: {}", rt.status_message()))
}

#[test]
fn measure_puts_the_parameter_of_a_dimension_into_the_field() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_with_a_width();
    let sketch = rt.frame.projection.browser().unwrap().sketches[0].clone();
    if !sketch.visible {
        let document = rt.active_document_number().unwrap();
        let show = oblikovati_gui::GuiShellAction::SetSketchVisibility {
            document,
            sketch: sketch.id,
            visible: true,
        };
        rt.run_action(&show).unwrap();
        frame(&mut rt);
    }
    rt.start_command("Create.Extrude").unwrap();
    frame(&mut rt);
    start(&mut rt, QuantityTool::Measure);
    assert!(rt.status_message().contains("Select an item to measure"));
    let parameter = click_the_width(&mut rt);
    assert_eq!(distance(&rt), PanelValue::Expression(parameter.clone()));
    click_the_width(&mut rt);
    let twice = format!("{parameter}{parameter}");
    assert_eq!(distance(&rt), PanelValue::Expression(twice));
}

#[test]
fn a_face_shows_the_dimensions_of_its_feature_for_the_field() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_with_a_width();
    rt.start_command("Create.Extrude").unwrap();
    frame(&mut rt);
    start(&mut rt, QuantityTool::FeatureDimension);
    let status = rt.status_message().to_owned();
    assert!(
        status.contains("feature") && status.contains("dimension"),
        "{status}"
    );
    super::part_panel_picks_tests::click_at(&mut rt, [1.0, 0.5]);
    let parameter = click_the_width(&mut rt);
    assert_eq!(distance(&rt), PanelValue::Expression(parameter));
}

#[test]
fn only_a_size_with_a_parameter_has_a_tolerance() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Create.Extrude").unwrap();
    start(&mut rt, QuantityTool::Tolerance);
    let status = rt.status_message();
    assert!(status.contains("no parameter yet"), "{status}");
    let feature = rt.frame.projection.browser_features()[0].id;
    let feature = oblikovati_foundation::FeatureId::new(feature.0).unwrap();
    rt.open_feature_edit(feature).unwrap();
    start(&mut rt, QuantityTool::Tolerance);
    assert_eq!(rt.status_message(), "Tolerance");
    assert!(super::ribbon_area_tests::bounds(&rt, "Hole").is_some());
}

/// Rotate with the upper of two lines and its start as the center. The lower line has a length.
fn rotate_beside_a_length() -> Runtime {
    let mut rt = rotate_without_picks();
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    click(&mut rt, [0.0, 1.0]);
    frame(&mut rt);
    rt
}

fn rotate_without_picks() -> Runtime {
    without_picks("Sketch.Rotate")
}

fn without_picks(command: &str) -> Runtime {
    let mut rt = started(command);
    let line = &entities(&mut rt, "line")[0]["id"];
    let length = json!({"sketchIndex": 0, "kind": "distance", "entities": [line],
        "expression": "30 mm", "textPoint": [1.5, -0.6]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, length);
    rt.sync_display_from_workspace().unwrap();
    frame(&mut rt);
    rt
}

fn sketch_angle(rt: &Runtime) -> Option<PanelValue> {
    let tool = rt.workspace().repl().active_tool().expect("Rotate");
    tool.commit_values().remove("primary")
}

#[test]
fn a_dimension_of_the_open_sketch_is_not_a_feature_dimension() {
    let _lease = crate::test_context::acquire();
    let mut rt = rotate_beside_a_length();
    let before = sketch_angle(&rt);
    let (field_id, tool) = ("primary".into(), QuantityTool::FeatureDimension);
    rt.handle_property_panel_event(&PropertyPanelEvent::QuantityTool { field_id, tool });
    frame(&mut rt);
    let label = rt.dimension_texts()[0].text.clone();
    super::ribbon_area_tests::click_on(&mut rt, label.trim());
    assert_eq!(sketch_angle(&rt), before);
    let status = rt.status_message();
    assert!(status.contains("in the open sketch"), "{status}");
}

#[test]
fn a_click_beside_the_dimensions_goes_to_the_tool_after_the_parameters() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Rotate");
    let field_id = "primary".into();
    rt.handle_property_panel_event(&PropertyPanelEvent::OpenParameters { field_id });
    assert!(rt.status_message().contains("Select a dimension"));
    rt.shell_mut().set_parameters_open(false);
    frame(&mut rt);
    click(&mut rt, [1.5, 1.0]);
    assert_eq!(rt.sketch_picks("entities").len(), 1);
    assert!(rt.frame.dimension_pick.is_none());
}

#[test]
fn escape_in_the_parameters_ends_the_tool_that_opened_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Rotate");
    let field_id = "primary".into();
    rt.handle_property_panel_event(&PropertyPanelEvent::OpenParameters { field_id });
    for _ in 0..4 {
        frame(&mut rt);
    }
    assert!(rt.shell().parameters_open());
    // F2 ends the edit of the field, thus one Escape is sufficient.
    super::ribbon_area_tests::click_on(&mut rt, "Keyword");
    assert!(rt.frame.want_text_input);
    let keys = [ViewportPhysicalKey::F2, ViewportPhysicalKey::Escape];
    super::sketch_tool_input_tests::press(&mut rt, &keys);
    frame(&mut rt);
    assert!(!rt.shell().parameters_open());
    assert_eq!(rt.status_message(), "Ready");
}

/// Scenario scale-18: the user types an operator between two clicks on a dimension, with and without
/// selected geometry.
#[test]
fn a_typed_operator_stays_between_two_picked_dimensions() {
    let _lease = crate::test_context::acquire();
    for started in [rotate_beside_a_length, rotate_without_picks] {
        divide_a_dimension_by_itself(started());
    }
}

fn divide_a_dimension_by_itself(mut rt: Runtime) {
    let (field_id, tool) = ("primary".into(), QuantityTool::Measure);
    rt.handle_property_panel_event(&PropertyPanelEvent::QuantityTool { field_id, tool });
    frame(&mut rt);
    let text = rt.dimension_texts().remove(0);
    super::ribbon_area_tests::click_on(&mut rt, text.text.trim());
    super::sketch_tool_input_tests::press(&mut rt, &[ViewportPhysicalKey::Slash]);
    super::ribbon_area_tests::click_on(&mut rt, text.text.trim());
    let wanted = format!("{0}/{0}", text.parameter);
    assert_eq!(sketch_angle(&rt), Some(PanelValue::Text(wanted)));
}

/// Scenario scale-18: the values before the geometry do not keep the tool from the geometry.
#[test]
fn a_tool_takes_its_geometry_after_a_picked_dimension() {
    let _lease = crate::test_context::acquire();
    let mut rt = without_picks("Sketch.Scale");
    rt.show_parameters_for("primary");
    frame(&mut rt);
    super::ribbon_area_tests::click_on(&mut rt, "Done");
    assert!(!rt.shell().parameters_open());
    let text = rt.dimension_texts().remove(0);
    super::ribbon_area_tests::click_on(&mut rt, text.text.trim());
    super::sketch_tool_input_tests::press(&mut rt, &[ViewportPhysicalKey::Slash]);
    super::ribbon_area_tests::click_on(&mut rt, text.text.trim());
    frame(&mut rt);
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    assert_eq!(
        rt.sketch_picks("entities").len(),
        1,
        "{}",
        rt.status_message()
    );
}

/// Scenario scale-17: Measure takes a line, and the open command does not get the click.
#[test]
fn measure_puts_the_length_of_a_line_into_the_field() {
    let _lease = crate::test_context::acquire();
    for started in [rotate_beside_a_length, rotate_without_picks] {
        measure_the_lower_line(started());
    }
}

fn measure_the_lower_line(mut rt: Runtime) {
    let picks = rt.sketch_picks("entities");
    let (field_id, tool) = ("primary".into(), QuantityTool::Measure);
    rt.handle_property_panel_event(&PropertyPanelEvent::QuantityTool { field_id, tool });
    frame(&mut rt);
    click(&mut rt, [2.8, 2.5]);
    assert!(rt.status_message().contains("No item"));
    click(&mut rt, [0.5, 0.0]);
    let wanted = PanelValue::Text("30.000 mm".into());
    assert_eq!(sketch_angle(&rt), Some(wanted));
    assert_eq!(rt.sketch_picks("entities"), picks);
}

/// Scenario scale-29: a sketch in the browser is no feature, thus the instruction stays.
#[test]
fn a_selected_sketch_does_not_answer_the_request_for_a_feature() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Rotate");
    let (field_id, tool) = ("primary".into(), QuantityTool::FeatureDimension);
    rt.handle_property_panel_event(&PropertyPanelEvent::QuantityTool { field_id, tool });
    rt.report_model_selection();
    assert!(rt.status_message().contains("Select a feature"));
    super::sketch_tool_input_tests::press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(rt.workspace().repl().active_tool().is_none());
    let status = rt.status_message();
    assert!(status.contains("Select a feature"), "{status}");
    rt.start_command("Sketch.Line").expect("line");
    super::sketch_tool_input_tests::press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(!rt.status_message().contains("Select a feature"));
}

/// Scenario rotate-19: the first Escape closes the tool, and the second one ends its request.
#[test]
fn a_second_escape_ends_the_request_for_a_feature() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.Rotate");
    let (field_id, tool) = ("primary".into(), QuantityTool::FeatureDimension);
    rt.handle_property_panel_event(&PropertyPanelEvent::QuantityTool { field_id, tool });
    let escape = [ViewportPhysicalKey::Escape];
    super::sketch_tool_input_tests::press(&mut rt, &escape);
    assert!(rt.status_message().contains("Select a feature"));
    super::sketch_tool_input_tests::press(&mut rt, &escape);
    assert_eq!(rt.status_message(), "Ready");
}

/// Scenario scale-15: the open menu of the factor asks for a dimension, and a click on other geometry
/// still goes to the tool.
#[test]
fn the_open_menu_of_a_sketch_value_offers_a_dimension() {
    let _lease = crate::test_context::acquire();
    let mut rt = without_picks("Sketch.Scale");
    rt.start_quantity_tool("primary", QuantityTool::Reference);
    assert_eq!(
        rt.status_message(),
        "Select a dimension to reference its parameter"
    );
    switch(&mut rt, "optimize", true);
    click(&mut rt, [1.5, 1.0]);
    assert_eq!(rt.sketch_picks("entities").len(), 1);
    assert!(rt.frame.dimension_pick.is_none(), "the offer ended");
}
