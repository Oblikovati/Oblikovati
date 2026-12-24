// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fillet` (fillet_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the isolated L-corner fillet has a radius dimension of 2 mm")]
fn given_isolated_fillet_2mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke General Dimension and click its radius leader")]
fn when_invoke_dim_click_radius_leader(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("Edit Dimension opens with selected 2.0000000 millimeters")]
fn then_edit_dim_2mm(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension opens with selected 2.0000000 millimeters");
}

#[then("Edit Dimension shows 2.0000000 millimeters")]
fn then_edit_dim_2mm_2(world: &mut BddWorld) {
    expect::text_shown(world, &["2.0000000 mm"]);
}

#[when("the user enter 1 and press Return")]
fn when_enter_1_press_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the arc becomes smaller and the underconstrained horizontal leg relocates")]
fn then_arc_smaller_leg_relocates(_world: &mut BddWorld) {
    expect::not_implemented(
        "the arc becomes smaller and the underconstrained horizontal leg relocates",
    );
}

#[when("the user reopen the radius leader")]
#[when("the user reopen its radius leader")]
fn when_reopen_radius_leader(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the radius editor shows 1 millimeter")]
#[then("the radius editor still shows 1 millimeter")]
fn then_radius_editor_1mm(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user edits d0 from 2 mm to 1 mm and accepts it in this session")]
fn given_edit_d0_to_1mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user reopens d0 through General Dimension")]
fn given_reopen_d0(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the radius edit dialog shows selected 1 millimeter")]
fn given_radius_dialog_shows_1mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enter 3 and press Escape")]
fn when_enter_3_press_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user dismiss the dialog and General Dimension with separate Escape inputs")]
fn when_dismiss_dialog_and_dim(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the prior larger arc and earlier horizontal-leg placement return")]
fn then_prior_larger_arc_returns(_world: &mut BddWorld) {
    expect::not_implemented("the prior larger arc and earlier horizontal-leg placement return");
}

#[then("the smaller arc and relocated horizontal leg return")]
fn then_smaller_arc_returns(_world: &mut BddWorld) {
    expect::not_implemented("the smaller arc and relocated horizontal leg return");
}

#[when("the user click its top-left and top-right corners without exiting the command")]
fn when_click_top_left_and_right(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both corners are rounded and equal-shaped constraint glyphs are visible")]
fn then_both_rounded_equal_glyphs(_world: &mut BddWorld) {
    expect::not_implemented(
        "both corners are rounded and equal-shaped constraint glyphs are visible",
    );
}

#[when("the user exit Fillet and open the first radius leader through General Dimension")]
fn when_exit_fillet_open_first_radius(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("both arcs become smaller and the underconstrained rectangle envelope changes")]
fn then_both_arcs_smaller(_world: &mut BddWorld) {
    expect::not_implemented(
        "both arcs become smaller and the underconstrained rectangle envelope changes",
    );
}

#[when("the user exit General Dimension and press Ctrl+Z")]
fn when_exit_dim_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("both larger arcs and the earlier envelope return")]
fn then_both_larger_arcs_return(_world: &mut BddWorld) {
    expect::not_implemented("both larger arcs and the earlier envelope return");
}

#[then("both smaller arcs and the changed envelope return")]
fn then_both_smaller_arcs_return(_world: &mut BddWorld) {
    expect::not_implemented("both smaller arcs and the changed envelope return");
}

#[given("an editable sketch contains the rectangle fixture with both bottom corners square")]
fn given_rectangle_bottom_square(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[when("the user invoke Fillet and enter 0.5 using separate keys")]
fn when_invoke_fillet_enter_0_5(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[when("the user click the equals-marked control before selecting both bottom corners")]
fn when_click_equals_select_bottom_corners(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("each new fillet has its own radius leader")]
fn then_each_fillet_own_leader(_world: &mut BddWorld) {
    expect::not_implemented("each new fillet has its own radius leader");
}

#[when("the user exit Fillet and open the bottom-left radius with General Dimension")]
fn when_exit_fillet_open_bottom_left(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the editor shows 0.5 millimeters")]
fn then_editor_shows_0_5mm(world: &mut BddWorld) {
    expect::text_shown(world, &["0.5 mm"]);
}

#[then("the distinct opposite radius dimension still shows 0.5 millimeters")]
fn then_editor_shows_0_5mm_2(_world: &mut BddWorld) {
    expect::not_implemented("the distinct opposite radius dimension still shows 0.5 millimeters");
}

#[when("the user change that radius to 1 and accept")]
fn when_change_radius_to_1_accept(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user open the opposite bottom-right radius")]
fn when_open_bottom_right_radius(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[given(
    "the user creates a 2 mm fillet on the separate L corner, then creates two independent 0.5 mm fillets on the rectangle with the equals-marked control selected, and exits Fillet in this session"
)]
fn given_history_2mm_and_independent_0_5mm(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[given("two independent fillets were created with a 0.5 mm radius")]
fn given_two_independent_0_5mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the equals-marked control was selected in that Fillet session")]
fn given_equals_was_selected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user reopen Fillet in the same session")]
fn when_reopen_fillet_same_session(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the field shows 0.500 millimeters and the equals button is highlighted")]
fn then_field_0_500_equals_highlighted(_world: &mut BddWorld) {
    expect::not_implemented(
        "the field shows 0.500 millimeters and the equals button is highlighted",
    );
}

#[when("the user open the radius dropdown")]
fn when_open_radius_dropdown(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("Parameters and recent radius entries are visible")]
fn then_params_and_recent_radii_visible(_world: &mut BddWorld) {
    expect::not_implemented("Parameters and recent radius entries are visible");
}

#[when("the user choose the recent 2.000 millimeter entry")]
fn when_choose_recent_2_000(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the radius field changes to 2.000 millimeters")]
fn then_radius_changes_to_2_000(_world: &mut BddWorld) {
    expect::not_implemented("the radius field changes to 2.000 millimeters");
}

#[then("Fillet closes and the existing outline remains")]
fn then_fillet_closes_existing_remains(_world: &mut BddWorld) {
    expect::not_implemented("Fillet closes and the existing outline remains");
}

#[given("the user opens Fillet and enters a 2 mm radius")]
fn given_open_fillet_2mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Fillet has radius 2.000 millimeters")]
fn given_fillet_has_2000(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user open the radius dropdown and choose Parameters")]
fn when_open_dropdown_choose_parameters(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the Parameters window opens with its model parameter table and controls visible")]
fn then_parameters_window_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Parameters window opens with its model parameter table and controls visible",
    );
}

#[when("the user click Done without editing values")]
fn when_click_done_no_edits(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Fillet returns with radius 2.000 millimeters")]
fn then_fillet_returns_2000(_world: &mut BddWorld) {
    expect::not_implemented("Fillet returns with radius 2.000 millimeters");
}

#[then("Fillet closes")]
fn then_fillet_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Fillet"], false);
}

#[given("an editable sketch contains the observed arc and adjoining horizontal line")]
fn given_arc_and_line(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user invoke Fillet and enter radius 1")]
fn when_invoke_fillet_enter_1(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[when("the user select the arc near its right end followed by the adjoining line")]
fn when_select_arc_then_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("a rounded transition is committed immediately and both sources are trimmed")]
fn then_arc_line_transition_committed(_world: &mut BddWorld) {
    expect::not_implemented(
        "a rounded transition is committed immediately and both sources are trimmed",
    );
}

#[then("Ready returns and the transition remains")]
fn then_ready_transition_remains(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the transition remains");
}

#[then("the earlier sharp source junction returns")]
fn then_sharp_junction_returns(_world: &mut BddWorld) {
    expect::not_implemented("the earlier sharp source junction returns");
}

#[then("the rounded transition and trimmed sources return")]
fn then_rounded_transition_returns(_world: &mut BddWorld) {
    expect::not_implemented("the rounded transition and trimmed sources return");
}
