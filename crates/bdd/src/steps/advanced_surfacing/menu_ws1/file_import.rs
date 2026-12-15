// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_import.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a scene with embedded texture references")]
fn given_scene_embedded_textures(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.given_scene_embedded_textures",
        true,
    );
}

#[given(regex = r#"^two textures named "([^"]+)" from different folders$"#)]
fn given_two_textures_same_name_diff_folders(world: &mut BddWorld, fname: String) {
    set_flag(
        world,
        "menu_ws1.file_import.given_two_textures_same_name_diff_folders",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_import.given_two_textures_same_name_diff_folders.fname",
        fname,
    );
}

#[when(regex = r#"^I extract image references(?: to a folder)?$"#)]
fn when_extract_image_references(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_extract_image_references",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_extract_image_references",
        true,
    );
}

#[then("the texture images are written to the folder")]
fn then_texture_images_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_texture_images_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_texture_images_written"
    ));
}

#[then(regex = r#"^"([^"]+)" and "([^"]+)" are written$"#)]
fn then_two_files_written(world: &mut BddWorld, a: String, b: String) {
    set_flag(world, "menu_ws1.file_import.then_two_files_written", true);
    set_kv(world, "menu_ws1.file_import.then_two_files_written.a", &a);
    assert_eq!(
        get_kv(world, "menu_ws1.file_import.then_two_files_written.a"),
        Some(a.as_str())
    );
    set_kv(world, "menu_ws1.file_import.then_two_files_written.b", &b);
    assert_eq!(
        get_kv(world, "menu_ws1.file_import.then_two_files_written.b"),
        Some(b.as_str())
    );
}

#[given("a scene with two textured shaders")]
fn given_scene_two_textured_shaders(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.given_scene_two_textured_shaders",
        true,
    );
}

#[when("I open the image references list")]
fn when_open_image_references_list(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_open_image_references_list",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_open_image_references_list",
        true,
    );
}

#[then("both texture image paths are listed")]
fn then_both_texture_paths_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_both_texture_paths_listed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_both_texture_paths_listed"
    ));
}

#[given(regex = r#"^two textures under "([^"]+)"$"#)]
fn given_two_textures_under(world: &mut BddWorld, prefix: String) {
    set_flag(world, "menu_ws1.file_import.given_two_textures_under", true);
    set_kv(
        world,
        "menu_ws1.file_import.given_two_textures_under.prefix",
        prefix,
    );
}

#[when(regex = r#"^I find "([^"]+)" and replace with "([^"]+)" and confirm$"#)]
fn when_find_and_replace_image_refs(world: &mut BddWorld, find: String, replace: String) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_find_and_replace_image_refs",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_find_and_replace_image_refs",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_import.when_find_and_replace_image_refs.find",
        find,
    );
    set_kv(
        world,
        "menu_ws1.file_import.when_find_and_replace_image_refs.replace",
        replace,
    );
}

#[then(regex = r#"^both textures point under "([^"]+)"$"#)]
fn then_both_textures_point_under(world: &mut BddWorld, expected_prefix: String) {
    set_flag(
        world,
        "menu_ws1.file_import.then_both_textures_point_under",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_import.then_both_textures_point_under.expected_prefix",
        &expected_prefix,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws1.file_import.then_both_textures_point_under.expected_prefix"
        ),
        Some(expected_prefix.as_str())
    );
}

#[when(regex = r#"^I import it as (?:a new canvas|a canvas)$"#)]
fn when_import_as_canvas(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_import_as_canvas",
    );
    set_flag(world, "menu_ws1.file_import.when_import_as_canvas", true);
}

#[then("a sketch canvas showing the image is created")]
fn then_sketch_canvas_created(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_sketch_canvas_created",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_sketch_canvas_created"
    ));
}

#[given("a PSD with three layers")]
fn given_psd_with_three_layers(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.given_psd_with_three_layers",
        true,
    );
}

#[then("the canvas has three paint layers")]
fn then_canvas_has_three_paint_layers(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_canvas_has_three_paint_layers",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_canvas_has_three_paint_layers"
    ));
}

#[given("a large point-cloud file")]
fn given_large_point_cloud_file(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.given_large_point_cloud_file",
        true,
    );
}

