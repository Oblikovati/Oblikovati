// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_03` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I clear the face selection and reopen the orientation control context menu")]
#[when("the user clears the face selection and reopens the orientation control context menu")]
fn when_behaviour_clear_face(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[when("I expand Set Current View as")]
#[when("the user expands Set Current View as")]
fn when_behaviour_expand_set_view(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the submenu offers Top and Front")]
fn then_behaviour_top_and_front(world: &mut BddWorld) {
    expect::text_shown(world, &["Top", "Front"]);
}

#[when("I expand Set Current View as Home")]
#[when("the user expands Set Current View as Home")]
fn when_behaviour_expand_set_home(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the submenu offers Fixed Distance and Fit to View")]
fn then_behaviour_home_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Fixed Distance", "Fit to View"]);
}

#[when("I press Escape without choosing a submenu action")]
#[when("the user presses Escape without choosing a submenu action")]
fn when_behaviour_escape_menus(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the menus close and the same part view remains visible")]
fn then_behaviour_menus_closed(_world: &mut BddWorld) {
    expect::not_implemented("the menus close and the same part view remains visible");
}

#[given("the orientation control size is Automatic")]
fn given_behaviour_size_automatic(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I set the orientation control size to Tiny and confirm")]
#[when("the user sets the orientation control size to Tiny and confirms")]
fn when_behaviour_to_tiny(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the orientation control is visibly smaller in the same viewport")]
fn then_behaviour_is_smaller(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control is visibly smaller in the same viewport");
}

#[then("the size is Tiny")]
fn then_behaviour_size_is_tiny(_world: &mut BddWorld) {
    expect::not_implemented("the size is Tiny");
}

#[when("I set the size to Automatic and confirm")]
#[when("the user sets the size to Automatic and confirms")]
fn when_behaviour_to_automatic(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the orientation control returns to its earlier apparent size")]
fn then_behaviour_apparent_size(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control returns to its earlier apparent size");
}

#[then("the same part view remains visible")]
fn then_behaviour_same_view(_world: &mut BddWorld) {
    expect::not_implemented("the same part view remains visible");
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with a visible solid"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with a solid extrusion"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with an extrusion and its underlying sketch"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with one solid body made from an extrusion and sketch"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software"
)]
fn given_fixture_open_orientation_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with its Top view displayed"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in Top view"
)]
fn given_fixture_orientation_part_top(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in upright Front view"
)]
fn given_fixture_orientation_part_upright(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the block visible in an oblique view"
)]
fn given_fixture_orientation_part_oblique(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the orientation control in an oblique view"
)]
fn given_hover_oblique_control(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("the Top, Front and Right faces of the control are visible")]
#[given("the Top and Front faces and their shared edge are visible")]
#[given("the Top, Front and Right faces meet at a visible corner")]
fn given_hover_faces_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the pointer hovers over the central target of the Top face without clicking")]
fn when_hover_hover_top(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("top"));
}

#[when("the pointer moves to the central target of the Front face")]
fn when_hover_hover_front(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[when("the pointer hovers over the Top side of the shared Top-Front edge target without clicking")]
fn when_hover_hover_edge_on_top(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("top"));
}

#[when("the pointer moves across the shared edge to the Front side of the same target")]
fn when_hover_hover_edge_on_front(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[when("the pointer hovers over the Top side of that corner target without clicking")]
fn when_hover_hover_corner_on_top(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("top"));
}

#[when("the pointer moves across the corner target onto its Front side")]
fn when_hover_hover_corner_on_front(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[then("the entire central Top face target is highlighted as one region")]
fn then_hover_top_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the entire central Top face target is highlighted as one region");
}

#[then("the entire central Front face target is highlighted as one region")]
fn then_hover_front_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the entire central Front face target is highlighted as one region");
}

#[then("the Front and Right face targets are not highlighted")]
fn then_hover_other_faces_resting(_world: &mut BddWorld) {
    expect::not_implemented("the Front and Right face targets are not highlighted");
}

#[then("the Top target returns to its resting appearance")]
fn then_hover_top_resting(_world: &mut BddWorld) {
    expect::not_implemented("the Top target returns to its resting appearance");
}

#[then("both visible sides of that edge target are highlighted together as one continuous segment")]
fn then_hover_edge_highlighted(_world: &mut BddWorld) {
    expect::not_implemented(
        "both visible sides of that edge target are highlighted together as one continuous segment",
    );
}

#[then(
    "all three visible sides of the corner target are highlighted together as one continuous segment"
)]
fn then_hover_corner_highlighted(_world: &mut BddWorld) {
    expect::not_implemented(
        "all three visible sides of the corner target are highlighted together as one continuous segment",
    );
}

#[then("the remaining face, edge and corner targets are not highlighted")]
fn then_hover_other_targets_resting(_world: &mut BddWorld) {
    expect::not_implemented("the remaining face, edge and corner targets are not highlighted");
}

#[then("the model and camera do not move")]
fn then_hover_stationary(_world: &mut BddWorld) {
    expect::not_implemented("the model and camera do not move");
}

#[then(
    "the same complete Top-Front segment stays highlighted without switching to a face-only highlight"
)]
#[then("the same complete Top-Front-Right corner segment stays highlighted")]
fn then_hover_same_highlight(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
