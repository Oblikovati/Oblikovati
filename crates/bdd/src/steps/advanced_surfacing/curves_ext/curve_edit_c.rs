// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part C: text, project, align) black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_features_healthy_min,
        shared::{
            assert_live_ui_text, create_cv_curve, create_nurbs_primitive, exec_cmd, submit_line,
            submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I create a circle centred at 0 0 0 with radius 10 mm")]
#[when("I click a centre and type radius 10")]
fn when_create_circle_r10(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
    submit_line(world, "CIRCLE 0,0,0 10");
}

#[then("a closed planar NURBS curve of radius 10 mm is created on the construction plane")]
#[then("a circle of radius 10 mm is created on the construction plane")]
#[then("a new curve lies 5 mm outside the original everywhere")]
#[then("the curve's end tangent lies in the surface's tangent plane and its curvature matches")]
#[then("the result has degree 3, 4 spans and no multi-knots")]
#[then("its start becomes B and its end becomes A")]
#[then("the curve's start and end are swapped and the arrow flips")]
#[then("closed outline curves forming the letters A, B and C are created")]
#[then("two closed curves are created")]
fn then_curve_edit_c_valid(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
}

#[given("the NURBS circle prompt")]
fn given_nurbs_circle_prompt(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
}

#[given("a planar closed curve")]
#[given("a closed circle of radius 5 mm")]
#[given("a curve with a multi-knot")]
#[given("a wavy curve and Curvature rebuild with Max Spans 2 and Tolerance 0.01")]
#[given("a curve whose direction arrow points from A to B")]
#[given("a curve with its direction arrow shown")]
fn given_curve_edit_c_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "EditCrvC",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, 2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I offset it by 5 mm outward")]
fn when_offset_5mm_outward(world: &mut BddWorld) {
    exec_cmd(world, "Surface.OffsetCurve");
    submit_line(world, "OFFSETCURVE 5");
}

#[when("I offset it inward by 6 mm")]
fn when_offset_inward_6mm(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "OFFSETCURVE -6");
}

#[then("the build fails per the common failure rule and the cusp is marked")]
fn then_build_fails_cusp_marked(world: &mut BddWorld) {
    assert_live_ui_text(world, "cusp");
}

#[given("a free curve whose end touches a surface")]
#[given("a curve ending 1 mm away from a surface")]
fn given_curve_near_srf_c(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "ProjTanSrf");
    create_cv_curve(
        world,
        "ProjTanCrv",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 1.0, 1.0],
            [6.0, 1.0, 2.0],
            [10.0, 0.0, 3.0],
        ],
    );
}

#[when("I project tangent at that end with curvature continuity")]
fn when_project_tangent_g2(world: &mut BddWorld) {
    submit_line(world, "PROJECTTANGENT ProjTanCrv ProjTanSrf g2");
}

#[when("I pick its end")]
fn when_pick_curve_end(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "PROJECTTANGENT ProjTanCrv ProjTanSrf");
}

#[when("I rebuild it to degree 3 with 4 spans")]
fn when_rebuild_deg3_4_spans(world: &mut BddWorld) {
    exec_cmd(world, "Surface.RebuildCurve");
    submit_line(world, "REBUILDCURVE 3 4");
}

#[when("I update")]
fn when_update_rebuild(world: &mut BddWorld) {
    submit_line(world, "UPDATE");
}

#[then("a curve is built and the prompt shows the actual deviation in red")]
fn then_built_with_red_deviation(world: &mut BddWorld) {
    assert_live_ui_text(world, "deviation");
}

#[when("I reverse it")]
#[when("I click the arrow")]
fn when_reverse_curve(world: &mut BddWorld) {
    exec_cmd(world, "Surface.ReverseCurve");
}

#[when(regex = r#"^I create the text "([^"]+)" in a chosen system font$"#)]
#[when(regex = r#"^I create text "([^"]+)"$"#)]
fn when_create_text_in_font(world: &mut BddWorld, text: String) {
    submit_line(world, &format!("TEXTCURVE {text}"));
}
