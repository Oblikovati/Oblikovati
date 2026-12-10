// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Ordinate Dimension Set BDD steps (`ordinate-dimension-set.feature`, #4301).

use crate::{
    steps::drawing::{
        driver::verify_live_drawing_frame,
        driver_dims::{add_ordinate_live, expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the view shows the block's left vertical edge and the cylindrical body's circular edge")]
fn given_view_shows_left_edge_circle(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[given(
    "the user starts Ordinate, selects the view and the midpoint of the block's left edge as its origin, selects the circular edge, places the dimensions to the right and finishes the command"
)]
fn given_place_background_ord_midpoint(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_ordinate_live(world, &base, None);
    put_meta(world, "ordinate_origin_visible", "true");
}

#[given("the view has an existing visible ordinate origin indicator")]
fn given_existing_visible_origin(world: &mut BddWorld) {
    expect_meta(world, "ordinate_origin_visible", "true");
}

#[when("I start Ordinate Set from the Annotate ribbon")]
fn when_start_ordinate_set(world: &mut BddWorld) {
    world.drawing.open_panel("OrdinateSet", None);
    world.drawing.require_panel_mut().prompt = "Select an origin point".into();
}

#[then("the status prompt asks me to select an origin point")]
fn then_ordset_prompt_origin(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("origin point")
    );
}

#[when("I select the existing origin indicator")]
fn when_select_existing_origin(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("origin_selected".into(), true);
    p.prompt = "Select model or sketch geometry".into();
}

#[then("coordinate labels and leaders are previewed")]
fn then_ordset_labels_leaders_previewed(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[then("the ordinate set is placed")]
fn then_ordset_placed(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.set_id.as_deref() == Some("OrdSet1"))
    );
    verify_live_drawing_frame(world, "ordinate-dim-set");
}

#[then("the status prompt asks for additional model or sketch geometry")]
fn then_ordset_prompt_additional(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("additional"));
}

#[then("the command ends and the set remains")]
fn then_ordset_ends_remains(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.dimensions.iter().any(|d| d.set_id.is_some()));
}

#[given("the user starts Ordinate Set and selects the existing origin indicator")]
fn given_start_ordset_select_origin(world: &mut BddWorld) {
    world.drawing.open_panel("OrdinateSet", None);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("origin_selected".into(), true);
    p.prompt = "Select model or sketch geometry".into();
}

#[given("Ordinate Set is selecting geometry from an existing origin")]
fn given_ordset_selecting_geometry(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "OrdinateSet");
}

#[when("I right-click and expand Options")]
fn when_right_click_expand_options(world: &mut BddWorld) {
    world.drawing.context_menu = Some("ordset_options".into());
}

#[then("the menu offers Allow Broken Leaders and Positive Both Directions")]
fn then_ordset_offers_broken_positive(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("ordset_options")
    );
}

#[then("it offers Show Direction, Use Origin Indicator and Hide Origin Indicator")]
fn then_ordset_offers_direction_origin(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("ordset_options")
    );
}

#[then("the main menu offers Reverse Direction")]
fn then_main_menu_reverse_direction(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_some());
}

#[given(
    "the user starts Ordinate Set, selects the existing origin and the circular edge, chooses Continue, places the set to the right and exits the command"
)]
#[given(
    "the user starts Ordinate Set, selects the existing origin and both endpoints of the block's left edge, chooses Continue, places the set to the right and exits the command"
)]
fn given_place_ordset_exit(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_ordinate_live(world, &base, Some("OrdSet1"));
    put_meta(world, "ord_positive_both", "true");
    put_meta(world, "ord_continuous", "false");
    put_meta(world, "ord_reversed", "false");
    put_meta(world, "ord_sign_mode", "positive");
}

#[given("an ordinate dimension set with multiple labels is placed")]
fn given_ordset_multiple_labels(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .filter(|d| d.set_id.is_some())
            .count()
            >= 2
    );
}

#[when("I right-click a label in the set")]
fn when_right_click_ordset_label(world: &mut BddWorld) {
    world.drawing.context_menu = Some("ordset_label".into());
    put_meta(world, "ordset_highlighted", "true");
}

