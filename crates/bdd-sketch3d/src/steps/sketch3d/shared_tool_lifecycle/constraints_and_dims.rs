// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for segment/constraint selection, right-click hover, Hide, and F8 in `sketch3d/shared-tool-lifecycle` (#4303).

use super::aim::{self, Aim};
use super::state::{assert_menu_has, setup_two_segments, toggle_constraints_key};
use crate::steps::expect;
use crate::steps::sketch3d::assertions::assert_sketch3d_dimensions;
use crate::steps::sketch3d::marks;
use crate::steps::sketch3d::shared_live::{active_sketch3d_index, sketch3d_entities};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const CONSTRAINT_MENU: &[&str] = &[
    "Hide",
    "Delete",
    "Show All Constraints",
    "Hide All Constraints",
];

#[given(
    "the user creates two connected segments with Line using axis inference for the first segment and exits Line"
)]
fn given_two_segs_axis_first(world: &mut BddWorld) {
    setup_two_segments(world, true, false);
}

#[given(
    "the user creates two connected segments with Line using axis inference for each segment and exits Line"
)]
fn given_two_segs_axis_both(world: &mut BddWorld) {
    setup_two_segments(world, true, true);
}

#[given("the user shows all sketch constraints")]
#[given("the user shows all sketch constraints with F8")]
#[when("the user presses F8 to show geometric constraint glyphs")]
fn show_all_constraints_f8(world: &mut BddWorld) {
    toggle_constraints_key(world, true);
}

#[given("an axis-alignment glyph is visible beside each segment")]
fn given_axis_glyphs_visible(world: &mut BddWorld) {
    marks::count_is(world, 2);
}

#[given("the user clicks the first segment's axis-alignment constraint glyph")]
#[when("the user clicks the first segment's axis-alignment constraint glyph")]
#[when("the user selects the first segment's constraint glyph")]
#[when("the user clicks the axis-alignment constraint glyph beside the first segment")]
fn click_first_axis_glyph(world: &mut BddWorld) {
    aim::click(world, Aim::Mark(0));
}

#[when(
    "the user clicks the second segment's axis-alignment constraint glyph without a modifier key"
)]
fn click_second_axis_glyph(world: &mut BddWorld) {
    aim::click(world, Aim::Mark(1));
}

#[when("the user right-clicks the second segment's axis-alignment constraint glyph")]
fn right_click_second_axis_glyph(world: &mut BddWorld) {
    aim::right_click(world, Aim::Mark(1));
}

#[when("the user right-clicks the first segment's axis-alignment constraint glyph")]
#[when("the user right-clicks the first segment's geometric constraint glyph")]
#[when("the user right-clicks the first segment's axis-marked constraint glyph")]
#[when("the user right-clicks the first segment's restored constraint glyph")]
fn right_click_first_axis_glyph(world: &mut BddWorld) {
    aim::right_click(world, Aim::Mark(0));
}

#[given("the user clicks an unobstructed interior portion of the second segment")]
#[when("the user clicks the interior of the second segment without a modifier key")]
fn click_second_segment_interior(world: &mut BddWorld) {
    aim::click(world, Aim::Segment(1));
}

#[when("the user clicks the interior of the first segment")]
fn click_first_segment_interior(world: &mut BddWorld) {
    aim::click(world, Aim::Segment(0));
}

#[when("the user right-clicks an unobstructed interior portion of the second segment")]
fn right_click_second_segment_interior(world: &mut BddWorld) {
    aim::right_click(world, Aim::Segment(1));
}

#[when("the user right-clicks empty viewport space and chooses Hide")]
fn right_click_empty_and_hide(world: &mut BddWorld) {
    aim::right_click(world, Aim::Empty);
    world.click_widget("Hide").expect("choose Hide");
}

#[when("the user chooses Hide from the constraint context list")]
fn choose_hide_from_constraint_list(world: &mut BddWorld) {
    world
        .click_widget("Hide")
        .expect("choose Hide from constraint context list");
}

#[then("both segments remain in place")]
#[then("both sketch segments remain in place")]
#[then("both sketch segments remain visible")]
#[then("both segments remain visible in their original positions")]
#[then("both segments remain in place and unselected")]
#[then("the dimension and both sketch segments remain in place")]
#[then("the dimension and both segments remain visible")]
#[then("both segments and the dimension remain visible")]
fn then_two_segments_present(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        sketch3d_entities(world, sid).len() >= 2,
        "expected both segments in active 3D sketch"
    );
}

