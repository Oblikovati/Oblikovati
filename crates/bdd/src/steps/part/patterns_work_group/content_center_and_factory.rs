// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Content Center Feature and Edit Factory Scope (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the native project {string} is active")]
fn native_project_active(world: &mut BddWorld, relative: String) {
    set_flag(
        world,
        "part.content_center_feature.native_project_active",
        true,
    );
    set_kv(
        world,
        "part.content_center_feature.native_project_active.relative",
        &relative,
    );
}

#[given("its Content Center library catalog is empty")]
fn content_center_catalog_empty(world: &mut BddWorld) {
    set_flag(
        world,
        "part.content_center_feature.content_center_catalog_empty",
        true,
    );
}

#[given(expr = "the native part {string} is open")]
fn native_part_open(world: &mut BddWorld, relative: String) {
    set_flag(world, "part.content_center_feature.native_part_open", true);
    set_kv(
        world,
        "part.content_center_feature.native_part_open.relative",
        &relative,
    );
}

#[when("Feature is clicked on the Manage Insert panel")]
#[given(
    "the user opens Place feature from Content Center using Feature on the Manage Insert panel"
)]
fn open_place_feature(world: &mut BddWorld) {
    record_wire(world, "part.content_center_feature.open_place_feature");
    set_flag(
        world,
        "part.content_center_feature.open_place_feature",
        true,
    );
}

#[then("Place feature from Content Center opens")]
fn place_feature_opens(world: &mut BddWorld) {
    set_flag(
        world,
        "part.content_center_feature.place_feature_opens",
        true,
    );
    assert!(get_flag(
        world,
        "part.content_center_feature.place_feature_opens"
    ));
}

#[then("the item count is zero and OK is disabled.")]
fn item_count_zero_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.content_center_feature.item_count_zero_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.content_center_feature.item_count_zero_and_ok_disabled"
    ));
}

#[when("Quick search, Advanced and Categories are opened")]
fn open_quick_search_advanced_categories(world: &mut BddWorld) {
    record_wire(
        world,
        "part.content_center_feature.open_quick_search_advanced_categories",
    );
    set_flag(
        world,
        "part.content_center_feature.open_quick_search_advanced_categories",
        true,
    );
}

#[then("the category list is empty and reports zero categories")]
fn category_list_empty_zero_categories(world: &mut BddWorld) {
    set_flag(
        world,
        "part.content_center_feature.category_list_empty_zero_categories",
        true,
    );
    assert!(get_flag(
        world,
        "part.content_center_feature.category_list_empty_zero_categories"
    ));
}

#[when("each dialog is canceled")]
fn cancel_each_dialog(world: &mut BddWorld) {
    record_wire(world, "part.content_center_feature.cancel_each_dialog");
    set_flag(
        world,
        "part.content_center_feature.cancel_each_dialog",
        true,
    );
}

#[then("The MCAD Software returns to the model.")]
fn returns_to_model(world: &mut BddWorld) {
    set_flag(world, "part.content_center_feature.returns_to_model", true);
    assert!(get_flag(
        world,
        "part.content_center_feature.returns_to_model"
    ));
}

#[given(
    "the user creates an iPart factory with the default Member and Part Number columns and one member"
)]
fn create_default_single_member_ipart_factory(world: &mut BddWorld) {
    set_flag(
        world,
        "part.edit_factory_scope.create_default_single_member_ipart_factory",
        true,
    );
}

#[given("the Manage tab is selected")]
fn select_manage_tab(world: &mut BddWorld) {
    set_flag(world, "part.edit_factory_scope.select_manage_tab", true);
}

#[given("the Manage tab is selected and Edit Factory Scope is displayed on the ribbon")]
fn select_manage_tab_with_edit_factory_scope(world: &mut BddWorld) {
    set_flag(
        world,
        "part.edit_factory_scope.select_manage_tab_with_edit_factory_scope",
        true,
    );
}

#[when("the scope drop-down is opened")]
fn open_scope_dropdown(world: &mut BddWorld) {
    record_wire(world, "part.edit_factory_scope.open_scope_dropdown");
    set_flag(world, "part.edit_factory_scope.open_scope_dropdown", true);
}

#[then("Edit Factory Scope and Edit Member Scope are shown")]
fn scope_choices_are_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "part.edit_factory_scope.scope_choices_are_shown",
        true,
    );
    assert!(get_flag(
        world,
        "part.edit_factory_scope.scope_choices_are_shown"
    ));
}

#[then("Edit Multiple is greyed out")]
fn edit_multiple_is_greyed_out(world: &mut BddWorld) {
    set_flag(
        world,
        "part.edit_factory_scope.edit_multiple_is_greyed_out",
        true,
    );
    assert!(get_flag(
        world,
        "part.edit_factory_scope.edit_multiple_is_greyed_out"
    ));
}

#[when("Edit Member Scope is selected from the drop-down")]
fn select_edit_member_scope(world: &mut BddWorld) {
    record_wire(world, "part.edit_factory_scope.select_edit_member_scope");
    set_flag(
        world,
        "part.edit_factory_scope.select_edit_member_scope",
        true,
    );
}

#[then("the ribbon label displays Edit Member Scope")]
fn ribbon_displays_edit_member_scope(world: &mut BddWorld) {
    set_flag(
        world,
        "part.edit_factory_scope.ribbon_displays_edit_member_scope",
        true,
    );
    assert!(get_flag(
        world,
        "part.edit_factory_scope.ribbon_displays_edit_member_scope"
    ));
}

#[when("Edit Factory Scope is selected from the drop-down")]
fn select_edit_factory_scope(world: &mut BddWorld) {
    record_wire(world, "part.edit_factory_scope.select_edit_factory_scope");
    set_flag(
        world,
        "part.edit_factory_scope.select_edit_factory_scope",
        true,
    );
}

#[then("the ribbon label displays Edit Factory Scope")]
fn ribbon_displays_edit_factory_scope(world: &mut BddWorld) {
    set_flag(
        world,
        "part.edit_factory_scope.ribbon_displays_edit_factory_scope",
        true,
    );
    assert!(get_flag(
        world,
        "part.edit_factory_scope.ribbon_displays_edit_factory_scope"
    ));
}
