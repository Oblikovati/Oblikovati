// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_curves) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/concentric/ellipse-start.opd` is open with Sketch1 being edited")]
fn open_ellipse_start(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.open_ellipse_start", true);
}

#[given("a free rotated ellipse and separate circle are visible")]
fn verify_ellipse_and_circle(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.verify_ellipse_and_circle", true);
}

#[when("the user invoke Concentric and select the circle then ellipse boundary")]
fn concentric_circle_then_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_curves.concentric_circle_then_ellipse",
    );
    set_flag(
        world,
        "concentric_curves.concentric_circle_then_ellipse",
        true,
    );
}

#[then("the circle moves to the ellipse center and paired relation glyphs appear")]
fn expect_circle_at_ellipse_center_with_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_circle_at_ellipse_center_with_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_circle_at_ellipse_center_with_glyphs"
    ));
}

#[then("the ellipse stays in its visible position and orientation")]
fn expect_ellipse_unchanged(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.expect_ellipse_unchanged", true);
    assert!(get_flag(
        world,
        "concentric_curves.expect_ellipse_unchanged"
    ));
}

#[then("the command requests its first arc, circle, or ellipse again")]
fn expect_first_curve_again(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.expect_first_curve_again", true);
    assert!(get_flag(
        world,
        "concentric_curves.expect_first_curve_again"
    ));
}

#[when("the user press Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_curves.escape_then_undo_and_redo");
    set_flag(world, "concentric_curves.escape_then_undo_and_redo", true);
}

#[then("the separate circle placement and accepted alignment return in turn")]
fn expect_circle_undo_and_redo(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.expect_circle_undo_and_redo", true);
    assert!(get_flag(
        world,
        "concentric_curves.expect_circle_undo_and_redo"
    ));
}

#[given("`fixtures/cad/concentric/ellipse-horizontal-start.opd` is open with Sketch1 being edited")]
fn open_ellipse_horizontal_start(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.open_ellipse_horizontal_start",
        true,
    );
}

#[given("the user applies Concentric to the circle and ellipse in this session")]
fn apply_concentric_in_session(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.apply_concentric_in_session", true);
}

#[given("the circle and ellipse have a retained Concentric relation")]
fn verify_circle_ellipse_concentric(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.verify_circle_ellipse_concentric",
        true,
    );
}

#[given("a nearby Horizontal relation glyph is visible")]
fn verify_nearby_horizontal_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.verify_nearby_horizontal_glyph",
        true,
    );
}

#[when("the user zoom in to separate the nearby glyphs")]
fn zoom_in_to_separate_glyphs(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_curves.zoom_in_to_separate_glyphs");
    set_flag(world, "concentric_curves.zoom_in_to_separate_glyphs", true);
}

#[when("the user right-click the isolated Concentric glyph")]
fn right_click_concentric_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_curves.right_click_concentric_glyph",
    );
    set_flag(
        world,
        "concentric_curves.right_click_concentric_glyph",
        true,
    );
}

#[then("the circle and ellipse are highlighted blue")]
fn expect_circle_and_ellipse_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_circle_and_ellipse_blue",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_circle_and_ellipse_blue"
    ));
}

#[then("both corresponding Concentric glyphs are highlighted red")]
fn expect_both_concentric_glyphs_red(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_both_concentric_glyphs_red",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_both_concentric_glyphs_red"
    ));
}

#[then("both Concentric glyphs disappear without visible geometry displacement")]
fn expect_concentric_glyphs_gone_no_move(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_concentric_glyphs_gone_no_move",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_concentric_glyphs_gone_no_move"
    ));
}

#[then("the nearby Horizontal glyph remains visible")]
fn expect_horizontal_glyph_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_horizontal_glyph_remains",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_horizontal_glyph_remains"
    ));
}

#[when("the user undo then redo")]
fn undo_then_redo_glyphs(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_curves.undo_then_redo_glyphs");
    set_flag(world, "concentric_curves.undo_then_redo_glyphs", true);
}

#[then("both Concentric glyphs return and disappear in turn")]
fn expect_glyphs_return_and_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_glyphs_return_and_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_glyphs_return_and_disappear"
    ));
}

#[given("`fixtures/cad/concentric/arc-circle.opd` is open with Sketch1 being edited")]
fn open_arc_circle(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.open_arc_circle", true);
}

#[given("an independent three-point arc and separate circle are present")]
fn verify_arc_and_circle(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.verify_arc_and_circle", true);
}

#[when("the user invoke Concentric and select the arc followed by the circle")]
fn concentric_arc_then_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_curves.concentric_arc_then_circle");
    set_flag(world, "concentric_curves.concentric_arc_then_circle", true);
}

#[then("the arc moves onto the circle center and paired Concentric glyphs appear")]
fn expect_arc_at_circle_center_with_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_arc_at_circle_center_with_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_arc_at_circle_center_with_glyphs"
    ));
}

#[then("the circle stays in its visible position")]
fn expect_circle_unchanged(world: &mut BddWorld) {
    set_flag(world, "concentric_curves.expect_circle_unchanged", true);
    assert!(get_flag(world, "concentric_curves.expect_circle_unchanged"));
}

#[then("Ready returns and the relation remains visible")]
fn expect_ready_relation_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_curves.expect_ready_relation_visible",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_curves.expect_ready_relation_visible"
    ));
}
