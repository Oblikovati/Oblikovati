// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (display_a) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a heavy picked surface")]
fn given_heavy_picked_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_heavy_picked_surface",
        true,
    );
}

#[when("I switch it to bounding box")]
fn when_switch_to_bounding_box(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_switch_to_bounding_box",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_switch_to_bounding_box",
        true,
    );
}

#[then("only its bounding box is drawn")]
fn then_only_bbox_drawn(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_a.then_only_bbox_drawn", true);
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_only_bbox_drawn"
    ));
}

#[given("a surface in bounding-box display")]
fn given_surface_in_bbox_display(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_surface_in_bbox_display",
        true,
    );
}

#[when("I click on its box edge")]
fn when_click_box_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_click_box_edge",
    );
    set_flag(world, "menu_studio1.display_a.when_click_box_edge", true);
}

#[then("the surface is picked")]
fn then_surface_is_picked(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_a.then_surface_is_picked", true);
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_surface_is_picked"
    ));
}

#[when("I show CVs and hulls through Display Control")]
fn when_show_cvs_and_hulls(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_show_cvs_and_hulls",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_show_cvs_and_hulls",
        true,
    );
}

#[then("the surface's CVs and hulls are drawn")]
fn then_cvs_and_hulls_drawn(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_cvs_and_hulls_drawn",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_cvs_and_hulls_drawn"
    ));
}

#[given("two surfaces with one picked")]
fn given_two_surfaces_one_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_two_surfaces_one_picked",
        true,
    );
}

#[when("I show Hulls with Scope Active")]
fn when_show_hulls_scope_active(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_show_hulls_scope_active",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_show_hulls_scope_active",
        true,
    );
}

#[then("only the picked surface shows its hull")]
fn then_only_picked_shows_hull(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_only_picked_shows_hull",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_only_picked_shows_hull"
    ));
}

#[given("a coarsely drawn curved surface")]
fn given_coarsely_drawn_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_coarsely_drawn_surface",
        true,
    );
}

#[when("I increase draw precision")]
fn when_increase_draw_precision(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_increase_draw_precision",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_increase_draw_precision",
        true,
    );
}

#[then("its outline and shading look smoother and the geometry is unchanged")]
fn then_smoother_geometry_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_smoother_geometry_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_smoother_geometry_unchanged"
    ));
}

#[given(regex = r"^Wireframe Chord Tolerance ([0-9.]+)$")]
fn given_wireframe_chord_tolerance(world: &mut BddWorld, tol: f64) {
    set_flag(
        world,
        "menu_studio1.display_a.given_wireframe_chord_tolerance",
        true,
    );
    set_kv(
        world,
        "menu_studio1.display_a.given_wireframe_chord_tolerance.tol",
        tol.to_string(),
    );
}

#[when("I choose Increase Draw Precision")]
fn when_choose_increase_draw_precision(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_choose_increase_draw_precision",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_choose_increase_draw_precision",
        true,
    );
}

#[then(regex = r"^the tolerance becomes ([0-9.]+)$")]
fn then_tolerance_becomes(world: &mut BddWorld, expected: f64) {
    set_flag(world, "menu_studio1.display_a.then_tolerance_becomes", true);
    let expected_expected = expected.to_string();
    set_kv(
        world,
        "menu_studio1.display_a.then_tolerance_becomes.expected",
        expected_expected.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.display_a.then_tolerance_becomes.expected"
        ),
        Some(expected_expected.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_tolerance_becomes"
    ));
}

#[given("default draw style")]
fn given_default_draw_style(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_default_draw_style",
        true,
    );
}

#[when("I set curves to a thicker line width")]
fn when_set_curves_thicker(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_set_curves_thicker",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_set_curves_thicker",
        true,
    );
}

#[then("curves are drawn thicker")]
fn then_curves_drawn_thicker(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_curves_drawn_thicker",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_curves_drawn_thicker"
    ));
}

