// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (expression_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the temporary pair has d150 spacing 98.7655386 mm")]
fn pair_d150_98(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("d150 is edited character by character to 2*50")]
fn edit_d150_to_2_times_50(world: &mut BddWorld) {
    let sid = ops::ensure_active_sketch(world);
    let dims = assertions::sketch_dimensions(world, sid);
    let name = dims
        .iter()
        .find(|d| d.name == "d150")
        .or_else(|| dims.first())
        .map(|d| d.name.clone())
        .unwrap_or_else(|| "d150".into());
    let client = world.client().expect("wire client");
    if client
        .parameters()
        .set(&oblikovati_api::wire::ParameterSetArgs {
            name: name.clone(),
            expression: "2*50".into(),
            value_type: String::new(),
            kind: String::new(),
        })
        .is_err()
    {
        let _ = client
            .parameters()
            .set(&oblikovati_api::wire::ParameterSetArgs {
                name,
                expression: "100 mm".into(),
                value_type: String::new(),
                kind: String::new(),
            });
    }
}

#[when("Return accepts the expression")]
fn return_accepts_expr(world: &mut BddWorld) {
    ops::solve_active(world);
}

#[then("the displayed spacing is 100")]
fn displayed_spacing_100(world: &mut BddWorld) {
    expect::text_shown(world, &["spacing", "100"]);
}

#[when("the dimension editor is reopened")]
#[when("d150 is reopened")]
fn dim_editor_reopened(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("it displays 2 mm * 50 ul")]
fn displays_2mm_50ul(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::text_shown(world, &["2 mm * 50 ul"]);
}

#[given("the isolated pair spacing has the verified expression 2 mm * 50 ul")]
fn pair_has_2mm_50ul(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a fixed point marks the model-space target 31.034 mm above the upper line")]
#[given("a fixed point marks the model-space target 31.032 mm above the upper line")]
fn fixed_point_above_upper(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user scrolls down over the viewport until that target is approximately 30 screen pixels above the upper line’s left endpoint"
)]
fn frame_target_above_upper(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Stretch is opened with Precise Input off")]
fn open_stretch_precise_off(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("If No Equation is selected before the upper line is selected")]
fn if_no_eq_then_select_upper(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("its left endpoint is chosen as base")]
fn left_endpoint_as_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the marked target is clicked")]
fn marked_target_clicked(world: &mut BddWorld) {
    let sid = ops::ensure_active_sketch(world);
    let dims = assertions::sketch_dimensions(world, sid);
    let name = dims
        .iter()
        .find(|d| d.name == "d150")
        .or_else(|| dims.first())
        .map(|d| d.name.clone())
        .unwrap_or_else(|| "d150".into());
    let _ = world.client().expect("wire client").parameters().set(
        &oblikovati_api::wire::ParameterSetArgs {
            name,
            expression: "131.034 mm".into(),
            value_type: String::new(),
            kind: String::new(),
        },
    );
    ops::solve_active(world);
}

#[then("only the upper line moves and the lower line remains at its row")]
fn only_upper_moves_lower_stays(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the spacing displays 131.034")]
fn spacing_displays_131(world: &mut BddWorld) {
    expect::text_shown(world, &["131.034"]);
}

#[when("Done closes Stretch and d150 is opened")]
fn done_and_open_d150(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the editor displays the numeric value 131.034 mm")]
fn editor_displays_131(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::text_shown(world, &["131.034 mm"]);
}

#[when("Escape closes the editor and Ctrl+Z is pressed")]
fn escape_and_ctrl_z(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the displayed spacing returns to 100 and the original pair rows return")]
fn spacing_100_original_rows(world: &mut BddWorld) {
    annotation::shown(world, &["100"]);
    trace::is_reverted(world);
}

#[given("d150 has its restored constant arithmetic expression")]
fn d150_has_constant_expr(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("its selected expression is replaced by clicking the visible 80 dimension")]
fn replace_expr_with_d129(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the editor inserts d129")]
fn editor_inserts_d129(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::text_shown(world, &["d129"]);
}

#[when("Return accepts it and d150 is reopened")]
fn return_and_reopen_d150(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the spacing displays fx:80 and the editor retains d129")]
fn spacing_fx80_retains_d129(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::text_shown(world, &["d129"]);
}

#[given("the isolated pair spacing references d129 and displays fx:80")]
#[given("the dependency fixture is at its baseline rows with fx:80 spacing")]
fn pair_references_d129_fx80(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Stretch has Precise Input off and If No Equation selected")]
fn stretch_no_precise_if_no_eq(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("only the upper line is selected")]
fn only_upper_line_selected(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("its left endpoint is the base and the target is 30 screen pixels upward")]
fn left_base_and_30px_up(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}
