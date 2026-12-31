// SPDX-License-Identifier: GPL-2.0-only
//! A planar face is the profile of Extrude (#4432).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box, selection},
};
use oblikovati_api::wire::{
    METHOD_MODEL_TREE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE, METHOD_SKETCH_EXIT_EDIT,
    METHOD_SKETCH_LIST, METHOD_TRANSACTION_UNDO,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use serde_json::json;

type Runtime = crate::runtime::DesktopRuntime<oblikovati_workspace::MemoryDocumentFiles>;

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

/// The visibility of the second sketch.
fn is_shown(rt: &mut Runtime) -> bool {
    let listed = call_wire(rt, METHOD_SKETCH_LIST, json!({}));
    listed["sketches"][1]["visible"] == json!(true)
}

/// The sketch stayed over the new body and took the clicks on its faces (#4432).
#[test]
fn a_feature_hides_the_sketch_on_a_face_that_it_uses_and_undo_shows_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_at(&mut rt, [1.0, 0.5]);
    let plane = rt.selected_model_items()[0].clone();
    let made = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": plane}));
    let square = json!({
        "sketchIndex": made["sketchIndex"], "kind": "rectangle", "points": [[0, 0], [0.2, 0.2]],
    });
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, square);
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    rt.escape_active_interaction();
    rt.start_command("Create.Extrude").expect("extrude");
    frame(&mut rt);
    let sketches = rt.build_frame_commands().browser.expect("browser").sketches;
    let profile = format!("sketch:{}/profile/0", sketches[1].id.0);
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "profiles".into(),
        value: PanelValue::Selection(vec![profile]),
    });
    frame(&mut rt);
    assert!(is_shown(&mut rt), "a preview hides nothing");
    rt.commit_part_panel(false).expect("the extrusion");
    assert!(!is_shown(&mut rt));
    rt.start_command("Edit.Undo").expect("undo");
    assert!(is_shown(&mut rt), "{}", rt.status_message());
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
