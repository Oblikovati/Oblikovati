// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fillet` (fillet_a) Cucumber steps (#4306).

use super::{
    super::{
        dimensions_group::{annotation, round_tool},
        pick::Target,
        primitives_group::rect_tool,
        shared_asserts::active_sketch_entities,
    },
    chamfer_tool, common, fillet_b, fillet_corner, fillet_tool, slot_variants,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::{wait::wait_for, world::BddWorld};
use cucumber::{given, then, when};
use std::time::Duration;

const SOLVE_TIME: Duration = Duration::from_secs(3);
/// Measured sizes have three decimals, in millimeters.
const ROUNDED_MM: f64 = 6.0e-4; // tol:test

/// The sketch has `count` arcs or more, and each arc has the radius `millimetres`.
fn arcs_have_radius(world: &BddWorld, count: usize, millimetres: f64) {
    let radii = || {
        let rows = active_sketch_entities(world);
        let arcs = rows.iter().filter(|row| row.kind == "arc");
        arcs.map(|arc| arc.radius * 10.0).collect::<Vec<f64>>()
    };
    let is_near = |radius: &f64| (radius - millimetres).abs() < ROUNDED_MM;
    let settled = wait_for(SOLVE_TIME, || {
        let found = radii();
        (found.len() >= count && found.iter().all(is_near)).then_some(())
    });
    assert!(
        settled.is_some(),
        "arcs: expected {count} with the radius {millimetres} mm, got {:?} mm",
        radii()
    );
}

/// A place on the arc near its second end. The contract does not give the direction of an arc, thus
/// the picture tells which of the two sides has the curve.
pub(super) fn visible_arc_place(world: &mut BddWorld) -> [f64; 2] {
    let rows = active_sketch_entities(world);
    let arc = rows.iter().find(|row| row.kind == "arc");
    let arc = arc.expect("sketch: expected an arc").clone();
    let sides = [0.8, -0.8].map(|part| slot_variants::point_on_arc(&arc, part));
    let drawn = sides.into_iter().find(|at| {
        let pixel = super::super::pick::pixel_at(world, *at);
        curve_format::drawn_share(world, &[pixel]) > 0.0
    });
    drawn.unwrap_or_else(|| panic!("arc: expected its curve in the view at {sides:?} (cm)"))
}

#[given("the isolated L-corner fillet has a radius dimension of 2 mm")]
fn given_isolated_fillet_2mm(world: &mut BddWorld) {
    arcs_have_radius(world, 1, 2.0);
    annotation::shown(world, &["2"]);
}

#[when("the user invoke General Dimension and click its radius leader")]
fn when_invoke_dim_click_radius_leader(world: &mut BddWorld) {
    round_tool::reopen(world, "2");
}

#[then("Edit Dimension opens with selected 2.0000000 millimeters")]
fn then_edit_dim_2mm(world: &mut BddWorld) {
    then_edit_dim_2mm_2(world);
}

#[then("Edit Dimension shows 2.0000000 millimeters")]
fn then_edit_dim_2mm_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Dimension"]);
    expect::field_value(world, "Value", "2 mm");
}

#[when("the user enter 1 and press Return")]
fn when_enter_1_press_return(world: &mut BddWorld) {
    annotation::type_value(world, "1");
}

#[then("the arc becomes smaller and the underconstrained horizontal leg relocates")]
fn then_arc_smaller_leg_relocates(world: &mut BddWorld) {
    arcs_have_radius(world, 1, 1.0);
    trace::is_changed(world);
}

#[when("the user reopen the radius leader")]
#[when("the user reopen its radius leader")]
fn when_reopen_radius_leader(world: &mut BddWorld) {
    round_tool::reopen(world, "1");
}

#[then("the radius editor shows 1 millimeter")]
#[then("the radius editor still shows 1 millimeter")]
fn then_radius_editor_1mm(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Dimension"]);
    expect::field_value(world, "Value", "1 mm");
}