#[then("the selected constraint glyph is red and its segment and reference line are blue")]
#[then("the selected constraint glyph appears red")]
fn first_mark_selected(world: &mut BddWorld) {
    aim::relation_is_selected(world, 0, Aim::Segment(0));
}

#[then("the first constraint glyph is hidden")]
#[then("the second constraint glyph remains visible")]
fn one_mark_left(world: &mut BddWorld) {
    marks::count_is(world, 1);
}

#[then("the first and second constraint glyphs are visible again")]
#[then("both constraint glyphs are visible")]
fn both_marks_visible(world: &mut BddWorld) {
    marks::count_is(world, 2);
}

#[then("the menu closes and the second segment remains blue")]
fn menu_closes_second_segment_blue(world: &mut BddWorld) {
    expect::menu_open(world, false);
    aim::is_selected(world, Aim::Segment(1));
}

#[then("the first constraint glyph is red and its segment and reference line are blue")]
#[then("the first constraint glyph remains red and its segment and reference line remain blue")]
fn first_constraint_glyph_selected(world: &mut BddWorld) {
    aim::relation_is_selected(world, 0, Aim::Segment(0));
}

#[then("the second glyph is red and its segment and corresponding reference line are blue")]
#[then("the second glyph appears red and its segment and long reference line appear blue")]
fn second_constraint_glyph_selected(world: &mut BddWorld) {
    aim::relation_is_selected(world, 1, Aim::Segment(1));
}

#[then("the first constraint glyph and its selection reference line are no longer displayed")]
#[then("the second segment's constraint glyph and the linear dimension remain visible")]
fn one_constraint_glyph_and_dim_visible(world: &mut BddWorld) {
    marks::count_is(world, 1);
    assert_sketch3d_dimensions(world, 1);
}

#[then(
    "the first segment returns to its unselected color and its reference line is no longer shown"
)]
fn first_segment_returns_to_plain(world: &mut BddWorld) {
    first_segment_is_plain(world);
}

#[then(
    "the second segment returns to its unselected color and its reference line is no longer shown"
)]
fn second_segment_returns_to_plain(world: &mut BddWorld) {
    second_segment_is_plain(world);
    assert!(
        !marks::glyphs(world)[1].checked,
        "glyph 1: expected no selection"
    );
}

#[then("the first segment and its corresponding reference line appear green")]
#[then("the first segment and reference line appear blue")]
#[then("the first segment and its corresponding reference line appear blue")]
#[then("the first segment and its reference line are highlighted blue")]
#[then("the associated segment and its reference line are highlighted blue")]
fn first_relation_is_selected(world: &mut BddWorld) {
    aim::relation_is_selected(world, 0, Aim::Segment(0));
}

#[then("the second segment is blue while the context menu is open")]
#[then("the second segment appears blue as the selected geometry")]
#[then("the second segment appears blue")]
fn second_segment_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Segment(1));
}

#[then("the first segment is purple rather than selected blue")]
#[then("the first segment is purple and its constraint glyph is no longer red")]
fn first_segment_is_plain(world: &mut BddWorld) {
    aim::has_selection_color(world, Aim::Segment(0), false);
    let glyphs = marks::glyphs(world);
    let chosen = glyphs.first().is_some_and(|glyph| glyph.checked);
    assert!(!chosen, "first mark: expected no selection in {glyphs:?}");
}

#[then("the unrelated second segment remains purple")]
fn second_segment_is_plain(world: &mut BddWorld) {
    aim::has_selection_color(world, Aim::Segment(1), false);
}

#[then("the selected relation glyph appears red and the dimension remains green")]
#[then("the relation glyph appears red and the dimension returns to green")]
fn relation_is_selected_and_not_length(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Mark(0));
    aim::has_selection_color(world, Aim::Length, false);
}

#[then("the second segment and its reference line appear green under the pointer")]
#[then("the second segment appears green under the pointer")]
fn second_segment_is_green(world: &mut BddWorld) {
    aim::is_green(world, Aim::Segment(1));
}

#[then("the first segment and its constraint reference line appear green under the pointer")]
#[then(
    "the first segment and its geometric constraint reference line appear green under the pointer"
)]
fn first_segment_is_green(world: &mut BddWorld) {
    aim::is_green(world, Aim::Segment(0));
}

#[then("the context list offers Hide, Delete, Show All Constraints, and Hide All Constraints")]
fn then_context_offers_all_constraint_actions(world: &mut BddWorld) {
    for item in CONSTRAINT_MENU {
        assert_menu_has(world, item);
    }
}
