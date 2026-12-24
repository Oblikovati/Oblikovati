// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary View scale-linking and override steps for `auxiliary-view.feature`.

use super::{auxiliary, parent, place_auxiliary};
use crate::{
    steps::{
        drawing::{
            helpers::sheet_mm_to_screen,
            panel_fields::enter_text,
            view_ui::{
                PREVIEW, confirm_view_panel, open_view, provide_model, start_base_view_of,
                view_on_screen, wait_for_marks,
            },
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const LINK: &str = "Scale from Base";
/// The place of the new view: the large block has 100 mm on the paper at 1:100.
const DISTANCE_MM: f64 = 110.0;
/// The middle of the second base view, away from the form and from the first view.
const LARGE_MM: [f64; 2] = [150.0, 220.0];

/// The width of the auxiliary view on the paper, for a parent that has the scale `factor`.
fn assert_size(world: &BddWorld, factor: f64) {
    let view = auxiliary(world);
    // tol:metric — a scale is a ratio of two small numbers.
    let same = (view.scale - factor).abs() < 1e-9;
    assert!(same, "scale {}: expected {factor}", view.scale);
    let [_, _, _, child] = view_on_screen(world, &view.name);
    let [_, _, _, own] = view_on_screen(world, &parent(world).name);
    let ratio = f64::from(child) / f64::from(own);
    let expected = factor / parent(world).scale;
    assert!(
        (ratio - expected).abs() < 0.05 * expected,
        "height {child} beside {own}: expected the ratio {expected}"
    );
}

fn assert_parent_scale(world: &BddWorld, factor: f64) {
    let scale = parent(world).scale;
    // tol:metric — a scale is a ratio of two small numbers.
    assert!(
        (scale - factor).abs() < 1e-9,
        "scale {scale}: expected {factor}"
    );
}

#[given(
    expr = "the user starts Base View, selects `{word}`, sets scale to 1:100 and places a second Front base view"
)]
fn place_second_large_base_view(world: &mut BddWorld, relative: String) {
    let model = provide_model(world, &relative);
    start_base_view_of(world, &model);
    enter_text(world, "Scale", "1:100");
    wait_for_marks(world, PREVIEW, 1);
    let place = sheet_mm_to_screen(world, LARGE_MM);
    world.click_at(place).expect("click the place of the view");
    confirm_view_panel(world);
    assert_eq!(parent(world).name, "VIEW:2");
}

#[given("the user uses that large-model view as the parent")]
fn verify_large_model_parent(world: &mut BddWorld) {
    assert_eq!(parent(world).name, "VIEW:2");
    assert_parent_scale(world, 0.01);
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places a parent-linked auxiliary view"
)]
fn place_parent_linked_aux(world: &mut BddWorld) {
    place_auxiliary(world, DISTANCE_MM);
}

#[given("a placed auxiliary view inherits its parent scale of 1 to 100")]
fn verify_aux_inherits_1_100(world: &mut BddWorld) {
    assert_size(world, 0.01);
}

#[then("the scale field shows 1 to 100 and is disabled")]
#[then("the scale field changes to 1 to 100 and is disabled")]
fn verify_scale_1_100_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &[LINK], true);
    expect::field_value(world, "Scale", "1:100");
    expect::widget_enabled(world, &["Scale"], false);
}

#[when("I clear the parent scale link")]
fn clear_parent_scale_link(world: &mut BddWorld) {
    expect::widget_checked(world, &[LINK], true);
    click_control(world, LINK);
    expect::widget_checked(world, &[LINK], false);
}

#[then("the scale field becomes editable")]
fn verify_scale_editable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Scale"], true);
}

#[when("I set the scale to 1 to 50 and confirm")]
fn set_scale_1_50_and_confirm(world: &mut BddWorld) {
    enter_text(world, "Scale", "1:50");
    confirm_view_panel(world);
}

#[then("the auxiliary view is twice its previous linear size")]
fn verify_aux_twice_size(world: &mut BddWorld) {
    assert_size(world, 0.02);
}

#[then("the parent view retains its 1 to 100 scale")]
fn verify_parent_retains_1_100(world: &mut BddWorld) {
    assert_parent_scale(world, 0.01);
}

#[given(
    "the user edits the auxiliary view, clears its scale link, sets scale to 1:50 and confirms"
)]
fn given_override_aux_scale_1_50(world: &mut BddWorld) {
    let view = auxiliary(world);
    open_view(world, &view);
    clear_parent_scale_link(world);
    set_scale_1_50_and_confirm(world);
}

#[given("a placed auxiliary view has an independent scale of 1 to 50")]
fn verify_aux_independent_1_50(world: &mut BddWorld) {
    assert_size(world, 0.02);
}

#[given("its parent view scale is 1 to 100")]
fn verify_parent_is_1_100(world: &mut BddWorld) {
    verify_parent_retains_1_100(world);
}

#[when("I enable the parent scale link")]
fn enable_parent_scale_link(world: &mut BddWorld) {
    click_control(world, LINK);
    expect::widget_checked(world, &[LINK], true);
}

#[when("I confirm the editor")]
fn confirm_drawing_view_editor(world: &mut BddWorld) {
    confirm_view_panel(world);
}

#[then("the auxiliary view shrinks to its parent-linked size")]
#[then("the auxiliary view is half its previous linear size")]
fn verify_aux_half_size(world: &mut BddWorld) {
    let scale = parent(world).scale;
    assert_size(world, scale);
}

#[when("I change the parent view scale to 1 to 200 and confirm")]
fn change_parent_scale_to_1_200(world: &mut BddWorld) {
    let view = parent(world);
    open_view(world, &view);
    enter_text(world, "Scale", "1:200");
    confirm_view_panel(world);
}

#[then("it remains linked to the parent scale")]
fn verify_aux_remains_linked(world: &mut BddWorld) {
    assert_parent_scale(world, 0.005);
    let view = auxiliary(world);
    open_view(world, &view);
    expect::widget_checked(world, &[LINK], true);
    expect::field_value(world, "Scale", "1:200");
}
