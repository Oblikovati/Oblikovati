// SPDX-License-Identifier: GPL-2.0-only
//! Duplicate Curve copies a curve inside a surface; the other curve tools do not take one (#4405).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box, selection},
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_MODEL_TREE};
use serde_json::json;

#[test]
fn a_click_inside_a_face_selects_its_inner_curve_only_for_a_copy() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    // A flat face of the box has no spline surface, thus it has no inner curves.
    let size =
        json!({"shape": "plane", "position": [1, 0.5, 1], "width": "100 mm", "depth": "100 mm"});
    let plane = json!({"kind": "surfacePrimitive", "args": size});
    call_wire(&mut rt, METHOD_FEATURES_ADD, plane);
    frame(&mut rt);
    rt.start_command("Surface.CurveSection").expect("section");
    frame(&mut rt);
    click_at(&mut rt, [1.6, 0.9]);
    assert!(selection(&rt, "curves").is_empty());
    rt.escape_active_interaction();
    rt.start_command("Surface.DuplicateCurve")
        .expect("duplicate");
    frame(&mut rt);
    click_at(&mut rt, [1.6, 0.9]);
    let items = selection(&rt, "curves");
    assert!(
        items.len() == 1 && items[0].starts_with("iso:"),
        "{items:?}"
    );
    rt.commit_part_panel(false).expect("the copy");
    let tree = call_wire(&mut rt, METHOD_MODEL_TREE, json!({})).to_string();
    assert!(tree.contains("Duplicate"), "{tree}");
}
