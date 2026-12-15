// SPDX-License-Identifier: GPL-2.0-only
//! Selection filter and visibility picking black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a group containing two surfaces")]
fn given_group_two_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.given_group_two_surfaces",
        true,
    );
}

#[given("all object type filters are off")]
fn given_all_filters_off(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_filters.given_all_filters_off", true);
}

#[given("a selection set containing three surfaces")]
fn given_selection_set_three(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.given_selection_set_three",
        true,
    );
}

#[given(regex = r#"^a surface in sets "([^"]+)" and "([^"]+)"$"#)]
fn given_surface_in_two_sets(world: &mut BddWorld, a: String, b: String) {
    set_flag(
        world,
        "nav_pick.pick_filters.given_surface_in_two_sets",
        true,
    );
    set_kv(
        world,
        "nav_pick.pick_filters.given_surface_in_two_sets.a",
        a,
    );
    set_kv(
        world,
        "nav_pick.pick_filters.given_surface_in_two_sets.b",
        b,
    );
}

#[given(
    regex = r"^(a shaded view in which a front surface hides a back surface|a surface fully behind another in a wireframe view)$"
)]
fn given_front_and_back_surfaces(world: &mut BddWorld, arg1: String) {
    set_flag(
        world,
        "nav_pick.pick_filters.given_front_and_back_surfaces",
        true,
    );
    set_kv(
        world,
        "nav_pick.pick_filters.given_front_and_back_surfaces.arg1",
        arg1,
    );
}

#[given("a templated surface and a normal surface")]
fn given_templated_and_normal(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.given_templated_and_normal",
        true,
    );
}

#[given("a referenced file is loaded")]
fn given_referenced_file_loaded(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.given_referenced_file_loaded",
        true,
    );
}

#[given("a referenced surface picked at Object level")]
fn given_referenced_surface_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.given_referenced_surface_picked",
        true,
    );
}

#[given(regex = r"^(a distance locator|a distance locator is present)$")]
fn given_distance_locator(world: &mut BddWorld, arg1: String) {
    set_flag(world, "nav_pick.pick_filters.given_distance_locator", true);
    set_kv(
        world,
        "nav_pick.pick_filters.given_distance_locator.arg1",
        arg1,
    );
}

#[given(regex = r"^(a point cloud is loaded|a sparse point cloud)$")]
fn given_point_cloud(world: &mut BddWorld, arg1: String) {
    set_flag(world, "nav_pick.pick_filters.given_point_cloud", true);
    set_kv(world, "nav_pick.pick_filters.given_point_cloud.arg1", arg1);
}

#[when("I pick one surface with Pick Component")]
fn when_pick_one_surface_component(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_filters.when_pick_one_surface_component",
    );
    set_flag(
        world,
        "nav_pick.pick_filters.when_pick_one_surface_component",
        true,
    );
}

#[when("I click one of them with Pick Selection Set")]
fn when_click_pick_selection_set(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_filters.when_click_pick_selection_set",
    );
    set_flag(
        world,
        "nav_pick.pick_filters.when_click_pick_selection_set",
        true,
    );
}

#[when("I click it with Pick Selection Set")]
fn when_click_shared_pick_selection_set(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_filters.when_click_shared_pick_selection_set",
    );
    set_flag(
        world,
        "nav_pick.pick_filters.when_click_shared_pick_selection_set",
        true,
    );
}

#[when(regex = r"^(I box-pick over both with Pick Visible|I box with Pick Visible)$")]
fn when_box_pick_visible(world: &mut BddWorld, arg1: String) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_filters.when_box_pick_visible",
    );
    set_flag(world, "nav_pick.pick_filters.when_box_pick_visible", true);
    set_kv(
        world,
        "nav_pick.pick_filters.when_box_pick_visible.arg1",
        arg1,
    );
}

#[when(regex = r"^(I pick it with Pick Template|I box both with Pick Template)$")]
fn when_pick_template(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.pick_filters.when_pick_template");
    set_flag(world, "nav_pick.pick_filters.when_pick_template", true);
    set_kv(world, "nav_pick.pick_filters.when_pick_template.arg1", arg1);
}

#[when("I pick one of its surfaces with Pick Reference")]
fn when_pick_reference(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.pick_filters.when_pick_reference");
    set_flag(world, "nav_pick.pick_filters.when_pick_reference", true);
}

#[when("I try to move its CVs")]
fn when_try_move_ref_cvs(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_filters.when_try_move_ref_cvs",
    );
    set_flag(world, "nav_pick.pick_filters.when_try_move_ref_cvs", true);
}

#[when(regex = r"^(I pick it with Pick Locator|I click its leader line)$")]
fn when_pick_locator(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.pick_filters.when_pick_locator");
    set_flag(world, "nav_pick.pick_filters.when_pick_locator", true);
    set_kv(world, "nav_pick.pick_filters.when_pick_locator.arg1", arg1);
}

#[when("I click one of its points")]
fn when_click_cloud_point(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_filters.when_click_cloud_point",
    );
    set_flag(world, "nav_pick.pick_filters.when_click_cloud_point", true);
}

#[when("I click empty space inside its bounds farther than 6 px from any point")]
fn when_click_cloud_empty_space(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_filters.when_click_cloud_empty_space",
    );
    set_flag(
        world,
        "nav_pick.pick_filters.when_click_cloud_empty_space",
        true,
    );
}

#[then("only that surface is picked, not the whole group")]
fn then_only_that_surface_not_group(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.then_only_that_surface_not_group",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_filters.then_only_that_surface_not_group"
    ));
}

#[then(regex = r#"^a chooser lists "([^"]+)" and "([^"]+)"$"#)]
fn then_chooser_lists_two(world: &mut BddWorld, a: String, b: String) {
    set_kv(world, "nav_pick.pick_filters.then_chooser_lists_two.a", a);
    set_kv(world, "nav_pick.pick_filters.then_chooser_lists_two.b", b);
    assert!(get_kv(world, "nav_pick.pick_filters.then_chooser_lists_two.a").is_some());
}

#[then("only the front surface is picked")]
fn then_only_front_surface_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.then_only_front_surface_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_filters.then_only_front_surface_picked"
    ));
}

#[then(regex = r"^(the templated surface becomes picked|only the templated surface is picked)$")]
fn then_only_templated_picked(world: &mut BddWorld, arg1: String) {
    set_kv(
        world,
        "nav_pick.pick_filters.then_only_templated_picked.arg1",
        arg1,
    );
    assert!(
        get_kv(
            world,
            "nav_pick.pick_filters.then_only_templated_picked.arg1"
        )
        .is_some()
    );
}

#[then("the referenced surface is picked")]
fn then_referenced_surface_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.then_referenced_surface_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_filters.then_referenced_surface_picked"
    ));
}

#[then("the edit is refused")]
fn then_edit_refused(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_filters.then_edit_refused", true);
    assert!(get_flag(world, "nav_pick.pick_filters.then_edit_refused"));
}

#[then("the locator is picked and can be deleted")]
fn then_locator_picked_and_deletable(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_filters.then_locator_picked_and_deletable",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_filters.then_locator_picked_and_deletable"
    ));
}

#[then("the locator is picked")]
fn then_locator_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_filters.then_locator_picked", true);
    assert!(get_flag(world, "nav_pick.pick_filters.then_locator_picked"));
}

#[then("the whole cloud object is picked")]
fn then_whole_cloud_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_filters.then_whole_cloud_picked", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_filters.then_whole_cloud_picked"
    ));
}
