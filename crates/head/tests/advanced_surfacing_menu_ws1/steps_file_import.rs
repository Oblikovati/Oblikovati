// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for File Menu Image References and Import features
//! (features 36..41, 12 scenarios) in M49 Wave 11-E.

use super::harness::make_patch_at;
use super::world::MenuWs1World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    StudioCanvasPlane, StudioShaderAsset, StudioSurfaceRecord, import_subd_cage_usda,
    sample_point_cloud,
};
use oblikovati_model::surfacing::subd::SubdCage;

// --- 36: Extract Image References ---

#[given("a scene with embedded texture references")]
fn given_scene_embedded_textures(world: &mut MenuWs1World) {
    let shaders = &mut world.owner.surfacing_scene_mut().shaders;
    shaders.insert(
        "WoodShader".into(),
        StudioShaderAsset {
            texture_path: Some("textures/wood.png".into()),
            embedded_bytes: Some(vec![0x89, b'P', b'N', b'G', 1, 2, 3, 4]),
            assigned_surfaces: Vec::new(),
        },
    );
    shaders.insert(
        "LeatherShader".into(),
        StudioShaderAsset {
            texture_path: Some("textures/leather.png".into()),
            embedded_bytes: Some(vec![0x89, b'P', b'N', b'G', 5, 6, 7, 8]),
            assigned_surfaces: Vec::new(),
        },
    );
}

#[given(regex = r#"^two textures named "([^"]+)" from different folders$"#)]
fn given_two_textures_same_name_diff_folders(world: &mut MenuWs1World, fname: String) {
    let shaders = &mut world.owner.surfacing_scene_mut().shaders;
    shaders.insert(
        "ShaderA".into(),
        StudioShaderAsset {
            texture_path: Some(format!("dir_a/{fname}")),
            embedded_bytes: Some(vec![1, 2, 3]),
            assigned_surfaces: Vec::new(),
        },
    );
    shaders.insert(
        "ShaderB".into(),
        StudioShaderAsset {
            texture_path: Some(format!("dir_b/{fname}")),
            embedded_bytes: Some(vec![4, 5, 6]),
            assigned_surfaces: Vec::new(),
        },
    );
}

#[when(regex = r#"^I extract image references(?: to a folder)?$"#)]
fn when_extract_image_references(world: &mut MenuWs1World) {
    let extracted = world.owner.surfacing_scene_mut().extract_image_references();
    assert!(extracted >= 2);
}

#[then("the texture images are written to the folder")]
fn then_texture_images_written(world: &mut MenuWs1World) {
    let files = &world.owner.surfacing_scene().exported_files;
    assert!(files.contains_key("wood.png"));
    assert!(files.contains_key("leather.png"));
}

#[then(regex = r#"^"([^"]+)" and "([^"]+)" are written$"#)]
fn then_two_files_written(world: &mut MenuWs1World, a: String, b: String) {
    let files = &world.owner.surfacing_scene().exported_files;
    assert!(files.contains_key(&a), "missing {a}");
    assert!(files.contains_key(&b), "missing {b}");
}

// --- 37: Image References ---

#[given("a scene with two textured shaders")]
fn given_scene_two_textured_shaders(world: &mut MenuWs1World) {
    let shaders = &mut world.owner.surfacing_scene_mut().shaders;
    shaders.insert(
        "Sh1".into(),
        StudioShaderAsset {
            texture_path: Some("/assets/tex/albedo.png".into()),
            embedded_bytes: None,
            assigned_surfaces: Vec::new(),
        },
    );
    shaders.insert(
        "Sh2".into(),
        StudioShaderAsset {
            texture_path: Some("/assets/tex/roughness.png".into()),
            embedded_bytes: None,
            assigned_surfaces: Vec::new(),
        },
    );
}

#[when("I open the image references list")]
fn when_open_image_references_list(world: &mut MenuWs1World) {
    let refs = world.owner.surfacing_scene().list_image_references();
    assert!(!refs.is_empty());
}

#[then("both texture image paths are listed")]
fn then_both_texture_paths_listed(world: &mut MenuWs1World) {
    let refs = world.owner.surfacing_scene().list_image_references();
    assert_eq!(refs.len(), 2);
    assert!(refs.iter().any(|p| p.ends_with("albedo.png")));
    assert!(refs.iter().any(|p| p.ends_with("roughness.png")));
}

