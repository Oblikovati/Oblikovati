// SPDX-License-Identifier: GPL-2.0-only
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::call_wire;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A part with one sketch that has this number of separate circles.
fn part_with_circles(count: u32) -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Circles"}),
    );
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    for index in 0..count {
        let circle = json!({"sketchIndex": 0, "kind": "circle", "radius": "4 mm",
            "points": [[2.0 * f64::from(index), 0.0]]});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    }
    rt.finish_active_sketch_shell_action();
    rt
}

fn profiles_of_new(rt: &mut Runtime, command: &str) -> Vec<String> {
    rt.start_command(command).unwrap();
    rt.selected_items("profile")
}

#[test]
fn a_new_revolution_has_the_only_profile_also_after_cancel() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_circles(1);
    let first = profiles_of_new(&mut rt, "Create.Revolve");
    assert_eq!(first.len(), 1, "{}", rt.status_message);
    rt.cancel_part_panel();
    assert_eq!(profiles_of_new(&mut rt, "Create.Revolve"), first);
    assert!(rt.selected_items("axis").is_empty());
}

#[test]
fn two_profiles_wait_for_a_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_circles(2);
    assert!(profiles_of_new(&mut rt, "Create.Revolve").is_empty());
}

#[test]
fn the_first_click_on_the_own_profile_keeps_it_and_the_second_one_removes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_circles(1);
    let first = profiles_of_new(&mut rt, "Create.Revolve");
    let row = first[0].split("/profile").next().unwrap().to_owned();
    let field = rt
        .field_of_kind(oblikovati_command_core::SelectorKind::Profile)
        .unwrap();
    rt.shell
        .property_panel_mut()
        .set_active_selector(Some(field.id.clone()));
    rt.offer_row_to_panel(&row).unwrap();
    assert_eq!(rt.selected_items("profile"), first);
    rt.shell
        .property_panel_mut()
        .set_active_selector(Some(field.id));
    rt.offer_row_to_panel(&row).unwrap();
    assert!(rt.selected_items("profile").is_empty());
}
