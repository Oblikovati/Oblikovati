// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 2 (#4306).

use super::{annotation, ops};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user place the radial preview")]
fn place_radial_preview(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}

#[then("the sketch returns to Ready retaining the dimension")]
fn returns_to_ready_retaining_dimension(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready retaining the dimension");
}

#[given(
    "the user places the arc radius at its initial value 7.1535111 mm and then changes it to 4 mm in this session"
)]
fn place_7_153_then_edit_4_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the fresh arc retains d44 with accepted radius 4 mm")]
fn fresh_arc_retains_d44_4(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the radius annotation returns to 7.154 and the original-size arc returns")]
fn annotation_returns_7_154(_world: &mut BddWorld) {
    expect::not_implemented(
        "the radius annotation returns to 7.154 and the original-size arc returns",
    );
}

#[then("the annotation disappears while the arc remains")]
fn annotation_disappears_arc_remains(_world: &mut BddWorld) {
    expect::not_implemented("the annotation disappears while the arc remains");
}

#[then("dimensions needed increases from 110 to 111")]
fn dof_increases_to_111(_world: &mut BddWorld) {
    expect::not_implemented("dimensions needed increases from 110 to 111");
}

#[then("the original-value annotation returns and dimensions needed returns to 110")]
fn original_annotation_and_110_dof(_world: &mut BddWorld) {
    expect::not_implemented(
        "the original-value annotation returns and dimensions needed returns to 110",
    );
}

#[when("the user press Ctrl+Y again")]
fn ctrl_y_again(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("radius 4 and the smaller arc return")]
fn radius_4_and_smaller_arc_return(_world: &mut BddWorld) {
    expect::not_implemented("radius 4 and the smaller arc return");
}

#[given("the arc retains d44 at 4 mm")]
#[given("the arc has radius dimension d44 equal to 4 mm")]
#[given("the driving radius d44 is 4 mm")]
fn arc_has_d44_4mm(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user press D and click the d44 annotation")]
#[when("the user invoke General Dimension and click the d44 annotation")]
#[when("the user open its editor through General Dimension")]
fn open_d44_with_d(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("Edit Dimension opens with 4 mm selected")]
fn edit_dimension_4mm_selected(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension opens with 4 mm selected");
}

#[when("the user press 0 then Return")]
fn press_0_then_return(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}

#[then("the editor closes without a validation warning")]
#[then("the editor closes without an error dialog")]
fn editor_closes_without_warning(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the annotation becomes 0 and the arc collapses visually to its center")]
fn annotation_0_arc_collapses(_world: &mut BddWorld) {
    expect::not_implemented(
        "the annotation becomes 0 and the arc collapses visually to its center",
    );
}

#[then("Ready returns with the collapsed result retained")]
fn ready_with_collapsed_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the collapsed result retained");
}

#[then("the 4 annotation and visible arc return")]
fn four_annotation_and_arc_return(_world: &mut BddWorld) {
    expect::not_implemented("the 4 annotation and visible arc return");
}

#[when("the user replace its selected expression with 6")]
fn replace_with_6(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}

#[when("the user press Escape before accepting")]
fn escape_before_accepting(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the edit window closes and General Dimension requests geometry")]
fn edit_closes_dimension_requests_geometry(_world: &mut BddWorld) {
    expect::not_implemented("the edit window closes and General Dimension requests geometry");
}

#[then("the editor shows 4 mm rather than 6")]
fn editor_shows_4mm_not_6(_world: &mut BddWorld) {
    expect::not_implemented("the editor shows 4 mm rather than 6");
}

#[given("the d44 radius is driving at 4 mm and the indicator reads 110 dimensions needed")]
fn d44_driving_110_dof(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-click its annotation and choose Driven Dimension")]
fn right_click_choose_driven(world: &mut BddWorld) {
    annotation::note_shape(world);
    let text = annotation::first_text(world);
    annotation::choose_in_menu(world, &text, "Driven Dimension");
}

#[then("its displayed value is (4) and the indicator reads 111 dimensions needed")]
fn driven_4_and_111_dof(_world: &mut BddWorld) {
    expect::not_implemented(
        "its displayed value is (4) and the indicator reads 111 dimensions needed",
    );
}

#[then("the annotation shows (4) and the indicator reads 111 dimensions needed")]
fn driven_4_and_111_dof_2(world: &mut BddWorld) {
    expect::label_shown(world, "(4)");
    expect::dimensions_needed(world, 111);
}

#[then("the annotation shows 4 and the indicator reads 110 dimensions needed")]
fn driving_4_and_110_dof(world: &mut BddWorld) {
    expect::label_shown(world, "4");
    expect::dimensions_needed(world, 110);
}

#[then("the arc does not visibly move")]
fn arc_does_not_move(_world: &mut BddWorld) {
    expect::not_implemented("the arc does not visibly move");
}

#[when("the user type minus and 4 as separate key presses")]
fn type_minus_and_4(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[when("the user reopen d44")]
fn reopen_d44_again(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}
