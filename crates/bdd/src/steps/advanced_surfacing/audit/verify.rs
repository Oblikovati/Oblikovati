// SPDX-License-Identifier: GPL-2.0-only
//! Selects the check of each saved-document audit `Then` step (#4405).
//!
//! A step without a check of its own fails. A general check, such as an open panel or a finite
//! body, would accept each step here, thus none is permitted as a last resort.

use super::checks::{
    assert_curve_edit_degree, assert_curve_edit_degree_and_param,
    assert_curve_edit_degree_and_spans, assert_curve_edit_param, assert_edge_fillet,
    assert_one_span_blend, assert_only_edge_row_moved, assert_primitive_not_editable,
    assert_same_quadrant, assert_snapped_blend_start, assert_two_face_stitched_shell,
};
use super::collections::{
    assert_hood_contains_panel_lh, assert_surface_membership, assert_surfaces_kept_layers,
    assert_three_surfaces_no_group,
};
use super::curve_checks::{
    assert_arc, assert_circle, assert_cubic, assert_edge_box, assert_end_on_reference, assert_line,
    assert_projected_below_source, assert_reference_unchanged,
};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::{assert_bodies_finite, assert_no_bodies},
            curves::{FILLET_LINE_A, FILLET_LINE_B},
            domain_checks::{
                assert_feature_scalar_cm, assert_freeform_box_cage_intact,
                assert_freeform_edge_crease, assert_freeform_other_edges_smooth,
                assert_no_surface_bodies,
            },
            shared::list_model_features,
        },
        expect,
    },
    world::BddWorld,
};

/// Both lines of the curve fillet still have the points that the step before gave them.
fn assert_fillet_lines_untrimmed(world: &BddWorld) {
    assert_feature_scalar_cm(world, "CurveFilletUntrimmed", "Radius", 0.5);
    assert_cubic(world, "LineA", &FILLET_LINE_A);
    assert_cubic(world, "LineB", &FILLET_LINE_B);
}

/// The round is gone, and each input surface has its full 100 mm x 100 mm boundary.
fn assert_round_inputs_restored(world: &BddWorld) {
    let features = list_model_features(world);
    assert!(
        !features.iter().any(|f| f.name == "RoundFilletAuto"),
        "expected no RoundFilletAuto after the delete, got {features:?}"
    );
    assert_edge_box(world, "SetA", [0.0; 3], [10.0, 10.0, 0.0]);
    assert_edge_box(world, "SetB", [0.0; 3], [10.0, 0.0, 10.0]);
}

/// Verify a saved-document feature option or Edit Feature readback step.
///
/// # Example
/// `assert_audit_feature_readback(world, "it has the same keypoints as before");`
pub(super) fn assert_audit_feature_readback(world: &mut BddWorld, step: &str) {
    match step {
        "Edit Feature is not offered for the sphere" => assert_primitive_not_editable(world),
        "it has the same keypoints as before" => assert_arc(world, "AuditKpArc15", 1.5, 200.0),
        "both lines have the same end points as before" => assert_fillet_lines_untrimmed(world),
        "both input surfaces have the boundaries they had before the round" => {
            assert_round_inputs_restored(world);
        }
        "a blend curve of degree 5 with one span is created" => assert_one_span_blend(world),
        "each surface is still on the layer it was on before" => assert_surfaces_kept_layers(world),
        "a free curve in space lies on the patch below the original curve" => {
            assert_projected_below_source(world);
        }
        "P2 differs from its shape before the alignment only in the edge CV row" => {
            assert_only_edge_row_moved(world);
        }
        "every other edge has crease weight 0"
        | "every other edge of the cube has crease weight 0" => {
            assert_freeform_other_edges_smooth(world, [0, 1]);
        }
        _ => expect::not_implemented(step),
    }
}

/// Verify a saved-document locator, curve, or folder audit step.
///
/// # Example
/// `assert_audit_locator_state(world, "that edge has crease weight 0");`
pub(super) fn assert_audit_locator_state(world: &mut BddWorld, step: &str) {
    if !try_assert_curve(world, step) {
        assert_body_state(world, step);
    }
}

