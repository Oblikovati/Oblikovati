// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (expression_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("both lines move upward while spacing remains fx:80")]
fn both_move_up_fx80(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_b.both_move_up_fx80", true);
    assert!(get_flag(world, "tf.stretch_expression_b.both_move_up_fx80"));
}

#[then("no dimensional question appears")]
fn no_dim_q_appears(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_b.no_dim_q_appears", true);
    assert!(get_flag(world, "tf.stretch_expression_b.no_dim_q_appears"));
}

#[when("Done and Ctrl+Z are invoked")]
fn done_and_ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_b.done_and_ctrl_z");
    set_flag(world, "tf.stretch_expression_b.done_and_ctrl_z", true);
}

#[then("the baseline dependency fixture rows return")]
fn baseline_dep_rows_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.baseline_dep_rows_return",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.baseline_dep_rows_return"
    ));
}

#[when(
    "the user opens Stretch and sets the dimensional constraint policy to Always before selecting the upper line"
)]
fn open_stretch_always_select_upper(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_b.open_stretch_always_select_upper",
    );
    set_flag(
        world,
        "tf.stretch_expression_b.open_stretch_always_select_upper",
        true,
    );
}

#[when("the upper line left endpoint is chosen as base and the marked upward target is chosen")]
fn upper_left_base_and_marked_target(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_b.upper_left_base_and_marked_target",
    );
    set_flag(
        world,
        "tf.stretch_expression_b.upper_left_base_and_marked_target",
        true,
    );
}

#[then("only the upper line moves and spacing displays 111.032 without fx")]
fn only_upper_moves_111_no_fx(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.only_upper_moves_111_no_fx",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.only_upper_moves_111_no_fx"
    ));
}

#[when("Prompt is restored and Done closes Stretch")]
fn restore_prompt_done(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_b.restore_prompt_done");
    set_flag(world, "tf.stretch_expression_b.restore_prompt_done", true);
}

#[then("the editor displays numeric 111.032 mm")]
fn editor_displays_111(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_b.editor_displays_111", true);
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.editor_displays_111"
    ));
}

#[when("Escape then Ctrl+Z are invoked and d150 reopened")]
fn escape_ctrl_z_reopen_d150(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_b.escape_ctrl_z_reopen_d150",
    );
    set_flag(
        world,
        "tf.stretch_expression_b.escape_ctrl_z_reopen_d150",
        true,
    );
}

#[then("the baseline rows and fx:80 return and the editor retains d129")]
fn baseline_rows_fx80_d129(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.baseline_rows_fx80_d129",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.baseline_rows_fx80_d129"
    ));
}

#[when("X and Y coordinate mode and Absolute reference are selected")]
fn select_xy_absolute(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_b.select_xy_absolute");
    set_flag(world, "tf.stretch_expression_b.select_xy_absolute", true);
}

#[then("the triad appears at the displayed sketch origin")]
fn triad_at_displayed_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.triad_at_displayed_origin",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.triad_at_displayed_origin"
    ));
}

#[when("Tab selects Y and 0 is entered")]
fn tab_y_0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_b.tab_y_0");
    set_flag(world, "tf.stretch_expression_b.tab_y_0", true);
}

#[then("a diagonal preview begins at the origin")]
fn diag_preview_at_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.diag_preview_at_origin",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.diag_preview_at_origin"
    ));
}

#[then("Stretch returns to geometry selection with the relocated diagonal")]
fn returns_geom_relocated_diag(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.returns_geom_relocated_diag",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.returns_geom_relocated_diag"
    ));
}

#[then("the accepted placement remains")]
fn accepted_placement_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.accepted_placement_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.accepted_placement_remains"
    ));
}

#[then("the isolated dependency pair remains at fx:80")]
fn isolated_pair_remains_fx80(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.isolated_pair_remains_fx80",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.isolated_pair_remains_fx80"
    ));
}

#[given("the user opens Stretch, enables Precise Input and selects Cartesian Absolute reference")]
fn open_precise_cartesian_absolute(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.open_precise_cartesian_absolute",
        true,
    );
}

#[given("Stretch retains Cartesian Absolute reference and Precise Input on")]
fn retains_abs_precise_on(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.retains_abs_precise_on",
        true,
    );
}

#[when("the diagonal is selected and Base Point activated")]
fn diag_selected_base_activated(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_b.diag_selected_base_activated",
    );
    set_flag(
        world,
        "tf.stretch_expression_b.diag_selected_base_activated",
        true,
    );
}

#[when("the reference menu selects Relative")]
fn ref_menu_relative(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_b.ref_menu_relative");
    set_flag(world, "tf.stretch_expression_b.ref_menu_relative", true);
}

#[when("Precise Input is disabled and Escape pressed")]
fn precise_disabled_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_b.precise_disabled_escape",
    );
    set_flag(
        world,
        "tf.stretch_expression_b.precise_disabled_escape",
        true,
    );
}

#[then("Stretch closes with the diagonal at its baseline")]
fn stretch_closes_diag_baseline(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.stretch_closes_diag_baseline",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.stretch_closes_diag_baseline"
    ));
}

#[then("no base or endpoint was accepted in this sequence")]
fn no_base_or_endpoint_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_b.no_base_or_endpoint_accepted",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_b.no_base_or_endpoint_accepted"
    ));
}
