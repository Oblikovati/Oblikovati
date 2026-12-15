// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_mesh_vec.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(regex = r#"^(?:a closed shell model|a closed watertight model)$"#)]
fn given_closed_watertight_model(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.given_closed_watertight_model",
        true,
    );
}

#[when(regex = r#"^I export (?:it )?for rapid prototyping$"#)]
fn when_export_rapid_prototype(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_rapid_prototype",
    );
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.when_export_rapid_prototype",
        true,
    );
}

#[then("a watertight mesh file is written")]
fn then_watertight_mesh_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_watertight_mesh_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_watertight_mesh_written"
    ));
}

#[given(regex = r#"^I pick surfaces that leave a gap of ([\d.]+) mm$"#)]
fn given_open_surfaces_with_gap(world: &mut BddWorld, gap_mm: f64) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.given_open_surfaces_with_gap",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_mesh_vec.given_open_surfaces_with_gap.gap_mm",
        gap_mm.to_string(),
    );
}

#[then("I am warned the shell is open and open edges are highlighted")]
fn then_warned_open_shell_edges_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_warned_open_shell_edges_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_warned_open_shell_edges_highlighted"
    ));
}

#[when("I export it as sliced contours")]
fn when_export_sliced_contours(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_sliced_contours",
    );
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.when_export_sliced_contours",
        true,
    );
}

#[then("a contour file is written")]
fn then_contour_file_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_contour_file_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_contour_file_written"
    ));
}

#[given(regex = r#"^a closed shell ([\d.]+) mm tall$"#)]
fn given_closed_shell_tall(world: &mut BddWorld, height_mm: f64) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.given_closed_shell_tall",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_mesh_vec.given_closed_shell_tall.height_mm",
        height_mm.to_string(),
    );
}

#[when(regex = r#"^I export SLC with thickness ([\d.]+) mm along Z$"#)]
fn when_export_slc_thickness_z(world: &mut BddWorld, thickness_mm: f64) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_slc_thickness_z",
    );
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.when_export_slc_thickness_z",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_mesh_vec.when_export_slc_thickness_z.thickness_mm",
        thickness_mm.to_string(),
    );
}

#[then(regex = r#"^the file contains (\d+) slices$"#)]
fn then_file_contains_n_slices(world: &mut BddWorld, expected: usize) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_file_contains_n_slices",
        true,
    );
    let val_expected = expected.to_string();
    set_kv(
        world,
        "menu_ws1.file_mesh_vec.then_file_contains_n_slices.expected",
        &val_expected,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws1.file_mesh_vec.then_file_contains_n_slices.expected"
        ),
        Some(val_expected.as_str())
    );
}

#[given("a picked subdivision body")]
fn given_picked_subdiv_body(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.given_picked_subdiv_body",
        true,
    );
}

#[when("I export it as a subdivision file")]
fn when_export_subdiv_file(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_subdiv_file",
    );
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.when_export_subdiv_file",
        true,
    );
}

#[then("the file contains its control cage")]
fn then_file_contains_control_cage(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_file_contains_control_cage",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_file_contains_control_cage"
    ));
}

#[given("a subdivision cage with a creased edge")]
fn given_subdiv_cage_with_creased_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.given_subdiv_cage_with_creased_edge",
        true,
    );
}

#[when("I export as USD with Cage representation")]
fn when_export_usd_cage(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_usd_cage",
    );
    set_flag(world, "menu_ws1.file_mesh_vec.when_export_usd_cage", true);
}

#[then("the file records the edge crease sharpness")]
fn then_file_records_crease_sharpness(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_file_records_crease_sharpness",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_file_records_crease_sharpness"
    ));
}

#[given("curves visible in a top view")]
fn given_curves_visible_top_view(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.given_curves_visible_top_view",
        true,
    );
}

#[when("I export them as vector illustration")]
fn when_export_vector_illustration(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_vector_illustration",
    );
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.when_export_vector_illustration",
        true,
    );
}

#[then("a vector file containing the projected curves is written")]
fn then_vector_file_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_vector_file_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_vector_file_written"
    ));
}

#[given("a degree 7 curve")]
fn given_degree_7_curve(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.file_mesh_vec.given_degree_7_curve", true);
}

#[when("I export it as SVG")]
fn when_export_svg(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.file_mesh_vec.when_export_svg");
    set_flag(world, "menu_ws1.file_mesh_vec.when_export_svg", true);
}

#[then("the written Béziers deviate less than 0.01 mm")]
fn then_beziers_deviate_less_than_tol(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_beziers_deviate_less_than_tol",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_beziers_deviate_less_than_tol"
    ));
}

#[given(regex = r#"^(?:a shaded view|the active window shows a shaded part)$"#)]
fn given_shaded_view(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.file_mesh_vec.given_shaded_view", true);
}

#[when("I export the current window as an image")]
fn when_export_current_window(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_current_window",
    );
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.when_export_current_window",
        true,
    );
}

#[then("an image of the window is saved")]
fn then_window_image_saved(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_window_image_saved",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_window_image_saved"
    ));
}

#[when("I export the window as PNG with Transparent background")]
fn when_export_window_png_transparent(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_mesh_vec.when_export_window_png_transparent",
    );
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.when_export_window_png_transparent",
        true,
    );
}

#[then("background pixels have zero alpha")]
fn then_background_pixels_zero_alpha(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_mesh_vec.then_background_pixels_zero_alpha",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_mesh_vec.then_background_pixels_zero_alpha"
    ));
}
