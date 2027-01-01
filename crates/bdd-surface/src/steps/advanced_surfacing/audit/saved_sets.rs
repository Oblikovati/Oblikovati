// SPDX-License-Identifier: GPL-2.0-only
//! Layers, selection sets and groups that must keep their name, state and members through a save
//! and a reopen of the document (#4405).

use super::super::shared::create_cv_curve;
use super::super::tree_rows::{assert_children, assert_top_level};
use super::body_groups::group_bodies;
use super::collections::{
    add_flat_patch, assert_collection_no_color, assert_collection_rgb, body_keys,
    create_collection, create_set_of_panels, find_collection, rename_collection, rgb,
    set_collection_visible,
};
use crate::{steps::advanced_surfacing::domain_checks, world::BddWorld};
use cucumber::{given, then, when};

/// Surfaces of the selection set "hood".
pub(super) const HOOD_PANELS: [&str; 3] = ["HoodPanel1", "HoodPanel2", "HoodPanel3"];

/// Curves of the group "grp2", in the order in which they were grouped.
const GROUPED_CURVES: [&str; 2] = ["k1", "k2"];

/// The set `set` has the bodies of `features` as its members, in this order.
fn assert_members(world: &BddWorld, set: &str, features: &[&str]) {
    let found = find_collection(world, set);
    assert_eq!(
        found.body_keys.clone().unwrap_or_default(),
        body_keys(world, features),
        "expected the bodies of {features:?} in {found:?}"
    );
}

fn assert_visible(world: &BddWorld, set: &str, visible: bool) {
    let found = find_collection(world, set);
    assert_eq!(found.visible, visible, "{set:?}: visible, got {found:?}");
}

#[given("layer \"body\" is hidden and layer \"trim\" is visible")]
fn given_hidden_and_visible_layer(world: &mut BddWorld) {
    create_set_of_panels(world, "body", &["BodyPanel"]);
    set_collection_visible(world, "body", false);
    add_flat_patch(world, "TrimPanel", [15.0, 25.0], [0.0, 10.0]);
    let keys = body_keys(world, &["TrimPanel"]);
    create_collection(world, "trim", None, Some(keys));
}

#[then("layer \"body\" is hidden and layer \"trim\" is visible")]
fn then_hidden_and_visible_layer(world: &mut BddWorld) {
    assert_visible(world, "body", false);
    assert_members(world, "body", &["BodyPanel"]);
    assert_visible(world, "trim", true);
    assert_members(world, "trim", &["TrimPanel"]);
}

#[given("a curve on layer \"L1\"")]
fn given_curve_on_layer_l1(world: &mut BddWorld) {
    let cvs = [[0.0; 3], [3.0, 2.0, 0.0], [6.0, 2.0, 0.0], [9.0, 0.0, 0.0]];
    create_cv_curve(world, "LayerCurve", &cvs);
    let keys = body_keys(world, &["LayerCurve"]);
    create_collection(world, "L1", None, Some(keys));
}

#[when("I rename layer \"L1\" to \"body\", save the document and reopen it")]
fn when_rename_layer_and_reopen(world: &mut BddWorld) {
    rename_collection(world, "L1", "body");
    domain_checks::save_close_and_reopen_active_part(world);
}

#[then("the curve is on layer \"body\"")]
fn then_curve_on_layer_body(world: &mut BddWorld) {
    assert_members(world, "body", &["LayerCurve"]);
}

#[given("a selection set named \"hood\" containing three surfaces")]
fn given_hood_with_three_surfaces(world: &mut BddWorld) {
    create_set_of_panels(world, "hood", &HOOD_PANELS);
}

#[then("a selection set \"hood\" containing the same three surfaces exists")]
fn then_hood_has_the_same_surfaces(world: &mut BddWorld) {
    assert_members(world, "hood", &HOOD_PANELS);
}

#[given("a selection set \"hood\" with two surfaces and Visible turned off")]
fn given_hidden_hood(world: &mut BddWorld) {
    create_set_of_panels(world, "hood", &HOOD_PANELS[..2]);
    set_collection_visible(world, "hood", false);
}

#[then("the Visible checkbox of \"hood\" is off")]
fn then_hood_is_hidden(world: &mut BddWorld) {
    assert_visible(world, "hood", false);
    assert_members(world, "hood", &HOOD_PANELS[..2]);
}

#[given("two curves named \"k1\" and \"k2\" grouped in that order under a group named \"grp2\"")]
fn given_grouped_curves(world: &mut BddWorld) {
    for (index, name) in GROUPED_CURVES.iter().enumerate() {
        let y = 5.0 * index as f64;
        let cvs = [[0.0, y, 0.0], [3.0, y, 1.0], [6.0, y, 1.0], [9.0, y, 0.0]];
        create_cv_curve(world, name, &cvs);
    }
    group_bodies(world, "grp2", &GROUPED_CURVES);
}

#[then("the top level contains the group \"grp2\"")]
fn then_group_exists(world: &mut BddWorld) {
    assert_top_level(world, "grp2");
}

#[then("the children of \"grp2\" are \"k1\" then \"k2\"")]
fn then_group_children_in_order(world: &mut BddWorld) {
    assert_children(world, "grp2", &GROUPED_CURVES);
}

#[given("layer A has the colour red 200, green 40, blue 10")]
fn given_layer_a_colour(world: &mut BddWorld) {
    create_collection(world, "LayerA", Some(rgb(200, 40, 10)), None);
}

#[then("layer A has the colour red 200, green 40, blue 10")]
fn then_layer_a_colour(world: &mut BddWorld) {
    assert_collection_rgb(world, "LayerA", 200, 40, 10);
}

#[given("layer A has a colour and layer B has none")]
fn given_one_coloured_layer(world: &mut BddWorld) {
    given_layer_a_colour(world);
    create_collection(world, "LayerB", None, None);
}

#[then("layer A has its colour and layer B has no colour")]
fn then_one_coloured_layer(world: &mut BddWorld) {
    then_layer_a_colour(world);
    assert_collection_no_color(world, "LayerB");
}
