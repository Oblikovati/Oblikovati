// SPDX-License-Identifier: GPL-2.0-only
//! Group and Ungroup on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, click_at, frame, runtime_over_box},
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_MODEL_SELECT, METHOD_TRANSACTION_UNDO};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A box and two lines beside it; the lines are the bodies 1 and 2.
fn box_and_lines() -> Runtime {
    let mut rt = runtime_over_box();
    for y in [-0.5, -1.0] {
        let args = json!({"shape": "line", "points": [[0.0, y, 0.0], [2.0, y, 0.0]]});
        let line = json!({"kind": "keypointCurve", "args": args});
        call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    }
    frame(&mut rt);
    rt
}

fn accept(rt: &mut Runtime, name: Option<&str>) {
    rt.start_command(GROUP).unwrap();
    frame(rt);
    if let Some(name) = name {
        change(rt, NAME, PanelValue::Text(name.into()));
    }
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

/// The second line is the first member.
fn grouped_lines() -> Runtime {
    let mut rt = box_and_lines();
    let picked = json!({"refs": ["body/2", "body/1"], "mode": "replace"});
    call_wire(&mut rt, METHOD_MODEL_SELECT, picked);
    accept(&mut rt, None);
    rt
}

fn rows(rt: &mut Runtime) -> Vec<(String, Vec<i64>)> {
    frame(rt);
    let browser = rt.frame.projection.browser().unwrap();
    let places = |group: &GuiBrowserGroup| group.members.iter().map(|it| it.index).collect();
    let groups = browser.groups.iter();
    groups.map(|it| (it.name.clone(), places(it))).collect()
}

#[test]
fn a_click_on_a_member_picks_the_group() {
    let _lease = crate::test_context::acquire();
    let mut rt = grouped_lines();
    assert_eq!(rows(&mut rt), [("Group1".to_owned(), vec![2, 1])]);
    rt.clear_picked_items().unwrap();
    click_at(&mut rt, [1.0, -0.5]);
    let mut picked = rt.picked_items().unwrap();
    picked.sort_unstable();
    assert_eq!(picked, ["body/1", "body/2"]);
}

#[test]
fn a_member_has_the_name_of_its_feature_or_of_the_user() {
    let _lease = crate::test_context::acquire();
    let mut rt = grouped_lines();
    rows(&mut rt);
    let browser = rt.frame.projection.browser().unwrap();
    let members = &browser.groups[0].members;
    let feature = |id| browser.features.iter().find(|it| it.id == id).unwrap();
    for member in members {
        assert_eq!(member.name, feature(member.feature).name);
    }
    assert_ne!(members[0].name, members[1].name);
}

#[test]
fn a_group_takes_the_rows_of_its_members_out_of_the_lists() {
    let _lease = crate::test_context::acquire();
    let mut rt = grouped_lines();
    frame(&mut rt);
    let browser = rt.frame.projection.browser().unwrap();
    assert_eq!((browser.bodies.len(), browser.curve_bodies.len()), (1, 0));
}

#[test]
fn ungroup_is_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = grouped_lines();
    rt.start_command(UNGROUP).unwrap();
    assert!(rows(&mut rt).is_empty());
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(rows(&mut rt).len(), 1);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(rows(&mut rt).is_empty());
}

#[test]
fn a_used_name_and_an_empty_pick_are_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = grouped_lines();
    accept(&mut rt, Some("Group1"));
    assert_eq!(
        rt.status_message,
        "Group name \"Group1\": expected a new name"
    );
    rt.clear_picked_items().unwrap();
    accept(&mut rt, Some("Deck"));
    assert_eq!(rt.status_message, "Group: nothing selected");
    assert_eq!(rows(&mut rt).len(), 1);
}
