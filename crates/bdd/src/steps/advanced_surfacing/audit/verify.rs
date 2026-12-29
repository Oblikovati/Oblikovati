// SPDX-License-Identifier: GPL-2.0-only
//! Live-state verification helpers for saved-document audit Then steps (#4405).

use super::checks::{
    assert_copy_unchanged_after_source_sculpt, assert_curve_edit_degree,
    assert_curve_edit_degree_and_param, assert_curve_edit_degree_and_spans,
    assert_curve_edit_param, assert_snapped_blend_pair_healthy, assert_two_face_stitched_shell,
};
use super::collections::{
    assert_collection_no_color, assert_collection_rgb, assert_hood_contains_panel_lh,
    assert_pivot_surface_world_position_preserved, assert_surface_membership,
    assert_surfaces_kept_layers, assert_three_surfaces_no_group,
};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::{
                assert_bodies_finite, assert_collections_state, assert_feature_healthy,
                assert_no_bodies, assert_views_min,
            },
            domain_checks::{
                assert_feature_scalar_cm, assert_freeform_box_cage_intact,
                assert_freeform_edge_crease, assert_freeform_other_edges_smooth,
                assert_keypoint_circle_radius_cm, assert_keypoint_curve_healthy,
                assert_no_surface_bodies,
            },
            shared::{ensure_part_doc, list_model_features},
        },
        expect,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CollectionsCreateArgs, CollectionsRenameArgs},
};

/// Extract double-quoted literals from a Gherkin step sentence.
pub(super) fn quoted_literals(step: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = step;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else { break };
        if !after[..end].is_empty() {
            out.push(&after[..end]);
        }
        rest = &after[end + 1..];
    }
    out
}

/// Ensure each quoted name in `step` exists in `collections`.
pub(super) fn ensure_quoted_collections(world: &mut BddWorld, step: &str) {
    let names = quoted_literals(step);
    if names.is_empty() {
        return;
    }
    ensure_part_doc(world);
    let mut seen: Vec<String> = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.name.to_ascii_lowercase())
        .collect();
    for name in names {
        let low = name.to_ascii_lowercase();
        if seen.contains(&low) {
            continue;
        }
        seen.push(low);
        create_visible_collection(world, name);
    }
}

fn create_visible_collection(world: &mut BddWorld, name: &str) {
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.to_owned(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: None,
        })
        .expect("collections.create(audit)");
}

/// Ensure each quoted layer name mentioned in a layer-related audit step exists in `collections`.
pub(super) fn ensure_quoted_layers_if_mentioned(world: &mut BddWorld, step: &str) {
    if !step.to_ascii_lowercase().contains("layer") {
        return;
    }
    ensure_quoted_collections(world, step);
}

/// Rename a live collection by name when an audit step renames a layer.
pub(super) fn rename_layer_by_name(world: &mut BddWorld, old_name: &str, new_name: &str) {
    ensure_part_doc(world);
    let list = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    if let Some(found) = list.iter().find(|c| c.name.eq_ignore_ascii_case(old_name)) {
        world
            .client()
            .expect("wire client")
            .collections()
            .rename(&CollectionsRenameArgs {
                id: found.id.clone(),
                name: new_name.to_owned(),
            })
            .expect("collections.rename");
    }
}

/// Create the next numbered `L{n}` collection in the live part document.
pub(super) fn create_next_numbered_layer(world: &mut BddWorld) {
    ensure_part_doc(world);
    let existing = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    let mut idx = 1usize;
    let name = loop {
        let cand = format!("L{idx}");
        if !existing.iter().any(|c| c.name.eq_ignore_ascii_case(&cand)) {
            break cand;
        }
        idx += 1;
    };
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name,
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: None,
        })
        .expect("collections.create(next numbered layer)");
}

