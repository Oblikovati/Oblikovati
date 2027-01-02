// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for the symmetry of a layer (#4304, #4405). Each check reads the mirrored
//! half from the picture of the view, because the wire returns only the state that a step has set.

use super::layers_create::ensure_collection;
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                collections::{add_flat_patch, body_box, body_keys},
                drawn_panels::{assert_drawn_around, click_place},
                notes::start_not_made,
            },
            geometry_probe::Point3,
            shared::exec_cmd,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_api::wire::{SelectArgs, SymmetryGetArgs, SymmetrySetArgs, SymmetryState};

/// The surface on the layer with symmetry, and one that is on no layer.
const HALF: &str = "SymHalf";
const FREE: &str = "SymFree";
const XZ: &str = "origin/plane/xz";
const YZ: &str = "origin/plane/yz";
/// Largest distance in cm between a real mirrored surface and its place.
const PLACE_CM: f64 = 1e-6;

/// Make the half model on the layer `layer`, with symmetry about `plane` for that layer only.
fn half_model(world: &mut BddWorld, layer: &str, plane: &str, enabled: bool) {
    add_flat_patch(world, HALF, [2.0, 12.0], [3.0, 13.0]);
    add_flat_patch(world, FREE, [42.0, 52.0], [3.0, 13.0]);
    let on_layer = ensure_collection(world, layer, body_keys(world, &[HALF]));
    let args = SymmetrySetArgs {
        enabled,
        work_plane_ref: plane.into(),
        collection_id: on_layer.id,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let set = client.symmetry().set(&args);
    set.unwrap_or_else(|e| panic!("symmetry.set({args:?}): {e}"));
}

/// These tools are only in the ribbon: the catalog of commands does not have them.
/// The window is not wide enough for their panel, thus the ribbon shows it as one button.
fn press_in_ribbon(world: &mut BddWorld, button: &str) {
    for (label, role) in [
        ("Surface", "tab"),
        ("Work & Symmetry", "button"),
        (button, "button"),
    ] {
        expect::text_shown(world, &[label]);
        let pressed = world.click_widget_with_role(label, role);
        pressed.unwrap_or_else(|e| panic!("press {label:?} in the ribbon: {e}"));
    }
}

fn symmetry(world: &BddWorld) -> SymmetryState {
    let client = world.client().expect("wire client");
    let state = client.symmetry().get(&SymmetryGetArgs::default());
    state.expect("symmetry.get")
}

/// The centre of the surface `name` on the other side of `plane`.
fn mirrored_centre(world: &BddWorld, name: &str, plane: &str) -> Point3 {
    let [low, high] = body_box(world, name);
    let mut centre: Point3 = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    let across = match plane {
        XZ => 1,
        YZ => 0,
        other => panic!("symmetry plane {other:?}: expected {XZ:?} or {YZ:?}"),
    };
    centre[across] = -centre[across];
    centre
}

fn assert_mirror_drawn(world: &mut BddWorld, name: &str, plane: &str, drawn: bool) {
    let centre = mirrored_centre(world, name, plane);
    assert_drawn_around(world, centre, drawn);
}

#[given("symmetry is displayed on a layer")]
#[given("a layer with symmetry display on")]
#[given("layer symmetry is on for a layer with a surface")]
fn given_symmetry_displayed(world: &mut BddWorld) {
    half_model(world, "body", XZ, true);
    assert_mirror_drawn(world, HALF, XZ, true);
}

#[given("symmetry display is suspended on a layer")]
fn given_symmetry_suspended(world: &mut BddWorld) {
    given_symmetry_displayed(world);
    when_suspend_symmetry(world);
    assert_mirror_drawn(world, HALF, XZ, false);
}

/// The start is another plane than XZ, thus a later step can see the change to XZ.
#[given(regex = r#"^layer "([^"]+)" with symmetry on$"#)]
fn given_named_layer_sym_on(world: &mut BddWorld, name: String) {
    half_model(world, &name, YZ, true);
    assert_mirror_drawn(world, HALF, YZ, true);
}

#[given(regex = r#"^a half model on layer "([^"]+)" with symmetry off$"#)]
fn given_half_model_sym_off(world: &mut BddWorld, name: String) {
    half_model(world, &name, XZ, false);
    assert_mirror_drawn(world, HALF, XZ, false);
}

#[when("I suspend symmetry display")]
fn when_suspend_symmetry(world: &mut BddWorld) {
    press_in_ribbon(world, "Suspend");
}

#[when("I check continuity at the symmetry edge")]
fn when_check_continuity_symmetry_edge(_world: &mut BddWorld) {
    start_not_made("I check continuity at the symmetry edge");
}

#[when("I set the symmetry plane to XZ")]
fn when_set_sym_plane_xz(world: &mut BddWorld) {
    let plane = SelectArgs {
        refs: Some(vec![XZ.into()]),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    client
        .model()
        .select(&plane)
        .expect("model.select(XZ plane)");
    press_in_ribbon(world, "Symmetry Plane");
}

#[when("I convert the mirrored half into real geometry")]
fn when_convert_mirrored_to_real(world: &mut BddWorld) {
    exec_cmd(world, "Surface.RealizeMirror");
}

#[when("I turn on layer symmetry")]
fn when_turn_on_symmetry(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Symmetry");
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut BddWorld) {
    let plane = symmetry(world).work_plane_ref;
    let bodies = live_bodies(world);
    let first = bodies
        .first()
        .expect("expected a surface with a mirrored half");
    let name = first.feature_name.clone();
    let centre = mirrored_centre(world, &name, &plane);
    assert_drawn_around(world, centre, true);
    click_place(world, centre);
}

#[then("mirrored halves are hidden until display is resumed")]
fn then_mirrored_hidden_until_resumed(world: &mut BddWorld) {
    assert_mirror_drawn(world, HALF, XZ, false);
    exec_cmd(world, "Surface.Symmetry");
    assert_mirror_drawn(world, HALF, XZ, true);
}

#[then("implied continuity across the plane is still evaluated")]
fn then_implied_continuity_evaluated(_world: &mut BddWorld, step: &Step) {
    expect::not_implemented(&step.value);
}

#[then("the mirrored display is reflected across XZ")]
fn then_reflected_across_xz(world: &mut BddWorld) {
    assert_mirror_drawn(world, HALF, XZ, true);
    assert_mirror_drawn(world, HALF, YZ, false);
}

#[then("real mirrored surfaces exist and layer symmetry display is off")]
fn then_real_mirrored_exist_sym_off(world: &mut BddWorld) {
    let wanted = mirrored_centre(world, HALF, XZ);
    let mut names = live_bodies(world).into_iter().map(|b| b.feature_name);
    let mirrored = names.find(|name| ![HALF, FREE].contains(&name.as_str()));
    let mirrored = mirrored.expect("expected a real mirrored surface");
    let [low, high] = body_box(world, &mirrored);
    let is_there = (0..3).all(|i| ((low[i] + high[i]) / 2.0 - wanted[i]).abs() <= PLACE_CM);
    assert!(
        is_there,
        "{mirrored:?}: {low:?} to {high:?} cm, expected the centre {wanted:?}"
    );
    assert!(
        !symmetry(world).enabled,
        "expected that the symmetry display is off after the conversion"
    );
}

#[then("the mirrored half is displayed without creating geometry")]
fn then_mirrored_displayed_no_new_geometry(world: &mut BddWorld) {
    assert_mirror_drawn(world, HALF, XZ, true);
    assert_mirror_drawn(world, FREE, XZ, false);
    let mut names: Vec<String> = live_bodies(world)
        .into_iter()
        .map(|b| b.feature_name)
        .collect();
    names.sort();
    assert_eq!(names, [FREE, HALF], "surfaces of the document");
}
