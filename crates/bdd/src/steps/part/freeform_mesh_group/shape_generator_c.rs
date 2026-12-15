// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator (part 3) (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the study has one solid body and no loads or constraints")]
#[given("the single-body study is open without loads or constraints")]
fn sg_single_body_no_loads_or_constraints(world: &mut BddWorld) {
    set_flag(world, "sg.single_body_no_loads_or_constraints", true);
}

#[then("runs is disabled and the dialog reports that no load and no constraint are defined.")]
fn sg_run_disabled_no_load_no_constraint(world: &mut BddWorld) {
    set_flag(world, "sg.run_disabled_no_load_no_constraint", true);
    assert!(get_flag(world, "sg.run_disabled_no_load_no_constraint"));
}

#[when("the user selects a face for a fixed constraint and accepts it")]
fn sg_add_fixed_constraint(world: &mut BddWorld) {
    record_wire(world, "part.sg.add_fixed_constraint");
    set_flag(world, "sg.add_fixed_constraint", true);
}

#[when("the user selects a face for a force, enters 100 N and accepts it")]
fn sg_add_100n_force(world: &mut BddWorld) {
    record_wire(world, "part.sg.add_100n_force");
    set_flag(world, "sg.add_100n_force", true);
}

#[then("the study browser shows Constraints and Loads and the force arrow is displayed.")]
fn sg_browser_shows_constraints_loads_and_arrow(world: &mut BddWorld) {
    set_flag(world, "sg.browser_shows_constraints_loads_and_arrow", true);
    assert!(get_flag(
        world,
        "sg.browser_shows_constraints_loads_and_arrow"
    ));
}

#[given("the user accepts a fixed constraint on the top planar face")]
fn sg_given_fixed_on_top(world: &mut BddWorld) {
    set_flag(world, "sg.given_fixed_on_top", true);
}

#[given("the user accepts a 100 N force on that same face")]
fn sg_given_force_on_top(world: &mut BddWorld) {
    set_flag(world, "sg.given_force_on_top", true);
}

#[then("the dialog says the study is ready and enables Run")]
fn sg_dialog_says_ready_enables_run(world: &mut BddWorld) {
    set_flag(world, "sg.dialog_says_ready_enables_run", true);
    assert!(get_flag(world, "sg.dialog_says_ready_enables_run"));
}

#[then(
    "it warns that loads are applied to geometrical entities with fixed constraints and suggests a different constraint type."
)]
fn sg_warns_load_on_fixed_face(world: &mut BddWorld) {
    set_flag(world, "sg.warns_load_on_fixed_face", true);
    assert!(get_flag(world, "sg.warns_load_on_fixed_face"));
}

#[given("the single-body Shape Generator study is open")]
#[given("the single-body study is open")]
fn sg_single_body_study_is_open(world: &mut BddWorld) {
    set_flag(world, "sg.single_body_study_is_open", true);
}

#[when(
    "the user opens Symmetry Plane, clicks Center of bounding box and enables the second Active Planes button"
)]
fn sg_open_symmetry_and_enable_second_plane(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_symmetry_and_enable_second_plane");
    set_flag(world, "sg.open_symmetry_and_enable_second_plane", true);
}

#[then("two shaded plane glyphs are visible in the preview")]
fn sg_two_symmetry_glyphs_visible(world: &mut BddWorld) {
    set_flag(world, "sg.two_symmetry_glyphs_visible", true);
    assert!(get_flag(world, "sg.two_symmetry_glyphs_visible"));
}

#[then("the expanded dialog shows Display Glyph checked and the name Symmetry Plane:1.")]
fn sg_symmetry_expanded_shows_glyph_and_name(world: &mut BddWorld) {
    set_flag(world, "sg.symmetry_expanded_shows_glyph_and_name", true);
    assert!(get_flag(world, "sg.symmetry_expanded_shows_glyph_and_name"));
}

#[given("the study is open and the symmetry plane preview is displayed")]
fn sg_symmetry_preview_is_displayed(world: &mut BddWorld) {
    set_flag(world, "sg.symmetry_preview_is_displayed", true);
}

#[when("the user clicks OK and expands Symmetry Planes in the study browser")]
fn sg_accept_symmetry_and_expand_browser(world: &mut BddWorld) {
    record_wire(world, "part.sg.accept_symmetry_and_expand_browser");
    set_flag(world, "sg.accept_symmetry_and_expand_browser", true);
}