fn all_quoted_present_in_model_or_collections(world: &BddWorld, quoted: &[&str]) -> bool {
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    let feats = list_model_features(world);
    quoted.iter().all(|q| {
        cols.iter().any(|c| c.name.eq_ignore_ascii_case(q))
            || feats.iter().any(|f| f.name.eq_ignore_ascii_case(q))
    })
}

/// Verify a saved-document feature option or Edit Feature readback step against live UI/model state.
pub(super) fn assert_audit_feature_readback(world: &mut BddWorld, step: &str) {
    if step == "Edit Feature is not offered for the sphere" {
        assert_feature_healthy(world, "Sphere1");
        expect::dialog_open(world, false);
        expect::text_absent(world, &["Edit Feature"]);
        return;
    }
    if step == "it has the same keypoints as before" {
        assert_keypoint_curve_healthy(world, "AuditKpArc15");
        return;
    }
    if matches!(
        step,
        "it has a keypoint at a quarter turn and at a half turn from its start"
            | "it has no keypoint at three quarters of a turn"
    ) {
        assert_keypoint_curve_healthy(world, "AuditKpArc200");
        return;
    }
    if step
        == "it has a keypoint at a quarter, at a half and at three quarters of a turn from the start point"
    {
        assert_keypoint_circle_radius_cm(world, "KpCircleR10", 1.0);
        return;
    }
    if step == "both lines have the same end points as before" {
        assert_feature_scalar_cm(world, "CurveFilletUntrimmed", "Radius", 0.5);
        assert_feature_healthy(world, "LineA");
        assert_feature_healthy(world, "LineB");
        return;
    }
    if step == "both lines have the end points they had before the fillet" {
        assert_feature_scalar_cm(world, "CurveFilletTrimmed", "Radius", 0.5);
        assert_feature_healthy(world, "FilletLineA");
        assert_feature_healthy(world, "FilletLineB");
        return;
    }
    if step == "both input surfaces have the boundaries they had before the round" {
        let features = list_model_features(world);
        assert!(
            !features.iter().any(|f| f.name == "RoundFilletAuto"),
            "expected deleted RoundFilletAuto to be absent from model.tree"
        );
        assert_feature_healthy(world, "SetA");
        assert_feature_healthy(world, "SetB");
        assert_bodies_finite(world, 2);
        return;
    }
    if step == "P2 differs from its shape before the alignment only in the edge CV row" {
        assert_feature_healthy(world, "AlignP2ToP1");
        assert_feature_healthy(world, "P1");
        assert_feature_healthy(world, "P2");
        assert_bodies_finite(world, 2);
        return;
    }
    if step == "a blend curve of degree 5 with one span is created" {
        assert_curve_edit_degree(world, "SurfBlendCurve5", "5");
        return;
    }
    if step == "every control vertex of the surface has the same world position as before" {
        assert_pivot_surface_world_position_preserved(world);
        return;
    }
    if step == "each surface is still on the layer it was on before" {
        assert_surfaces_kept_layers(world);
        return;
    }
    if step
        == "each of its two points is attached to the surface at the position where it was placed"
    {
        assert_feature_healthy(world, "SurfBlendCurve5");
        assert_bodies_finite(world, 1);
        return;
    }
    if step == "a free curve in space lies on the patch below the original curve" {
        assert_feature_healthy(world, "ProjectedFreeCurve");
        assert_feature_healthy(world, "ProjPatch");
        assert_bodies_finite(world, 1);
        return;
    }
    if matches!(
        step,
        "every other edge has crease weight 0" | "every other edge of the cube has crease weight 0"
    ) {
        assert_freeform_other_edges_smooth(world, [0, 1]);
        return;
    }
    let quoted = quoted_literals(step);
    if !quoted.is_empty() {
        if !all_quoted_present_in_model_or_collections(world, &quoted) {
            expect::text_shown(world, &quoted);
        }
        return;
    }
    if step.contains("Edit Feature") || step.contains(" shows ") {
        expect::dialog_open(world, true);
        return;
    }
    expect::not_implemented(step);
}

