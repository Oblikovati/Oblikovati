// SPDX-License-Identifier: GPL-2.0-only
//! A sketch below its feature, and the row that Share Sketch adds at the top level (#4430).

use super::{author_extruded_part, call_wire};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    featureargs::{KIND_LOFT, Loft, LoftSection},
    *,
};
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserSketch, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap()
}

fn circle(rt: &mut Runtime, height: f64) {
    let circle = json!({"sketchIndex": 0, "kind": "circle", "points": [[0., 0., height]],
        "radius": "1 cm"});
    call_wire(rt, METHOD_SKETCH3_D_ADD_ENTITY, circle);
}

/// A loft between two circles of one 3D sketch.
fn lofted_part() -> Runtime {
    let mut rt = runtime();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Loft"}),
    );
    call_wire(&mut rt, METHOD_SKETCH3_D_CREATE, json!({"name": "Guide"}));
    circle(&mut rt, 0.);
    circle(&mut rt, 3.);
    let section = |profile_index| LoftSection {
        sketch3_d_index: Some(Box::new(0)),
        profile_index,
        ..Default::default()
    };
    let loft = Loft {
        sections: Some(vec![section(0), section(1)]),
        ..Default::default()
    };
    call_wire(
        &mut rt,
        METHOD_FEATURES_ADD,
        json!({"kind": KIND_LOFT, "args": loft}),
    );
    rt.sync_display_from_workspace().expect("display");
    rt
}

fn only_sketch(rt: &mut Runtime) -> GuiBrowserSketch {
    rt.refresh_document_projection();
    let browser = rt.build_frame_commands().browser.expect("browser");
    assert_eq!(browser.sketches.len(), 1);
    assert_eq!(
        browser.sketches[0].consumed_by,
        Some(browser.features[0].id)
    );
    browser.sketches[0].clone()
}

fn share(rt: &mut Runtime, shared: bool) {
    let sketch = only_sketch(rt).id;
    let document = rt.active_document_number().expect("document");
    let choice = GuiBrowserChoice::ShareSketch { sketch, shared };
    rt.run_action(&GuiShellAction::BrowserChoice { document, choice })
        .expect("share");
}

fn share_and_undo(mut rt: Runtime) {
    assert!(!only_sketch(&mut rt).is_shared());
    share(&mut rt, true);
    assert!(only_sketch(&mut rt).is_shared());
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, Value::Null);
    assert!(!only_sketch(&mut rt).is_shared());
    call_wire(&mut rt, METHOD_TRANSACTION_REDO, Value::Null);
    share(&mut rt, false);
    assert!(!only_sketch(&mut rt).is_shared());
}

fn rename_and_undo(mut rt: Runtime) {
    let before = only_sketch(&mut rt);
    let (sketch, name) = (before.id, "Nose Profile".to_owned());
    let document = rt.active_document_number().expect("document");
    let choice = GuiBrowserChoice::RenameSketch { sketch, name };
    rt.run_action(&GuiShellAction::BrowserChoice { document, choice })
        .expect("rename");
    assert_eq!(only_sketch(&mut rt).name, "Nose Profile");
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, Value::Null);
    assert_eq!(only_sketch(&mut rt).name, before.name);
}

#[test]
fn a_2d_and_a_3d_sketch_can_get_a_new_name() {
    let _lease = crate::test_context::acquire();
    rename_and_undo(lofted_part());
    let mut rt = runtime();
    author_extruded_part(&mut rt, "Box", "2 cm");
    rt.sync_display_from_workspace().expect("display");
    rename_and_undo(rt);
}

#[test]
fn a_3d_sketch_of_a_loft_can_be_shared() {
    let _lease = crate::test_context::acquire();
    share_and_undo(lofted_part());
}

#[test]
fn a_2d_sketch_of_an_extrusion_can_be_shared() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime();
    author_extruded_part(&mut rt, "Box", "2 cm");
    rt.sync_display_from_workspace().expect("display");
    share_and_undo(rt);
}
