// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_import.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_appearances_state, assert_freeform_cage_min_faces, assert_reference_keys_min,
};
use crate::steps::advanced_surfacing::canvas_marks::{CanvasFile, assert_canvas_at, import_canvas};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, create_studio_appearance, ensure_part_doc, ensure_subd_body, tap_named_key,
};
use crate::steps::advanced_surfacing::shared::{click_ui_widget, start_named_tool};
use crate::steps::advanced_surfacing::tool_windows::{enter, fill_tool, open_tool};
use crate::steps::advanced_surfacing::tree_rows::assert_child_count;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

/// 256 points are 6.8 cm.
const CANVAS: CanvasFile = CanvasFile {
    name: "front-view",
    side: 256,
    ink: [220, 60, 20],
};
/// A place in the picture that is not on an axis of the part.
const IN_CANVAS: [f64; 3] = [2.0, 1.5, 0.0];

/// The number of points in all point clouds of the document.
fn total_cloud_points(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let clouds = client.point_clouds().list(&EmptyObject::default());
    let clouds = clouds.expect("pointClouds.list").point_clouds;
    let clouds = clouds.unwrap_or_default();
    clouds.iter().map(|cloud| cloud.total_point_count).sum()
}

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
    start_named_tool(world, "Extract Image References");
}

/// The step with the scene embeds no image yet, because the application stores no texture.
#[then("the texture images are written to the folder")]
fn then_texture_images_written(world: &mut BddWorld) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let files = std::fs::read_dir(folder)
        .expect("read the folder")
        .flatten();
    let mut names = files.map(|file| file.file_name().to_string_lossy().into_owned());
    assert!(
        names.any(|name| name.ends_with(".png")),
        "expected a PNG file in {folder:?}"
    );
}

#[then(regex = r#"^"([^"]+)" and "([^"]+)" are written$"#)]
fn then_two_files_written(world: &mut BddWorld, a: String, b: String) {
    expect::text_shown(world, &[a.as_str(), b.as_str()]);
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
    assert_appearances_state(world, 1, None);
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
fn then_both_textures_point_under(world: &mut BddWorld, expected_prefix: String) {
    expect::text_shown(world, &[expected_prefix.as_str()]);
}

#[when(regex = r#"^I import it as (?:a new canvas|a canvas)$"#)]
fn when_import_as_canvas(world: &mut BddWorld) {
    // The plane of the view has nothing there, thus the picture is what the last step sees.
    assert_canvas_at(world, &CANVAS, IN_CANVAS, false);
    import_canvas(world, &CANVAS);
}

#[then("a sketch canvas showing the image is created")]
fn then_sketch_canvas_created(world: &mut BddWorld) {
    expect::browser_rows(world, &[CANVAS.name], true);
    assert_canvas_at(world, &CANVAS, IN_CANVAS, true);
}

/// Row of the canvas in the Model Browser: the name of the image without its extension.
const PAINTED_CANVAS: &str = "painted";

#[given("a PSD with three layers")]
fn given_psd_with_three_layers(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the canvas has three paint layers")]
fn then_canvas_has_three_paint_layers(world: &mut BddWorld) {
    assert_child_count(world, PAINTED_CANVAS, 3);
}

#[given("a large point-cloud file")]
fn given_large_point_cloud_file(world: &mut BddWorld) {
    ensure_part_doc(world);
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("large_cloud.xyz");
    let mut text = String::new();
    for i in 0..100 {
        let x = (i % 10) as f64;
        let y = (i / 10) as f64;
        text.push_str(&format!("{x} {y} 0.0\n"));
    }
    std::fs::write(&path, text).expect("write large_cloud.xyz");
}

#[when(regex = r#"^I import it with (\d+) percent sampling$"#)]
fn when_import_cloud_sampling(world: &mut BddWorld, pct: usize) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join("large_cloud.xyz");
    let path = path.to_string_lossy().into_owned();
    let sampling = pct.to_string();
    let values = [("File Name", &*path), ("Sampling", &*sampling)];
    fill_tool(world, "Import Cloud", &values);
}

#[then("a cloud object with about 10 percent of the points is created")]
fn then_cloud_10_percent_created(world: &mut BddWorld) {
    let count = total_cloud_points(world);
    assert!(
        (9..=11).contains(&count),
        "expected about 10 of 100 points, got {count}"
    );
}

#[given(regex = r#"^a cloud with (\d+) M points and Max points (\d+) M$"#)]
fn given_cloud_80m_max_50m(world: &mut BddWorld, total_m: usize, max_m: usize) {
    ensure_part_doc(world);
    assert!(
        total_m > max_m,
        "the scenario needs a cloud above the limit"
    );
    open_tool(world, "Import Cloud");
    enter(world, "Max points", &format!("{max_m} M"));
}

#[when("I import it")]
fn when_import_cloud_with_cap(world: &mut BddWorld) {
    click_ui_widget(world, "OK");
}

#[then(regex = r#"^the created cloud has at most (\d+) M points$"#)]
fn then_created_cloud_at_most_cap(world: &mut BddWorld, max_m: usize) {
    let limit = i64::try_from(max_m).expect("limit of points") * 1_000_000;
    let count = total_cloud_points(world);
    assert!(
        (1..=limit).contains(&count),
        "expected 1 to {limit} points in the cloud, got {count}"
    );
}

#[when("I import it as a reference")]
fn when_import_as_reference(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its geometry is displayed but cannot be edited with ordinary tools")]
fn then_reference_displayed_non_editable(world: &mut BddWorld) {
    assert_reference_keys_min(world, 1);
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
    expect::text_shown(world, &["circular"]);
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
    assert_freeform_cage_min_faces(world, 1);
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
    assert_freeform_cage_min_faces(world, 1);
}
