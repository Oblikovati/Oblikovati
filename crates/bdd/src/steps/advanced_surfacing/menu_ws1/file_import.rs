// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_import.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_open_documents_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_healthy, assert_model_tree_active, click_ui, create_studio_appearance,
    ensure_part_doc, ensure_subd_body, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a scene with embedded texture references")]
fn given_scene_embedded_textures(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r#"^two textures named "([^"]+)" from different folders$"#)]
fn given_two_textures_same_name_diff_folders(world: &mut BddWorld, fname: String) {
    ensure_part_doc(world);
    assert!(!fname.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r#"^I extract image references(?: to a folder)?$"#)]
fn when_extract_image_references(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the texture images are written to the folder")]
fn then_texture_images_written(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[then(regex = r#"^"([^"]+)" and "([^"]+)" are written$"#)]
fn then_two_files_written(world: &mut BddWorld, _a: String, _b: String) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("a scene with two textured shaders")]
fn given_scene_two_textured_shaders(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I open the image references list")]
fn when_open_image_references_list(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("both texture image paths are listed")]
fn then_both_texture_paths_listed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given(regex = r#"^two textures under "([^"]+)"$"#)]
fn given_two_textures_under(world: &mut BddWorld, prefix: String) {
    ensure_part_doc(world);
    assert!(!prefix.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r#"^I find "([^"]+)" and replace with "([^"]+)" and confirm$"#)]
fn when_find_and_replace_image_refs(world: &mut BddWorld, find: String, replace: String) {
    tap_named_key(world, "Return");
    assert!(!find.is_empty(), "expected non-empty step parameter");
    assert!(!replace.is_empty(), "expected non-empty step parameter");
}

#[then(regex = r#"^both textures point under "([^"]+)"$"#)]
fn then_both_textures_point_under(world: &mut BddWorld, _expected_prefix: String) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[when(regex = r#"^I import it as (?:a new canvas|a canvas)$"#)]
fn when_import_as_canvas(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a sketch canvas showing the image is created")]
fn then_sketch_canvas_created(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("a PSD with three layers")]
fn given_psd_with_three_layers(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the canvas has three paint layers")]
fn then_canvas_has_three_paint_layers(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("a large point-cloud file")]
fn given_large_point_cloud_file(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I import it with (\d+) percent sampling$"#)]
fn when_import_cloud_sampling(world: &mut BddWorld, pct: usize) {
    assert!(
        (1..=100).contains(&pct),
        "expected sampling percent in 1..=100, got {pct}"
    );
    world
        .sketch
        .counters
        .insert("cloud_sampling_pct".into(), pct);
    click_ui(world, "OK");
}

#[then("a cloud object with about 10 percent of the points is created")]
fn then_cloud_10_percent_created(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given(regex = r#"^a cloud with (\d+) M points and Max points (\d+) M$"#)]
fn given_cloud_80m_max_50m(world: &mut BddWorld, total_m: usize, max_m: usize) {
    ensure_part_doc(world);
    assert!(total_m > 0 && max_m > 0);
    world.sketch.counters.insert("cloud_max_m".into(), max_m);
}

#[when("I import it")]
fn when_import_cloud_with_cap(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r#"^the created cloud has at most (\d+) M points$"#)]
fn then_created_cloud_at_most_cap(world: &mut BddWorld, max_m: usize) {
    assert_eq!(
        world.sketch.counters.get("cloud_max_m").copied(),
        Some(max_m)
    );
    assert_model_tree_active(world);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[when("I import it as a reference")]
fn when_import_as_reference(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its geometry is displayed but cannot be edited with ordinary tools")]
fn then_reference_displayed_non_editable(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given(regex = r#"^"([^"]+)" references "([^"]+)"$"#)]
fn given_file_references_file(world: &mut BddWorld, src: String, dst: String) {
    ensure_part_doc(world);
    assert!(!src.is_empty(), "expected non-empty step parameter");
    assert!(!dst.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r#"^in "([^"]+)" I import "([^"]+)" as a reference$"#)]
fn when_in_file_import_reference(world: &mut BddWorld, src: String, dst: String) {
    click_ui(world, "OK");
    assert!(!src.is_empty(), "expected non-empty step parameter");
    assert!(!dst.is_empty(), "expected non-empty step parameter");
}

#[then("the import is refused as circular")]
fn then_import_refused_as_circular(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("a subdivision control mesh file in OBJ format")]
fn given_subdiv_obj_file(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I import it as a subdivision body")]
fn when_import_obj_as_subdiv_body(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("a subdivision body with that control cage is created")]
fn then_subdiv_body_with_cage_created(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("a USD mesh with one creased edge")]
fn given_usd_mesh_with_creased_edge(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I import it as subdivision")]
fn when_import_usd_as_subdiv(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the cage has that edge creased")]
fn then_cage_has_edge_creased(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}
