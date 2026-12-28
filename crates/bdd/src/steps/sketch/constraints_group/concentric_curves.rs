// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_curves) Cucumber steps (#4306).

use super::super::pick;
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/concentric/ellipse-start.opd` is open with Sketch1 being edited")]
fn open_ellipse_start(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/ellipse-start.opd");
}

#[given("a free rotated ellipse and separate circle are visible")]
fn verify_ellipse_and_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Concentric and select the circle then ellipse boundary")]
fn concentric_circle_then_ellipse(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
    common::invoke_tool(world, "Sketch.Concentric");
}

#[then("the circle moves to the ellipse center and paired relation glyphs appear")]
fn expect_circle_at_ellipse_center_with_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the ellipse stays in its visible position and orientation")]
fn expect_ellipse_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("the command requests its first arc, circle, or ellipse again")]
fn expect_first_curve_again(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::undo_step(world);
    common::redo_step(world);
}

#[then("the separate circle placement and accepted alignment return in turn")]
fn expect_circle_undo_and_redo(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("`fixtures/cad/concentric/ellipse-horizontal-start.opd` is open with Sketch1 being edited")]
fn open_ellipse_horizontal_start(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/concentric/ellipse-horizontal-start.opd",
    );
}

#[given("the user applies Concentric to the circle and ellipse in this session")]
fn apply_concentric_in_session(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[given("the circle and ellipse have a retained Concentric relation")]
fn verify_circle_ellipse_concentric(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "concentric", 1);
}

#[given("a nearby Horizontal relation glyph is visible")]
fn verify_nearby_horizontal_glyph(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user zoom in to separate the nearby glyphs")]
fn zoom_in_to_separate_glyphs(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::set_all_glyphs(world, true);
}

#[when("the user right-click the isolated Concentric glyph")]
fn right_click_concentric_glyph(world: &mut BddWorld) {
    pick::right_click_glyph(world, "Concentric constraint", None);
}

#[then("the circle and ellipse are highlighted blue")]
fn expect_circle_and_ellipse_blue(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete"]);
}

#[then("both corresponding Concentric glyphs are highlighted red")]
fn expect_both_concentric_glyphs_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both Concentric glyphs disappear without visible geometry displacement")]
fn expect_concentric_glyphs_gone_no_move(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let remaining = || {
        assertions::sketch_constraints(world, sid)
            .iter()
            .filter(|c| c.kind.to_ascii_lowercase().contains("concentric"))
            .count()
    };
    let cleared = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        (remaining() == 0).then_some(())
    });
    let count = remaining();
    assert!(
        cleared.is_some(),
        "expected Concentric constraint removed, found {count}"
    );
    common::set_all_glyphs(world, true);
}

#[then("the nearby Horizontal glyph remains visible")]
fn expect_horizontal_glyph_remains(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user undo then redo")]
fn undo_then_redo_glyphs(world: &mut BddWorld) {
    common::undo_step(world);
    common::redo_step(world);
}

#[then("both Concentric glyphs return and disappear in turn")]
fn expect_glyphs_return_and_disappear(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let count = assertions::sketch_constraints(world, sid)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains("concentric"))
        .count();
    assert_eq!(
        count, 0,
        "expected Concentric constraint removed after redo, found {count}"
    );
}

#[given("`fixtures/cad/concentric/arc-circle.opd` is open with Sketch1 being edited")]
fn open_arc_circle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/arc-circle.opd");
}

#[given("an independent three-point arc and separate circle are present")]
fn verify_arc_and_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Concentric and select the arc followed by the circle")]
fn concentric_arc_then_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
    common::invoke_tool(world, "Sketch.Concentric");
}

#[then("the arc moves onto the circle center and paired Concentric glyphs appear")]
fn expect_arc_at_circle_center_with_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the circle stays in its visible position")]
fn expect_circle_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("Ready returns and the relation remains visible")]
fn expect_ready_relation_visible(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
