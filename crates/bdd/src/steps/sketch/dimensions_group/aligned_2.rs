// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-aligned` part 2 (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::{annotation, line_tool, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Aligned is chosen")]
fn aligned_is_chosen(world: &mut BddWorld) {
    annotation::choose_row(world, "Aligned");
}

#[then("an offset preview parallel to the line appears")]
fn offset_preview_parallel_appears(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    line_tool::size_follows_pointer(world);
}

#[when("8 then Return are pressed")]
fn press_8_then_return(world: &mut BddWorld) {
    annotation::type_value(world, "8");
}

#[then("the annotation reads 8 and the line visibly lengthens")]
fn annotation_8_and_lengthens(world: &mut BddWorld) {
    line_tool::moved_to(world, "8");
    line_tool::is_long(world, 0, 8.0);
}

#[when("General Dimension selects the line and the visible Aligned row")]
fn select_line_and_aligned_row(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    annotation::note_shape(world);
    line_tool::select_size(world, &picks, "Aligned");
}

#[when("placement opens Edit Dimension d70")]
fn placement_opens_d70(world: &mut BddWorld) {
    annotation::place_text(world);
    expect::text_shown(world, &["Edit Dimension : d70"]);
}

#[then("40.1620118 mm is selected")]
fn value_40_1620118_selected(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d70", "40.1620118 mm");
}

#[when("individual keys 0 then Return are performed")]
fn keys_0_return(world: &mut BddWorld) {
    annotation::type_value(world, "0");
}

#[then("the editor closes without a warning and the annotation reads 0")]
fn editor_closes_no_warning_reads_0(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["0"]);
}

#[then("the prior sloping span is no longer visible at its former location")]
fn prior_sloping_span_collapsed(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 0.0);
}

#[given("the user edits d70 to zero and accepts it in this session")]
fn edit_d70_to_zero_in_session(world: &mut BddWorld) {
    round_tool::change(world, "40.162", "0");
}

#[then("the retained annotation reads 40.162 and the sloping span returns")]
#[then("40.162 and the preceding sloping span return")]
#[then("the retained annotation reads 40.162 and the earlier line form returns")]
fn annotation_40_162_and_span_returns(world: &mut BddWorld) {
    annotation::shown(world, &["40.162"]);
    line_tool::is_long(world, 0, 40.162);
}

#[then("the annotation reads 0 and the collapsed visible state returns")]
fn annotation_0_collapsed_returns(world: &mut BddWorld) {
    annotation::shown(world, &["0"]);
    line_tool::is_long(world, 0, 0.0);
}

#[given("General Dimension is active and d70 is reopened")]
fn general_dim_active_d70_reopened(world: &mut BddWorld) {
    round_tool::reopen(world, "40.162");
}

#[then("the editor closes and the annotation reads 45")]
fn editor_closes_reads_45(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["45"]);
}

#[then("the visible line lengthens")]
fn visible_line_lengthens(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 45.0);
}

#[given("General Dimension is inactive")]
fn general_dim_inactive(world: &mut BddWorld) {
    // A selected item also has a text in the status bar, thus "Ready" is not the only answer.
    // Each prompt of the tool begins with "Select".
    let client = world.client().expect("wire client");
    let prompt = || client.status().text().expect("status.getText").text;
    let ended = crate::wait::wait_for(std::time::Duration::from_secs(3), || {
        (!prompt().starts_with("Select")).then_some(())
    });
    assert!(
        ended.is_some(),
        "General Dimension: expected no prompt, got {:?}",
        prompt()
    );
}

#[when("Measure selects both exposed endpoints")]
fn measure_both_exposed_endpoints(world: &mut BddWorld) {
    let picks = line_tool::both_ends(world, 0);
    round_tool::leave(world);
    measure_tool::select(world, &picks);
}

#[then("both selections are Point and separation is 45.000 mm")]
fn both_point_sep_45(world: &mut BddWorld) {
    line_tool::two_points_measured(world);
    measure_tool::reports(world, &["Minimum Distance 45.000 mm"]);
}

#[then("Delta X is 0.000 mm and Delta Y is 25.597 mm")]
fn delta_x_0_y_25_597(world: &mut BddWorld) {
    line_tool::deltas(world, &[("X", "0.000"), ("Y", "25.597")]);
}

#[then("Delta Z is 37.011 mm")]
fn delta_z_37_011(world: &mut BddWorld) {
    line_tool::deltas(world, &[("Z", "37.011")]);
}

#[given("the user edits d70 to 45 mm in this session, closes Measure and returns to Ready")]
fn edit_d70_to_45_close_measure_ready(world: &mut BddWorld) {
    round_tool::change(world, "40.162", "45");
    assert!(measure_tool::rows(world).is_empty());
}

#[then("the retained annotation reads 45 and the longer line form returns")]
fn annotation_45_longer_returns(world: &mut BddWorld) {
    annotation::shown(world, &["45"]);
    line_tool::is_long(world, 0, 45.0);
}

#[given("the user reopens d70 for editing")]
fn reopen_d70_for_editing(world: &mut BddWorld) {
    round_tool::reopen(world, "45");
}

#[given("the user reopens d70 with 45 mm selected")]
fn reopen_d70_45_selected(world: &mut BddWorld) {
    round_tool::reopen(world, "45");
    round_tool::editor_holds(world, "d70", "45 mm");
}

#[when("5 is typed and Escape is pressed")]
#[when("5 then Escape are performed")]
fn type_5_and_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "5");
    annotation::escape(world, 1);
}

#[then("the editor closes and annotation 45 remains")]
#[then("the editor closes with annotation 45 retained")]
fn editor_closes_annotation_45_remains(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["45"]);
}

#[then("the preceding visible line remains")]
fn preceding_visible_line_remains(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 45.0);
}
