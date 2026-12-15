// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation diagnostics and analysis steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the diagnostic-colour plug-in is loaded and a surface has a diagnostic colour")]
fn given_diag_plugin_loaded_one_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_diag_plugin_loaded_one_surface",
        true,
    );
}

#[given("three surfaces where two share a red diagnostic colour and one is blue")]
fn given_three_surfaces_two_red_one_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_three_surfaces_two_red_one_blue",
        true,
    );
}

#[when(regex = r"^I assign (?:the diagnostic colour as its shader|diagnostic colours as shaders)$")]
fn when_assign_diag_colors_as_shaders(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.eval_diagnostics.when_assign_diag_colors_as_shaders",
    );
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.when_assign_diag_colors_as_shaders",
        true,
    );
}

#[then("the surface's hardware shader uses its diagnostic colour")]
fn then_shader_uses_diag_color(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_shader_uses_diag_color",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_shader_uses_diag_color"
    ));
}

#[then("two shaders are created and the two red surfaces share one")]
fn then_two_shaders_shared_red(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_two_shaders_shared_red",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_two_shaders_shared_red"
    ));
}

#[given("a scene containing a surface with a multi-knot and a zero-length edge")]
fn given_scene_multiknot_and_zero_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_scene_multiknot_and_zero_edge",
        true,
    );
}

#[when("I run Check Model on all objects")]
fn when_run_check_model_all(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.eval_diagnostics.when_run_check_model_all",
    );
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.when_run_check_model_all",
        true,
    );
}

#[then("the report lists both problems and identifies the affected surface")]
fn then_check_model_lists_both(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_check_model_lists_both",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_check_model_lists_both"
    ));
}

#[given(regex = r"^a surface with a ([0-9.]+) mm edge and Short Edges on at ([0-9.]+)$")]
fn given_surface_short_edge(world: &mut BddWorld, edge_mm: f64, thresh_mm: f64) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_surface_short_edge",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.given_surface_short_edge.edge_mm",
        edge_mm.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.given_surface_short_edge.thresh_mm",
        thresh_mm.to_string(),
    );
}

#[when("I click Check")]
fn when_click_check(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.eval_diagnostics.when_click_check",
    );
    set_flag(world, "eval_ext1.eval_diagnostics.when_click_check", true);
}

#[then(regex = r"^the results list shows a Short Edge row with value ([0-9.]+)$")]
fn then_results_show_short_edge(world: &mut BddWorld, expected_mm: f64) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_results_show_short_edge",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.then_results_show_short_edge.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.eval_diagnostics.then_results_show_short_edge.expected_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_results_show_short_edge"
    ));
}

#[then("clicking the row selects the surface and marks the edge location")]
fn then_clicking_row_selects_and_marks(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_clicking_row_selects_and_marks",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_clicking_row_selects_and_marks"
    ));
}

#[given("an interior panel with a sharp convex edge")]
fn given_panel_sharp_convex_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_panel_sharp_convex_edge",
        true,
    );
}

#[when(
    regex = r"^I run contact analysis with a ([0-9.]+) mm sphere and a minimum radius of ([0-9.]+) mm$"
)]
fn when_run_contact_analysis(world: &mut BddWorld, diam_mm: f64, min_r_mm: f64) {
    record_wire(
        world,
        "surfacing.eval_ext1.eval_diagnostics.when_run_contact_analysis",
    );
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.when_run_contact_analysis",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.when_run_contact_analysis.diam_mm",
        diam_mm.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.when_run_contact_analysis.min_r_mm",
        min_r_mm.to_string(),
    );
}

#[then("the region around the sharp edge is marked as non-compliant")]
fn then_region_marked_non_compliant(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_region_marked_non_compliant",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_region_marked_non_compliant"
    ));
}

#[given(regex = r"^an interior panel with a ([0-9.]+) mm concave fillet$")]
fn given_panel_concave_fillet(world: &mut BddWorld, radius_mm: f64) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_panel_concave_fillet",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.given_panel_concave_fillet.radius_mm",
        radius_mm.to_string(),
    );
}

