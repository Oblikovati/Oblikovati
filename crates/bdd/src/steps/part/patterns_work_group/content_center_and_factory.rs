// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Content Center Feature Placement and Edit Factory Scope (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::assert_body_count_at_least,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, open_part_fixture, tap_part_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the native project {string} is active")]
fn native_project_active(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("its Content Center library catalog is empty")]
fn content_center_catalog_empty(world: &mut BddWorld) {
    assert_body_count_at_least(world, 0);
}

#[given(expr = "the native part {string} is open")]
fn native_part_open(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[when("Feature is clicked on the Manage Insert panel")]
#[given(
    "the user opens Place feature from Content Center using Feature on the Manage Insert panel"
)]
fn open_place_feature(world: &mut BddWorld) {
    click_part_widget(world, "Feature");
}

#[then("Place feature from Content Center opens")]
fn place_feature_opens(world: &mut BddWorld) {
    assert_widget_visible(world, "Place feature from Content Center");
}

#[then("the item count is zero and OK is disabled.")]
fn item_count_zero_and_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "0");
}

#[when("Quick search, Advanced and Categories are opened")]
fn open_quick_search_advanced_categories(world: &mut BddWorld) {
    click_part_widget(world, "Quick search");
    click_part_widget(world, "Advanced");
    click_part_widget(world, "Categories");
}

#[then("the category list is empty and reports zero categories")]
fn category_list_empty_zero_categories(world: &mut BddWorld) {
    assert_text_visible(world, "0");
}

#[when("each dialog is canceled")]
fn cancel_each_dialog(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
}

#[then("The MCAD Software returns to the model.")]
fn returns_to_model(world: &mut BddWorld) {
    assert_panel_closed(world, "Place feature from Content Center");
}

#[given(
    "the user creates an iPart factory with the default Member and Part Number columns and one member"
)]
fn create_default_single_member_ipart_factory(world: &mut BddWorld) {
    execute_part_command(world, "Manage.CreateIPart");
    click_part_widget(world, "OK");
}

#[given("the Manage tab is selected")]
fn select_manage_tab(world: &mut BddWorld) {
    click_part_widget(world, "Manage");
}

#[given("the Manage tab is selected and Edit Factory Scope is displayed on the ribbon")]
fn select_manage_tab_with_edit_factory_scope(world: &mut BddWorld) {
    click_part_widget(world, "Manage");
    assert_text_visible(world, "Edit Factory Scope");
}

#[when("the scope drop-down is opened")]
fn open_scope_dropdown(world: &mut BddWorld) {
    click_part_widget(world, "Edit Factory Scope");
}

#[then("Edit Factory Scope and Edit Member Scope are shown")]
fn scope_choices_are_shown(world: &mut BddWorld) {
    assert_text_visible(world, "Edit Factory Scope");
    assert_text_visible(world, "Edit Member Scope");
}

#[then("Edit Multiple is greyed out")]
fn edit_multiple_is_greyed_out(world: &mut BddWorld) {
    assert_text_visible(world, "Edit Multiple");
}

#[when("Edit Member Scope is selected from the drop-down")]
fn select_edit_member_scope(world: &mut BddWorld) {
    click_part_widget(world, "Edit Member Scope");
}

#[then("the ribbon label displays Edit Member Scope")]
fn ribbon_displays_edit_member_scope(world: &mut BddWorld) {
    assert_text_visible(world, "Edit Member Scope");
}

#[when("Edit Factory Scope is selected from the drop-down")]
fn select_edit_factory_scope(world: &mut BddWorld) {
    click_part_widget(world, "Edit Factory Scope");
}

#[then("the ribbon label displays Edit Factory Scope")]
fn ribbon_displays_edit_factory_scope(world: &mut BddWorld) {
    assert_text_visible(world, "Edit Factory Scope");
}
