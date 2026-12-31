// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::{call_wire, part_panel_picks_tests::frame};
use oblikovati_api::wire::{
    METHOD_COLLECTIONS_CREATE, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD,
};
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn add(rt: &mut Runtime, kind: &str, args: Value) -> Value {
    call_wire(rt, METHOD_FEATURES_ADD, json!({"kind": kind, "args": args}))
}

/// Put the only curve on a surface on a layer of its own.
fn add_layer(rt: &mut Runtime, name: &str, locked: bool) {
    let bodies = rt.listed_bodies().unwrap();
    let keys: Vec<_> = bodies
        .iter()
        .filter(|it| it.faces == 0)
        .map(|it| &it.key)
        .collect();
    let layer = json!({"name": name, "visible": true, "referenceLock": locked, "bodyKeys": keys});
    call_wire(rt, METHOD_COLLECTIONS_CREATE, layer);
}

/// A flat surface with a curve on it, a layer for the curve, and a shader that nothing has.
fn part_with_unused_objects(locked: bool) -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let row = |y: f64| [0.0, 5.0, 10.0].map(|x| [x, y, 0.0]);
    let sheet = json!({"uCurves": [row(0.0), row(5.0), row(10.0)]});
    add(&mut rt, "networkSurface", sheet);
    let face = rt.listed_bodies().unwrap()[0]
        .face_keys
        .clone()
        .unwrap()
        .remove(0);
    let places = [[0.1, 0.1], [0.5, 0.1], [0.5, 0.5]];
    let curve = json!({"surface": {"referenceKey": face}, "uvPoints": places});
    add(&mut rt, "curveOnSurface", curve);
    add_layer(&mut rt, "CurveLayer", locked);
    rt.workspace.create_appearance("Generic").unwrap();
    frame(&mut rt);
    rt
}

fn counts(rt: &mut Runtime) -> Counts {
    Counts::of(&rt.unused_objects().unwrap())
}

fn press_ok(rt: &mut Runtime) {
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
}

#[test]
fn clean_up_asks_and_deletes_the_unused_objects_in_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_unused_objects(false);
    rt.start_command(COMMAND).unwrap();
    press_ok(&mut rt);
    let question = rt.frame.sheet_notice.as_ref().expect("a question");
    let expected = "Delete 0 locators, 1 curves on surface, 1 shaders, 1 layers?";
    assert_eq!(question.text, expected);
    assert!(rt.accept_sheet_notice());
    assert_eq!(rt.listed_bodies().unwrap().len(), 1, "the surface stays");
    assert!(rt.listed_layers().unwrap().is_empty());
    assert_eq!(counts(&mut rt), Counts::default());
    rt.start_command("edit.undo").unwrap();
    assert_eq!(counts(&mut rt), Counts([0, 1, 1, 1]), "one undo step");
}

#[test]
fn a_locked_layer_keeps_its_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_unused_objects(true);
    assert_eq!(counts(&mut rt), Counts([0, 0, 1, 0]));
}

#[test]
fn a_category_that_is_off_keeps_its_objects_and_stays_off() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    let mut rt = part_with_unused_objects(false);
    rt.frame.prompt_prefs_path = Some(options.clone());
    rt.start_command(COMMAND).unwrap();
    for category in [Category::UnusedCurves, Category::UnusedShaders] {
        let off = PanelValue::Toggle(false);
        assert!(rt.edit_clean_up_panel(category.label(), &off));
    }
    press_ok(&mut rt);
    assert_eq!(rt.frame.sheet_notice, None);
    assert_eq!(rt.status_message(), scene_delete::NOTHING);
    let kept = load(&options).unwrap();
    assert!(!kept.takes(Category::UnusedCurves) && kept.takes(Category::EmptyLayers));
}
