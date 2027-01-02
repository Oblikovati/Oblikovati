// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box},
};
use oblikovati_api::{
    types::WORK_POINT_MIDPOINT_OF_EDGE,
    wire::{
        METHOD_COLLECTIONS_CREATE, METHOD_FEATURES_ADD, METHOD_WORK_POINTS_CREATE,
        METHOD_WORK_POINTS_LIST,
    },
};
use oblikovati_viewport::ViewportModifiers;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

pub(in crate::runtime::shell_actions) type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn surface(index: i64, faces: i64) -> BodyInfo {
    BodyInfo {
        index,
        faces,
        feature_id: index as u64,
        face_keys: (faces > 0).then(|| vec!["0a".into()]),
        edge_keys: Some(vec!["0b".into()]),
        ..Default::default()
    }
}

#[test]
fn a_part_of_an_object_is_not_the_object() {
    let picks = |body: &BodyInfo, item: &str| is_whole(body, &[item.to_owned()]);
    let [curve, sheet, shell] = [0, 1, 4].map(|faces| surface(1, faces));
    assert!(picks(&curve, "edge:0b") && !picks(&sheet, "edge:0b"));
    assert!(picks(&sheet, "face:0a") && !picks(&shell, "face:0a"));
    assert!(picks(&shell, "body/1") && !picks(&shell, "body/2"));
    let solid = BodyInfo {
        solid: true,
        ..surface(1, 1)
    };
    assert!(!picks(&solid, "body/1"));
}

#[test]
fn the_last_feature_goes_first_and_a_locked_layer_keeps_its_objects() {
    let mut bodies = [1, 2, 3].map(|index| surface(index, 1));
    bodies[1].key = "0c".into();
    let layer = BodyCollectionInfo {
        body_keys: Some(vec!["0C".into()]),
        reference_lock: true,
        ..Default::default()
    };
    let order = [1, 2, 3, 4].map(DatumFeatureId);
    let found = doomed(&bodies, &[layer], &order);
    assert_eq!(found.features, [3, 1].map(DatumFeatureId));
    assert_eq!(
        report(2, found.locked),
        "2 objects deleted (1 skipped: locked)"
    );
}

pub(in crate::runtime::shell_actions) fn box_and_line() -> Runtime {
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, -0.5, 0.0], [2.0, -0.5, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt
}

fn press_delete(rt: &mut Runtime) -> bool {
    rt.keep_event_from_gui(&ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::Delete,
        modifiers: ViewportModifiers::default(),
        pressed: true,
        command: None,
        layout_key: ViewportPhysicalKey::Delete,
    }))
}

pub(in crate::runtime::shell_actions) fn bodies(rt: &mut Runtime) -> usize {
    rt.listed_bodies().unwrap().len()
}

#[test]
fn the_delete_key_asks_before_a_picked_curve_goes_away() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    assert!(!press_delete(&mut rt), "nothing is picked");
    click_at(&mut rt, [1.0, -0.5]);
    assert!(press_delete(&mut rt));
    let notice = rt.frame.sheet_notice.clone().unwrap();
    assert_eq!((notice.title, bodies(&mut rt)), (DELETE_ACTIVE_TITLE, 2));
    assert!(rt.accept_sheet_notice());
    assert_eq!(rt.status_message(), "1 objects deleted");
    assert_eq!(bodies(&mut rt), 1);
    rt.start_command("edit.undo").unwrap();
    assert_eq!(bodies(&mut rt), 2, "one undo step");
}

#[test]
fn the_delete_key_tells_that_a_default_plane_stays() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    rt.select_items(vec!["origin/plane/xy".into()]);
    assert!(press_delete(&mut rt));
    assert_eq!(rt.status_message(), PROTECTED);
    assert!(rt.frame.sheet_notice.is_none());
}

/// Add a line 1 cm beside the last line, and return its ID.
fn offset_last_line(rt: &mut Runtime) -> u64 {
    let source = rt.feature_order().pop().unwrap().0;
    let args = json!({
        "curve": {"featureId": source}, "operation": "offset",
        "plane": "origin/plane/xy", "distance": "-1 cm"
    });
    let request = json!({"kind": "editCurve", "args": args});
    let made = call_wire(rt, METHOD_FEATURES_ADD, request);
    frame(rt);
    made["id"].as_u64().unwrap()
}

