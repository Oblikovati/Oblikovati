// SPDX-License-Identifier: GPL-2.0-only
//! Templates: objects that the view draws as reference and that Pick Object does not pick. Their
//! state must survive a save and a reopen of the document (#4405).

use super::{
    super::{
        domain_checks::{create_keypoint_line, save_close_and_reopen_active_part},
        drawn_marks::{assert_marks, remember_places},
        geometry_probe::{Point3, feature_body},
        nav_pick::view_pick::{assert_reported, click_shown, pick_all, pick_place_with},
        shared::start_named_tool,
    },
    collections::{body_box, create_collection, find_collection},
    drawn_panels::{click_place, look_down_at},
    notes::{recall, remember},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::BodySetVisibleArgs;

/// A curve along X, and its middle in cm.
type Line = (&'static str, Point3);

const FIRST: Line = ("TemplateCurve", [5.0, 5.0, 0.0]);
const SECOND: Line = ("NormalCurve", [5.0, 15.0, 0.0]);
/// The binding of "a picked surface" in `shared_steps.rs` makes this surface.
const PICKED: &str = "Srf1";
const LAYER: &str = "TemplateLayer";
const TEMPLATE: &str = "Template";
const PICK_NOTHING: &str = "Pick Nothing";

fn add_line(world: &mut BddWorld, (name, at): Line) {
    let [x, y, z] = at;
    create_keypoint_line(world, name, [x - 5.0, y, z], [x + 5.0, y, z]);
    remember_places(world, name, &[at]);
}

fn make_template(world: &mut BddWorld, (name, at): Line) {
    look_down_at(world, at);
    click_place(world, at);
    assert_reported(world, &[name]);
    start_named_tool(world, TEMPLATE);
}

/// The kept picture has the usual colour of a curve that is not picked.
fn assert_template(world: &mut BddWorld, (name, at): Line) {
    pick_place_with(world, "Pick Object", at);
    assert_reported(world, &[]);
    assert_marks(world, name, &[at], true);
    pick_place_with(world, "Pick Template", at);
    assert_reported(world, &[name]);
}

fn set_curve_visible(world: &mut BddWorld, name: &str, visible: bool) {
    let args = BodySetVisibleArgs {
        body_index: feature_body(world, name).index,
        visible,
    };
    let client = world.client().expect("wire client");
    let reply = client.body().set_visible(&args);
    reply.unwrap_or_else(|e| panic!("body.setVisible({args:?}): {e}"));
}

#[given("a templated curve and a normal curve")]
fn given_templated_and_normal_curve(world: &mut BddWorld) {
    add_line(world, FIRST);
    add_line(world, SECOND);
    make_template(world, FIRST);
}

#[then("the first curve is templated")]
fn then_first_curve_is_templated(world: &mut BddWorld) {
    assert_template(world, FIRST);
}

#[then("the second curve is normal")]
fn then_second_curve_is_normal(world: &mut BddWorld) {
    let (name, at) = SECOND;
    // Pick Template adds to the selection, and the first curve is picked.
    start_named_tool(world, PICK_NOTHING);
    pick_place_with(world, "Pick Template", at);
    assert_reported(world, &[]);
    assert_marks(world, name, &[at], false);
    pick_place_with(world, "Pick Object", at);
    assert_reported(world, &[name]);
}

#[given("a curve that is templated and invisible")]
fn given_templated_invisible_curve(world: &mut BddWorld) {
    add_line(world, FIRST);
    make_template(world, FIRST);
    set_curve_visible(world, FIRST.0, false);
}

#[when("I save the document, reopen it and make the curve visible")]
fn when_reopen_and_show_curve(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    let is_visible = feature_body(world, FIRST.0).visible;
    assert!(!is_visible, "expected a hidden curve after the reopen");
    set_curve_visible(world, FIRST.0, true);
}

#[then("the curve is drawn as reference and is still templated")]
fn then_curve_is_drawn_as_reference(world: &mut BddWorld) {
    assert_template(world, FIRST);
}

fn middle_of_picked(world: &BddWorld) -> Point3 {
    let [low, high] = body_box(world, PICKED);
    std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0)
}

#[when("I template it and then make it normal again")]
fn when_template_and_make_normal(world: &mut BddWorld) {
    let key = feature_body(world, PICKED).key;
    create_collection(world, LAYER, None, Some(vec![key]));
    remember(world, "template-box", &body_box(world, PICKED).concat());
    let at = middle_of_picked(world);
    // The kept picture has the colour of a surface that is not picked.
    start_named_tool(world, PICK_NOTHING);
    assert_reported(world, &[]);
    remember_places(world, PICKED, &[at]);
    pick_all(world, &[PICKED]);
    start_named_tool(world, TEMPLATE);
    assert_marks(world, PICKED, &[at], true);
    pick_all(world, &[PICKED]);
    start_named_tool(world, TEMPLATE);
}

/// The surface is found by its name.
#[then("the surface has the same geometry, name and layer as before")]
fn then_surface_is_as_before(world: &mut BddWorld) {
    let shape = body_box(world, PICKED).concat();
    assert_eq!(shape, recall(world, "template-box"), "box of {PICKED:?}");
    let key = feature_body(world, PICKED).key;
    let members = find_collection(world, LAYER).body_keys;
    assert_eq!(members, Some(vec![key]), "members of {LAYER:?}");
    let at = middle_of_picked(world);
    assert_marks(world, PICKED, &[at], false);
    start_named_tool(world, "Pick Object");
    click_shown(world, PICKED);
    assert_reported(world, &[PICKED]);
}