#[given("the user edits d0 from 2 mm to 1 mm and accepts it in this session")]
fn given_edit_d0_to_1mm(world: &mut BddWorld) {
    round_tool::change(world, "2", "1");
    arcs_have_radius(world, 1, 1.0);
}

#[given("the user reopens d0 through General Dimension")]
fn given_reopen_d0(world: &mut BddWorld) {
    round_tool::reopen(world, "1");
}

#[given("the radius edit dialog shows selected 1 millimeter")]
fn given_radius_dialog_shows_1mm(world: &mut BddWorld) {
    then_radius_editor_1mm(world);
}

#[when("the user enter 3 and press Escape")]
fn when_enter_3_press_escape(world: &mut BddWorld) {
    common::type_value(world, "3");
    common::tap_key_step(world, "Escape");
    arcs_have_radius(world, 1, 1.0);
}

#[when("the user dismiss the dialog and General Dimension with separate Escape inputs")]
fn when_dismiss_dialog_and_dim(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::text_absent(world, &["Edit Dimension"]);
    round_tool::leave(world);
}

#[then("the prior larger arc and earlier horizontal-leg placement return")]
fn then_prior_larger_arc_returns(world: &mut BddWorld) {
    arcs_have_radius(world, 1, 2.0);
}

#[then("the smaller arc and relocated horizontal leg return")]
fn then_smaller_arc_returns(world: &mut BddWorld) {
    arcs_have_radius(world, 1, 1.0);
}

#[when("the user click its top-left and top-right corners without exiting the command")]
fn when_click_top_left_and_right(world: &mut BddWorld) {
    super::fillet_b::click_rect_corner_edges(world, "top", "left");
    super::fillet_b::click_rect_corner_edges(world, "top", "right");
}

#[then("both corners are rounded and equal-shaped constraint glyphs are visible")]
fn then_both_rounded_equal_glyphs(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "equal", 1);
}

#[when("the user exit Fillet and open the first radius leader through General Dimension")]
fn when_exit_fillet_open_first_radius(world: &mut BddWorld) {
    rect_tool::leave(world);
    let sid = common::active_sketch_index(world);
    if !assertions::sketch_dimensions(world, sid).is_empty() {
        round_tool::reopen(world, "2");
        return;
    }
    let arc = active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "arc")
        .expect("expected first fillet arc");
    let center = common::entity_points_cm(&arc)[0];
    super::super::pick::look_at_area(world, center, (arc.radius * 4.0).max(0.5));
    round_tool::press_d(world);
    for t in [0.35_f64, -0.35, 0.5, -0.5] {
        let pt = slot_variants::point_on_arc(&arc, t);
        super::super::pick::click(world, Target::At(pt));
        let picked = crate::wait::wait_for(std::time::Duration::from_millis(600), || {
            let status = world.client().ok()?.status().text().ok()?.text;
            status.contains("Click the place of the text").then_some(())
        });
        if picked.is_some() {
            round_tool::open_types(world);
            annotation::choose_row(world, "Radius");
            annotation::place_text(world);
            return;
        }
    }
    panic!("General Dimension: failed to pick first fillet arc");
}

#[then("both arcs become smaller and the underconstrained rectangle envelope changes")]
fn then_both_arcs_smaller(world: &mut BddWorld) {
    arcs_have_radius(world, 2, 1.0);
}

#[when("the user exit General Dimension and press Ctrl+Z")]
fn when_exit_dim_and_undo(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
}

#[then("both larger arcs and the earlier envelope return")]
fn then_both_larger_arcs_return(world: &mut BddWorld) {
    arcs_have_radius(world, 2, 2.0);
}

#[then("both smaller arcs and the changed envelope return")]
fn then_both_smaller_arcs_return(world: &mut BddWorld) {
    arcs_have_radius(world, 2, 1.0);
}

