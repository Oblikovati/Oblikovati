// SPDX-License-Identifier: GPL-2.0-only
//! A planar face is the profile of Extrude (#4432).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box, selection},
};
use oblikovati_api::wire::{METHOD_MODEL_TREE, METHOD_TRANSACTION_UNDO};
use serde_json::json;

#[test]
fn a_face_that_is_selected_before_extrude_is_its_profile() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_at(&mut rt, [1.0, 0.5]);
    rt.start_command("Create.Extrude").expect("extrude");
    frame(&mut rt);
    let items = selection(&rt, "profiles");
    assert!(
        items.len() == 1 && items[0].starts_with("face:"),
        "{items:?}: {}",
        rt.status_message()
    );
    rt.commit_part_panel(false).expect("the extrusion");
    let tree = call_wire(&mut rt, METHOD_MODEL_TREE, json!({})).to_string();
    assert!(tree.contains("Extrusion2"), "{tree}");
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    let document = rt.workspace().active_document().unwrap();
    let part = document.as_part().unwrap().document();
    let left = (
        part.features().features().len(),
        part.sketches().sketches().len(),
    );
    assert_eq!(left, (1, 1), "one step removes the feature and its sketch");
}

/// Revolve cannot use a face, thus its panel stays empty.
#[test]
fn a_selected_face_is_not_a_profile_of_revolve() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_at(&mut rt, [1.0, 0.5]);
    rt.start_command("Create.Revolve").expect("revolve");
    frame(&mut rt);
    assert!(selection(&rt, "profile").is_empty());
}
