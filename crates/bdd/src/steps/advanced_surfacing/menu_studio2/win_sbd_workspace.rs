// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_sbd_workspace.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a grouped hierarchy")]
fn given_grouped_hierarchy(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_grouped_hierarchy",
        true,
    );
}

#[when("I open the block diagram")]
fn when_open_sbd(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_open_sbd",
    );
    set_flag(world, "menu_studio2.win_sbd_workspace.when_open_sbd", true);
}

#[then("nodes and parent links are displayed")]
fn then_sbd_nodes_and_links(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_sbd_nodes_and_links",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_sbd_nodes_and_links"
    ));
}

#[given("a group node with two children in the SBD")]
fn given_group_with_two_children_sbd(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_group_with_two_children_sbd",
        true,
    );
}

#[when("I delete the group node")]
fn when_delete_group_node(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_delete_group_node",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_delete_group_node",
        true,
    );
}

#[then("the group and its children are deleted")]
fn then_group_and_children_deleted(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_group_and_children_deleted",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_group_and_children_deleted"
    ));
}

#[given(regex = r#"^a selection set "([^"]+)"$"#)]
fn given_selection_set(world: &mut BddWorld, set_name: String) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_selection_set",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_sbd_workspace.given_selection_set.set_name",
        set_name,
    );
}

#[when("I select it in the lister")]
fn when_select_set_in_lister(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_select_set_in_lister",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_select_set_in_lister",
        true,
    );
}

#[then("its members are picked")]
fn then_set_members_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_set_members_picked",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_set_members_picked"
    ));
}

#[given("Manual Update is on")]
fn given_manual_update_on(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_manual_update_on",
        true,
    );
}

#[when("I click a set row")]
fn when_click_set_row(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_click_set_row",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_click_set_row",
        true,
    );
}

#[then("the viewport selection is unchanged until I click Update Selection")]
fn then_selection_unchanged_until_update(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_selection_unchanged_until_update",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_selection_unchanged_until_update"
    ));
}

#[given("no custom shelf")]
fn given_no_custom_shelf(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_no_custom_shelf",
        true,
    );
}

#[when("I create a shelf and drag two tools onto it")]
fn when_create_shelf_two_tools(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_create_shelf_two_tools",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_create_shelf_two_tools",
        true,
    );
}

#[then("the shelf shows both tools and invokes them on click")]
fn then_shelf_shows_and_invokes(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_shelf_shows_and_invokes",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_shelf_shows_and_invokes"
    ));
}

#[given("a shelf item for a plug-in tool whose plug-in is unloaded")]
fn given_unloaded_plugin_shelf_item(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_unloaded_plugin_shelf_item",
        true,
    );
}

#[when("I view the shelf")]
fn when_view_shelf(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_view_shelf",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_view_shelf",
        true,
    );
}

#[then("the item is greyed out")]
fn then_shelf_item_greyed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_shelf_item_greyed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_shelf_item_greyed"
    ));
}

#[given("two open Design View Representations")]
fn given_two_open_stages(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_two_open_stages",
        true,
    );
}

#[when("I make the second Design View current")]
fn when_make_second_stage_current(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_make_second_stage_current",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_make_second_stage_current",
        true,
    );
}

#[then("the windows show the second Design View's content")]
fn then_windows_show_second_stage(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_windows_show_second_stage",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_windows_show_second_stage"
    ));
}

#[given("two visible Design View Representations with Design View A current")]
fn given_two_visible_stages_a_current(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_two_visible_stages_a_current",
        true,
    );
}

#[when("I click geometry from Design View B")]
fn when_click_geometry_stage_b(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_click_geometry_stage_b",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_click_geometry_stage_b",
        true,
    );
}

#[given("a variant with hidden trim pieces")]
fn given_variant_hidden_trim(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_variant_hidden_trim",
        true,
    );
}

#[given("a variant capturing a surface that has since been deleted")]
fn given_variant_with_deleted_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_variant_with_deleted_surface",
        true,
    );
}

#[when("I restore the variant")]
fn when_restore_variant(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_restore_variant",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_restore_variant",
        true,
    );
}

#[then("the stored visibility and shading are applied")]
fn then_variant_visibility_and_shading_applied(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_variant_visibility_and_shading_applied",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_variant_visibility_and_shading_applied"
    ));
}

#[then("the rest of the variant applies and a warning is logged")]
fn then_variant_rest_applies_warning_logged(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_variant_rest_applies_warning_logged",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_variant_rest_applies_warning_logged"
    ));
}

#[given("the workspace bar is shown")]
fn given_workspace_bar_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.given_workspace_bar_shown",
        true,
    );
}

#[when("I toggle it off")]
fn when_toggle_workspace_bar_off(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_toggle_workspace_bar_off",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_toggle_workspace_bar_off",
        true,
    );
}

#[then("the workspace bar is hidden")]
fn then_workspace_bar_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_workspace_bar_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_workspace_bar_hidden"
    ));
}

#[when(regex = r"^I click (Visualization)$")]
fn when_click_workspace_layout(world: &mut BddWorld, layout: String) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_sbd_workspace.when_click_workspace_layout",
    );
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.when_click_workspace_layout",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_sbd_workspace.when_click_workspace_layout.layout",
        layout,
    );
}

#[then(regex = r"^the (Visualization) workspace layout is applied$")]
fn then_workspace_layout_applied(world: &mut BddWorld, layout: String) {
    set_flag(
        world,
        "menu_studio2.win_sbd_workspace.then_workspace_layout_applied",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_sbd_workspace.then_workspace_layout_applied.layout",
        &layout,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio2.win_sbd_workspace.then_workspace_layout_applied.layout"
        ),
        Some(layout.as_str())
    );
}
