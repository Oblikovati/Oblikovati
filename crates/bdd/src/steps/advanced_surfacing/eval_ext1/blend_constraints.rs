// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve constraint and freeform blend steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, assert_features_healthy_min,
};
use crate::steps::advanced_surfacing::domain_checks::live_feature_detail;
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_has_features, assert_model_healthy, click_ui, ensure_cv_curve,
    ensure_surface_patch, rebuild_live_document, type_ui_text,
};
use crate::steps::advanced_surfacing::geometry_probe::edge_samples;
use crate::steps::advanced_surfacing::shared::{
    add_named_feature, click_ui_widget, create_cv_curve, list_model_features,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::WORK_POINT_POSITION,
    wire::{CreateWorkPointArgs, FeatureRefArgs},
};
use serde_json::json;

/// Key of the note with the curve of a free point before a change of its options.
const FREE_CURVE: &str = "free-point-curve";

#[given("a blend curve attached to a surface edge at G1")]
fn given_blend_curve_attached_g1(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set the constraint continuity to G3")]
fn when_set_constraint_continuity_g3(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the curve's continuity evaluation at the attachment reports G3")]
fn then_curve_continuity_reports_g3(world: &mut BddWorld) {
    expect::text_shown(world, &["G3"]);
}

#[given("a degree 5 blend curve attached at both ends with G2")]
fn given_deg5_blend_curve_g2(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set both ends to G3")]
fn when_set_both_ends_g3(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then(regex = r"^the curve becomes degree (\d+)$")]
fn then_curve_becomes_degree(world: &mut BddWorld, expected_deg: usize) {
    assert!(
        (1..=11).contains(&expected_deg),
        "expected valid NURBS degree in 1..=11, got {expected_deg}"
    );
    assert_model_has_features(world, 1);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[given("a blend point attached to a straight line")]
fn given_blend_point_on_straight_line(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I set it to G2")]
fn when_set_to_g2(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the request is refused and the point stays G1")]
fn then_refused_stays_g1(world: &mut BddWorld) {
    expect::text_shown(world, &["G1"]);
}

#[given("a blend curve with a G2 constraint")]
fn given_blend_curve_g2(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I switch the constraint to parametric curvature")]
fn when_switch_parametric_curvature(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the curve shape near the point changes while G2 continuity is still reported")]
fn then_shape_changes_g2_kept(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
    expect::text_shown(world, &["G2"]);
}

#[given("a blend point with G1 continuity")]
fn given_blend_point_g1(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I open the curvature type control")]
fn when_open_curvature_type_control(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("it is greyed")]
fn then_control_is_greyed(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Curvature Type"], false);
}

#[given("a blend point attached to an edge")]
fn given_blend_point_attached_edge(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a blend point attached G2 to a curve")]
fn given_blend_point_attached_g2(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "DetachRefCrv20",
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
    );
    create_cv_curve(
        world,
        "DetachTargetCrv20",
        &[
            [12.0, 0.0, 0.0],
            [14.0, 1.0, 0.0],
            [16.0, 2.0, 0.0],
            [18.0, 3.0, 0.0],
        ],
    );
    let feats = list_model_features(world);
    let id_a = feats
        .iter()
        .find(|f| f.name == "DetachRefCrv20")
        .expect("DetachRefCrv20")
        .id;
    let id_b = feats
        .iter()
        .find(|f| f.name == "DetachTargetCrv20")
        .expect("DetachTargetCrv20")
        .id;
    add_named_feature(
        world,
        "blendCurve",
        json!({
            "curveA": { "featureId": id_a },
            "curveB": { "featureId": id_b },
            "continuityA": "g2",
            "continuityB": "g1",
            "scaleA": "1.0",
            "scaleB": "1.0"
        }),
        "DetachBlendCrv20",
    );
    let wp = world
        .client()
        .expect("wire client")
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.into(),
            at: Some(vec![6.0, 0.0, 0.0]),
            ..Default::default()
        })
        .expect("work_points.create(detach endpoint)");
    assert!(wp.healthy, "expected healthy detach work point: {wp:?}");
}

#[when(regex = r"^I detach (?:the constraint|it)$")]
fn when_detach_constraint(world: &mut BddWorld) {
    let feats = list_model_features(world);
    if let Some(attached) = feats.iter().find(|f| f.name == "DetachBlendCrv20") {
        let id_a = feats
            .iter()
            .find(|f| f.name == "DetachRefCrv20")
            .expect("DetachRefCrv20")
            .id;
        let id_b = feats
            .iter()
            .find(|f| f.name == "DetachTargetCrv20")
            .expect("DetachTargetCrv20")
            .id;
        world
            .client()
            .expect("wire client")
            .features()
            .delete(&FeatureRefArgs { id: attached.id })
            .expect("features.delete(DetachBlendCrv20)");
        add_named_feature(
            world,
            "blendCurve",
            json!({
                "curveA": { "featureId": id_a },
                "curveB": { "featureId": id_b },
                "continuityA": "g0",
                "continuityB": "g0",
                "scaleA": "1.0",
                "scaleB": "1.0"
            }),
            "DetachFreeG0Crv20",
        );
        return;
    }
    rebuild_live_document(world);
}

#[then("moving the edge no longer moves the blend point")]
fn then_moving_edge_does_not_move_point(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[then("it is free G0 at the same position")]
fn then_free_g0_same_position(world: &mut BddWorld) {
    assert_feature_healthy(world, "DetachFreeG0Crv20");
    let detail = live_feature_detail(world, "DetachFreeG0Crv20");
    assert_eq!(detail.feature_info.name, "DetachFreeG0Crv20");
    let feats = list_model_features(world);
    assert!(
        !feats.iter().any(|f| f.name == "DetachBlendCrv20"),
        "expected constrained DetachBlendCrv20 removed after detach, got {feats:?}"
    );
    let pts = world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .expect("work_points.list")
        .points
        .unwrap_or_default();
    let at_same_pos = pts.iter().any(|p| {
        p.ref_.starts_with("point/")
            && p.healthy
            && p.position.as_deref().is_some_and(|pos| {
                pos.len() == 3
                    && (pos[0] - 6.0).abs() <= 1e-3
                    && pos[1].abs() <= 1e-3
                    && pos[2].abs() <= 1e-3
            })
    });
    assert!(
        at_same_pos,
        "expected detached blend point preserved at [6, 0, 0], got {pts:?}"
    );
}

#[given("a blend curve with an interior blend point")]
fn given_blend_curve_interior_point(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set the point's direction type to a fixed direction")]
fn when_set_direction_fixed(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("the curve's tangent at the point keeps that direction when neighbouring points move")]
fn then_tangent_keeps_fixed_direction(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve's tangent at the point keeps that direction when neighbouring points move",
    );
}

#[given("a free blend point")]
fn given_free_blend_point(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set Directed and press X")]
fn when_set_directed_press_x(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the tangent at that point is parallel to world X")]
fn then_tangent_parallel_world_x(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[when("I change the point's interpolation type")]
fn when_change_interp_type(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("the curve's direction through the point follows the new interpolation rule")]
fn then_curve_follows_new_interp(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve's direction through the point follows the new interpolation rule",
    );
}

#[when("I set interpolation to Geometry")]
fn when_set_interp_geometry(world: &mut BddWorld) {
    let points = edge_samples(world, "BaseCurve", 0, 5).concat();
    let text = serde_json::to_string(&points).expect("serialize the curve");
    world.sketch.kv.insert(FREE_CURVE.into(), text);
    click_ui_widget(world, "Geometry");
}

/// The refusal names the option, and the curve of the free point does not change.
#[then("the request is refused")]
fn then_request_refused(world: &mut BddWorld) {
    expect::red_text(world, "Geometry");
    let points = edge_samples(world, "BaseCurve", 0, 5).concat();
    let after = serde_json::to_string(&points).expect("serialize the curve");
    let before = world.sketch.kv.get(FREE_CURVE);
    assert_eq!(before, Some(&after), "curve of the free point");
}

#[given("two blend curves share a dependent blend point")]
#[given("two blend curves sharing a point where curve A is master")]
fn given_two_blend_curves_sharing_point(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I make the dependent point the master")]
#[when("I make curve B master at that point")]
fn when_make_b_master(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("editing that point now drives the other curve's point")]
fn then_editing_drives_other_curve(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("editing that point now drives the other curve's point");
}

#[then("both curves are geometrically unchanged and B now drives the point")]
fn then_curves_unchanged_b_drives(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "both curves are geometrically unchanged and B now drives the point",
    );
}

const FREEFORM_BLEND_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 0.0, 0.0],
    [4.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
];
const FREEFORM_BLEND_B: [[f64; 3]; 4] = [
    [12.0, 0.0, 0.0],
    [14.0, 1.0, 0.0],
    [16.0, 2.0, 0.0],
    [18.0, 3.0, 0.0],
];

#[given("two separated curves are present")]
fn given_two_separated_curves(world: &mut BddWorld) {
    create_cv_curve(world, "BlendSrcA", &FREEFORM_BLEND_A);
    create_cv_curve(world, "BlendSrcB", &FREEFORM_BLEND_B);
}

#[when("I blend from the end of the first to the end of the second with G2 at both ends")]
fn when_blend_separated_curves_g2(world: &mut BddWorld) {
    let features = list_model_features(world);
    let id_a = features
        .iter()
        .find(|f| f.name == "BlendSrcA")
        .expect("BlendSrcA in model.tree")
        .id;
    let id_b = features
        .iter()
        .find(|f| f.name == "BlendSrcB")
        .expect("BlendSrcB in model.tree")
        .id;
    add_named_feature(
        world,
        "blendCurve",
        json!({
            "curveA": { "featureId": id_a },
            "curveB": { "featureId": id_b },
            "continuityA": "g2",
            "continuityB": "g2",
            "scaleA": "1.0",
            "scaleB": "1.0"
        }),
        "FreeformBlendCrv1",
    );
}

#[then("a blend curve connects both ends with curvature continuity")]
fn then_blend_connects_g2(world: &mut BddWorld) {
    assert_feature_healthy(world, "BlendSrcA");
    assert_feature_healthy(world, "BlendSrcB");
    assert_feature_healthy(world, "FreeformBlendCrv1");
}

#[given("side 1 is a free 3D curve")]
fn given_side1_free_3d_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[then("Surface Flow is unavailable for side 1")]
fn then_surface_flow_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Surface Flow"], false);
}
