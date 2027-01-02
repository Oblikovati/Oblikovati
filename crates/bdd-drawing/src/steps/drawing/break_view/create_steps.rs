// SPDX-License-Identifier: GPL-2.0-only
//! The user makes a break with the mouse.

use super::{
    ENDS, GUIDE, PANEL, PROPAGATE, SELECT_END, SELECT_START, SELECT_VIEW, assert_jagged, click_end,
    click_view, expect_propagation, length_mm, open_form, place_along, target,
};
use crate::{
    steps::{
        drawing::{
            projected_view,
            view_ui::{
                assert_nested, panel_offers, place_base_view, provide_model, start_base_view_of,
                start_view_command, view_of_kind, wait_for_marks,
            },
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The part of its length that a view has at most after a break of the middle third.
const SHORTENED: f64 = 0.8;

#[given(expr = "the user places a Front base view of `{word}` at scale {word}")]
fn place_front_base_at_scale(world: &mut BddWorld, relative: String, scale: String) {
    let model = provide_model(world, &relative);
    start_base_view_of(world, &model);
    place_base_view(world, &scale, false);
}

#[given("the user creates an aligned projected view above the base view")]
fn create_projected_above(world: &mut BddWorld) {
    projected_view::place_above(world);
}

#[when("I start Break from Place Views")]
fn start_break(world: &mut BddWorld) {
    start_view_command(world, "Break");
}

#[then("the software prompts me to select a view or view sketch")]
fn prompts_for_view(world: &mut BddWorld) {
    expect::status(world, &[SELECT_VIEW]);
    expect::panel_open(world, &[PANEL], false);
}

/// Crop has this step too, and then no panel opens.
#[when("I select the projected view")]
fn select_projected(world: &mut BddWorld) {
    let view = view_of_kind(world, "projected").name;
    click_view(world, &view);
}

#[given("the user starts Break and selects the projected view")]
fn start_on_projected(world: &mut BddWorld) {
    let view = view_of_kind(world, "projected").name;
    open_form(world, &view);
}

#[then("the Break form opens and prompts for the start point of material to be removed")]
#[given("the Break form is open for a selected drawing view")]
#[given("the Break form is open for a drawing view")]
#[given("the Break form is open for the projected child")]
#[given("the Break form is open for that view")]
fn form_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::status(world, &[SELECT_START]);
}

#[then("the form offers style, orientation, display, gap, symbols and propagation controls")]
fn form_controls(world: &mut BddWorld) {
    panel_offers(
        world,
        &["Rectangular", "Structural", "Horizontal", "Vertical"],
    );
    panel_offers(world, &["Display", "Gap (mm)", "Symbols", PROPAGATE]);
}

#[then("OK is disabled while the boundary points are incomplete")]
fn ok_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[when("I leave Propagate to parent view unchecked")]
fn propagation_is_off(world: &mut BddWorld) {
    expect_propagation(world, false);
}

#[when("I select the first boundary point on the view")]
fn select_first_end(world: &mut BddWorld) {
    click_end(world, 0, ENDS[0]);
}

/// The first line stays at the first end, and the second line follows the pointer.
#[then("a boundary guide appears and the software prompts for the end point")]
fn guide_and_prompt(world: &mut BddWorld) {
    expect::status(world, &[SELECT_END]);
    let at = place_along(world, 0, 0.5);
    world.hover_at(at).expect("move the pointer over the view");
    let guide = wait_for_marks(world, GUIDE, 2);
    assert!(guide.iter().all(|[_, _, w, h]| h > w), "{guide:?}: upright");
}

#[when("I select a second boundary point farther along the view")]
fn select_second_end(world: &mut BddWorld) {
    click_end(world, 0, ENDS[1]);
}

/// The parent has the full length of the model.
#[then("the form closes and the view is shortened between break lines")]
fn view_is_shortened(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    wait_for_marks(world, GUIDE, 0);
    let base = view_of_kind(world, "base").name;
    let [own, full] = [target(world), base].map(|view| length_mm(world, &view, 0));
    assert!(
        own < SHORTENED * full,
        "{own} mm of {full} mm: a shorter view"
    );
}

#[then("a Break entry appears beneath that view in the drawing browser")]
#[then("a Break entry appears beneath the auxiliary view in the drawing browser")]
fn entry_below_view(world: &mut BddWorld) {
    let view = target(world);
    assert_nested(world, "Break1", &view);
}

#[then("its parent view remains unbroken")]
fn parent_is_unbroken(world: &mut BddWorld) {
    let base = view_of_kind(world, "base").name;
    assert_full_length(world, &base);
}

/// The fixture is a block of 6000 mm, thus the scale gives the length of a view without a break.
pub(super) fn assert_full_length(world: &BddWorld, view: &str) {
    let full = 6000.0 * view_of_kind(world, "base").scale;
    let own = length_mm(world, view, 0);
    // tol:metric — a tenth of a millimetre of the sheet is less than the width of a line.
    assert!(
        (own - full).abs() < 0.1,
        "view {view:?}: {own} mm of {full} mm"
    );
}

#[when("I select the first illustrated style")]
fn choose_first_style(world: &mut BddWorld) {
    click_control(world, "Rectangular");
    expect::radio_chosen(world, "Rectangular");
}

/// The line at the pointer shows how the break will look.
#[then("the preview shows repeated jagged break boundaries")]
fn preview_is_jagged(world: &mut BddWorld) {
    let at = place_along(world, 0, ENDS[0]);
    world.hover_at(at).expect("move the pointer over the view");
    wait_for_marks(world, GUIDE, 1);
    assert_jagged(world, GUIDE, true);
}

#[then("the Symbols control is disabled")]
fn symbols_are_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Symbols", false);
}

#[given(
    "the user selects the second break style, leaves propagation unchecked, and chooses boundaries approximately one-third and two-thirds along the view"
)]
fn create_second_style(world: &mut BddWorld) {
    click_control(world, "Structural");
    expect::radio_chosen(world, "Structural");
    propagation_is_off(world);
    select_first_end(world);
    expect::status(world, &[SELECT_END]);
    select_second_end(world);
    view_is_shortened(world);
}
