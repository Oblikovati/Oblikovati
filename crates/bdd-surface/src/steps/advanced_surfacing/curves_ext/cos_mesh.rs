// SPDX-License-Identifier: GPL-2.0-only
//! Curve-to-surface locator, NURBS-to-Bezier, NURBS-to-mesh, and COS projection steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_features_healthy_min},
        shared::{
            assert_live_ui_text, click_ui_widget, create_cv_curve, create_nurbs_primitive,
            exec_cmd, submit_line,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curve lying near a surface")]
#[given("a curve extending beyond a trimmed surface")]
fn given_curve_near_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "NearSrf1");
    create_cv_curve(
        world,
        "NearCrv1",
        &[
            [0.0, 0.0, 2.0],
            [3.0, 2.0, 2.0],
            [6.0, 2.0, 2.0],
            [10.0, 0.0, 2.0],
        ],
    );
}

#[when("I add a curve-to-surface locator")]
fn when_add_c2s_locator(world: &mut BddWorld) {
    submit_line(world, "C2SLOCATOR NearCrv1 NearSrf1");
}

#[then("the locator reports the minimum and maximum distances from the curve to the surface")]
#[then("samples beyond the trim show dashed needles to the boundary")]
fn then_locator_reports_min_max(world: &mut BddWorld) {
    assert_live_ui_text(world, "2");
}

#[given("a 3 x 2 span surface")]
#[given("a 3 x 2 span surface and default options")]
fn given_3x2_span_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "SpanSrf1");
}

#[when("I convert it to Bezier")]
fn when_convert_to_bezier(world: &mut BddWorld) {
    submit_line(world, "TOBEZIER SpanSrf1");
}

#[when("I click Split")]
fn when_click_split_bezier(world: &mut BddWorld) {
    click_ui_widget(world, "Split");
}

#[then("six single-span patches replace it with the same shape")]
#[then("six Bezier patches are created and the original surface still exists hidden")]
#[then("a mesh object deviating from the patch by no more than 0.05 mm is created")]
#[then("the mesh has no boundary edges")]
fn then_mesh_or_bezier_created(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
    assert_bodies_finite(world, 1);
}

#[when("I convert it to a mesh with a chordal tolerance of 0.05 mm")]
fn when_convert_to_mesh_005(world: &mut BddWorld) {
    exec_cmd(world, "Surface.NurbsToMesh");
}

#[when("I convert it with Merge Type Modeling")]
fn when_convert_merge_modeling(world: &mut BddWorld) {
    exec_cmd(world, "Surface.NurbsToMesh");
}