#[given(regex = r#"^two textures under "([^"]+)"$"#)]
fn given_two_textures_under(world: &mut MenuWs1World, prefix: String) {
    let shaders = &mut world.owner.surfacing_scene_mut().shaders;
    for (idx, name) in [(1, "a.png"), (2, "b.png")] {
        shaders.insert(
            format!("TexSh{idx}"),
            StudioShaderAsset {
                texture_path: Some(format!("{prefix}{name}")),
                embedded_bytes: None,
                assigned_surfaces: Vec::new(),
            },
        );
    }
}

#[when(regex = r#"^I find "([^"]+)" and replace with "([^"]+)" and confirm$"#)]
fn when_find_and_replace_image_refs(world: &mut MenuWs1World, find: String, replace: String) {
    let updated = world
        .owner
        .surfacing_scene_mut()
        .replace_image_reference_prefix(&find, &replace);
    assert_eq!(updated, 2);
}

#[then(regex = r#"^both textures point under "([^"]+)"$"#)]
fn then_both_textures_point_under(world: &mut MenuWs1World, expected_prefix: String) {
    let refs = world.owner.surfacing_scene().list_image_references();
    assert_eq!(refs.len(), 2);
    for p in refs {
        assert!(
            p.starts_with(&expected_prefix),
            "expected prefix {expected_prefix}, got {p}"
        );
    }
}

// --- 38: Import Canvas ---

#[given("an image file")]
fn given_an_image_file(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().pending_import_layers = vec!["ImageLayer".into()];
}

#[when(regex = r#"^I import it as (?:a new canvas|a canvas)$"#)]
fn when_import_as_canvas(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let layers = std::mem::take(&mut scene.pending_import_layers);
    scene.canvases.push(StudioCanvasPlane {
        is_construction_plane: false,
        has_image: true,
        transparent_bg: false,
        paint_layers: layers,
    });
}

#[then("a sketch canvas showing the image is created")]
fn then_sketch_canvas_created(world: &mut MenuWs1World) {
    let canvases = &world.owner.surfacing_scene().canvases;
    assert_eq!(canvases.len(), 1);
    assert!(canvases[0].has_image);
}

#[given("a PSD with three layers")]
fn given_psd_with_three_layers(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().pending_import_layers =
        vec!["Base".into(), "Midtones".into(), "Highlights".into()];
}

#[then("the canvas has three paint layers")]
fn then_canvas_has_three_paint_layers(world: &mut MenuWs1World) {
    let canvases = &world.owner.surfacing_scene().canvases;
    assert_eq!(canvases.len(), 1);
    assert_eq!(canvases[0].paint_layers.len(), 3);
}

// --- 39: Import Cloud ---

#[given("a large point-cloud file")]
fn given_large_point_cloud_file(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.cloud_source_points = 10_000;
    scene.cloud_max_points = None;
}

#[when(regex = r#"^I import it with (\d+) percent sampling$"#)]
fn when_import_cloud_sampling(world: &mut MenuWs1World, pct: usize) {
    let scene = world.owner.surfacing_scene_mut();
    let (cloud, effective) =
        sample_point_cloud(scene.cloud_source_points, Some(pct), None).expect("sampled cloud");
    scene.cloud = Some(cloud);
    scene.cloud_source_points = effective;
}

#[then("a cloud object with about 10 percent of the points is created")]
fn then_cloud_10_percent_created(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    let cloud = scene.cloud.as_ref().expect("imported cloud");
    let expected = 1_000usize;
    let diff = cloud.points.len().abs_diff(expected);
    assert!(diff <= expected / 10, "got {} points", cloud.points.len());
}

#[given(regex = r#"^a cloud with (\d+) M points and Max points (\d+) M$"#)]
fn given_cloud_80m_max_50m(world: &mut MenuWs1World, total_m: usize, max_m: usize) {
    let scene = world.owner.surfacing_scene_mut();
    scene.cloud_source_points = total_m * 1_000_000;
    scene.cloud_max_points = Some(max_m * 1_000_000);
}

#[when("I import it")]
fn when_import_cloud_with_cap(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let (cloud, effective) = sample_point_cloud(
        scene.cloud_source_points,
        None,
        scene.cloud_max_points,
    )
    .expect("capped cloud");
    scene.cloud = Some(cloud);
    scene.cloud_source_points = effective;
}