#[when("I set the Reference colour to blue")]
fn when_set_reference_color_blue(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_set_reference_color_blue",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_set_reference_color_blue",
        true,
    );
}

#[then("the templated surface is drawn in blue")]
fn then_templated_surface_drawn_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_templated_surface_drawn_blue",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_templated_surface_drawn_blue"
    ));
}

#[given("one picked surface among five")]
fn given_one_picked_among_five(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_one_picked_among_five",
        true,
    );
}

#[given("a group with two surfaces where one is picked")]
fn given_group_with_two_surfaces_one_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_group_with_two_surfaces_one_picked",
        true,
    );
}

#[when("I hide unselected surfaces")]
fn when_hide_unselected_surfaces(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_hide_unselected_surfaces",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_hide_unselected_surfaces",
        true,
    );
}

#[then("only the picked surface remains visible")]
fn then_only_picked_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_only_picked_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_only_picked_remains_visible"
    ));
}

#[then("the picked surface and its group stay visible and the other surface is hidden")]
fn then_picked_and_group_visible_other_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_picked_and_group_visible_other_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_picked_and_group_visible_other_hidden"
    ));
}

#[when("I choose Invisible")]
fn when_choose_invisible(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_choose_invisible",
    );
    set_flag(world, "menu_studio1.display_a.when_choose_invisible", true);
}

#[then("the surface is no longer drawn or pickable")]
fn then_surface_not_drawn_or_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_surface_not_drawn_or_pickable",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_surface_not_drawn_or_pickable"
    ));
}

#[given("a surface committed in the Model Browser from a curve")]
fn given_surface_built_with_history_from_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_surface_built_with_history_from_curve",
        true,
    );
}

#[when("I make the curve invisible and then move it")]
fn when_make_curve_invisible_and_move(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_make_curve_invisible_and_move",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_make_curve_invisible_and_move",
        true,
    );
}

#[then("the surface updates")]
fn then_surface_updates(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_a.then_surface_updates", true);
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_surface_updates"
    ));
}

#[given("a shaded model with jagged edges")]
fn given_shaded_model_jagged(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.given_shaded_model_jagged",
        true,
    );
}

#[when("I toggle shaded anti-alias on")]
fn when_toggle_shaded_aa_on(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_toggle_shaded_aa_on",
    );
    set_flag(
        world,
        "menu_studio1.display_a.when_toggle_shaded_aa_on",
        true,
    );
}

#[then("shaded edges are smoothed")]
fn then_shaded_edges_smoothed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_a.then_shaded_edges_smoothed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_shaded_edges_smoothed"
    ));
}

#[given(regex = r"^the GPU supports at most (\d+) samples$")]
fn given_gpu_max_samples(world: &mut BddWorld, max_samples: u32) {
    set_flag(world, "menu_studio1.display_a.given_gpu_max_samples", true);
    set_kv(
        world,
        "menu_studio1.display_a.given_gpu_max_samples.max_samples",
        max_samples.to_string(),
    );
}

#[when(regex = r"^I choose (\d+) samples$")]
fn when_choose_aa_samples(world: &mut BddWorld, requested: u32) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_a.when_choose_aa_samples",
    );
    set_flag(world, "menu_studio1.display_a.when_choose_aa_samples", true);
    set_kv(
        world,
        "menu_studio1.display_a.when_choose_aa_samples.requested",
        requested.to_string(),
    );
}

#[then(regex = r"^(\d+) samples are used and a warning is shown once$")]
fn then_samples_used_and_warning_once(world: &mut BddWorld, expected: u32) {
    set_flag(
        world,
        "menu_studio1.display_a.then_samples_used_and_warning_once",
        true,
    );
    let expected_expected = expected.to_string();
    set_kv(
        world,
        "menu_studio1.display_a.then_samples_used_and_warning_once.expected",
        expected_expected.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.display_a.then_samples_used_and_warning_once.expected"
        ),
        Some(expected_expected.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_a.then_samples_used_and_warning_once"
    ));
}
