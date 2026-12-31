// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (extra_steps part b) (#4306).

use super::{ops, rotate_state, scale_tool};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::{
    assertions,
    blocks_proj_group::new_sketch_tool,
    curve_format,
    dimensions_group::{annotation, line_tool},
    model_checks, pick, trace,
};
use crate::steps::sketch3d::shared_live::status_text;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the retained result shows driven length 86.049")]
fn retained_result_shows_length(world: &mut BddWorld) {
    annotation::shown(world, &["(86.049)"]);
    rotate_state::a_line_grew(world);
    rotate_state::note(world);
}

#[then("the changed line remains")]
fn retained_changed_line_if_no_eq(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    annotation::shown(world, &["(86.049)"]);
}

#[given("two horizontal lines are visible above the ellipse")]
fn two_horizontal_lines_above_ellipse(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
    expect::sketch_has(world, "ellipse", 1);
}

#[given("Scale is open with no geometry selected")]
#[given("Scale is open")]
fn scale_is_open(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    expect::selected(world, 0);
}

#[when("the user choose Measure from the factor menu")]
fn choose_measure_from_factor_menu(world: &mut BddWorld) {
    scale_tool::open_menu(world);
    curve_format::choose_row(world, "Measure");
}

#[then("the status bar requests an item to measure without opening a separate window")]
fn status_requests_measure_no_window(world: &mut BddWorld) {
    expect::status(world, &["measure"]);
    expect::no_dialog_except(world, &[scale_tool::SCALE]);
}

#[when("the user click the upper horizontal line")]
fn click_upper_horizontal_line(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    // Measure takes the middle of a line as a point, which has no length.
    let lines = [0, 1].map(|line| line_tool::curve(world, line));
    let upper = lines
        .into_iter()
        .min_by_key(|at| pick::locate(world, *at)[1]);
    pick::click(world, upper.expect("two lines"));
}

#[then("the factor field contains a red clipped value ending in mm")]
fn factor_red_ending_in_mm(world: &mut BddWorld) {
    let factor = || world.find_widget(scale_tool::FACTOR).expect("Factor").value;
    model_checks::settles(
        || factor().ends_with("mm"),
        || {
            let status = status_text(world);
            format!(
                "Factor: expected a length in mm, got {:?} with the status {status:?}",
                factor()
            )
        },
    );
    expect::red_text(world, scale_tool::FACTOR);
}

#[when("the user hover the factor field")]
fn hover_factor_field(world: &mut BddWorld) {
    let pointed = world.hover_widget(scale_tool::FACTOR);
    pointed.expect("point at the factor");
}

#[then("the warning says Expected [ul] but found [mm]")]
fn warning_expected_ul_found_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["Expected [ul] but found [mm]"]);
}

#[then("Scale closes and the status returns to Ready without applying the factor")]
fn scale_closes_ready_no_apply(world: &mut BddWorld) {
    scale_tool::is_closed(world);
    trace::is_unchanged(world);
}

#[given("a writable copy of `fixtures/cad/scale/two-sketches.opd` is open")]
fn open_two_sketches(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/scale/two-sketches.opd");
}

#[given("Sketch1 is hidden and Sketch2 is being edited")]
fn sketch1_hidden_sketch2_edited(world: &mut BddWorld) {
    new_sketch_tool::finish(world);
    tree::choose_in_menu(world, "Sketch1", "Visibility");
    tree::choose_in_menu(world, "Sketch2", "Edit Sketch");
    model_checks::sketch_is_shown(world, "Sketch1", false);
    model_checks::edited_sketch_is(world, "Sketch2");
}

#[when("the user choose Select Feature Dimension and click inactive hidden Sketch1 in the browser")]
fn select_feature_dim_click_hidden_sketch1(world: &mut BddWorld) {
    scale_tool::choose_feature_dimension(world);
    let row = world.click_widget_with_role("Sketch1", "tree item");
    row.expect("click Sketch1 in the browser");
}

#[then("the factor stays blank and no new dimension set is displayed")]
fn factor_stays_blank_no_dims(world: &mut BddWorld) {
    expect::field_value(world, scale_tool::FACTOR, "");
    expect::status(world, &["feature"]);
    let sid = ops::active_sketch_index(world);
    let dims = assertions::sketch_dimensions(world, sid).len();
    assert_eq!(dims, 0, "expected no new dimension set, got {dims}");
}

#[then("Scale closes while the feature-first instruction persists")]
fn scale_closes_feature_instruction_persists(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], false);
    expect::status(world, &["feature"]);
}