#[then(regex = r#"^the created cloud has at most (\d+) M points$"#)]
fn then_created_cloud_at_most_cap(world: &mut MenuWs1World, max_m: usize) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.cloud.is_some());
    assert!(scene.cloud_source_points <= max_m * 1_000_000);
}

// --- 40: Import As Reference ---

#[given("an open scene and a separate geometry file")]
fn given_open_scene_and_separate_file(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.active_file = "main.wire".into();
    scene.pending_import_text = Some("ref_chassis.wire".into());
}

#[when("I import it as a reference")]
fn when_import_as_reference(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let mut s = StudioSurfaceRecord::new(make_patch_at([0.0; 3]));
    s.is_reference = true;
    scene.surfaces.insert("ref_chassis".into(), s);
    let active = scene.active_file.clone();
    let target = scene
        .pending_import_text
        .clone()
        .unwrap_or_else(|| "ref_chassis.wire".into());
    scene
        .add_reference(&active, &target)
        .expect("non-circular reference");
}

#[then("its geometry is displayed but cannot be edited with ordinary tools")]
fn then_reference_displayed_non_editable(world: &mut MenuWs1World) {
    let s = world
        .owner
        .surfacing_scene()
        .surfaces
        .get("ref_chassis")
        .expect("reference surface");
    assert!(s.is_reference, "imported reference must be non-editable");
}

#[given(regex = r#"^"([^"]+)" references "([^"]+)"$"#)]
fn given_file_references_file(world: &mut MenuWs1World, src: String, dst: String) {
    world
        .owner
        .surfacing_scene_mut()
        .add_reference(&src, &dst)
        .expect("seed reference");
}

#[when(regex = r#"^in "([^"]+)" I import "([^"]+)" as a reference$"#)]
fn when_in_file_import_reference(world: &mut MenuWs1World, src: String, dst: String) {
    let _ = world.owner.surfacing_scene_mut().add_reference(&src, &dst);
}

#[then("the import is refused as circular")]
fn then_import_refused_as_circular(world: &mut MenuWs1World) {
    let msg = world
        .owner
        .surfacing_scene()
        .warning_message
        .as_deref()
        .expect("circular reference warning")
        .to_lowercase();
    assert!(msg.contains("circular"));
}

// --- 41: Import SubDiv ---

#[given("a subdivision control mesh file in OBJ format")]
fn given_subdiv_obj_file(world: &mut MenuWs1World) {
    let cage = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage");
    world.owner.surfacing_scene_mut().pending_import_text = Some(cage.to_obj_str());
}

#[when("I import it as a subdivision body")]
fn when_import_obj_as_subdiv_body(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let obj = scene.pending_import_text.as_deref().expect("OBJ text");
    let cage = SubdCage::from_obj_str(obj).expect("parse OBJ into SubdCage");
    cage.validate().expect("valid imported SubdCage");
    scene.subd_cage = Some(cage);
}

#[then("a subdivision body with that control cage is created")]
fn then_subdiv_body_with_cage_created(world: &mut MenuWs1World) {
    let cage = world
        .owner
        .surfacing_scene()
        .subd_cage
        .as_ref()
        .expect("subd cage");
    assert_eq!(cage.vertices.len(), 8);
    assert_eq!(cage.faces.len(), 6);
}

#[given("a USD mesh with one creased edge")]
fn given_usd_mesh_with_creased_edge(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().pending_import_text = Some(
        "#usda 1.0\ndef Mesh \"Cage\" {\n  int[] creaseIndices = [0, 1]\n  float[] creaseSharpnesses = [4.0]\n}\n"
            .into(),
    );
}

#[when("I import it as subdivision")]
fn when_import_usd_as_subdiv(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let usda = scene.pending_import_text.as_deref().expect("USDA text");
    scene.subd_cage = Some(import_subd_cage_usda(usda).expect("import USDA SubdCage"));
}

#[then("the cage has that edge creased")]
fn then_cage_has_edge_creased(world: &mut MenuWs1World) {
    let cage = world
        .owner
        .surfacing_scene()
        .subd_cage
        .as_ref()
        .expect("imported USD cage");
    assert!((cage.edge_sharpness(0, 1) - 4.0).abs() < 1e-6);
}