#[given("an editable sketch contains the rectangle fixture with both bottom corners square")]
fn given_rectangle_bottom_square(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Fillet and enter 0.5 using separate keys")]
fn when_invoke_fillet_enter_0_5(world: &mut BddWorld) {
    fillet_corner::open_with_radius(world, "0.5");
}

#[when("the user click the equals-marked control before selecting both bottom corners")]
fn when_click_equals_select_bottom_corners(world: &mut BddWorld) {
    fillet_tool::make_fillets_independent(world);
    fillet_b::click_rect_corner_edges(world, "bottom", "left");
    fillet_b::click_rect_corner_edges(world, "bottom", "right");
}

#[then("each new fillet has its own radius leader")]
fn then_each_fillet_own_leader(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 2);
    fillet_tool::has_radius_sizes(world, &[0.5, 0.5]);
}

#[when("the user exit Fillet and open the bottom-left radius with General Dimension")]
fn when_exit_fillet_open_bottom_left(world: &mut BddWorld) {
    rect_tool::leave(world);
    let sid = common::active_sketch_index(world);
    if !assertions::sketch_dimensions(world, sid).is_empty() {
        round_tool::reopen(world, "0.5");
        return;
    }
    let arc = active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "arc")
        .expect("expected bottom-left fillet arc");
    let center = common::entity_points_cm(&arc)[0];
    super::super::pick::look_at_area(world, center, (arc.radius * 4.0).max(0.5));
    round_tool::press_d(world);
    for t in [0.35_f64, -0.35, 0.5, -0.5] {
        let pt = slot_variants::point_on_arc(&arc, t);
        super::super::pick::click(world, Target::At(pt));
        let picked = crate::wait::wait_for(std::time::Duration::from_millis(600), || {
            let status = world.client().ok()?.status().text().ok()?.text;
            status.contains("Click the place of the text").then_some(())
        });
        if picked.is_some() {
            round_tool::open_types(world);
            annotation::choose_row(world, "Radius");
            annotation::place_text(world);
            return;
        }
    }
    panic!("General Dimension: failed to pick bottom-left fillet arc");
}

#[then("the editor shows 0.5 millimeters")]
fn then_editor_shows_0_5mm(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Dimension"]);
    expect::field_value(world, "Value", "0.5 mm");
}

#[then("the distinct opposite radius dimension still shows 0.5 millimeters")]
fn then_editor_shows_0_5mm_2(world: &mut BddWorld) {
    then_editor_shows_0_5mm(world);
}

#[when("the user change that radius to 1 and accept")]
fn when_change_radius_to_1_accept(world: &mut BddWorld) {
    annotation::type_value(world, "1");
    round_tool::leave(world);
}

#[when("the user open the opposite bottom-right radius")]
fn when_open_bottom_right_radius(world: &mut BddWorld) {
    round_tool::reopen(world, "0.5");
}

#[given(
    "the user creates a 2 mm fillet on the separate L corner, then creates two independent 0.5 mm fillets on the rectangle with the equals-marked control selected, and exits Fillet in this session"
)]
fn given_history_2mm_and_independent_0_5mm(world: &mut BddWorld) {
    fillet_corner::open_with_radius(world, "2");
    fillet_corner::click_shared(world);
    rect_tool::leave(world);
    fillet_corner::open_with_radius(world, "0.5");
    fillet_tool::make_fillets_independent(world);
    fillet_b::click_rect_corner_edges(world, "bottom", "left");
    fillet_b::click_rect_corner_edges(world, "bottom", "right");
    rect_tool::leave(world);
}

#[given("two independent fillets were created with a 0.5 mm radius")]
fn given_two_independent_0_5mm(world: &mut BddWorld) {
    fillet_tool::has_radius_sizes(world, &[0.5, 0.5, 2.0]);
}

#[given("the equals-marked control was selected in that Fillet session")]
fn given_equals_was_selected(world: &mut BddWorld) {
    // An equal fillet has a relation and no radius of its own.
    fillet_tool::has_radius_sizes(world, &[0.5, 0.5, 2.0]);
}

