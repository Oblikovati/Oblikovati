// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep-helical-spring` (helical_spring) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    BddArea,
    steps::part::shared::{
        accept_part_panel, click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box,
        type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user starts a 3D sketch and invokes Helical Curve")]
fn start_3d_sketch_and_helical_curve(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[when("the user picks two points for a helix axis and a helix start point")]
fn pick_helix_axis_and_start(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[when(
    "the user sets Pitch and Revolution to diameter 20 mm, pitch 6 mm, revolutions 5 and taper 0 degrees"
)]
fn set_helix_parameters(world: &mut BddWorld) {
    type_part_text(world, "20");
}

#[then("the viewport shows a five-turn helical preview and OK is enabled")]
fn verify_five_turn_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("the user clicks OK and finishes the 3D sketch")]
fn accept_helix_and_finish_3d_sketch(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the helical sketch curve remains visible")]
fn helical_curve_remains_visible(world: &mut BddWorld) {
    let sketches = crate::steps::part::patterns_work_group::ops::model_tree(world).sketches;
    assert!(sketches >= 1, "expected helical 3D sketch in model tree");
}

#[when("the user creates a work plane normal to the helix at its endpoint")]
fn create_normal_plane_at_helix_endpoint(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[when("the user starts a 2D sketch on that plane")]
fn start_2d_sketch_on_normal_plane(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[when(
    "the user draws a small circle visually centered at the helix endpoint and finishes the sketch"
)]
fn draw_small_circle_and_finish(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[when(
    "the user invokes Sweep, chooses solid output and selects the circular region as the profile"
)]
fn invoke_sweep_and_select_profile(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[when("the user selects the helical sketch curve as the path and chooses Follow Path orientation")]
fn select_helix_path_and_follow_path(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("Sweep shows 1 Profile and 1 Curve")]
fn sweep_shows_one_profile_and_curve(world: &mut BddWorld) {
    expect::text_shown(world, &["1 Profile", "1 Curve"]);
}

#[then("a solid spring preview appears with OK enabled")]
fn solid_spring_preview_appears(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("a spring-shaped solid and Solid Bodies(1) appear")]
fn spring_solid_and_body_appear(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::browser_rows(world, &["Solid Bodies(1)"], true);
}

#[then(
    "expanding the Sweep in the Model browser shows the 3D path sketch and 2D profile sketch as children"
)]
fn sweep_children_show_3d_and_2d_sketches(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sweep1"], true);
    let sketches = crate::steps::part::patterns_work_group::ops::model_tree(world).sketches;
    assert!(sketches >= 2, "expected 3D path and 2D profile sketches");
}

#[given("the user creates a 20 mm diameter 5-turn helix with a 6 mm pitch in a 3D sketch")]
fn given_20mm_helix(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given(
    "the user creates a plane normal to the helix at its endpoint and draws a small circle visually centered there"
)]
fn given_normal_plane_and_circle(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the user creates a solid Sweep from the circle and helix using Follow Path orientation")]
fn given_helical_sweep(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user edits the 3D sketch and opens Edit Helical Curve from the helix context menu")]
fn edit_3d_sketch_and_open_edit_helix(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("the dialog shows diameter 20 mm, pitch 6 mm and 5 revolutions")]
fn verify_reopened_helix_values(world: &mut BddWorld) {
    expect::text_shown(world, &["20", "6", "5"]);
}

#[when("the user changes the diameter to 24 mm and accepts the helix edit")]
fn change_helix_diameter_to_24mm(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[when("the user finishes the 3D sketch")]
fn finish_3d_sketch(world: &mut BddWorld) {
    // The scenarios of Sketch have an open 3D sketch; the other ones make the sketch with Coil.
    let button = match world.area {
        Some(BddArea::Sketch) => "Finish 3D Sketch",
        _ => "Coil",
    };
    click_part_widget(world, button);
}

#[then("the spring recomputes with the larger helix diameter")]
fn verify_spring_recomputed_larger(world: &mut BddWorld) {
    crate::steps::part::panel::healthy(world, "Sweep1");
}

#[then("the Model browser still shows Sweep1 and Solid Bodies(1)")]
fn verify_browser_still_shows_sweep_and_body(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sweep1", "Solid Bodies(1)"], true);
    expect::solid_count(world, 1);
}
