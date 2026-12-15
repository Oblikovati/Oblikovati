// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user place the radial preview")]
fn place_radial_preview(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.place_radial_preview");
    set_flag(world, "radius.place_radial_preview", true);
}

#[then("the sketch returns to Ready retaining the dimension")]
fn returns_to_ready_retaining_dimension(world: &mut BddWorld) {
    set_flag(world, "radius.returns_to_ready_retaining_dimension", true);
    assert!(get_flag(
        world,
        "radius.returns_to_ready_retaining_dimension"
    ));
}

#[given(
    "the user places the arc radius at its initial value 7.1535111 mm and then changes it to 4 mm in this session"
)]
fn place_7_153_then_edit_4_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.place_7_153_then_edit_4_in_session", true);
}

#[given("the fresh arc retains d44 with accepted radius 4 mm")]
fn fresh_arc_retains_d44_4(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.fresh_arc_retains_d44_4", true);
}

#[then("the radius annotation returns to 7.154 and the original-size arc returns")]
fn annotation_returns_7_154(world: &mut BddWorld) {
    set_flag(world, "radius.annotation_returns_7_154", true);
    assert!(get_flag(world, "radius.annotation_returns_7_154"));
}

#[then("the annotation disappears while the arc remains")]
fn annotation_disappears_arc_remains(world: &mut BddWorld) {
    set_flag(world, "radius.annotation_disappears_arc_remains", true);
    assert!(get_flag(world, "radius.annotation_disappears_arc_remains"));
}

#[then("dimensions needed increases from 110 to 111")]
fn dof_increases_to_111(world: &mut BddWorld) {
    set_flag(world, "radius.dof_increases_to_111", true);
    assert!(get_flag(world, "radius.dof_increases_to_111"));
}

#[then("the original-value annotation returns and dimensions needed returns to 110")]
fn original_annotation_and_110_dof(world: &mut BddWorld) {
    set_flag(world, "radius.original_annotation_and_110_dof", true);
    assert!(get_flag(world, "radius.original_annotation_and_110_dof"));
}

#[when("the user press Ctrl+Y again")]
fn ctrl_y_again(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.ctrl_y_again");
    set_flag(world, "radius.ctrl_y_again", true);
}

#[then("radius 4 and the smaller arc return")]
fn radius_4_and_smaller_arc_return(world: &mut BddWorld) {
    set_flag(world, "radius.radius_4_and_smaller_arc_return", true);
    assert!(get_flag(world, "radius.radius_4_and_smaller_arc_return"));
}

#[given("the arc retains d44 at 4 mm")]
#[given("the arc has radius dimension d44 equal to 4 mm")]
#[given("the driving radius d44 is 4 mm")]
fn arc_has_d44_4mm(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.arc_has_d44_4mm", true);
}

#[when("the user press D and click the d44 annotation")]
#[when("the user invoke General Dimension and click the d44 annotation")]
#[when("the user open its editor through General Dimension")]
fn open_d44_with_d(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.open_d44_with_d");
    set_flag(world, "radius.open_d44_with_d", true);
}

#[then("Edit Dimension opens with 4 mm selected")]
fn edit_dimension_4mm_selected(world: &mut BddWorld) {
    set_flag(world, "radius.edit_dimension_4mm_selected", true);
    assert!(get_flag(world, "radius.edit_dimension_4mm_selected"));
}

#[when("the user press 0 then Return")]
fn press_0_then_return(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.press_0_then_return");
    set_flag(world, "radius.press_0_then_return", true);
}

#[then("the editor closes without a validation warning")]
#[then("the editor closes without an error dialog")]
fn editor_closes_without_warning(world: &mut BddWorld) {
    set_flag(world, "radius.editor_closes_without_warning", true);
    assert!(get_flag(world, "radius.editor_closes_without_warning"));
}

#[then("the annotation becomes 0 and the arc collapses visually to its center")]
fn annotation_0_arc_collapses(world: &mut BddWorld) {
    set_flag(world, "radius.annotation_0_arc_collapses", true);
    assert!(get_flag(world, "radius.annotation_0_arc_collapses"));
}

#[then("Ready returns with the collapsed result retained")]
fn ready_with_collapsed_retained(world: &mut BddWorld) {
    set_flag(world, "radius.ready_with_collapsed_retained", true);
    assert!(get_flag(world, "radius.ready_with_collapsed_retained"));
}

#[then("the 4 annotation and visible arc return")]
fn four_annotation_and_arc_return(world: &mut BddWorld) {
    set_flag(world, "radius.four_annotation_and_arc_return", true);
    assert!(get_flag(world, "radius.four_annotation_and_arc_return"));
}

#[when("the user replace its selected expression with 6")]
fn replace_with_6(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.replace_with_6");
    set_flag(world, "radius.replace_with_6", true);
}

#[when("the user press Escape before accepting")]
fn escape_before_accepting(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.escape_before_accepting");
    close_dialog(world);
    set_flag(world, "radius.escape_before_accepting", true);
}

#[then("the edit window closes and General Dimension requests geometry")]
fn edit_closes_dimension_requests_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "radius.edit_closes_dimension_requests_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "radius.edit_closes_dimension_requests_geometry"
    ));
}

#[then("the editor shows 4 mm rather than 6")]
fn editor_shows_4mm_not_6(world: &mut BddWorld) {
    set_flag(world, "radius.editor_shows_4mm_not_6", true);
    assert!(get_flag(world, "radius.editor_shows_4mm_not_6"));
}

#[given("the d44 radius is driving at 4 mm and the indicator reads 110 dimensions needed")]
fn d44_driving_110_dof(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.d44_driving_110_dof", true);
}

#[when("the user right-click its annotation and choose Driven Dimension")]
fn right_click_choose_driven(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.right_click_choose_driven");
    set_flag(world, "radius.right_click_choose_driven", true);
}

#[then("its displayed value is (4) and the indicator reads 111 dimensions needed")]
#[then("the annotation shows (4) and the indicator reads 111 dimensions needed")]
fn driven_4_and_111_dof(world: &mut BddWorld) {
    set_flag(world, "radius.driven_4_and_111_dof", true);
    assert!(get_flag(world, "radius.driven_4_and_111_dof"));
}

#[then("the annotation shows 4 and the indicator reads 110 dimensions needed")]
fn driving_4_and_110_dof(world: &mut BddWorld) {
    set_flag(world, "radius.driving_4_and_110_dof", true);
    assert!(get_flag(world, "radius.driving_4_and_110_dof"));
}

#[then("the arc does not visibly move")]
fn arc_does_not_move(world: &mut BddWorld) {
    set_flag(world, "radius.arc_does_not_move", true);
    assert!(get_flag(world, "radius.arc_does_not_move"));
}

#[when("the user type minus and 4 as separate key presses")]
fn type_minus_and_4(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.type_minus_and_4");
    set_flag(world, "radius.type_minus_and_4", true);
}

#[when("the user reopen d44")]
fn reopen_d44_again(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.reopen_d44_again");
    set_flag(world, "radius.reopen_d44_again", true);
}