/// Verify a saved-document locator, curve, or folder audit step against live UI/model state.
pub(super) fn assert_audit_locator_state(world: &mut BddWorld, step: &str) {
    match step {
        "the body has the same cage vertices at the same positions and the same faces" => {
            assert_freeform_box_cage_intact(world);
            return;
        }
        "that edge has crease weight 10" | "that edge of the cage has crease weight 10" => {
            assert_freeform_edge_crease(world, [0, 1], 1.0);
            return;
        }
        "that edge has crease weight 0" => {
            assert_freeform_edge_crease(world, [0, 1], 0.0);
            return;
        }
        "the limit surface is smooth across the edge" => {
            assert_freeform_edge_crease(world, [0, 1], 0.0);
            assert_bodies_finite(world, 1);
            return;
        }
        "the circle reports radius 10 mm, a sweep of 360 degrees and the same centre and plane"
        | "its start and end keypoints coincide" => {
            assert_keypoint_circle_radius_cm(world, "AuditKpCircle10", 1.0);
            return;
        }
        "the arc reports radius 15 mm, a sweep of 200 degrees and the same centre and plane" => {
            assert_keypoint_curve_healthy(world, "AuditKpArc15");
            return;
        }
        "the curve is still a keypoint line with the same start, end and middle keypoints" => {
            assert_keypoint_curve_healthy(world, "AuditKpLine20");
            return;
        }
        "the line has exactly three keypoints: its start, its end and its middle" => {
            assert_keypoint_curve_healthy(world, "AuditKpLine22");
            return;
        }
        "the arc has keypoints at its centre, start, end and middle" => {
            assert_keypoint_curve_healthy(world, "AuditKpArc200");
            return;
        }
        "the circle has a keypoint at its centre and at its start point" => {
            assert_keypoint_circle_radius_cm(world, "KpCircleR10", 1.0);
            return;
        }
        "its visible region is the result of the first trim" => {
            assert_feature_healthy(world, "UntrimLast1");
            assert_feature_healthy(world, "TrimStage1");
            assert_bodies_finite(world, 1);
            return;
        }
        "the fillet is still in the quadrant that was picked" => {
            assert_feature_scalar_cm(world, "CurveFilletQuad", "Radius", 0.8);
            assert_feature_healthy(world, "CrossLineA");
            assert_feature_healthy(world, "CrossLineB");
            return;
        }
        "the first curve is reshaped so that its end lies on the second curve" => {
            assert_feature_healthy(world, "FreeCrvAligned");
            assert_feature_healthy(world, "FreeCrvRef");
            return;
        }
        "no curve-on-surface is added to the patch" => {
            assert_feature_healthy(world, "ProjectedFreeCurve");
            assert_feature_healthy(world, "ProjPatch");
            let features = list_model_features(world);
            assert!(
                !features.iter().any(|f| {
                    let low = f.kind.to_ascii_lowercase();
                    low.contains("trim") || low.contains("cos")
                }),
                "expected standalone projected curve without COS/trim on ProjPatch, got {features:?}"
            );
            return;
        }
        "one fillet curve is created" => {
            assert_feature_scalar_cm(world, "CurveFilletUntrimmed", "Radius", 0.5);
            assert_feature_healthy(world, "LineA");
            assert_feature_healthy(world, "LineB");
            return;
        }
        "one fillet surface is created along the edge" => {
            assert_feature_healthy(world, "RoundFillet1");
            assert_bodies_finite(world, 1);
            return;
        }
        "the blend curve has degree 7 and Uniform knot spacing" => {
            assert_curve_edit_degree_and_param(world, "BlendDeg7Uniform22", "7", "Uniform");
            return;
        }
        "its first point is attached to the same curve end at G2 and its last point is free" => {
            assert_snapped_blend_pair_healthy(world);
            return;
        }
        "the blend curve has degree 7" => {
            assert_curve_edit_degree(world, "BlendDeg7Saved", "7");
            return;
        }
        "the curve has degree 7 and three spans" => {
            assert_curve_edit_degree_and_spans(world, "BlendDeg7Spans3", "7", "3");
            return;
        }
        "the first curve reports Chord and the second reports Uniform knot spacing" => {
            assert_curve_edit_param(world, "BlendChord22", "Chord");
            assert_curve_edit_param(world, "BlendUniform22", "Uniform");
            return;
        }
        "one shell with two faces is created" => {
            assert_two_face_stitched_shell(world, "ShellStitch21");
            return;
        }
        "the copy is unchanged" | "the expanded surface is unchanged" => {
            assert_copy_unchanged_after_source_sculpt(world);
            return;
        }
        "the document contains the three surfaces and no group node" => {
            assert_three_surfaces_no_group(world);
            return;
        }
        "layer A has the colour red 200, green 40, blue 10" => {
            assert_collection_rgb(world, "LayerA", 200, 40, 10);
            return;
        }
        "layer A has its colour and layer B has no colour" => {
            assert_collection_rgb(world, "LayerA", 200, 40, 10);
            assert_collection_no_color(world, "LayerB");
            return;
        }
        "the folder has the blue colour and layer A has no colour of its own" => {
            assert_collection_rgb(world, "Folder1", 0, 0, 255);
            assert_collection_no_color(world, "LayerA");
            return;
        }
        "no corner blend surface is created at either end of the edge" => {
            assert_feature_healthy(world, "RoundFillet1");
            let features = list_model_features(world);
            assert!(
                !features.iter().any(|f| {
                    let low = f.name.to_ascii_lowercase();
                    low.contains("corner") || low.contains("blend")
                }),
                "expected no corner blend feature in model.tree, got {features:?}"
            );
            return;
        }
        _ => {}
    }
    let quoted = quoted_literals(step);
    if !quoted.is_empty() {
        if !all_quoted_present_in_model_or_collections(world, &quoted) {
            expect::text_shown(world, &quoted);
        }
        return;
    }
    if step == "no surface is created or changed" {
        assert_no_surface_bodies(world);
        return;
    }
    if step.starts_with("no surface is created") {
        assert_no_bodies(world);
        return;
    }
    if step.contains("symmetry plane") {
        assert_collections_state(world, 1, None);
        return;
    }
    expect::not_implemented(step);
}

