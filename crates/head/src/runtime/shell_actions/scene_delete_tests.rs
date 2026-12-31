// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box},
};
use oblikovati_api::wire::{METHOD_COLLECTIONS_CREATE, METHOD_FEATURES_ADD};
use oblikovati_viewport::ViewportModifiers;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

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
    bodies[1].collection_id = "locked".into();
    let layer = BodyCollectionInfo {
        id: "locked".into(),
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

fn box_and_line() -> Runtime {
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

fn bodies(rt: &mut Runtime) -> usize {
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
