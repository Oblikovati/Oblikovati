// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_03` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I clear the face selection and reopen the orientation control context menu")]
#[when("the user clears the face selection and reopens the orientation control context menu")]
fn when_behaviour_clear_face(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.clear_face");
}

#[when("I expand Set Current View as")]
#[when("the user expands Set Current View as")]
fn when_behaviour_expand_set_view(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.expand_set_view");
}

#[then("the submenu offers Top and Front")]
fn then_behaviour_top_and_front(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.top_and_front");
}

#[when("I expand Set Current View as Home")]
#[when("the user expands Set Current View as Home")]
fn when_behaviour_expand_set_home(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.expand_set_home");
}

#[then("the submenu offers Fixed Distance and Fit to View")]
fn then_behaviour_home_rows(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.home_rows");
}

#[when("I press Escape without choosing a submenu action")]
#[when("the user presses Escape without choosing a submenu action")]
fn when_behaviour_escape_menus(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.escape_menus");
}

#[then("the menus close and the same part view remains visible")]
fn then_behaviour_menus_closed(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.menus_closed");
}

#[given("the orientation control size is Automatic")]
fn given_behaviour_size_automatic(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.size_automatic");
}

#[when("I set the orientation control size to Tiny and confirm")]
#[when("the user sets the orientation control size to Tiny and confirms")]
fn when_behaviour_to_tiny(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.to_tiny");
}

#[then("the orientation control is visibly smaller in the same viewport")]
fn then_behaviour_is_smaller(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.is_smaller");
}

#[then("the size is Tiny")]
fn then_behaviour_size_is_tiny(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.size_is_tiny");
}

#[when("I set the size to Automatic and confirm")]
#[when("the user sets the size to Automatic and confirms")]
fn when_behaviour_to_automatic(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.to_automatic");
}

#[then("the orientation control returns to its earlier apparent size")]
fn then_behaviour_apparent_size(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.apparent_size");
}

#[then("the same part view remains visible")]
fn then_behaviour_same_view(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.same_view");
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
    step_op(
        world,
        "viewport_orientation",
        "fixture.open_orientation_part",
    );
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with its Top view displayed"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in Top view"
)]
fn given_fixture_orientation_part_top(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "fixture.orientation_part_top",
    );
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in upright Front view"
)]
fn given_fixture_orientation_part_upright(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "fixture.orientation_part_upright",
    );
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the block visible in an oblique view"
)]
fn given_fixture_orientation_part_oblique(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "fixture.orientation_part_oblique",
    );
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the orientation control in an oblique view"
)]
fn given_hover_oblique_control(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.oblique_control");
}

#[given("the Top, Front and Right faces of the control are visible")]
#[given("the Top and Front faces and their shared edge are visible")]
#[given("the Top, Front and Right faces meet at a visible corner")]
fn given_hover_faces_visible(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.faces_visible");
}

#[when("the pointer hovers over the central target of the Top face without clicking")]
fn when_hover_hover_top(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.hover_top");
}

#[when("the pointer moves to the central target of the Front face")]
fn when_hover_hover_front(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.hover_front");
}

#[when("the pointer hovers over the Top side of the shared Top-Front edge target without clicking")]
fn when_hover_hover_edge_on_top(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.hover_edge_on_top");
}

#[when("the pointer moves across the shared edge to the Front side of the same target")]
fn when_hover_hover_edge_on_front(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.hover_edge_on_front");
}

#[when("the pointer hovers over the Top side of that corner target without clicking")]
fn when_hover_hover_corner_on_top(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.hover_corner_on_top");
}

#[when("the pointer moves across the corner target onto its Front side")]
fn when_hover_hover_corner_on_front(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.hover_corner_on_front");
}

#[then("the entire central Top face target is highlighted as one region")]
fn then_hover_top_highlighted(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.top_highlighted");
}

#[then("the entire central Front face target is highlighted as one region")]
fn then_hover_front_highlighted(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.front_highlighted");
}

#[then("the Front and Right face targets are not highlighted")]
fn then_hover_other_faces_resting(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.other_faces_resting");
}

#[then("the Top target returns to its resting appearance")]
fn then_hover_top_resting(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.top_resting");
}

#[then("both visible sides of that edge target are highlighted together as one continuous segment")]
fn then_hover_edge_highlighted(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.edge_highlighted");
}

#[then(
    "all three visible sides of the corner target are highlighted together as one continuous segment"
)]
fn then_hover_corner_highlighted(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.corner_highlighted");
}

#[then("the remaining face, edge and corner targets are not highlighted")]
fn then_hover_other_targets_resting(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.other_targets_resting");
}

#[then("the model and camera do not move")]
fn then_hover_stationary(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.stationary");
}

#[then(
    "the same complete Top-Front segment stays highlighted without switching to a face-only highlight"
)]
#[then("the same complete Top-Front-Right corner segment stays highlighted")]
fn then_hover_same_highlight(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.same_highlight");
}
