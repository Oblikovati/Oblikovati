// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for circle offset numeric validation: zero, radius-equal, negative, above-radius (Scenarios 5-7).
use super::{ApplicationWorld, offset_helpers as h};
use cucumber::{given, then, when};

#[given("the circle has a displayed radius of 6.000 mm")]
#[given("an editable sketch contains the observed circle of displayed radius 6.000 mm")]
fn verify_6mm_circle(world: &mut ApplicationWorld) {
    let c = h::source_circle(world);
    assert!((c.radius - 0.6).abs() < 1e-4, "expected 6 mm radius circle");
}

#[when("the user selects the circle and enters 0 as the offset distance")]
fn select_circle_enter_zero(world: &mut ApplicationWorld) {
    let c = h::source_circle(world);
    let edge_px = h::circle_right_edge_px(world, c);
    world.sketch_click(edge_px);
    world.pump(Vec::new());
    let (center, r) = h::circle_info(world, c.id);
    let inward_px = world.sketch_pixel_of([center[0] + r * 0.5, center[1]]);
    world.hover(inward_px);
    world.pump(Vec::new());
    h::type_text(world, "0");
}

#[then("the input remains red and Offset still requests an offset position")]
fn input_red_offset_requests_position(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_hud
            .as_ref()
            .is_some_and(|hud| hud.fields.iter().any(|f| f.invalid)),
        "expected red invalid HUD input"
    );
    h::expect_offset_requests_position(world);
}

#[then("no modal warning appears")]
fn no_modal_warning(world: &mut ApplicationWorld) {
    world.expect_no_text("Warning");
    world.expect_no_text("Error");
}

#[when("the user replace the input with 2 mm and press Enter")]
fn replace_input_with_2mm_enter(world: &mut ApplicationWorld) {
    h::clear_typed_and_enter(world, "2 mm");
    h::press_enter(world);
}

#[then("an inner circle and a 2 mm annotation appear")]
fn inner_circle_and_2mm_annotation(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.circles().len(), 2, "expected source + inner circle");
    assert!(
        g.circles().iter().any(|c| (c.radius - 0.4).abs() < 1e-3),
        "expected 4 mm inner circle"
    );
    assert!(
        h::has_annotation_containing(world, "2"),
        "expected 2 mm annotation"
    );
}

#[then("Offset requests another source curve")]
fn offset_requests_another_source_curve(world: &mut ApplicationWorld) {
    h::expect_offset_requests_curve(world);
}

#[when("the user press Escape and measure the inner circle")]
fn escape_and_measure_inner_circle(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::open_measure(world);
    let g = h::current_sketch(world);
    let inner = *g
        .circles()
        .iter()
        .min_by(|a, b| a.radius.total_cmp(&b.radius))
        .expect("inner circle");
    let px = h::circle_right_edge_px(world, inner);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("its displayed radius is 4.000 mm and its diameter is 8.000 mm")]
fn measure_inner_4mm_8mm(world: &mut ApplicationWorld) {
    h::expect_measure_contains(world, "4.000 mm");
    h::expect_measure_contains(world, "8.000 mm");
}

#[given("the user starts Offset on the 6 mm circle and selects its inward side")]
fn start_offset_6mm_inward(world: &mut ApplicationWorld) {
    h::ensure_offset_options(world, true, true);
    let c = h::source_circle(world);
    let edge_px = h::circle_right_edge_px(world, c);
    world.sketch_click(edge_px);
    world.pump(Vec::new());
    let (center, r) = h::circle_info(world, c.id);
    let inward_px = world.sketch_pixel_of([center[0] + r * 0.5, center[1]]);
    world.hover(inward_px);
    world.pump(Vec::new());
}

#[given("Offset is active on the observed circle of displayed radius 6.000 mm")]
fn offset_active_on_6mm_circle(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_offset.is_some());
    verify_6mm_circle(world);
}

#[given("the inward offset position is being selected")]
fn inward_position_being_selected(world: &mut ApplicationWorld) {
    h::expect_offset_requests_position(world);
}

#[when("the user enter 6 mm and press Enter")]
fn enter_6mm_and_press_enter(world: &mut ApplicationWorld) {
    h::type_text(world, "6 mm");
    h::press_enter(world);
}

#[then("Offset continues to request an offset position")]
#[then("Offset still requests an offset position")]
#[then("Offset requests an offset position")]
fn offset_continues_requesting_position(world: &mut ApplicationWorld) {
    h::expect_offset_requests_position(world);
}

#[then("no modal warning or visibly separated circle appears")]
#[then("no modal warning or visibly separated result appears")]
fn no_modal_or_separated_circle(world: &mut ApplicationWorld) {
    no_modal_warning(world);
    assert_eq!(h::current_sketch(world).circles().len(), 1);
}

#[then("Offset ends and the source circle remains")]
fn offset_ends_source_circle_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_offset.is_none());
    world.expect_ready();
    assert_eq!(h::current_sketch(world).circles().len(), 1);
}

#[given("the inward side of the circle is used for offset placement")]
fn inward_side_prepared(_world: &mut ApplicationWorld) {}

#[when("the user invoke Offset, select the circle and enter -2")]
fn invoke_offset_select_circle_enter_neg2(world: &mut ApplicationWorld) {
    start_offset_6mm_inward(world);
    h::type_text(world, "-2");
}

#[then("-2 is displayed in red")]
fn neg2_displayed_in_red(world: &mut ApplicationWorld) {
    assert!(
        h::has_red_hud_text(world, "-2"),
        "expected '-2' displayed in red in HUD"
    );
}

#[then("the value remains red and Offset continues to request an offset position")]
fn value_remains_red_and_requests_position(world: &mut ApplicationWorld) {
    input_red_offset_requests_position(world);
}

#[when("the user replace the value with 7 mm and press Enter")]
fn replace_value_with_7mm_enter(world: &mut ApplicationWorld) {
    h::clear_typed_and_enter(world, "7 mm");
    h::press_enter(world);
}
