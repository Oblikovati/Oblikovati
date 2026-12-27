// SPDX-License-Identifier: GPL-2.0-only
//! The button Document Settings of the ribbon opens a panel with the units of the document (#4422).

use super::{
    call_wire,
    part_panel_picks_tests::runtime_over_box,
    ribbon_area_tests::click_on,
    sketch_tool_input_tests::{Runtime, frame},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_gui::{PropertyPanelEvent, ShellPanelKind};
use serde_json::json;

fn shown_unit(rt: &Runtime) -> (String, Vec<String>) {
    let spec = rt.shell().property_panel().spec().expect("open panel");
    let mut controls = spec.sections.iter().flat_map(|it| &it.controls);
    let found = controls.find_map(|it| match it {
        PanelControlSpec::EnumChoice {
            id,
            selected,
            options,
            ..
        } if id == "length_unit" => Some((selected.clone(), options.clone())),
        _ => None,
    });
    found.expect("the unit of length")
}

fn set_length_unit(rt: &mut Runtime, unit: &str) {
    let units = serde_json::json!({ "lengthUnit": unit, "angleUnit": "deg" });
    let method = oblikovati_api::wire::METHOD_DOCUMENTS_SET_UNITS;
    rt.call_workspace_json(method, &units).expect("units");
}

#[test]
fn the_ribbon_button_opens_the_settings_of_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    set_length_unit(&mut rt, "ft");
    click_on(&mut rt, "Tools");
    click_on(&mut rt, "Document Settings");
    frame(&mut rt);
    let active = rt.shell().active_shell_panel();
    assert_eq!(active, Some(ShellPanelKind::DocumentSettings));
    let (unit, options) = shown_unit(&rt);
    assert_eq!(unit, "ft");
    assert!(options.contains(&unit), "{options:?}");
}

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    rt.edit_shell_panel_field(field, value);
}

#[test]
fn the_six_pages_change_the_document_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.open_shell_panel(ShellPanelKind::DocumentSettings);
    let spec = rt.shell().property_panel().spec().expect("panel");
    let titles: Vec<_> = spec.sections.iter().map(|it| it.title.clone()).collect();
    let pages = [
        "Standard",
        "Units",
        "Sketch",
        "Modeling",
        "Bill of Materials",
    ];
    assert_eq!(titles[..5], pages);
    assert_eq!(titles[5], "Default Tolerance");
    assert_eq!(spec.actions.ok_label, "Close");
    assert!(!spec.actions.can_apply && !spec.actions.can_cancel);
    change(&mut rt, "length_precision", PanelValue::Text("4".into()));
    change(&mut rt, "use_standard_tolerances", PanelValue::Toggle(true));
    let spec = rt.shell().property_panel().spec().expect("panel");
    assert!(spec.actions.can_apply && spec.actions.can_cancel);
    assert_eq!(spec.actions.ok_label, "OK");
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert_eq!(
        rt.shell().active_shell_panel(),
        None,
        "{}",
        rt.status_message
    );
    let units = call_wire(&mut rt, "documents.getUnits", json!({}));
    assert_eq!(units["lengthDisplayPrecision"], 4);
    let settings = call_wire(&mut rt, "parameters.getSettings", json!({}));
    assert_eq!(settings["useStandardTolerances"], true);
    rt.start_command("Edit.Undo").expect("undo");
    let units = call_wire(&mut rt, "documents.getUnits", json!({}));
    assert_eq!(units["lengthDisplayPrecision"], 3);
}

#[test]
fn a_wrong_number_keeps_the_panel_open_and_names_the_field() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.open_shell_panel(ShellPanelKind::DocumentSettings);
    change(&mut rt, "length_precision", PanelValue::Text("many".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let open = rt.shell().active_shell_panel();
    assert_eq!(open, Some(ShellPanelKind::DocumentSettings));
    let status = &rt.status_message;
    assert!(
        status.contains("Length Decimal Places \"many\""),
        "{status}"
    );
}
