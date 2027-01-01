// SPDX-License-Identifier: GPL-2.0-only
//! The user cancels, propagates, turns, and changes a break.

use super::{
    ENDS, GUIDE, PANEL, PROPAGATE, SELECT_END, assert_jagged, click_end,
    create_steps::assert_full_length, expect_propagation, length_mm, open_form, target,
};
use crate::{
    steps::{
        drawing::{
            auxiliary_view,
            frame_probe::has_selected_ink,
            helpers::{click_dialog_button_live, click_menu_item_live, wait_for_widget},
            view_ui::{browser_row, marks, view_of_kind, wait_for_marks},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SELECTED: &str = "Selected Item";
/// The two ends of a break of the low auxiliary view.
const UPRIGHT_ENDS: [f64; 2] = [0.2, 0.8];

#[given("the user starts another Break on the unbroken parent and selects its first boundary")]
fn start_on_parent(world: &mut BddWorld) {
    let base = view_of_kind(world, "base").name;
    open_form(world, &base);
    click_end(world, 0, ENDS[0]);
}

#[given("the drawing contains an existing broken view")]
#[then("the existing broken view remains unchanged")]
fn broken_view_exists(world: &mut BddWorld) {
    let broken = view_of_kind(world, "projected").name;
    let full = 6000.0 * view_of_kind(world, "base").scale;
    let own = length_mm(world, &broken, 0);
    assert!(own < full, "{own} mm of {full} mm: a broken view");
    let _ = browser_row(world, "Break1");
}

#[given("I have started a break on another view and selected its first boundary")]
fn first_end_is_selected(world: &mut BddWorld) {
    assert_eq!(target(world), view_of_kind(world, "base").name);
    expect::panel_open(world, &[PANEL], true);
    expect::status(world, &[SELECT_END]);
}

#[when("I choose Cancel in the Break form")]
fn cancel_form(world: &mut BddWorld) {
    click_dialog_button_live(world, "Cancel");
}

#[then("the form and temporary boundary guide disappear")]
#[then("the temporary guide disappears")]
fn form_and_guide_disappear(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    wait_for_marks(world, GUIDE, 0);
}

#[then("the second view remains unbroken")]
fn second_view_is_unbroken(world: &mut BddWorld) {
    let view = target(world);
    assert_full_length(world, &view);
}

#[given("a parent view and a projected child view show a common elongated model")]
fn both_show_the_model(world: &mut BddWorld) {
    for kind in ["base", "projected"] {
        let view = view_of_kind(world, kind).name;
        assert_full_length(world, &view);
    }
}

#[when("I enable Propagate to parent view")]
fn enable_propagation(world: &mut BddWorld) {
    click_control(world, PROPAGATE);
    expect::widget_checked(world, &[PROPAGATE], true);
}

#[when("I select the start and end boundary points across the child view")]
fn select_both_ends(world: &mut BddWorld) {
    click_end(world, 0, ENDS[0]);
    expect::status(world, &[SELECT_END]);
    click_end(world, 0, ENDS[1]);
    expect::panel_open(world, &[PANEL], false);
}

#[then("the selected view displays a break and is shortened")]
fn selected_view_is_shorter(world: &mut BddWorld) {
    broken_view_exists(world);
}

#[then("a corresponding break appears in the parent view")]
fn parent_has_the_break(world: &mut BddWorld) {
    let base = view_of_kind(world, "base").name;
    let [parent, child] = [base, target(world)].map(|view| length_mm(world, &view, 0));
    // tol:metric — both views show the same model at the same scale.
    assert!((parent - child).abs() < 0.1, "{parent} mm and {child} mm");
}

#[when("I select the second orientation button")]
fn choose_second_orientation(world: &mut BddWorld) {
    click_control(world, "Vertical");
    expect::radio_chosen(world, "Vertical");
}

#[when("I choose the first break boundary point")]
fn choose_first_end(world: &mut BddWorld) {
    click_end(world, 1, UPRIGHT_ENDS[0]);
}

#[then("a horizontal boundary guide appears across the view")]
fn guide_is_level(world: &mut BddWorld) {
    let at = super::place_along(world, 1, 0.5);
    world.hover_at(at).expect("move the pointer over the view");
    let guide = wait_for_marks(world, GUIDE, 2);
    assert!(guide.iter().all(|[_, _, w, h]| w > h), "{guide:?}: level");
}

#[then("the software prompts for the end point")]
fn prompts_for_end(world: &mut BddWorld) {
    expect::status(world, &[SELECT_END]);
}

#[given("a projected view has a break with the second illustrated style")]
fn projected_has_second_style(world: &mut BddWorld) {
    broken_view_exists(world);
}

#[when("I right-click its Break entry in the drawing browser")]
fn right_click_entry(world: &mut BddWorld) {
    let row = browser_row(world, "Break1").center().expect("a row");
    world.right_click_at(row).expect("right-click the row");
}

#[then("its break boundaries highlight in the drawing")]
fn boundaries_are_highlighted(world: &mut BddWorld) {
    wait_for_marks(world, SELECTED, 2);
    for place in marks(world, SELECTED) {
        assert!(
            has_selected_ink(world, place),
            "{place:?}: expected green ink"
        );
    }
}

#[then("the context menu offers Edit Break")]
fn menu_offers_edit(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Break");
}

#[when("I choose Edit Break")]
fn choose_edit(world: &mut BddWorld) {
    click_menu_item_live(world, "Edit Break");
}

#[then("the Break editor opens with OK enabled")]
fn editor_is_ready(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::radio_chosen(world, "Structural");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("I select the first illustrated style and confirm")]
fn change_to_first_style(world: &mut BddWorld) {
    click_control(world, "Rectangular");
    expect::radio_chosen(world, "Rectangular");
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &[PANEL], false);
}

#[then("the shortened view shows repeated jagged break boundaries")]
fn view_is_jagged(world: &mut BddWorld) {
    broken_view_exists(world);
    wait_for_marks(world, SELECTED, 2);
    assert_jagged(world, SELECTED, true);
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places an auxiliary view"
)]
fn place_auxiliary(world: &mut BddWorld) {
    auxiliary_view::place_beside(world);
}

#[given("the user starts Break and selects that auxiliary view")]
fn start_on_auxiliary(world: &mut BddWorld) {
    let view = view_of_kind(world, "auxiliary").name;
    open_form(world, &view);
}

#[given("a drawing contains a placed auxiliary view")]
fn auxiliary_exists(world: &mut BddWorld) {
    assert_eq!(target(world), view_of_kind(world, "auxiliary").name);
}

#[when("I choose the second orientation and leave propagation unchecked")]
fn second_orientation_alone(world: &mut BddWorld) {
    choose_second_orientation(world);
    expect_propagation(world, false);
}

#[when("I select two vertically separated boundary points")]
fn select_upright_ends(world: &mut BddWorld) {
    click_end(world, 1, UPRIGHT_ENDS[0]);
    expect::status(world, &[SELECT_END]);
    click_end(world, 1, UPRIGHT_ENDS[1]);
}

/// The view beside its parent has the height of the parent before the break.
#[then("the view is shortened vertically between horizontal break boundaries")]
fn view_is_lower(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    let base = view_of_kind(world, "base").name;
    let [own, full] = [target(world), base].map(|view| length_mm(world, &view, 1));
    assert!(own < 0.8 * full, "{own} mm of {full} mm: a lower view");
}
