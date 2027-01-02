// SPDX-License-Identifier: GPL-2.0-only
//! The menu of a quantity field, and the name of a new body (#4424, #4425).

use super::part_panel_picks_tests::{change, frame, runtime_over_box};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;

#[test]
fn the_open_panel_has_the_parameters_of_the_part() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Create.Extrude").expect("extrude");
    frame(&mut rt);
    let document = rt.workspace().active_document().unwrap();
    let count = document.parameters().unwrap().ids().len();
    let spec = rt.shell.property_panel().spec().expect("the panel");
    assert_eq!(spec.parameters.len(), count);
    let field_id = "distance".into();
    rt.handle_property_panel_event(&PropertyPanelEvent::OpenParameters { field_id });
    frame(&mut rt);
    assert!(super::ribbon_area_tests::bounds(&rt, "Model Parameters").is_some());
    assert!(rt.status_message().contains("Select a dimension"));
    assert!(rt.workspace().repl().active_tool().is_some());
}

#[test]
fn the_name_of_the_new_body_follows_the_operation() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Create.Extrude").expect("extrude");
    change(&mut rt, "boolean", PanelValue::Choice("New Solid".into()));
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    let name = tool.commit_values().remove("body_name");
    assert_eq!(name, Some(PanelValue::Text("Solid2".into())));
}
