// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the block diagram, selection sets, shelves, Design Views, variants, and the workspace
//! bar (#4304).

use super::win_history_obj::click_row;
use crate::steps::{
    advanced_surfacing::{
        audit::{
            collections::{body_keys, create_set_of_panels, set_collection_visible},
            drawn_panels::{assert_drawn, click_panel},
        },
        eval::blackbox::ensure_part_doc,
        nav_pick::view_pick::{assert_picked_in_turn, assert_reported},
        selection_sets::{PICK, choose_radio, create_set_of_surfaces},
        shared::{click_ui_widget, list_model_features, send_key, start_named_tool},
        tool_windows::{fill_tool, open_tool},
        tree_rows::assert_in_one_folder,
    },
    expect,
    shell::{
        browser_tree::tree,
        live_controls::{await_control, center},
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CopyPartDesignViewArgs, PartDesignViewRef, SetPartDesignViewBodyVisibilityArgs},
};

const GROUP: &str = "PanelGroup";
const MEMBERS: [&str; 2] = ["GroupedPanel1", "GroupedPanel2"];
const DIAGRAM: &str = "Scene Block Diagram";
const SHELF: &str = "My Shelf";
/// Two tools, each with the title of its panel.
const SHELVED: [(&str, &str); 2] = [("Surface Fillet", "Surface Fillet"), ("Stitch", "Stitch")];
const UNLOADED: &str = "UnloadedPluginTool";
const VIEWS: [&str; 2] = ["DesignViewA", "DesignViewB"];
const VARIANT: &str = "Trim off";
const WORKSPACE_BAR: &str = "Workspace Bar";

/// Double-click the Design View `name`. Its row is below the row of the active one.
fn activate_view(world: &mut BddWorld, active: &str, name: &str) {
    tree::set_open(world, [&format!("View: {active}"), name], true);
    let clicked = world.double_click_widget(name);
    clicked.unwrap_or_else(|e| panic!("double-click the row {name:?}: {e}"));
}

/// Copy the first Design View to `view`, and make the copy the active one.
fn add_view(world: &BddWorld, view: &str) -> u64 {
    let client = world.client().expect("wire client");
    let views = client.part_design_views();
    let listed = views.list(&EmptyObject::default());
    let listed = listed.expect("partDesignViews.list").views;
    let copy = CopyPartDesignViewArgs {
        source_id: listed.unwrap_or_default().first().expect("a first view").id,
        name: view.into(),
    };
    let copied = views.copy(&copy);
    let id = copied
        .unwrap_or_else(|e| panic!("copy to {view:?}: {e}"))
        .view
        .id;
    let activated = views.activate(&PartDesignViewRef { id });
    activated.unwrap_or_else(|e| panic!("activate {view:?}: {e}"));
    id
}

/// Add a Design View `view` in which only the surface `name` is visible.
fn show_only(world: &mut BddWorld, view: &str, name: &str) {
    let id = add_view(world, view);
    for (visible, is_named) in [(true, true), (false, false)] {
        let names = MEMBERS.into_iter().filter(|it| (*it == name) == is_named);
        let args = SetPartDesignViewBodyVisibilityArgs {
            id,
            body_keys: Some(body_keys(world, &names.collect::<Vec<_>>())),
            visible,
        };
        let client = world.client().expect("wire client");
        let set = client.part_design_views().set_body_visibility(&args);
        set.unwrap_or_else(|e| panic!("partDesignViews.setBodyVisibility({args:?}): {e}"));
    }
}

#[given("a grouped hierarchy")]
fn given_grouped_hierarchy(world: &mut BddWorld) {
    create_set_of_panels(world, GROUP, &MEMBERS);
}

#[when("I open the block diagram")]
fn when_open_sbd(world: &mut BddWorld) {
    open_tool(world, DIAGRAM);
}

#[then("nodes and parent links are displayed")]
fn then_sbd_nodes_and_links(world: &mut BddWorld) {
    expect::text_shown(world, &[GROUP, MEMBERS[0], MEMBERS[1]]);
    assert_in_one_folder(world, &MEMBERS, &[]);
}

#[given("a group node with two children in the SBD")]
fn given_group_with_two_children_sbd(world: &mut BddWorld) {
    create_set_of_panels(world, GROUP, &MEMBERS);
    open_tool(world, DIAGRAM);
}

#[when("I delete the group node")]
fn when_delete_group_node(world: &mut BddWorld) {
    click_ui_widget(world, GROUP);
    send_key(world, "Delete");
}

#[then("the group and its children are deleted")]
fn then_group_and_children_deleted(world: &mut BddWorld) {
    expect::browser_rows(world, &[GROUP, MEMBERS[0], MEMBERS[1]], false);
    let left = list_model_features(world);
    assert!(left.is_empty(), "expected no feature, got {left:?}");
}

#[given(regex = r#"^a selection set "([^"]+)"$"#)]
fn given_selection_set(world: &mut BddWorld, set_name: String) {
    create_set_of_surfaces(world, &set_name, &MEMBERS);
}

#[when("I select it in the lister")]
fn when_select_set_in_lister(world: &mut BddWorld) {
    open_tool(world, "Selection Sets");
    choose_radio(world, "Auto Update");
    choose_radio(world, "hood");
}

#[then("its members are picked")]
fn then_set_members_picked(world: &mut BddWorld) {
    assert_picked_in_turn(world, &MEMBERS);
}

#[given("Manual Update is on")]
fn given_manual_update_on(world: &mut BddWorld) {
    create_set_of_surfaces(world, "hood", &MEMBERS);
    open_tool(world, "Selection Sets");
    choose_radio(world, "Manual Update");
}

