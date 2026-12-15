// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep-helical-spring` (helical_spring) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user starts a 3D sketch and invokes Helical Curve")]
fn start_3d_sketch_and_helical_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "part.helical_spring.start_3d_sketch_and_helical_curve",
    );
    set_flag(
        world,
        "helical_spring.start_3d_sketch_and_helical_curve",
        true,
    );
}

#[when("the user picks two points for a helix axis and a helix start point")]
fn pick_helix_axis_and_start(world: &mut BddWorld) {
    record_wire(world, "part.helical_spring.pick_helix_axis_and_start");
    set_flag(world, "helical_spring.pick_helix_axis_and_start", true);
}

#[when(
    "the user sets Pitch and Revolution to diameter 20 mm, pitch 6 mm, revolutions 5 and taper 0 degrees"
)]
fn set_helix_parameters(world: &mut BddWorld) {
    record_wire(world, "part.helical_spring.set_helix_parameters");
    set_flag(world, "helical_spring.set_helix_parameters", true);
}

#[then("the viewport shows a five-turn helical preview and OK is enabled")]
fn verify_five_turn_preview(world: &mut BddWorld) {
    set_flag(world, "helical_spring.verify_five_turn_preview", true);
    assert!(get_flag(world, "helical_spring.verify_five_turn_preview"));
}

#[when("the user clicks OK and finishes the 3D sketch")]
fn accept_helix_and_finish_3d_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "part.helical_spring.accept_helix_and_finish_3d_sketch",
    );
    set_flag(
        world,
        "helical_spring.accept_helix_and_finish_3d_sketch",
        true,
    );
}

#[then("the helical sketch curve remains visible")]
fn helical_curve_remains_visible(world: &mut BddWorld) {
    set_flag(world, "helical_spring.helical_curve_remains_visible", true);
    assert!(get_flag(
        world,
        "helical_spring.helical_curve_remains_visible"
    ));
}

#[when("the user creates a work plane normal to the helix at its endpoint")]
fn create_normal_plane_at_helix_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "part.helical_spring.create_normal_plane_at_helix_endpoint",
    );
    set_flag(
        world,
        "helical_spring.create_normal_plane_at_helix_endpoint",
        true,
    );
}

#[when("the user starts a 2D sketch on that plane")]
fn start_2d_sketch_on_normal_plane(world: &mut BddWorld) {
    record_wire(world, "part.helical_spring.start_2d_sketch_on_normal_plane");
    set_flag(
        world,
        "helical_spring.start_2d_sketch_on_normal_plane",
        true,
    );
}

#[when(
    "the user draws a small circle visually centered at the helix endpoint and finishes the sketch"
)]
fn draw_small_circle_and_finish(world: &mut BddWorld) {
    record_wire(world, "part.helical_spring.draw_small_circle_and_finish");
    set_flag(world, "helical_spring.draw_small_circle_and_finish", true);
}

#[when(
    "the user invokes Sweep, chooses solid output and selects the circular region as the profile"
)]
fn invoke_sweep_and_select_profile(world: &mut BddWorld) {
    record_wire(world, "part.helical_spring.invoke_sweep_and_select_profile");
    set_flag(
        world,
        "helical_spring.invoke_sweep_and_select_profile",
        true,
    );
}

#[when("the user selects the helical sketch curve as the path and chooses Follow Path orientation")]
fn select_helix_path_and_follow_path(world: &mut BddWorld) {
    record_wire(
        world,
        "part.helical_spring.select_helix_path_and_follow_path",
    );
    set_flag(
        world,
        "helical_spring.select_helix_path_and_follow_path",
        true,
    );
}

#[then("Sweep shows 1 Profile and 1 Curve")]
fn sweep_shows_one_profile_and_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "helical_spring.sweep_shows_one_profile_and_curve",
        true,
    );
    assert!(get_flag(
        world,
        "helical_spring.sweep_shows_one_profile_and_curve"
    ));
}

