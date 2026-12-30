// SPDX-License-Identifier: GPL-2.0-only
//! A tolerance of a Freeform panel is only free when the panel uses it (#4405).
use crate::runtime::{
    DesktopRuntime,
    tests::{call_wire, lock_gui_runtime},
};
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

/// Whether the user can change `tolerance` after each of the `values` of the field `switch`.
fn free_after(command: &str, [switch, tolerance]: [&str; 2], values: &[PanelValue]) -> Vec<bool> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command(command).unwrap();
    let is_free = |rt: &DesktopRuntime<_>| {
        let panel = rt.shell().property_panel().active_spec().unwrap();
        !panel.disabled_fields.contains(tolerance)
    };
    let mut free = vec![is_free(&rt)];
    for value in values {
        rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
            field_id: switch.into(),
            value: value.clone(),
        });
        free.push(is_free(&rt));
    }
    free
}

#[test]
fn the_tolerance_of_mirror_follows_weld() {
    let _guard = lock_gui_runtime();
    let values = [false, true].map(PanelValue::Toggle);
    let free = free_after("Freeform.Mirror", ["weld", "weld_tolerance"], &values);
    assert_eq!(free, [true, false, true]);
}

#[test]
fn only_weld_to_tolerance_uses_the_tolerance_of_weld_vertices() {
    let _guard = lock_gui_runtime();
    let modes = [
        "Vertex to Midpoint",
        "Weld to Tolerance",
        "Vertex to Vertex",
    ];
    let values = modes.map(|mode| PanelValue::Choice(mode.into()));
    let free = free_after("Freeform.WeldVertices", ["mode", "tolerance"], &values);
    assert_eq!(free, [false, false, true, false]);
}
