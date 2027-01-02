// SPDX-License-Identifier: GPL-2.0-only
//! Surfaces and layers that are hidden, and whose state must survive a save and a reopen of the
//! document. A surface is drawn when neither it nor its layer is hidden (#4405).

use super::super::{
    domain_checks::save_close_and_reopen_active_part, geometry_probe::feature_body,
};
use super::{
    collections::{
        add_flat_patch, create_collection, create_set_of_panels, find_collection,
        set_collection_visible,
    },
    drawn_panels::assert_drawn,
    saved_sets::HOOD_PANELS,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::BodySetVisibleArgs;

/// The surface that a step hides with its own state, and the surface that it does not hide.
const HIDDEN: &str = "HiddenPanel";
const SHOWN: &str = "ShownPanel";
const LAYER: &str = "PanelLayer";

pub(crate) fn hide_surface(world: &mut BddWorld, name: &str) {
    let args = BodySetVisibleArgs {
        body_index: feature_body(world, name).index,
        visible: false,
    };
    let client = world.client().expect("wire client");
    let reply = client.body().set_visible(&args);
    reply.unwrap_or_else(|e| panic!("body.setVisible({args:?}): {e}"));
    assert_drawn(world, name, false);
}

#[given("an invisible surface and a visible surface")]
fn given_hidden_and_shown_surface(world: &mut BddWorld) {
    add_flat_patch(world, HIDDEN, [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, SHOWN, [15.0, 25.0], [0.0, 10.0]);
    hide_surface(world, HIDDEN);
}

#[then("the first surface is not drawn")]
#[then("the surface is still not drawn")]
fn then_hidden_surface_is_not_drawn(world: &mut BddWorld) {
    assert_drawn(world, HIDDEN, false);
}

#[then("the second surface is drawn")]
fn then_shown_surface_is_drawn(world: &mut BddWorld) {
    assert_drawn(world, SHOWN, true);
}

#[given("an invisible surface on a layer that is also invisible")]
fn given_hidden_surface_on_hidden_layer(world: &mut BddWorld) {
    add_flat_patch(world, HIDDEN, [0.0, 10.0], [0.0, 10.0]);
    hide_surface(world, HIDDEN);
    let key = feature_body(world, HIDDEN).key;
    create_collection(world, LAYER, None, Some(vec![key]));
    set_collection_visible(world, LAYER, false);
}

#[when("I make the layer visible")]
fn when_show_layer(world: &mut BddWorld) {
    set_collection_visible(world, LAYER, true);
}

#[given("a hidden layer that holds an individually invisible surface and a visible surface")]
fn given_hidden_layer_with_two_surfaces(world: &mut BddWorld) {
    create_set_of_panels(world, LAYER, &[HIDDEN, SHOWN]);
    hide_surface(world, HIDDEN);
    set_collection_visible(world, LAYER, false);
    assert_drawn(world, SHOWN, false);
}

#[when("I save the document, reopen it and show the layer")]
fn when_reopen_and_show_layer(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    assert!(
        !find_collection(world, LAYER).visible,
        "expected a hidden layer after the reopen"
    );
    set_collection_visible(world, LAYER, true);
}

#[then("the visible surface is drawn and the individually invisible surface is not")]
fn then_only_the_shown_surface_is_drawn(world: &mut BddWorld) {
    assert_drawn(world, SHOWN, true);
    assert_drawn(world, HIDDEN, false);
}

#[given("a group of two visible surfaces")]
fn given_group_of_two_surfaces(world: &mut BddWorld) {
    create_set_of_panels(world, LAYER, &HOOD_PANELS[..2]);
}

#[when("I make the group invisible and then visible again")]
fn when_hide_and_show_group(world: &mut BddWorld) {
    set_collection_visible(world, LAYER, false);
    assert_panels_drawn(world, false);
    set_collection_visible(world, LAYER, true);
}

fn assert_panels_drawn(world: &mut BddWorld, drawn: bool) {
    for panel in &HOOD_PANELS[..2] {
        assert_drawn(world, panel, drawn);
    }
}

#[then("both surfaces are drawn")]
fn then_both_surfaces_are_drawn(world: &mut BddWorld) {
    assert_panels_drawn(world, true);
}

#[then("the two surfaces are not drawn")]
fn then_both_surfaces_are_hidden(world: &mut BddWorld) {
    assert_panels_drawn(world, false);
}