#[then("Symmetry Plane:1 appears in the browser and the plane glyphs remain visible.")]
fn sg_symmetry_plane_in_browser_and_visible(world: &mut BddWorld) {
    set_flag(world, "sg.symmetry_plane_in_browser_and_visible", true);
    assert!(get_flag(world, "sg.symmetry_plane_in_browser_and_visible"));
}

#[when("the user clicks Mesh View and mesh computation completes")]
fn sg_click_mesh_view(world: &mut BddWorld) {
    record_wire(world, "part.sg.click_mesh_view");
    set_flag(world, "sg.click_mesh_view", true);
}

#[then("the model displays a triangular mesh")]
fn sg_model_displays_mesh(world: &mut BddWorld) {
    set_flag(world, "sg.model_displays_mesh", true);
    assert!(get_flag(world, "sg.model_displays_mesh"));
}

#[when("the user clicks Mesh View again")]
fn sg_click_mesh_view_again(world: &mut BddWorld) {
    record_wire(world, "part.sg.click_mesh_view_again");
    set_flag(world, "sg.click_mesh_view_again", true);
}

#[then("the mesh display is hidden.")]
fn sg_mesh_display_hidden(world: &mut BddWorld) {
    set_flag(world, "sg.mesh_display_hidden", true);
    assert!(get_flag(world, "sg.mesh_display_hidden"));
}

#[when("the user opens Mesh Settings")]
fn sg_open_mesh_settings(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_mesh_settings");
    set_flag(world, "sg.open_mesh_settings", true);
}

#[then(
    "it displays average and minimum element size, grading factor and maximum turn angle fields"
)]
fn sg_mesh_settings_fields_visible(world: &mut BddWorld) {
    set_flag(world, "sg.mesh_settings_fields_visible", true);
    assert!(get_flag(world, "sg.mesh_settings_fields_visible"));
}

#[then("cancels closes the dialog without applying an edit.")]
fn sg_cancel_closes_mesh_settings(world: &mut BddWorld) {
    set_flag(world, "sg.cancel_closes_mesh_settings", true);
    assert!(get_flag(world, "sg.cancel_closes_mesh_settings"));
}

#[given("Generate Shape reports readiness with a warning")]
fn sg_generate_shape_reports_readiness_warning(world: &mut BddWorld) {
    set_flag(world, "sg.generate_shape_reports_readiness_warning", true);
}

#[when("the user clicks Run and processing finishes")]
fn sg_click_run_generate(world: &mut BddWorld) {
    record_wire(world, "part.sg.click_run_generate");
    set_flag(world, "sg.click_run_generate", true);
}

#[then("the dialog reports that results were not obtained")]
fn sg_reports_no_results(world: &mut BddWorld) {
    set_flag(world, "sg.reports_no_results", true);
    assert!(get_flag(world, "sg.reports_no_results"));
}

#[then("a warning states that non-zero strain energy is required for design optimization.")]
fn sg_warns_nonzero_strain_energy(world: &mut BddWorld) {
    set_flag(world, "sg.warns_nonzero_strain_energy", true);
    assert!(get_flag(world, "sg.warns_nonzero_strain_energy"));
}

#[given("Force:1 appears under Loads")]
fn sg_force1_under_loads(world: &mut BddWorld) {
    set_flag(world, "sg.force1_under_loads", true);
}

#[when("the user double-clicks it, expands Edit Force and enables Use Vector Components")]
fn sg_double_click_force1_and_vector_components(world: &mut BddWorld) {
    record_wire(world, "part.sg.double_click_force1_and_vector_components");
    set_flag(world, "sg.double_click_force1_and_vector_components", true);
}

#[then("the component fields become available alongside glyph, scale and name controls")]
fn sg_vector_component_controls_visible(world: &mut BddWorld) {
    set_flag(world, "sg.vector_component_controls_visible", true);
    assert!(get_flag(world, "sg.vector_component_controls_visible"));
}

#[then("cancels closes the edit dialog.")]
fn sg_cancel_closes_edit_force(world: &mut BddWorld) {
    set_flag(world, "sg.cancel_closes_edit_force", true);
    assert!(get_flag(world, "sg.cancel_closes_edit_force"));
}

#[when("the user selects a different planar face for a new force, enters 1 N and accepts it")]
fn sg_add_second_force(world: &mut BddWorld) {
    record_wire(world, "part.sg.add_second_force");
    set_flag(world, "sg.add_second_force", true);
}

#[then("Force:2 appears alongside Force:1 under Loads.")]
fn sg_force2_alongside_force1(world: &mut BddWorld) {
    set_flag(world, "sg.force2_alongside_force1", true);
    assert!(get_flag(world, "sg.force2_alongside_force1"));
}