/// Run the check of a step about one curve. False when `step` is not such a step.
fn try_assert_curve(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "the circle reports radius 10 mm, a sweep of 360 degrees and the same centre and plane"
        | "its start and end keypoints coincide" => assert_circle(world, "AuditKpCircle10", 1.0),
        "the arc reports radius 15 mm, a sweep of 200 degrees and the same centre and plane" => {
            assert_arc(world, "AuditKpArc15", 1.5, 200.0);
        }
        "the curve is still a keypoint line with the same start, end and middle keypoints" => {
            assert_line(world, "AuditKpLine20", [0.0; 3], [2.0, 0.0, 0.0]);
        }
        "the fillet is still in the quadrant that was picked" => assert_same_quadrant(world),
        "the first curve is reshaped so that its end lies on the second curve" => {
            assert_end_on_reference(world);
        }
        "one fillet curve is created" => {
            assert_feature_scalar_cm(world, "CurveFilletUntrimmed", "Radius", 0.5);
        }
        "the blend curve has degree 7 and Uniform knot spacing" => {
            assert_curve_edit_degree_and_param(world, "BlendDeg7Uniform22", "7", "Uniform");
        }
        "its first point is attached to the same curve end at G2 and its last point is free" => {
            assert_snapped_blend_start(world);
        }
        "the blend curve has degree 7" => assert_curve_edit_degree(world, "BlendDeg7Saved", "7"),
        "the curve has degree 7 and three spans" => {
            assert_curve_edit_degree_and_spans(world, "BlendDeg7Spans3", "7", "3");
        }
        "the first curve reports Chord and the second reports Uniform knot spacing" => {
            assert_curve_edit_param(world, "BlendChord22", "Chord");
            assert_curve_edit_param(world, "BlendUniform22", "Uniform");
        }
        _ => return false,
    }
    true
}

/// Run the check of a step about surfaces, bodies or sets.
fn assert_body_state(world: &mut BddWorld, step: &str) {
    match step {
        "the body has the same cage vertices at the same positions and the same faces" => {
            assert_freeform_box_cage_intact(world);
        }
        "that edge has crease weight 10" | "that edge of the cage has crease weight 10" => {
            assert_freeform_edge_crease(world, [0, 1], 1.0);
        }
        "that edge has crease weight 0" => assert_freeform_edge_crease(world, [0, 1], 0.0),
        "the limit surface is smooth across the edge" => {
            assert_freeform_edge_crease(world, [0, 1], 0.0);
            assert_bodies_finite(world, 1);
        }
        "one fillet surface is created along the edge" => assert_edge_fillet(world),
        "no corner blend surface is created at either end of the edge" => assert_edge_fillet(world),
        "one shell with two faces is created" => {
            assert_two_face_stitched_shell(world, "ShellStitch21");
        }
        "the document contains the three surfaces and no group node" => {
            assert_three_surfaces_no_group(world);
        }
        "no surface is created or changed" => assert_no_surface_bodies(world),
        _ if step.starts_with("no surface is created") => assert_no_bodies(world),
        _ => expect::not_implemented(step),
    }
}

/// Verify a saved-document scene, rebuild, or tolerance audit step.
///
/// # Example
/// `assert_audit_scene_state(world, "the second curve is unchanged");`
pub(super) fn assert_audit_scene_state(world: &BddWorld, step: &str) {
    match step {
        "the second curve is unchanged" => assert_reference_unchanged(world),
        "the same edge has crease weight 10" => assert_freeform_edge_crease(world, [0, 1], 1.0),
        "the surface is a member of \"roof\"" => assert_surface_membership(world, "roof", true),
        "the surface is not a member of \"hood\"" => {
            assert_surface_membership(world, "hood", false);
        }
        "the set \"hood\" contains the surface \"panel_lh\"" => {
            assert_hood_contains_panel_lh(world);
        }
        _ => expect::not_implemented(step),
    }
}