/// The line of `box_and_line` is the source of a second line beside it.
#[test]
fn an_object_stays_with_a_mark_when_its_source_goes_away() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    let made = offset_last_line(&mut rt);
    let problem = |rt: &Runtime| problem_of(rt, made);
    assert_eq!(problem(&rt), None);
    click_at(&mut rt, [1.0, -0.5]);
    assert!(press_delete(&mut rt) && rt.accept_sheet_notice());
    frame(&mut rt);
    assert_eq!(bodies(&mut rt), 2, "the box and the offset");
    assert_eq!(problem(&rt).as_deref(), Some("History broken"));
    rt.start_command("edit.undo").unwrap();
    frame(&mut rt);
    assert_eq!((bodies(&mut rt), problem(&rt)), (3, None), "one undo step");
}

/// The text beside the feature `id` in the browser.
fn problem_of(rt: &Runtime, id: u64) -> Option<String> {
    let mut rows = rt.frame.projection.browser_features().iter();
    let row = rows.find(|row| row.id.0 == id);
    row.expect("the row of the feature").problem.clone()
}

/// A point at the middle of the line of `box_and_line`.
fn point_on_line(rt: &mut Runtime) -> u64 {
    let bodies = rt.listed_bodies().unwrap();
    let line = bodies.into_iter().find(|body| body.faces == 0).unwrap();
    let edge = format!("edge:{}", line.edge_keys.unwrap()[0]);
    let point = json!({"kind": WORK_POINT_MIDPOINT_OF_EDGE.0, "refs": [edge]});
    call_wire(rt, METHOD_WORK_POINTS_CREATE, point);
    frame(rt);
    rt.feature_order().pop().unwrap().0
}

#[test]
fn a_point_names_its_deleted_curve_and_undo_attaches_it_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    let point = point_on_line(&mut rt);
    let kind = |rt: &mut Runtime| {
        let list = call_wire(rt, METHOD_WORK_POINTS_LIST, json!({}));
        list["points"][1]["kind"].clone()
    };
    let attached = kind(&mut rt);
    assert_eq!(problem_of(&rt, point), None);
    click_at(&mut rt, [0.5, -0.5]);
    assert!(press_delete(&mut rt) && rt.accept_sheet_notice());
    frame(&mut rt);
    let lost = problem_of(&rt, point).expect("a mark on the point");
    assert!(lost.starts_with("lost reference: "), "{lost}");
    assert_ne!(kind(&mut rt), attached);
    rt.start_command("edit.undo").unwrap();
    frame(&mut rt);
    assert_eq!(problem_of(&rt, point), None, "one undo step");
    assert_eq!(kind(&mut rt), attached);
}

#[test]
fn delete_model_removes_all_features_and_sketches_in_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    rt.start_command(MODEL).unwrap();
    assert_eq!(bodies(&mut rt), 2, "the question is open");
    assert!(rt.accept_sheet_notice());
    frame(&mut rt);
    let browser = rt.frame.projection.browser().unwrap();
    assert!(browser.features.is_empty() && browser.sketches.is_empty());
    rt.start_command(MODEL).unwrap();
    assert_eq!(rt.status_message(), NOTHING);
    rt.start_command("edit.undo").unwrap();
    assert_eq!(bodies(&mut rt), 2, "one undo step");
}

#[test]
fn only_a_free_layer_without_bodies_is_a_null_node() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    let key = rt.listed_bodies().unwrap()[0].key.clone();
    let layers = [
        json!({"name": "Full", "bodyKeys": [key]}),
        json!({"name": "Locked", "referenceLock": true}),
        json!({"name": "Empty"}),
    ];
    for layer in layers {
        call_wire(&mut rt, METHOD_COLLECTIONS_CREATE, layer);
    }
    rt.start_command(NULL_NODES).unwrap();
    assert_eq!(rt.status_message(), "1 null nodes deleted");
    let left = rt.listed_layers().unwrap().into_iter().map(|it| it.name);
    assert_eq!(left.collect::<Vec<_>>(), ["Full", "Locked"]);
    rt.start_command(NULL_NODES).unwrap();
    assert_eq!(rt.status_message(), NOTHING);
}
