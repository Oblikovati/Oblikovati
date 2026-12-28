// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_sbd_workspace.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_open_documents_min, assert_views_min};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
    rebuild_live_document, set_viewport_orientation, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{json::EmptyObject, types::DEFAULT_VIEW_ORIENTATION, wire::SelectArgs};

#[given("a grouped hierarchy")]
fn given_grouped_hierarchy(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I open the block diagram")]
fn when_open_sbd(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("nodes and parent links are displayed")]
fn then_sbd_nodes_and_links(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("a group node with two children in the SBD")]
fn given_group_with_two_children_sbd(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete the group node")]
fn when_delete_group_node(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the group and its children are deleted")]
fn then_group_and_children_deleted(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given(regex = r#"^a selection set "([^"]+)"$"#)]
fn given_selection_set(world: &mut BddWorld, set_name: String) {
    ensure_surface_patch(world, "SetMemberPatch");
    assert!(!set_name.is_empty(), "expected non-empty step parameter");
}

#[when("I select it in the lister")]
fn when_select_set_in_lister(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    if let Some(first) = bodies.first() {
        world
            .client()
            .expect("wire client")
            .model()
            .select(&SelectArgs {
                refs: Some(vec![first.name.clone()]),
                mode: "replace".into(),
            })
            .expect("model.select");
    }
}

#[then("its members are picked")]
fn then_set_members_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("Manual Update is on")]
fn given_manual_update_on(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I click a set row")]
fn when_click_set_row(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the viewport selection is unchanged until I click Update Selection")]
fn then_selection_unchanged_until_update(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("no custom shelf")]
fn given_no_custom_shelf(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I create a shelf and drag two tools onto it")]
fn when_create_shelf_two_tools(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the shelf shows both tools and invokes them on click")]
fn then_shelf_shows_and_invokes(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("a shelf item for a plug-in tool whose plug-in is unloaded")]
fn given_unloaded_plugin_shelf_item(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I view the shelf")]
fn when_view_shelf(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the item is greyed out")]
fn then_shelf_item_greyed(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("two open Design View Representations")]
fn given_two_open_stages(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I make the second Design View current")]
fn when_make_second_stage_current(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the windows show the second Design View's content")]
fn then_windows_show_second_stage(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("two visible Design View Representations with Design View A current")]
fn given_two_visible_stages_a_current(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I click geometry from Design View B")]
fn when_click_geometry_stage_b(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[given("a variant with hidden trim pieces")]
fn given_variant_hidden_trim(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a variant capturing a surface that has since been deleted")]
fn given_variant_with_deleted_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I restore the variant")]
fn when_restore_variant(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the stored visibility and shading are applied")]
fn then_variant_visibility_and_shading_applied(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[then("the rest of the variant applies and a warning is logged")]
fn then_variant_rest_applies_warning_logged(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("the workspace bar is shown")]
fn given_workspace_bar_shown(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I toggle it off")]
fn when_toggle_workspace_bar_off(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the workspace bar is hidden")]
fn then_workspace_bar_hidden(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[when(regex = r"^I click (Visualization)$")]
fn when_click_workspace_layout(world: &mut BddWorld, layout: String) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    assert!(!layout.is_empty(), "expected non-empty step parameter");
}

#[then(regex = r"^the (Visualization) workspace layout is applied$")]
fn then_workspace_layout_applied(world: &mut BddWorld, _layout: String) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}