#[when("I click a set row")]
fn when_click_set_row(world: &mut BddWorld) {
    choose_radio(world, "hood");
}

#[then("the viewport selection is unchanged until I click Update Selection")]
fn then_selection_unchanged_until_update(world: &mut BddWorld) {
    assert_reported(world, &[]);
    click_ui_widget(world, PICK);
    assert_picked_in_turn(world, &MEMBERS);
}

#[given("no custom shelf")]
fn given_no_custom_shelf(world: &mut BddWorld) {
    ensure_part_doc(world);
    expect::text_absent(world, &[SHELF]);
}

#[when("I create a shelf and drag two tools onto it")]
fn when_create_shelf_two_tools(world: &mut BddWorld) {
    fill_tool(world, "New Shelf", &[("Name", SHELF)]);
    let shelf = await_control(world, "", SHELF);
    for (tool, _) in SHELVED {
        let from = center(&await_control(world, "button", tool));
        let dropped = world.drag_between(from, center(&shelf), 16);
        dropped.unwrap_or_else(|e| panic!("drag {tool:?} to the shelf: {e}"));
    }
}

#[then("the shelf shows both tools and invokes them on click")]
fn then_shelf_shows_and_invokes(world: &mut BddWorld) {
    click_ui_widget(world, SHELF);
    for (tool, title) in SHELVED {
        click_ui_widget(world, tool);
        expect::panel_open(world, &[title], true);
        send_key(world, "Escape");
    }
}

#[given("a shelf item for a plug-in tool whose plug-in is unloaded")]
fn given_unloaded_plugin_shelf_item(world: &mut BddWorld) {
    ensure_part_doc(world);
    fill_tool(world, "New Shelf", &[("Name", SHELF), ("Tool", UNLOADED)]);
}

#[when("I view the shelf")]
fn when_view_shelf(world: &mut BddWorld) {
    click_ui_widget(world, SHELF);
}

#[then("the item is greyed out")]
fn then_shelf_item_greyed(world: &mut BddWorld) {
    expect::widget_enabled(world, &[UNLOADED], false);
}

#[given("two open Design View Representations")]
fn given_two_open_stages(world: &mut BddWorld) {
    create_set_of_panels(world, GROUP, &MEMBERS);
    show_only(world, VIEWS[0], MEMBERS[0]);
    show_only(world, VIEWS[1], MEMBERS[1]);
    activate_view(world, VIEWS[1], VIEWS[0]);
    assert_drawn(world, MEMBERS[0], true);
}

#[when("I make the second Design View current")]
fn when_make_second_stage_current(world: &mut BddWorld) {
    activate_view(world, VIEWS[0], VIEWS[1]);
}

#[then("the windows show the second Design View's content")]
fn then_windows_show_second_stage(world: &mut BddWorld) {
    assert_drawn(world, MEMBERS[0], false);
    assert_drawn(world, MEMBERS[1], true);
}

#[given("two visible Design View Representations with Design View A current")]
fn given_two_visible_stages_a_current(world: &mut BddWorld) {
    given_two_open_stages(world);
}

#[when("I click geometry from Design View B")]
fn when_click_geometry_stage_b(world: &mut BddWorld) {
    click_panel(world, MEMBERS[1]);
}

#[given("a variant with hidden trim pieces")]
fn given_variant_hidden_trim(world: &mut BddWorld) {
    create_set_of_panels(world, GROUP, &MEMBERS);
    set_collection_visible(world, GROUP, false);
    fill_tool(world, "New Variant", &[("Name", VARIANT)]);
    set_collection_visible(world, GROUP, true);
}

#[given("a variant capturing a surface that has since been deleted")]
fn given_variant_with_deleted_surface(world: &mut BddWorld) {
    given_variant_hidden_trim(world);
    click_row(world, MEMBERS[0]);
    send_key(world, "Delete");
    expect::browser_rows(world, &MEMBERS[..1], false);
}

#[when("I restore the variant")]
fn when_restore_variant(world: &mut BddWorld) {
    open_tool(world, "Variant Lister");
    click_ui_widget(world, VARIANT);
    click_ui_widget(world, "Restore");
}

#[then("the stored visibility and shading are applied")]
fn then_variant_visibility_and_shading_applied(world: &mut BddWorld) {
    for name in MEMBERS {
        assert_drawn(world, name, false);
    }
}

#[then("the rest of the variant applies and a warning is logged")]
fn then_variant_rest_applies_warning_logged(world: &mut BddWorld) {
    assert_drawn(world, MEMBERS[1], false);
    expect::text_shown(world, &[MEMBERS[0], "warning"]);
}

#[given("the workspace bar is shown")]
fn given_workspace_bar_shown(world: &mut BddWorld) {
    ensure_part_doc(world);
    expect::text_shown(world, &[WORKSPACE_BAR]);
}

#[when("I toggle it off")]
fn when_toggle_workspace_bar_off(world: &mut BddWorld) {
    start_named_tool(world, WORKSPACE_BAR);
}

#[then("the workspace bar is hidden")]
fn then_workspace_bar_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &[WORKSPACE_BAR]);
}

#[when(regex = r"^I click (Visualization)$")]
fn when_click_workspace_layout(world: &mut BddWorld, layout: String) {
    click_ui_widget(world, &layout);
}

#[then(regex = r"^the (Visualization) workspace layout is applied$")]
fn then_workspace_layout_applied(world: &mut BddWorld, layout: String) {
    expect::field_value(world, "Workspace", &layout);
}
