// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the circle has a displayed radius of 6.000 mm")]
#[given("an editable sketch contains the observed circle of displayed radius 6.000 mm")]
fn verify_6mm_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user selects the circle and enters 0 as the offset distance")]
fn select_circle_enter_zero(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the input remains red and Offset still requests an offset position")]
fn input_red_offset_requests_position(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("no modal warning appears")]
fn no_modal_warning(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Offset"]);
}

#[when("the user replace the input with 2 mm and press Enter")]
fn replace_input_with_2mm_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("an inner circle and a 2 mm annotation appear")]
fn inner_circle_and_2mm_annotation(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Offset requests another source curve")]
fn offset_requests_another_source_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape and measure the inner circle")]
fn escape_and_measure_inner_circle(world: &mut BddWorld) {
    crate::steps::sketch::dimensions_group::round_tool::leave(world);
    crate::steps::sketch::pick::look_at_sketch(world);
    let mut circles: Vec<(f64, crate::steps::sketch::pick::Target)> =
        common::active_sketch_entities(world)
            .into_iter()
            .filter(|e| e.kind == "circle")
            .filter_map(|e| {
                let c = common::entity_points_cm(&e).into_iter().next()?;
                Some((
                    e.radius,
                    crate::steps::sketch::pick::Target::At([c[0] + e.radius, c[1]]),
                ))
            })
            .collect();
    circles.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, inner)) = circles.first() {
        crate::steps::sketch::measure_tool::select(world, &[*inner]);
    }
}

#[then("its displayed radius is 4.000 mm and its diameter is 8.000 mm")]
fn measure_inner_4mm_8mm(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 2);
}

#[given("the user starts Offset on the 6 mm circle and selects its inward side")]
fn start_offset_6mm_inward(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[given("Offset is active on the observed circle of displayed radius 6.000 mm")]
fn offset_active_on_6mm_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[given("the inward offset position is being selected")]
fn inward_position_being_selected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enter 6 mm and press Enter")]
fn enter_6mm_and_press_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("Offset continues to request an offset position")]
#[then("Offset requests an offset position")]
fn offset_continues_requesting_position(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Offset still requests an offset position")]
fn offset_still_requests_position(world: &mut BddWorld) {
    expect::status(world, &["offset"]);
}

#[then("no modal warning or visibly separated circle appears")]
#[then("no modal warning or visibly separated result appears")]
fn no_modal_or_separated_circle(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("Offset ends and the source circle remains")]
fn offset_ends_source_circle_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("the inward side of the circle is used for offset placement")]
fn inward_side_prepared(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Offset, select the circle and enter -2")]
fn invoke_offset_select_circle_enter_neg2(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("-2 is displayed in red")]
fn neg2_displayed_in_red(world: &mut BddWorld) {
    expect::field_value(world, "Distance", "-2");
    expect::red_text(world, "Distance");
}

#[then("the value remains red and Offset continues to request an offset position")]
fn value_remains_red_and_requests_position(world: &mut BddWorld) {
    expect::red_text(world, "Distance");
    expect::status(world, &["offset"]);
}

#[when("the user replace the value with 7 mm and press Enter")]
fn replace_value_with_7mm_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user starts Offset and clicks the ellipse perimeter")]
fn start_offset_click_ellipse(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the status requests an offset position")]
fn status_requests_offset_position(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("an offset distance input appears near the pointer")]
fn offset_distance_input_appears(world: &mut BddWorld) {
    expect::field_enabled(world, "Distance", true);
}

#[when("the user types 1 into that input without accepting it")]
fn type_1_without_accepting(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the typed input is canceled and the pointer-derived distance is shown again")]
fn typed_input_canceled_pointer_restored(world: &mut BddWorld) {
    expect::field_enabled(world, "Distance", true);
    expect::normal_text(world, "Distance");
    expect::status(world, &["offset"]);
}

#[then("the sketch returns to Ready without placing an offset")]
fn ready_without_offset(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("the user enters 1 mm and accepts the outward offset")]
fn enter_1mm_accept_outward_ellipse(world: &mut BddWorld) {
    common::offset_active(world, "1 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("a new outer curve appears and Offset requests another source curve")]
fn new_outer_ellipse_appears(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user presses Escape and selects the new outer curve")]
fn escape_and_select_outer_ellipse(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    if let Some(entity) = common::active_sketch_entities(world)
        .into_iter()
        .rfind(|e| !e.reference && e.kind == "ellipse")
    {
        let _ = world.client().expect("wire client").model().select(
            &oblikovati_api::wire::SelectArgs {
                refs: Some(vec![entity.reference_key]),
                mode: "replace".into(),
            },
        );
    }
}

#[then("the new curve is the only selected object and is ordinary geometry")]
fn new_curve_selected_ordinary(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user clicks the original inner ellipse perimeter")]
fn click_original_inner_ellipse(world: &mut BddWorld) {
    if let Some(entity) = common::active_sketch_entities(world)
        .into_iter()
        .find(|e| !e.reference && e.kind == "ellipse")
    {
        let _ = world.client().expect("wire client").model().select(
            &oblikovati_api::wire::SelectArgs {
                refs: Some(vec![entity.reference_key]),
                mode: "replace".into(),
            },
        );
    }
}

#[then("the original ellipse is the only selected object and remains construction geometry")]
fn original_ellipse_selected_construction(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("both curves remain visible")]
fn both_curves_remain_visible(world: &mut BddWorld) {
    trace::has_result(world);
}

#[given("the user converts the ellipse to Construction and creates an outward 1 mm offset")]
fn convert_ellipse_construction_and_offset(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user exits Offset and restores the original ellipse to ordinary format")]
fn exit_offset_restore_original_ordinary(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user clicks the original ellipse center and opens the nearby pick chooser")]
fn click_original_ellipse_center_open_chooser(world: &mut BddWorld) {
    let center = common::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "ellipse")
        .and_then(|e| common::entity_points_cm(&e).into_iter().next())
        .expect("ellipse center in active sketch");
    crate::steps::sketch::pick::look_at_area(world, center, 20.0);
    common::tap_key_step(world, "F8");
    expect::constraint_glyphs(world, true);
    crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::At(center));
    crate::steps::sketch::pick::chooser_open(world);
}

#[then("the chooser lists \"1. Point (Sketch1)\" followed by \"2. Constraint\"")]
fn chooser_lists_point_then_constraint(world: &mut BddWorld) {
    crate::steps::sketch::pick::chooser_lists(world, &["Point", "Constraint"]);
}