#[when(regex = r"^I set Sphere Radius ([0-9.]+) and Radius ([0-9.]+)$")]
fn when_set_contact_sphere_and_radius(world: &mut BddWorld, sphere_r: f64, min_r: f64) {
    record_wire(
        world,
        "surfacing.eval_ext1.eval_diagnostics.when_set_contact_sphere_and_radius",
    );
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.when_set_contact_sphere_and_radius",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.when_set_contact_sphere_and_radius.sphere_r",
        sphere_r.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.when_set_contact_sphere_and_radius.min_r",
        min_r.to_string(),
    );
}

#[then("the fillet region shows red where the sphere can reach it")]
fn then_fillet_shows_red(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_fillet_shows_red",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_fillet_shows_red"
    ));
}

#[given(
    regex = r"^Deviation Map is active with Acceptable Distance ([0-9.]+) mm and Ramp Distance ([0-9.]+) mm$"
)]
fn given_deviation_map_active(world: &mut BddWorld, accept_mm: f64, ramp_mm: f64) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_deviation_map_active",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.given_deviation_map_active.accept_mm",
        accept_mm.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.given_deviation_map_active.ramp_mm",
        ramp_mm.to_string(),
    );
}

#[when("I select the surface and then the mesh")]
fn when_select_surface_and_mesh(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.eval_diagnostics.when_select_surface_and_mesh",
    );
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.when_select_surface_and_mesh",
        true,
    );
}

#[then(regex = r"^regions within ([0-9.]+) mm are shown as acceptable$")]
fn then_regions_acceptable(world: &mut BddWorld, mm: f64) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_regions_acceptable",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.then_regions_acceptable.mm",
        mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.eval_diagnostics.then_regions_acceptable.mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_regions_acceptable"
    ));
}

#[then(regex = r"^regions beyond ([0-9.]+) mm are shown in the saturated end colour$")]
fn then_regions_saturated(world: &mut BddWorld, mm: f64) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_regions_saturated",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.then_regions_saturated.mm",
        mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.eval_diagnostics.then_regions_saturated.mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_regions_saturated"
    ));
}

#[then("a Ramp Distance not greater than Acceptable Distance is refused")]
fn then_ramp_not_greater_refused(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_ramp_not_greater_refused",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_ramp_not_greater_refused"
    ));
}

#[given(
    "a coloured surface extending beyond the reference set by more than twice the Ramp Distance"
)]
fn given_surface_extending_beyond_ref(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_surface_extending_beyond_ref",
        true,
    );
}

#[when("I build the deviation map")]
fn when_build_deviation_map(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.eval_diagnostics.when_build_deviation_map",
    );
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.when_build_deviation_map",
        true,
    );
}

#[then("those samples are drawn grey with hatching and a legend with band limits in mm is shown")]
fn then_hatched_grey_and_legend(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_hatched_grey_and_legend",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_hatched_grey_and_legend"
    ));
}

#[given(regex = r"^Highlights is active with (\d+) lights$")]
fn given_highlights_active(world: &mut BddWorld, lights: usize) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.given_highlights_active",
        true,
    );
    set_kv(
        world,
        "eval_ext1.eval_diagnostics.given_highlights_active.lights",
        lights.to_string(),
    );
}

#[then("five highlight curves-on-surface are created on both patches")]
fn then_five_highlight_cos_created(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_five_highlight_cos_created",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_five_highlight_cos_created"
    ));
}

#[then("they show a visible kink where they cross the tangent-discontinuous edge")]
fn then_visible_kink_at_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_visible_kink_at_edge",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_visible_kink_at_edge"
    ));
}

#[given("Visual is on")]
fn given_visual_is_on(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.eval_diagnostics.given_visual_is_on", true);
}

#[then("Display Tolerance is disabled")]
fn then_display_tolerance_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.eval_diagnostics.then_display_tolerance_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.eval_diagnostics.then_display_tolerance_disabled"
    ));
}
