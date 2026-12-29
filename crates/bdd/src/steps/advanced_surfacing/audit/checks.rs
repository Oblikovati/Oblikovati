// SPDX-License-Identifier: GPL-2.0-only
//! Live wire/UI verification helpers for saved-document audit `Then` steps (#4405).

use super::super::assertions::{assert_bodies_finite, assert_feature_healthy, live_bodies};
use crate::{steps::expect, world::BddWorld};
use oblikovati_api::wire::BodyRangeBoxArgs;

fn open_edit_feature(world: &mut BddWorld, name: &str) {
    world
        .right_click_widget(name)
        .unwrap_or_else(|e| panic!("right-click {name:?} in Model Browser: {e}"));
    world
        .click_widget("Edit Feature")
        .unwrap_or_else(|e| panic!("click Edit Feature on {name:?}: {e}"));
    expect::dialog_open(world, true);
}

fn close_edit_feature(world: &mut BddWorld) {
    world
        .click_widget("Cancel")
        .expect("click Cancel to close Edit Feature panel");
    expect::dialog_open(world, false);
}

/// Verify a curve feature is healthy and its live Edit Feature panel shows `degree`.
pub(super) fn assert_curve_edit_degree(world: &mut BddWorld, name: &str, degree: &str) {
    assert_feature_healthy(world, name);
    open_edit_feature(world, name);
    expect::field_value(world, "Degree", degree);
    close_edit_feature(world);
}

/// Verify a rebuilt curve feature is healthy and its Edit Feature panel shows `degree` & `spans`.
pub(super) fn assert_curve_edit_degree_and_spans(
    world: &mut BddWorld,
    name: &str,
    degree: &str,
    spans: &str,
) {
    assert_feature_healthy(world, name);
    open_edit_feature(world, name);
    expect::field_value(world, "Degree", degree);
    let nodes = world.query_widgets().expect("query widgets");
    if let Some(spans_node) = nodes.into_iter().find(|n| n.name == "Spans") {
        let _ = world.scroll_into_view(spans_node);
    }
    expect::field_value(world, "Spans", spans);
    close_edit_feature(world);
}

/// Verify a curve feature is healthy and its Edit Feature panel shows `degree` & `param`.
pub(super) fn assert_curve_edit_degree_and_param(
    world: &mut BddWorld,
    name: &str,
    degree: &str,
    param: &str,
) {
    assert_feature_healthy(world, name);
    open_edit_feature(world, name);
    expect::field_value(world, "Degree", degree);
    expect::text_shown(world, &[param]);
    close_edit_feature(world);
}

/// Verify a curve feature is healthy and its Edit Feature panel shows parametrization `param`.
pub(super) fn assert_curve_edit_param(world: &mut BddWorld, name: &str, param: &str) {
    assert_feature_healthy(world, name);
    open_edit_feature(world, name);
    expect::text_shown(world, &[param]);
    close_edit_feature(world);
}

/// Verify both `BlendDeg7Uniform22` and `BlendRefCurve22` survived `.opd` round-trip healthy.
pub(super) fn assert_snapped_blend_pair_healthy(world: &BddWorld) {
    assert_feature_healthy(world, "BlendDeg7Uniform22");
    assert_feature_healthy(world, "BlendRefCurve22");
}

/// Verify `ShellStitch21` created a single stitched shell body with 2 faces and >= 7 edges.
pub(super) fn assert_two_face_stitched_shell(world: &BddWorld, feature_name: &str) {
    assert_feature_healthy(world, feature_name);
    let bodies = live_bodies(world);
    let shell = bodies
        .iter()
        .find(|b| b.faces == 2 && b.edges >= 7)
        .unwrap_or_else(|| {
            panic!("expected a 2-face stitched shell body (>= 7 edges), got {bodies:?}")
        });
    assert!(
        !shell.solid,
        "expected open 2-face stitched shell, got solid body {shell:?}"
    );
    assert_bodies_finite(world, 1);
}

fn body_range_boxes(world: &BddWorld) -> Vec<(Vec<f64>, Vec<f64>)> {
    let cli = world.client().expect("wire client");
    live_bodies(world)
        .into_iter()
        .map(|b| {
            let r = cli
                .body()
                .range_box(&BodyRangeBoxArgs {
                    body_key: b.key,
                    ..Default::default()
                })
                .expect("body.range_box");
            (r.min.unwrap_or_default(), r.max.unwrap_or_default())
        })
        .collect()
}

/// Verify `DupSourcePatch` moved in Z under `SourceCvMove` while `DupCopyPatch` stayed flat.
pub(super) fn assert_copy_unchanged_after_source_sculpt(world: &BddWorld) {
    assert_feature_healthy(world, "DupSourcePatch");
    assert_feature_healthy(world, "DupCopyPatch");
    assert_feature_healthy(world, "SourceCvMove");
    let boxes = body_range_boxes(world);
    assert_eq!(
        boxes.len(),
        2,
        "expected 2 bodies (source + copy), got {boxes:?}"
    );
    let deformed = boxes
        .iter()
        .any(|(_, max)| max.get(2).copied().unwrap_or(0.0) > 0.5);
    let copy_flat = boxes.iter().any(|(min, max)| {
        min.len() >= 3
            && max.len() >= 3
            && min[0] >= 19.0
            && max[0] <= 31.0
            && min[2].abs() < 1e-4
            && max[2].abs() < 1e-4
    });
    assert!(
        deformed && copy_flat,
        "expected source deformed in Z and copy flat at x in [20,30], got {boxes:?}"
    );
}
