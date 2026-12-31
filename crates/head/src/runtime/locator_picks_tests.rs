// SPDX-License-Identifier: GPL-2.0-only
//! Pick Locator and the Delete key on the live runtime (#4405).

use super::super::tests::{Runtime, measured, step};
use crate::runtime::{
    model_selection::{ClickMode, tool_clicks::ToolPick},
    tests::part_panel_picks_tests::{change, frame},
};
use oblikovati_command_core::PanelValue;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

fn kept(rt: &Runtime) -> usize {
    rt.known_locators().len()
}

fn start_picks(rt: &mut Runtime, off: &[&str]) {
    rt.start_command("Select.PickLocator").unwrap();
    assert!(rt.cleanup_panel_is_open());
    for group in off {
        change(rt, group, PanelValue::Toggle(false));
    }
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert!(rt.pick_tool_runs() && !rt.cleanup_panel_is_open());
    frame(rt);
}

/// Click the line of the distance beside its label.
fn click_line(rt: &mut Runtime) {
    let at = rt
        .badge_pixel([0.2, 0.0, 0.0])
        .expect("a place in the view");
    let pick = ToolPick::Pixel(at, ClickMode::Replace);
    rt.take_pick_for_open_tool(pick).expect("the tool").unwrap();
    frame(rt);
}

fn press_delete(rt: &mut Runtime) -> bool {
    let key = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::Delete,
        pressed: true,
        command: None,
        layout_key: ViewportPhysicalKey::Delete,
        modifiers: Default::default(),
    });
    rt.delete_key_takes_objects(&key)
}

#[test]
fn a_click_on_the_line_picks_the_locator_and_delete_removes_it_as_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    start_picks(&mut rt, &[]);
    assert_eq!(kept(&rt), 1);
    click_line(&mut rt);
    assert_eq!(rt.selected_model_items(), ["locator/1"]);
    let rows = rt.build_frame_commands().browser.unwrap().locators;
    assert!(rows[0].selected);
    assert!(press_delete(&mut rt));
    assert_eq!(kept(&rt), 0);
    assert!(rt.selected_model_items().is_empty());
    assert!(!press_delete(&mut rt), "nothing is selected");
    step(&mut rt, false);
    assert_eq!(kept(&rt), 1);
}

#[test]
fn a_type_that_is_off_in_the_panel_takes_no_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    start_picks(&mut rt, &["Measurement"]);
    click_line(&mut rt);
    assert!(rt.selected_model_items().is_empty());
    assert_eq!(rt.status_message(), "Nothing to pick at this place");
}

#[test]
fn delete_locators_can_take_only_the_picked_ones() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    start_picks(&mut rt, &[]);
    rt.start_command("Inspect.DeleteLocators").unwrap();
    change(&mut rt, "Delete Active Locators", PanelValue::Toggle(true));
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert_eq!(kept(&rt), 1, "no locator is picked");
    start_picks(&mut rt, &[]);
    click_line(&mut rt);
    rt.start_command("Inspect.DeleteLocators").unwrap();
    change(&mut rt, "Delete Active Locators", PanelValue::Toggle(true));
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert_eq!(kept(&rt), 0);
}
