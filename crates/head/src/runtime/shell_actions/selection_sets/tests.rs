// SPDX-License-Identifier: GPL-2.0-only
//! The selection sets on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box},
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_TRANSACTION_UNDO};
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A box and a line. The selection is empty.
fn part_with_two_bodies() -> Runtime {
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, -1.0, 0.0], [2.0, -1.0, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt
}

fn pick(rt: &mut Runtime, places: &[usize]) {
    let bodies = rt.listed_bodies().unwrap();
    let keys: Vec<&String> = places.iter().map(|&at| &bodies[at].key).collect();
    rt.pick_bodies_where(|body| keys.contains(&&body.key))
        .unwrap();
}

fn press_ok(rt: &mut Runtime) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

fn create(rt: &mut Runtime, name: &str, members: &str, places: &[usize]) {
    pick(rt, places);
    rt.start_command(CREATE).unwrap();
    change(rt, NAME, PanelValue::Text(name.into()));
    change(rt, MEMBERS, PanelValue::Choice(members.into()));
    press_ok(rt);
}

fn sizes(rt: &mut Runtime) -> Vec<(String, usize)> {
    let sets = rt.selection_sets();
    sets.iter()
        .map(|set| (set.name.clone(), set.members.as_ref().map_or(0, Vec::len)))
        .collect()
}

fn size(name: &str, count: usize) -> (String, usize) {
    (name.into(), count)
}

#[test]
fn a_set_needs_picks_and_a_new_name() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_two_bodies();
    create(&mut rt, "hood", MULTIPLE, &[]);
    assert!(
        rt.status_message.contains("Pick one or more"),
        "{}",
        rt.status_message
    );
    create(&mut rt, "hood", MULTIPLE, &[0, 1]);
    create(&mut rt, "hood", MULTIPLE, &[0]);
    assert!(
        rt.status_message.contains("already exists"),
        "{}",
        rt.status_message
    );
    assert_eq!(
        rt.set_panel_command(),
        Some(CREATE),
        "the question stays open"
    );
    assert_eq!(sizes(&mut rt), [size("hood", 2)]);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(sizes(&mut rt).is_empty());
}

#[test]
fn the_lister_picks_at_once_or_at_the_button() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_two_bodies();
    create(&mut rt, "hood", MULTIPLE, &[0, 1]);
    pick(&mut rt, &[]);
    rt.start_command(LISTER).unwrap();
    change(&mut rt, SET, PanelValue::Choice("hood".into()));
    assert!(rt.picked_bodies().unwrap().is_empty());
    change(&mut rt, PICK, PanelValue::Toggle(true));
    assert_eq!(rt.picked_bodies().unwrap().len(), 2);
    pick(&mut rt, &[]);
    change(&mut rt, UPDATE, PanelValue::Choice(AUTO.into()));
    change(&mut rt, SET, PanelValue::Choice("hood".into()));
    assert_eq!(rt.picked_bodies().unwrap().len(), 2);
}

#[test]
fn the_lister_changes_the_chosen_set() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_two_bodies();
    create(&mut rt, "hood", EXCLUSIVE, &[0, 1]);
    rt.start_command(LISTER).unwrap();
    change(&mut rt, DUPLICATE, PanelValue::Toggle(true));
    change(&mut rt, EXCLUSIVE, PanelValue::Toggle(true));
    assert_eq!(sizes(&mut rt), [size("hood", 0), size("hood#2", 2)]);
    pick(&mut rt, &[1]);
    change(&mut rt, ASSIGN, PanelValue::Toggle(true));
    assert_eq!(sizes(&mut rt), [size("hood", 0), size("hood#2", 1)]);
    change(&mut rt, VISIBLE, PanelValue::Toggle(false));
    let shown: Vec<bool> = rt
        .listed_bodies()
        .unwrap()
        .iter()
        .map(|it| it.visible)
        .collect();
    assert_eq!(shown, [true, false]);
    change(&mut rt, DELETE, PanelValue::Toggle(true));
    assert_eq!(sizes(&mut rt), [size("hood", 0)]);
    change(&mut rt, ADD, PanelValue::Toggle(true));
    assert_eq!(rt.set_panel_command(), Some(CREATE));
}

#[test]
fn the_status_bar_names_a_hidden_body_of_a_picked_set() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_two_bodies();
    create(&mut rt, "hood", MULTIPLE, &[0, 1]);
    let hide = json!({ "bodyIndex": 1, "visible": false });
    call_wire(&mut rt, "body.setVisible", hide);
    rt.start_command(LISTER).unwrap();
    change(&mut rt, SET, PanelValue::Choice("hood".into()));
    change(&mut rt, PICK, PanelValue::Toggle(true));
    assert_eq!(rt.picked_bodies().unwrap().len(), 1);
    assert!(
        rt.status_message.contains("1 not picked"),
        "{}",
        rt.status_message
    );
    rt.status_message = "Ready".into();
    call_wire(&mut rt, "selectionSets.select", json!({ "name": "hood" }));
    assert!(
        rt.status_message.contains("(hidden)"),
        "{}",
        rt.status_message
    );
}