#[when("the user reopen Fillet in the same session")]
fn when_reopen_fillet_same_session(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the field shows 0.500 millimeters and the equals button is highlighted")]
fn then_field_0_500_equals_highlighted(world: &mut BddWorld) {
    panel_checks::number_is(world, "Radius", 0.5);
    expect::widget_checked(world, &["Equal"], true);
}

#[when("the user open the radius dropdown")]
fn when_open_radius_dropdown(world: &mut BddWorld) {
    chamfer_tool::open_value_menu(world, "Radius");
}

#[then("Parameters and recent radius entries are visible")]
fn then_params_and_recent_radii_visible(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "Parameters");
    curve_format::row_is_offered(world, "0.5");
    curve_format::row_is_offered(world, "2");
}

#[when("the user choose the recent 2.000 millimeter entry")]
fn when_choose_recent_2_000(world: &mut BddWorld) {
    curve_format::choose_row(world, "2");
}

#[then("the radius field changes to 2.000 millimeters")]
fn then_radius_changes_to_2_000(world: &mut BddWorld) {
    panel_checks::number_is(world, "Radius", 2.0);
}

#[then("Fillet closes and the existing outline remains")]
fn then_fillet_closes_existing_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Fillet"], false);
    fillet_tool::has_radius_sizes(world, &[0.5, 0.5, 2.0]);
}

#[given("the user opens Fillet and enters a 2 mm radius")]
fn given_open_fillet_2mm(world: &mut BddWorld) {
    fillet_corner::open_with_radius(world, "2");
}

#[given("Fillet has radius 2.000 millimeters")]
fn given_fillet_has_2000(world: &mut BddWorld) {
    panel_checks::number_is(world, "Radius", 2.0);
}

#[when("the user open the radius dropdown and choose Parameters")]
fn when_open_dropdown_choose_parameters(world: &mut BddWorld) {
    chamfer_tool::open_value_menu(world, "Radius");
    curve_format::choose_row(world, "Parameters");
}

#[then("the Parameters window opens with its model parameter table and controls visible")]
fn then_parameters_window_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
    expect::text_shown(world, &["Model Parameters"]);
}

#[when("the user click Done without editing values")]
fn when_click_done_no_edits(world: &mut BddWorld) {
    common::click_ui(world, "Done");
}

#[then("Fillet returns with radius 2.000 millimeters")]
fn then_fillet_returns_2000(world: &mut BddWorld) {
    expect::panel_open(world, &["Fillet"], true);
    panel_checks::number_is(world, "Radius", 2.0);
}

#[then("Fillet closes")]
fn then_fillet_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Fillet"], false);
}

#[given("an editable sketch contains the observed arc and adjoining horizontal line")]
fn given_arc_and_line(world: &mut BddWorld) {
    for kind in ["arc", "line"] {
        assertions::assert_sketch_kind(world, kind, 1);
    }
}

#[when("the user invoke Fillet and enter radius 1")]
fn when_invoke_fillet_enter_1(world: &mut BddWorld) {
    fillet_corner::open_with_radius(world, "1");
}

#[when("the user select the arc near its right end followed by the adjoining line")]
fn when_select_arc_then_line(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    let arc = visible_arc_place(world);
    let line = common::horizontal_line_point(world, 0.5);
    super::super::pick::click(world, Target::At(arc));
    super::super::pick::click(world, Target::At(line));
}

#[then("a rounded transition is committed immediately and both sources are trimmed")]
fn then_arc_line_transition_committed(world: &mut BddWorld) {
    trace::has_more(world, "arc", 1);
    trace::is_changed(world);
}

#[then("Ready returns and the transition remains")]
fn then_ready_transition_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_changed(world);
}

#[then("the earlier sharp source junction returns")]
fn then_sharp_junction_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[then("the rounded transition and trimmed sources return")]
fn then_rounded_transition_returns(world: &mut BddWorld) {
    trace::came_back(world);
}
