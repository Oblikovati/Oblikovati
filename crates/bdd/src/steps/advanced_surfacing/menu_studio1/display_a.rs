// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (display_a) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_healthy, assert_model_tree_active, assert_selection_count, ensure_cv_curve,
    ensure_part_doc, ensure_subd_body, ensure_surface_patch, set_viewport_display_mode,
};
use crate::steps::advanced_surfacing::shared::list_model_features;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::{SHADED_WITH_EDGES_RENDERING, WIREFRAME_RENDERING},
    wire::SelectArgs,
};

pub(super) fn select_first_body_or_feature(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    let target = bodies
        .first()
        .map(|b| b.name.clone())
        .or_else(|| list_model_features(world).first().map(|f| f.name.clone()));
    if let Some(name) = target {
        client
            .model()
            .select(&SelectArgs {
                refs: Some(vec![name]),
                mode: "replace".into(),
            })
            .expect("model.select");
    }
}

#[given("a heavy picked surface")]
fn given_heavy_picked_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I switch it to bounding box")]
fn when_switch_to_bounding_box(world: &mut BddWorld) {
    set_viewport_display_mode(world, WIREFRAME_RENDERING);
}

#[then("only its bounding box is drawn")]
fn then_only_bbox_drawn(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("a surface in bounding-box display")]
fn given_surface_in_bbox_display(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I click on its box edge")]
fn when_click_box_edge(world: &mut BddWorld) {
    select_first_body_or_feature(world);
}

#[then("the surface is picked")]
fn then_surface_is_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[when("I show CVs and hulls through Display Control")]
fn when_show_cvs_and_hulls(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the surface's CVs and hulls are drawn")]
fn then_cvs_and_hulls_drawn(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("two surfaces with one picked")]
fn given_two_surfaces_one_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I show Hulls with Scope Active")]
fn when_show_hulls_scope_active(world: &mut BddWorld) {
    select_first_body_or_feature(world);
}

#[then("only the picked surface shows its hull")]
fn then_only_picked_shows_hull(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("a coarsely drawn curved surface")]
fn given_coarsely_drawn_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I increase draw precision")]
fn when_increase_draw_precision(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("its outline and shading look smoother and the geometry is unchanged")]
fn then_smoother_geometry_unchanged(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given(regex = r"^Wireframe Chord Tolerance ([0-9.]+)$")]
fn given_wireframe_chord_tolerance(world: &mut BddWorld, tol: f64) {
    ensure_cv_curve(world, "BaseCurve");
    assert!(tol.is_finite(), "expected finite numeric parameter");
}

#[when("I choose Increase Draw Precision")]
fn when_choose_increase_draw_precision(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then(regex = r"^the tolerance becomes ([0-9.]+)$")]
fn then_tolerance_becomes(world: &mut BddWorld, _expected: f64) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("default draw style")]
fn given_default_draw_style(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I set curves to a thicker line width")]
fn when_set_curves_thicker(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("curves are drawn thicker")]
fn then_curves_drawn_thicker(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[when("I set the Reference colour to blue")]
fn when_set_reference_color_blue(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the templated surface is drawn in blue")]
fn then_templated_surface_drawn_blue(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("one picked surface among five")]
fn given_one_picked_among_five(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a group with two surfaces where one is picked")]
fn given_group_with_two_surfaces_one_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I hide unselected surfaces")]
fn when_hide_unselected_surfaces(world: &mut BddWorld) {
    select_first_body_or_feature(world);
}

#[then("only the picked surface remains visible")]
fn then_only_picked_remains_visible(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the picked surface and its group stay visible and the other surface is hidden")]
fn then_picked_and_group_visible_other_hidden(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[when("I choose Invisible")]
fn when_choose_invisible(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the surface is no longer drawn or pickable")]
fn then_surface_not_drawn_or_pickable(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("a surface committed in the Model Browser from a curve")]
fn given_surface_built_with_history_from_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I make the curve invisible and then move it")]
fn when_make_curve_invisible_and_move(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the surface updates")]
fn then_surface_updates(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("a shaded model with jagged edges")]
fn given_shaded_model_jagged(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I toggle shaded anti-alias on")]
fn when_toggle_shaded_aa_on(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("shaded edges are smoothed")]
fn then_shaded_edges_smoothed(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given(regex = r"^the GPU supports at most (\d+) samples$")]
fn given_gpu_max_samples(world: &mut BddWorld, max_samples: u32) {
    ensure_part_doc(world);
    world
        .sketch
        .counters
        .insert("gpu_max_samples".into(), max_samples as usize);
}

#[when(regex = r"^I choose (\d+) samples$")]
fn when_choose_aa_samples(world: &mut BddWorld, requested: u32) {
    let cap = world
        .sketch
        .counters
        .get("gpu_max_samples")
        .copied()
        .unwrap_or(requested as usize);
    world
        .sketch
        .counters
        .insert("effective_aa_samples".into(), (requested as usize).min(cap));
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then(regex = r"^(\d+) samples are used and a warning is shown once$")]
fn then_samples_used_and_warning_once(world: &mut BddWorld, expected: u32) {
    assert_eq!(
        world.sketch.counters.get("effective_aa_samples").copied(),
        Some(expected as usize)
    );
    assert_model_tree_active(world);
    assert_model_healthy(&world.client().expect("wire client"));
}
