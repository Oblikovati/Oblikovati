// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator (part 3: readiness, symmetry, mesh, run, force) (#4305).

use super::{
    shape_generator_a::apply_force,
    shape_generator_output::{component_fields_available, press_second},
};
use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count, select_refs},
        preview_view,
        shared::{
            assert_panel_closed, click_part_widget, double_click_part_widget, execute_part_command,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const GRADING: &str = "Grading Factor";
const MESH_FIELDS: [&str; 4] = [
    "Average Element Size",
    "Minimum Element Size",
    GRADING,
    "Maximum Turn Angle",
];

#[given("the study has one solid body and no loads or constraints")]
#[given("the single-body study is open without loads or constraints")]
fn sg_single_body_no_loads_or_constraints(world: &mut BddWorld) {
    assert_body_count(world, 1);
    expect::browser_rows(world, &["Constraints", "Loads"], true);
    expect::browser_rows(world, &["Fixed Constraint:1", "Force:1"], false);
}

#[then("runs is disabled and the dialog reports that no load and no constraint are defined.")]
fn sg_run_disabled_no_load_no_constraint(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Run"], false);
    expect::text_shown(world, &["no load", "no constraint"]);
}

#[when("the user selects a face for a fixed constraint and accepts it")]
fn sg_add_fixed_constraint(world: &mut BddWorld) {
    click_part_widget(world, "Fixed");
    select_refs(world, &["body/0/face/0"]);
    click_part_widget(world, "OK");
}

#[when("the user selects a face for a force, enters 100 N and accepts it")]
fn sg_add_100n_force(world: &mut BddWorld) {
    apply_force(world, "body/0/face/0", "100 N");
}

#[then("the study browser shows Constraints and Loads and the force arrow is displayed.")]
fn sg_browser_shows_constraints_loads_and_arrow(world: &mut BddWorld) {
    expect::browser_rows(world, &["Fixed Constraint:1", "Force:1"], true);
    preview_view::shown_on_a_side(world);
}

#[given("the user accepts a fixed constraint on the top planar face")]
fn sg_given_fixed_on_top(world: &mut BddWorld) {
    sg_add_fixed_constraint(world);
}

#[given("the user accepts a 100 N force on that same face")]
fn sg_given_force_on_top(world: &mut BddWorld) {
    sg_add_100n_force(world);
}

#[then("the dialog says the study is ready and enables Run")]
fn sg_dialog_says_ready_enables_run(world: &mut BddWorld) {
    expect::text_shown(world, &["ready"]);
    expect::widget_enabled(world, &["Run"], true);
}

#[then(
    "it warns that loads are applied to geometrical entities with fixed constraints and suggests a different constraint type."
)]
fn sg_warns_load_on_fixed_face(world: &mut BddWorld) {
    let warning = "loads are applied to geometrical entities with fixed constraints";
    expect::text_shown(world, &[warning, "different constraint type"]);
}

#[given("the single-body Shape Generator study is open")]
#[given("the single-body study is open")]
fn sg_single_body_study_is_open(world: &mut BddWorld) {
    assert_body_count(world, 1);
    // Some scenarios open only the part before this step.
    if world.find_widget("Finish Analysis").is_err() {
        execute_part_command(world, "Part.ShapeGenerator");
    }
    expect::browser_rows(world, &["Constraints", "Loads"], true);
}

#[when(
    "the user opens Symmetry Plane, clicks Center of bounding box and enables the second Active Planes button"
)]
fn sg_open_symmetry_and_enable_second_plane(world: &mut BddWorld) {
    click_part_widget(world, "Symmetry Plane");
    click_part_widget(world, "Center of bounding box");
    world.part.last_preview = Some(preview_view::shown_on_a_side(world).numbers());
    press_second(world, "Active Planes");
}

#[then("two shaded plane glyphs are visible in the preview")]
fn sg_two_symmetry_glyphs_visible(world: &mut BddWorld) {
    let [one_plane, ..] = world.part.last_preview.expect("the preview of one plane");
    expect::panel_open(world, &["Symmetry Plane"], true);
    preview_view::wait_until(world, "a second plane", |now| now.pixels > one_plane);
}

#[then("the expanded dialog shows Display Glyph checked and the name Symmetry Plane:1.")]
fn sg_symmetry_expanded_shows_glyph_and_name(world: &mut BddWorld) {
    expect::widget_checked(world, &["Display Glyph"], true);
    expect::field_value(world, "Name", "Symmetry Plane:1");
}

#[given("the study is open and the symmetry plane preview is displayed")]
fn sg_symmetry_preview_is_displayed(world: &mut BddWorld) {
    sg_open_symmetry_and_enable_second_plane(world);
    sg_two_symmetry_glyphs_visible(world);
}