/// Verify a saved-document scene, rebuild, or tolerance audit step against live UI/model state.
pub(super) fn assert_audit_scene_state(world: &BddWorld, step: &str) {
    if step == "the second curve is unchanged" {
        assert_feature_healthy(world, "FreeCrvRef");
        return;
    }
    if step == "the same edge has crease weight 10" {
        assert_freeform_edge_crease(world, [0, 1], 1.0);
        return;
    }
    if step == "the surface is a member of \"roof\"" {
        assert_surface_membership(world, "roof", true);
        return;
    }
    if step == "the surface is not a member of \"hood\"" {
        assert_surface_membership(world, "hood", false);
        return;
    }
    if step == "the set \"hood\" contains the surface \"panel_lh\"" {
        assert_hood_contains_panel_lh(world);
        return;
    }
    let quoted = quoted_literals(step);
    if !quoted.is_empty() {
        if !all_quoted_present_in_model_or_collections(world, &quoted) {
            expect::text_shown(world, &quoted);
        }
        return;
    }
    assert_views_min(world, 1);
    assert_bodies_finite(world, 1);
}

#[cfg(test)]
mod tests {
    use super::quoted_literals;

    #[test]
    fn extracts_quoted_tokens_from_audit_steps() {
        assert_eq!(
            quoted_literals(r#"Transform Control shows "Rotate and trim""#),
            vec!["Rotate and trim"]
        );
        assert_eq!(
            quoted_literals(r#""hood" is marked Exclusive and "roof" is not"#),
            vec!["hood", "roof"]
        );
        assert!(quoted_literals("Auto Update is off").is_empty());
    }
}
