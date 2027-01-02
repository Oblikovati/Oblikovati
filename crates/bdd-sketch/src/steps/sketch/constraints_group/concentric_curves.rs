// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_curves) Cucumber steps (#4306).

use super::concentric_tool::{self, CONCENTRIC, MARKS};
use super::{common, relation_flow, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const CIRCLE_AND_ELLIPSE: [&str; 2] = ["circle", "ellipse"];
const ARC_AND_CIRCLE: [&str; 2] = ["arc", "circle"];
/// The small circle is then larger than the part of a menu that is beside its mark.
const PIXELS_PER_MM: f64 = 38.0;
/// From the center of the curves to the middle of the near view, in centimeters.
const ABOVE_CM: f64 = 0.3;

#[given("`fixtures/cad/concentric/ellipse-start.opd` is open with Sketch1 being edited")]
fn open_ellipse_start(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/ellipse-start.opd");
}

#[given("a free rotated ellipse and separate circle are visible")]
fn verify_ellipse_and_circle(world: &mut BddWorld) {
    concentric_tool::are_separate(world, CIRCLE_AND_ELLIPSE);
}

#[when("the user invoke Concentric and select the circle then ellipse boundary")]
fn concentric_circle_then_ellipse(world: &mut BddWorld) {
    let curves = concentric_tool::circle_and_ellipse(world);
    relation_flow::relate(world, CONCENTRIC, &curves);
}

#[then("the circle moves to the ellipse center and paired relation glyphs appear")]
fn expect_circle_at_ellipse_center_with_glyphs(world: &mut BddWorld) {
    concentric_tool::first_came_to_second(world, CIRCLE_AND_ELLIPSE);
    relation_flow::marks_are(world, CONCENTRIC, MARKS);
}

#[then("the ellipse stays in its visible position and orientation")]
fn expect_ellipse_unchanged(world: &mut BddWorld) {
    concentric_tool::ellipse_stays(world);
}

#[then("the command requests its first arc, circle, or ellipse again")]
fn expect_first_curve_again(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[when("the user press Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut BddWorld) {
    round_tool::leave(world);
    relation_flow::undo_then_redo(world);
}

#[then("the separate circle placement and accepted alignment return in turn")]
fn expect_circle_undo_and_redo(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, CONCENTRIC, [0, 1]);
    trace::came_back(world);
    concentric_tool::first_came_to_second(world, CIRCLE_AND_ELLIPSE);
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
    let curves = concentric_tool::circle_and_ellipse(world);
    relation_flow::relate_and_leave(world, CONCENTRIC, &curves);
}

#[given("the circle and ellipse have a retained Concentric relation")]
fn verify_circle_ellipse_concentric(world: &mut BddWorld) {
    relation_flow::has(world, CONCENTRIC, 1);
    concentric_tool::first_came_to_second(world, CIRCLE_AND_ELLIPSE);
}

#[given("a nearby Horizontal relation glyph is visible")]
fn verify_nearby_horizontal_glyph(world: &mut BddWorld) {
    relation_tool::marks_are_shown(world, "Horizontal", 1);
}

#[when("the user zoom in to separate the nearby glyphs")]
fn zoom_in_to_separate_glyphs(world: &mut BddWorld) {
    let [x, y] = relation_tool::center_of(world, "ellipse");
    // Up in the view is the first axis of this sketch. The marks are above their curves.
    pick::look_at_scale(world, [x + ABOVE_CM, y], PIXELS_PER_MM);
}

#[when("the user right-click the isolated Concentric glyph")]
fn right_click_concentric_glyph(world: &mut BddWorld) {
    let [circle, _] = concentric_tool::circle_and_ellipse(world);
    common::tap_key_step(world, "F8");
    pick::right_click_glyph_near(world, "Concentric constraint", circle);
    expect::menu_open(world, true);
}

#[then("the circle and ellipse are highlighted blue")]
fn expect_circle_and_ellipse_blue(world: &mut BddWorld) {
    for curve in concentric_tool::circle_and_ellipse(world) {
        pick::target_has_selection_color(world, curve, true);
    }
}

#[then("both corresponding Concentric glyphs are highlighted red")]
fn expect_both_concentric_glyphs_red(world: &mut BddWorld) {
    relation_flow::selected_marks_are(world, CONCENTRIC, MARKS);
}

#[then("both Concentric glyphs disappear without visible geometry displacement")]
fn expect_concentric_glyphs_gone_no_move(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_flow::has(world, CONCENTRIC, 0);
    relation_flow::marks_are(world, CONCENTRIC, 0);
}

#[then("the nearby Horizontal glyph remains visible")]
fn expect_horizontal_glyph_remains(world: &mut BddWorld) {
    // The near view showed only the marks of the two curves.
    pick::look_at_sketch(world);
    relation_flow::marks_are(world, "Horizontal", 1);
}

#[when("the user undo then redo")]
fn undo_then_redo_glyphs(world: &mut BddWorld) {
    relation_flow::undo_then_redo(world);
}

#[then("both Concentric glyphs return and disappear in turn")]
fn expect_glyphs_return_and_disappear(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, CONCENTRIC, [1, 0]);
    relation_flow::marks_are(world, CONCENTRIC, 0);
    trace::is_unchanged(world);
}

#[given("`fixtures/cad/concentric/arc-circle.opd` is open with Sketch1 being edited")]
fn open_arc_circle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/arc-circle.opd");
}

#[given("an independent three-point arc and separate circle are present")]
fn verify_arc_and_circle(world: &mut BddWorld) {
    concentric_tool::are_separate(world, ARC_AND_CIRCLE);
}

#[when("the user invoke Concentric and select the arc followed by the circle")]
fn concentric_arc_then_circle(world: &mut BddWorld) {
    let curves = [Target::ArcNearStart, Target::CirclePerimeter];
    relation_flow::relate(world, CONCENTRIC, &curves);
}

#[then("the arc moves onto the circle center and paired Concentric glyphs appear")]
fn expect_arc_at_circle_center_with_glyphs(world: &mut BddWorld) {
    concentric_tool::first_came_to_second(world, ARC_AND_CIRCLE);
    relation_flow::marks_are(world, CONCENTRIC, MARKS);
}

#[then("the circle stays in its visible position")]
fn expect_circle_unchanged(world: &mut BddWorld) {
    trace::has_moved(world, 1);
}

#[then("Ready returns and the relation remains visible")]
fn expect_ready_relation_visible(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_flow::last_relation_remains(world);
    relation_flow::marks_are(world, CONCENTRIC, MARKS);
}
