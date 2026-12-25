// SPDX-License-Identifier: GPL-2.0-only
//! The button Document Settings of the ribbon opens a panel with the units of the document (#4422).

use super::{
    part_panel_picks_tests::runtime_over_box,
    ribbon_area_tests::click_on,
    sketch_tool_input_tests::{Runtime, frame},
};
use oblikovati_command_core::PanelControlSpec;
use oblikovati_gui::ShellPanelKind;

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
