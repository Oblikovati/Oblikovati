// SPDX-License-Identifier: GPL-2.0-only
//! Selection sets that must keep their name, members and state through a save and a reopen, and
//! through changes of their members (#4405).

use super::{
    collections::{add_flat_patch, rename_panel_to_panel_lh},
    saved_sets::HOOD_PANELS,
};
use crate::{
    steps::{
        advanced_surfacing::{
            selection_sets::{
                assert_exclusive, assert_listed, assert_set_members, create_set,
                create_set_of_surfaces, open_set,
            },
            shared::{click_ui_widget, list_model_features},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const HOOD: &str = "hood";
const ROOF: &str = "roof";
const EXCLUSIVE: &str = "Exclusive";
const SURFACE: &str = "SharedPanel";
const RENAMED: [&str; 2] = ["panel", "panel_lh"];

#[given("a selection set named \"hood\" containing three surfaces")]
fn given_hood_with_three_surfaces(world: &mut BddWorld) {
    create_set_of_surfaces(world, HOOD, &HOOD_PANELS);
}

#[then("a selection set \"hood\" containing the same three surfaces exists")]
fn then_hood_has_the_same_surfaces(world: &mut BddWorld) {
    assert_set_members(world, HOOD, &HOOD_PANELS);
}

/// The set has no state for this: its members are hidden.
#[given("a selection set \"hood\" with two surfaces and Visible turned off")]
fn given_hidden_hood(world: &mut BddWorld) {
    given_hood_with_two_surfaces(world);
    open_set(world, HOOD);
    expect::widget_checked(world, &["Visible"], true);
    click_ui_widget(world, "Visible");
    expect::widget_checked(world, &["Visible"], false);
    click_ui_widget(world, "OK");
}

#[then("the Visible checkbox of \"hood\" is off")]
fn then_hood_is_hidden(world: &mut BddWorld) {
    open_set(world, HOOD);
    expect::widget_checked(world, &["Visible"], false);
}

#[given("a selection set \"hood\" with two surfaces")]
fn given_hood_with_two_surfaces(world: &mut BddWorld) {
    create_set_of_surfaces(world, HOOD, &HOOD_PANELS[..2]);
}

#[when("I duplicate the set")]
fn when_duplicate_set(world: &mut BddWorld) {
    open_set(world, HOOD);
    click_ui_widget(world, "Duplicate Set");
}

#[then("the new set contains the same two surfaces and no new surface exists")]
fn then_copy_has_the_same_surfaces(world: &mut BddWorld) {
    for set in ["hood#2", HOOD] {
        assert_set_members(world, set, &HOOD_PANELS[..2]);
    }
    let features = list_model_features(world);
    assert_eq!(features.len(), 2, "two surfaces, got {features:?}");
}

#[given("a selection set named \"hood\" created with Members Exclusive")]
fn given_exclusive_hood(world: &mut BddWorld) {
    add_flat_patch(world, SURFACE, [0.0, 10.0], [0.0, 10.0]);
    create_set(world, HOOD, EXCLUSIVE, &[SURFACE]);
}

#[given("a selection set named \"roof\" created with Members Multiple")]
fn given_multiple_roof(world: &mut BddWorld) {
    create_set(world, ROOF, "Multiple", &[SURFACE]);
}

#[given("selection sets \"hood\" and \"roof\" where \"hood\" is exclusive")]
fn given_hood_and_roof(world: &mut BddWorld) {
    given_exclusive_hood(world);
    given_multiple_roof(world);
}

#[then("the lister shows \"hood\" and \"roof\"")]
fn then_lister_shows_both(world: &mut BddWorld) {
    assert_listed(world, &[HOOD, ROOF]);
}

#[then("\"hood\" is marked Exclusive and \"roof\" is not")]
fn then_only_hood_is_exclusive(world: &mut BddWorld) {
    then_hood_is_exclusive(world);
    then_roof_is_not_exclusive(world);
}

#[then("the set \"hood\" is exclusive")]
fn then_hood_is_exclusive(world: &mut BddWorld) {
    assert_exclusive(world, HOOD, true);
}

#[then("the set \"roof\" is not exclusive")]
fn then_roof_is_not_exclusive(world: &mut BddWorld) {
    assert_exclusive(world, ROOF, false);
}

#[given("an exclusive selection set named \"hood\" containing a surface")]
fn given_exclusive_hood_with_surface(world: &mut BddWorld) {
    given_exclusive_hood(world);
}

#[when("I create an exclusive selection set named \"roof\" from that surface")]
fn when_create_exclusive_roof(world: &mut BddWorld) {
    create_set(world, ROOF, EXCLUSIVE, &[SURFACE]);
}

#[then("the surface is a member of \"roof\"")]
fn then_surface_is_in_roof(world: &mut BddWorld) {
    assert_set_members(world, ROOF, &[SURFACE]);
}

#[then("the surface is not a member of \"hood\"")]
fn then_surface_is_not_in_hood(world: &mut BddWorld) {
    assert_set_members(world, HOOD, &[]);
}

#[given("a selection set named \"hood\" containing a surface named \"panel\"")]
fn given_hood_with_panel(world: &mut BddWorld) {
    create_set_of_surfaces(world, HOOD, &RENAMED[..1]);
}

#[when("I rename the surface to \"panel_lh\"")]
fn when_rename_panel(world: &mut BddWorld) {
    rename_panel_to_panel_lh(world);
}

#[then("the set \"hood\" contains the surface \"panel_lh\"")]
fn then_hood_has_renamed_panel(world: &mut BddWorld) {
    assert_set_members(world, HOOD, &RENAMED[1..]);
}