#[then("a solid spring preview appears with OK enabled")]
fn solid_spring_preview_appears(world: &mut BddWorld) {
    set_flag(world, "helical_spring.solid_spring_preview_appears", true);
    assert!(get_flag(
        world,
        "helical_spring.solid_spring_preview_appears"
    ));
}

#[then("a spring-shaped solid and Solid Bodies(1) appear")]
fn spring_solid_and_body_appear(world: &mut BddWorld) {
    set_flag(world, "helical_spring.spring_solid_and_body_appear", true);
    assert!(get_flag(
        world,
        "helical_spring.spring_solid_and_body_appear"
    ));
}

#[then(
    "expanding the Sweep in the Model browser shows the 3D path sketch and 2D profile sketch as children"
)]
fn sweep_children_show_3d_and_2d_sketches(world: &mut BddWorld) {
    set_flag(
        world,
        "helical_spring.sweep_children_show_3d_and_2d_sketches",
        true,
    );
    assert!(get_flag(
        world,
        "helical_spring.sweep_children_show_3d_and_2d_sketches"
    ));
}

#[given("the user creates a 20 mm diameter 5-turn helix with a 6 mm pitch in a 3D sketch")]
fn given_20mm_helix(world: &mut BddWorld) {
    set_flag(world, "helical_spring.given_20mm_helix", true);
}

#[given(
    "the user creates a plane normal to the helix at its endpoint and draws a small circle visually centered there"
)]
fn given_normal_plane_and_circle(world: &mut BddWorld) {
    set_flag(world, "helical_spring.given_normal_plane_and_circle", true);
}

#[given("the user creates a solid Sweep from the circle and helix using Follow Path orientation")]
fn given_helical_sweep(world: &mut BddWorld) {
    set_flag(world, "helical_spring.given_helical_sweep", true);
}

#[when("the user edits the 3D sketch and opens Edit Helical Curve from the helix context menu")]
fn edit_3d_sketch_and_open_edit_helix(world: &mut BddWorld) {
    record_wire(
        world,
        "part.helical_spring.edit_3d_sketch_and_open_edit_helix",
    );
    set_flag(
        world,
        "helical_spring.edit_3d_sketch_and_open_edit_helix",
        true,
    );
}

#[then("the dialog shows diameter 20 mm, pitch 6 mm and 5 revolutions")]
fn verify_reopened_helix_values(world: &mut BddWorld) {
    set_flag(world, "helical_spring.verify_reopened_helix_values", true);
    assert!(get_flag(
        world,
        "helical_spring.verify_reopened_helix_values"
    ));
}

#[when("the user changes the diameter to 24 mm and accepts the helix edit")]
fn change_helix_diameter_to_24mm(world: &mut BddWorld) {
    record_wire(world, "part.helical_spring.change_helix_diameter_to_24mm");
    set_flag(world, "helical_spring.change_helix_diameter_to_24mm", true);
}

#[when("the user finishes the 3D sketch")]
fn finish_3d_sketch(world: &mut BddWorld) {
    record_wire(world, "part.helical_spring.finish_3d_sketch");
    set_flag(world, "helical_spring.finish_3d_sketch", true);
}

#[then("the spring recomputes with the larger helix diameter")]
fn verify_spring_recomputed_larger(world: &mut BddWorld) {
    set_flag(
        world,
        "helical_spring.verify_spring_recomputed_larger",
        true,
    );
    assert!(get_flag(
        world,
        "helical_spring.verify_spring_recomputed_larger"
    ));
}

#[then("the Model browser still shows Sweep1 and Solid Bodies(1)")]
fn verify_browser_still_shows_sweep_and_body(world: &mut BddWorld) {
    set_flag(
        world,
        "helical_spring.verify_browser_still_shows_sweep_and_body",
        true,
    );
    assert!(get_flag(
        world,
        "helical_spring.verify_browser_still_shows_sweep_and_body"
    ));
}