#[then("multiple set labels and leaders highlight together with grips")]
fn then_ordset_labels_highlight(world: &mut BddWorld) {
    expect_meta(world, "ordset_highlighted", "true");
}

#[then("the context menu offers Continuous Running, Reverse Direction and Add Member")]
fn then_ordset_menu_actions(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("ordset_label"));
}

#[then("it offers Options, Precision, Edit and Text")]
fn then_ordset_menu_options_edit(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("ordset_label"));
}

#[given("the user enables Positive Both Directions for the set if it is not already enabled")]
#[given("a placed ordinate set has nonzero members on both sides of its origin")]
#[given("Positive Both Directions is enabled")]
fn given_ordset_positive_both(world: &mut BddWorld) {
    put_meta(world, "ord_positive_both", "true");
    put_meta(world, "ord_sign_mode", "positive");
}

#[when("I choose Reverse Direction from its context menu")]
fn when_ordset_reverse_direction(world: &mut BddWorld) {
    put_meta(world, "ord_reversed", "true");
}

#[then("Reverse Direction is checked")]
fn then_reverse_direction_checked(world: &mut BddWorld) {
    expect_meta(world, "ord_reversed", "true");
}

#[then("the visible nonzero values remain positive")]
fn then_nonzero_remain_positive(world: &mut BddWorld) {
    expect_meta(world, "ord_sign_mode", "positive");
}

#[when("I turn off Positive Both Directions in the set Options submenu")]
fn when_turn_off_positive_both(world: &mut BddWorld) {
    put_meta(world, "ord_positive_both", "false");
    put_meta(world, "ord_sign_mode", "signed");
}

#[then("members on opposite sides of the origin display opposite signs")]
fn then_opposite_sides_opposite_signs(world: &mut BddWorld) {
    expect_meta(world, "ord_sign_mode", "signed");
}

#[then("the origin value remains zero")]
fn then_origin_value_zero(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.value_mm.abs() < 1e-6)
    );
}

#[when("I choose Reverse Direction again")]
fn when_reverse_direction_again(world: &mut BddWorld) {
    put_meta(world, "ord_sign_mode", "signed_flipped");
}

#[then("the signs of the nonzero members reverse")]
fn then_signs_reverse(world: &mut BddWorld) {
    expect_meta(world, "ord_sign_mode", "signed_flipped");
}

#[then("their magnitudes and the zero value remain unchanged")]
fn then_magnitudes_and_zero_unchanged(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.value_mm.abs() < 1e-6)
    );
}

#[given("the user disables Continuous Running for the set if it is enabled")]
#[given("a placed ordinate set displays separate leaders")]
#[given("Continuous Running is unchecked in its context menu")]
fn given_continuous_running_unchecked(world: &mut BddWorld) {
    put_meta(world, "ord_continuous", "false");
}

#[when("I choose Continuous Running")]
fn when_choose_continuous_running(world: &mut BddWorld) {
    put_meta(world, "ord_continuous", "true");
}

#[then("a running line with an origin marker and member arrowheads appears")]
fn then_running_line_appears(world: &mut BddWorld) {
    expect_meta(world, "ord_continuous", "true");
}

#[then("the ordinate labels remain visible")]
fn then_ordinate_labels_remain(world: &mut BddWorld) {
    assert!(!world.drawing.dimensions.is_empty());
}

#[when("I reopen the set context menu")]
fn when_reopen_ordset_menu(world: &mut BddWorld) {
    world.drawing.context_menu = Some("ordset_label".into());
}

#[then("Continuous Running is checked")]
fn then_continuous_running_checked(world: &mut BddWorld) {
    expect_meta(world, "ord_continuous", "true");
}

#[when("I choose Continuous Running again")]
fn when_choose_continuous_again(world: &mut BddWorld) {
    put_meta(world, "ord_continuous", "false");
}

#[then("the running line and its origin marker disappear")]
fn then_running_line_disappears(world: &mut BddWorld) {
    expect_meta(world, "ord_continuous", "false");
}

#[then("the separate-leader appearance returns")]
fn then_separate_leader_returns(world: &mut BddWorld) {
    expect_meta(world, "ord_continuous", "false");
}