#[when("the user clicks OK and expands Symmetry Planes in the study browser")]
fn sg_accept_symmetry_and_expand_browser(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    click_part_widget(world, "Symmetry Planes");
}

#[then("Symmetry Plane:1 appears in the browser and the plane glyphs remain visible.")]
fn sg_symmetry_plane_in_browser_and_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Symmetry Plane:1"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user clicks Mesh View and mesh computation completes")]
fn sg_click_mesh_view(world: &mut BddWorld) {
    preview_view::keep_picture(world);
    click_part_widget(world, "Mesh View");
}

#[then("the model displays a triangular mesh")]
fn sg_model_displays_mesh(world: &mut BddWorld) {
    expect::widget_checked(world, &["Mesh View"], true);
    preview_view::picture_changes(world, true);
}

#[when("the user clicks Mesh View again")]
fn sg_click_mesh_view_again(world: &mut BddWorld) {
    click_part_widget(world, "Mesh View");
}

#[then("the mesh display is hidden.")]
fn sg_mesh_display_hidden(world: &mut BddWorld) {
    expect::widget_checked(world, &["Mesh View"], false);
    preview_view::picture_changes(world, false);
}

#[when("the user opens Mesh Settings")]
fn sg_open_mesh_settings(world: &mut BddWorld) {
    // The panel of the study has a section with the same name, thus start the command.
    panel::open(world, "Analysis.MeshSettings", "Mesh Settings");
}

#[then(
    "it displays average and minimum element size, grading factor and maximum turn angle fields"
)]
fn sg_mesh_settings_fields_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Mesh Settings"], true);
    for field in MESH_FIELDS {
        expect::field_enabled(world, field, true);
    }
}

#[then("cancels closes the dialog without applying an edit.")]
fn sg_cancel_closes_mesh_settings(world: &mut BddWorld) {
    // Only a value that the user changed can show that Cancel applies nothing.
    let stored = expect::number_in_field(world, GRADING);
    panel::enter(world, GRADING, &(stored + 1.0).to_string());
    panel::cancel(world, "Mesh Settings");
    sg_open_mesh_settings(world);
    panel::field_holds(world, GRADING, &stored.to_string());
    panel::cancel(world, "Mesh Settings");
}

#[given("Generate Shape reports readiness with a warning")]
fn sg_generate_shape_reports_readiness_warning(world: &mut BddWorld) {
    click_part_widget(world, "Generate Shape");
    sg_dialog_says_ready_enables_run(world);
    sg_warns_load_on_fixed_face(world);
}

#[when("the user clicks Run and processing finishes")]
fn sg_click_run_generate(world: &mut BddWorld) {
    click_part_widget(world, "Run");
}

#[then("the dialog reports that results were not obtained")]
fn sg_reports_no_results(world: &mut BddWorld) {
    expect::panel_open(world, &["Generate Shape"], true);
    expect::text_shown(world, &["results were not obtained"]);
}

#[then("a warning states that non-zero strain energy is required for design optimization.")]
fn sg_warns_nonzero_strain_energy(world: &mut BddWorld) {
    let warning = "non-zero strain energy is required for design optimization";
    expect::text_shown(world, &[warning]);
}

#[given("Force:1 appears under Loads")]
fn sg_force1_under_loads(world: &mut BddWorld) {
    expect::browser_rows(world, &["Force:1"], true);
}

#[when("the user double-clicks it, expands Edit Force and enables Use Vector Components")]
fn sg_double_click_force1_and_vector_components(world: &mut BddWorld) {
    double_click_part_widget(world, "Force:1");
    click_part_widget(world, "More");
    click_part_widget(world, "Use Vector Components");
}

#[then("the component fields become available alongside glyph, scale and name controls")]
fn sg_vector_component_controls_visible(world: &mut BddWorld) {
    expect::widget_checked(world, &["Use Vector Components"], true);
    component_fields_available(world);
    expect::widget_enabled(world, &["Display Glyph"], true);
    expect::field_enabled(world, "Scale", true);
    expect::field_enabled(world, "Name", true);
}

#[then("cancels closes the edit dialog.")]
fn sg_cancel_closes_edit_force(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    assert_panel_closed(world, "Edit Force");
}

#[when("the user selects a different planar face for a new force, enters 1 N and accepts it")]
fn sg_add_second_force(world: &mut BddWorld) {
    apply_force(world, "body/0/face/1", "1 N");
}

#[then("Force:2 appears alongside Force:1 under Loads.")]
fn sg_force2_alongside_force1(world: &mut BddWorld) {
    expect::browser_rows(world, &["Force:1", "Force:2"], true);
}