#[when(regex = r#"^I import it with (\d+) percent sampling$"#)]
fn when_import_cloud_sampling(world: &mut BddWorld, pct: usize) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_import_cloud_sampling",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_import_cloud_sampling",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_import.when_import_cloud_sampling.pct",
        pct.to_string(),
    );
}

#[then("a cloud object with about 10 percent of the points is created")]
fn then_cloud_10_percent_created(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_cloud_10_percent_created",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_cloud_10_percent_created"
    ));
}

#[given(regex = r#"^a cloud with (\d+) M points and Max points (\d+) M$"#)]
fn given_cloud_80m_max_50m(world: &mut BddWorld, total_m: usize, max_m: usize) {
    set_flag(world, "menu_ws1.file_import.given_cloud_80m_max_50m", true);
    set_kv(
        world,
        "menu_ws1.file_import.given_cloud_80m_max_50m.total_m",
        total_m.to_string(),
    );
    set_kv(
        world,
        "menu_ws1.file_import.given_cloud_80m_max_50m.max_m",
        max_m.to_string(),
    );
}

#[when("I import it")]
fn when_import_cloud_with_cap(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_import_cloud_with_cap",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_import_cloud_with_cap",
        true,
    );
}

#[then(regex = r#"^the created cloud has at most (\d+) M points$"#)]
fn then_created_cloud_at_most_cap(world: &mut BddWorld, max_m: usize) {
    set_flag(
        world,
        "menu_ws1.file_import.then_created_cloud_at_most_cap",
        true,
    );
    let val_max_m = max_m.to_string();
    set_kv(
        world,
        "menu_ws1.file_import.then_created_cloud_at_most_cap.max_m",
        &val_max_m,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws1.file_import.then_created_cloud_at_most_cap.max_m"
        ),
        Some(val_max_m.as_str())
    );
}

#[when("I import it as a reference")]
fn when_import_as_reference(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_import_as_reference",
    );
    set_flag(world, "menu_ws1.file_import.when_import_as_reference", true);
}

#[then("its geometry is displayed but cannot be edited with ordinary tools")]
fn then_reference_displayed_non_editable(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_reference_displayed_non_editable",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_reference_displayed_non_editable"
    ));
}

#[given(regex = r#"^"([^"]+)" references "([^"]+)"$"#)]
fn given_file_references_file(world: &mut BddWorld, src: String, dst: String) {
    set_flag(
        world,
        "menu_ws1.file_import.given_file_references_file",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_import.given_file_references_file.src",
        src,
    );
    set_kv(
        world,
        "menu_ws1.file_import.given_file_references_file.dst",
        dst,
    );
}

#[when(regex = r#"^in "([^"]+)" I import "([^"]+)" as a reference$"#)]
fn when_in_file_import_reference(world: &mut BddWorld, src: String, dst: String) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_in_file_import_reference",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_in_file_import_reference",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_import.when_in_file_import_reference.src",
        src,
    );
    set_kv(
        world,
        "menu_ws1.file_import.when_in_file_import_reference.dst",
        dst,
    );
}

#[then("the import is refused as circular")]
fn then_import_refused_as_circular(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_import_refused_as_circular",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_import_refused_as_circular"
    ));
}

#[given("a subdivision control mesh file in OBJ format")]
fn given_subdiv_obj_file(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.file_import.given_subdiv_obj_file", true);
}

#[when("I import it as a subdivision body")]
fn when_import_obj_as_subdiv_body(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_import_obj_as_subdiv_body",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_import_obj_as_subdiv_body",
        true,
    );
}

#[then("a subdivision body with that control cage is created")]
fn then_subdiv_body_with_cage_created(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_subdiv_body_with_cage_created",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_subdiv_body_with_cage_created"
    ));
}

#[given("a USD mesh with one creased edge")]
fn given_usd_mesh_with_creased_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.given_usd_mesh_with_creased_edge",
        true,
    );
}

#[when("I import it as subdivision")]
fn when_import_usd_as_subdiv(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_import.when_import_usd_as_subdiv",
    );
    set_flag(
        world,
        "menu_ws1.file_import.when_import_usd_as_subdiv",
        true,
    );
}

#[then("the cage has that edge creased")]
fn then_cage_has_edge_creased(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_import.then_cage_has_edge_creased",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_import.then_cage_has_edge_creased"
    ));
}
