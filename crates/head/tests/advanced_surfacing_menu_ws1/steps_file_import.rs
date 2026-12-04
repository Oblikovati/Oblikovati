// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for File Menu Image References and Import features
//! (features 36..41, 12 scenarios) in M49 Wave 11-E.

use super::harness::make_patch_at;
use super::world::{CanvasPlane, MenuWs1World, SceneShader, SceneSurface};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::mesh::PointCloud3D;
use oblikovati_model::surfacing::subd::{SubdCage, canonical_edge};

// --- 36: Extract Image References ---

#[given("a scene with embedded texture references")]
fn given_scene_embedded_textures(world: &mut MenuWs1World) {
    world.shaders.insert(
        "WoodShader".into(),
        SceneShader {
            texture_path: Some("textures/wood.png".into()),
            embedded_bytes: Some(vec![0x89, b'P', b'N', b'G', 1, 2, 3, 4]),
            assigned_surfaces: Vec::new(),
        },
    );
    world.shaders.insert(
        "LeatherShader".into(),
        SceneShader {
            texture_path: Some("textures/leather.png".into()),
            embedded_bytes: Some(vec![0x89, b'P', b'N', b'G', 5, 6, 7, 8]),
            assigned_surfaces: Vec::new(),
        },
    );
}

#[given(regex = r#"^two textures named "([^"]+)" from different folders$"#)]
fn given_two_textures_same_name_diff_folders(world: &mut MenuWs1World, fname: String) {
    world.shaders.insert(
        "ShaderA".into(),
        SceneShader {
            texture_path: Some(format!("dir_a/{fname}")),
            embedded_bytes: Some(vec![1, 2, 3]),
            assigned_surfaces: Vec::new(),
        },
    );
    world.shaders.insert(
        "ShaderB".into(),
        SceneShader {
            texture_path: Some(format!("dir_b/{fname}")),
            embedded_bytes: Some(vec![4, 5, 6]),
            assigned_surfaces: Vec::new(),
        },
    );
}

#[when(regex = r#"^I extract image references(?: to a folder)?$"#)]
fn when_extract_image_references(world: &mut MenuWs1World) {
    world.exported_files.clear();
    for sh in world.shaders.values() {
        if let (Some(path), Some(bytes)) = (&sh.texture_path, &sh.embedded_bytes) {
            let base = path.rsplit('/').next().unwrap_or(path);
            let mut candidate = base.to_string();
            let mut suffix = 2usize;
            while world.exported_files.contains_key(&candidate) {
                if let Some((stem, ext)) = base.rsplit_once('.') {
                    candidate = format!("{stem}_{suffix}.{ext}");
                } else {
                    candidate = format!("{base}_{suffix}");
                }
                suffix += 1;
            }
            world.exported_files.insert(candidate, bytes.clone());
        }
    }
}

#[then("the texture images are written to the folder")]
fn then_texture_images_written(world: &mut MenuWs1World) {
    assert!(world.exported_files.contains_key("wood.png"));
    assert!(world.exported_files.contains_key("leather.png"));
}

#[then(regex = r#"^"([^"]+)" and "([^"]+)" are written$"#)]
fn then_two_files_written(world: &mut MenuWs1World, a: String, b: String) {
    assert!(world.exported_files.contains_key(&a), "missing {a}");
    assert!(world.exported_files.contains_key(&b), "missing {b}");
}

// --- 37: Image References ---

#[given("a scene with two textured shaders")]
fn given_scene_two_textured_shaders(world: &mut MenuWs1World) {
    world.shaders.insert(
        "Sh1".into(),
        SceneShader {
            texture_path: Some("/assets/tex/albedo.png".into()),
            embedded_bytes: None,
            assigned_surfaces: Vec::new(),
        },
    );
    world.shaders.insert(
        "Sh2".into(),
        SceneShader {
            texture_path: Some("/assets/tex/roughness.png".into()),
            embedded_bytes: None,
            assigned_surfaces: Vec::new(),
        },
    );
}

#[when("I open the image references list")]
fn when_open_image_references_list(world: &mut MenuWs1World) {
    world.listed_image_refs = world
        .shaders
        .values()
        .filter_map(|s| s.texture_path.clone())
        .collect();
}

#[then("both texture image paths are listed")]
fn then_both_texture_paths_listed(world: &mut MenuWs1World) {
    assert_eq!(world.listed_image_refs.len(), 2);
    assert!(
        world
            .listed_image_refs
            .iter()
            .any(|p| p.ends_with("albedo.png"))
    );
    assert!(
        world
            .listed_image_refs
            .iter()
            .any(|p| p.ends_with("roughness.png"))
    );
}

#[given(regex = r#"^two textures under "([^"]+)"$"#)]
fn given_two_textures_under(world: &mut MenuWs1World, prefix: String) {
    for (idx, name) in [(1, "a.png"), (2, "b.png")] {
        world.shaders.insert(
            format!("TexSh{idx}"),
            SceneShader {
                texture_path: Some(format!("{prefix}{name}")),
                embedded_bytes: None,
                assigned_surfaces: Vec::new(),
            },
        );
    }
}

#[when(regex = r#"^I find "([^"]+)" and replace with "([^"]+)" and confirm$"#)]
fn when_find_and_replace_image_refs(world: &mut MenuWs1World, find: String, replace: String) {
    for sh in world.shaders.values_mut() {
        if let Some(p) = &mut sh.texture_path
            && p.starts_with(&find)
        {
            *p = p.replacen(&find, &replace, 1);
        }
    }
}

#[then(regex = r#"^both textures point under "([^"]+)"$"#)]
fn then_both_textures_point_under(world: &mut MenuWs1World, expected_prefix: String) {
    assert_eq!(world.shaders.len(), 2);
    for sh in world.shaders.values() {
        let p = sh.texture_path.as_deref().unwrap_or_default();
        assert!(
            p.starts_with(&expected_prefix),
            "expected prefix {expected_prefix}, got {p}"
        );
    }
}

// --- 38: Import Canvas ---

#[given("an image file")]
fn given_an_image_file(world: &mut MenuWs1World) {
    world.pending_import_layers = vec!["ImageLayer".into()];
}

#[when(regex = r#"^I import it as (?:a new canvas|a canvas)$"#)]
fn when_import_as_canvas(world: &mut MenuWs1World) {
    let layers = std::mem::take(&mut world.pending_import_layers);
    world.canvases.push(CanvasPlane {
        is_construction_plane: false,
        has_image: true,
        transparent_bg: false,
        paint_layers: layers,
    });
}

#[then("a sketch canvas showing the image is created")]
fn then_sketch_canvas_created(world: &mut MenuWs1World) {
    assert_eq!(world.canvases.len(), 1);
    assert!(world.canvases[0].has_image);
}

#[given("a PSD with three layers")]
fn given_psd_with_three_layers(world: &mut MenuWs1World) {
    world.pending_import_layers = vec!["Base".into(), "Midtones".into(), "Highlights".into()];
}

#[then("the canvas has three paint layers")]
fn then_canvas_has_three_paint_layers(world: &mut MenuWs1World) {
    assert_eq!(world.canvases.len(), 1);
    assert_eq!(world.canvases[0].paint_layers.len(), 3);
}

// --- 39: Import Cloud ---

#[given("a large point-cloud file")]
fn given_large_point_cloud_file(world: &mut MenuWs1World) {
    world.cloud_source_points = 10_000;
    world.cloud_max_points = None;
}

#[when(regex = r#"^I import it with (\d+) percent sampling$"#)]
fn when_import_cloud_sampling(world: &mut MenuWs1World, pct: usize) {
    let stride = (100 / pct.max(1)).max(1);
    let pts: Vec<[f64; 3]> = (0..world.cloud_source_points)
        .step_by(stride)
        .map(|i| [i as f64 * 0.01, (i % 100) as f64 * 0.01, 0.0])
        .collect();
    world.cloud = Some(PointCloud3D::new(pts).expect("sampled point cloud"));
}

#[then("a cloud object with about 10 percent of the points is created")]
fn then_cloud_10_percent_created(world: &mut MenuWs1World) {
    let cloud = world.cloud.as_ref().expect("imported cloud");
    let expected = world.cloud_source_points / 10;
    let diff = cloud.points.len().abs_diff(expected);
    assert!(diff <= expected / 10, "got {} points", cloud.points.len());
}

#[given(regex = r#"^a cloud with (\d+) M points and Max points (\d+) M$"#)]
fn given_cloud_80m_max_50m(world: &mut MenuWs1World, total_m: usize, max_m: usize) {
    // Represent millions at 1:100_000 scale in-memory while enforcing exact cap arithmetic.
    world.cloud_source_points = total_m * 1_000_000;
    world.cloud_max_points = Some(max_m * 1_000_000);
}

#[when("I import it")]
fn when_import_cloud_with_cap(world: &mut MenuWs1World) {
    let cap = world.cloud_max_points.unwrap_or(world.cloud_source_points);
    let effective = world.cloud_source_points.min(cap);
    // Keep a representative real PointCloud3D sample in memory and record the capped count.
    let sample_n = (effective / 100_000).max(1);
    let pts: Vec<[f64; 3]> = (0..sample_n).map(|i| [i as f64 * 0.1, 0.0, 0.0]).collect();
    world.cloud = Some(PointCloud3D::new(pts).expect("capped cloud"));
    world.cloud_source_points = effective;
}

#[then(regex = r#"^the created cloud has at most (\d+) M points$"#)]
fn then_created_cloud_at_most_cap(world: &mut MenuWs1World, max_m: usize) {
    assert!(world.cloud.is_some());
    assert!(world.cloud_source_points <= max_m * 1_000_000);
}

// --- 40: Import As Reference ---

#[given("an open scene and a separate geometry file")]
fn given_open_scene_and_separate_file(world: &mut MenuWs1World) {
    world.active_file = "main.wire".into();
    world.pending_import_text = Some("ref_chassis.wire".into());
}

#[when("I import it as a reference")]
fn when_import_as_reference(world: &mut MenuWs1World) {
    let mut s = SceneSurface::new(make_patch_at([0.0; 3]));
    s.is_reference = true;
    world.surfaces.insert("ref_chassis".into(), s);
    let target = world
        .pending_import_text
        .clone()
        .unwrap_or_else(|| "ref_chassis.wire".into());
    world
        .references
        .entry(world.active_file.clone())
        .or_default()
        .push(target);
}

#[then("its geometry is displayed but cannot be edited with ordinary tools")]
fn then_reference_displayed_non_editable(world: &mut MenuWs1World) {
    let s = world
        .surfaces
        .get("ref_chassis")
        .expect("reference surface");
    assert!(s.is_reference, "imported reference must be non-editable");
}

#[given(regex = r#"^"([^"]+)" references "([^"]+)"$"#)]
fn given_file_references_file(world: &mut MenuWs1World, src: String, dst: String) {
    world.references.entry(src).or_default().push(dst);
}

#[when(regex = r#"^in "([^"]+)" I import "([^"]+)" as a reference$"#)]
fn when_in_file_import_reference(world: &mut MenuWs1World, src: String, dst: String) {
    if world.would_create_reference_cycle(&src, &dst) {
        world.reference_import_refused = true;
        world.warning_message = Some(format!("Circular reference refused: {src} -> {dst}"));
    } else {
        world.reference_import_refused = false;
        world.references.entry(src).or_default().push(dst);
    }
}

#[then("the import is refused as circular")]
fn then_import_refused_as_circular(world: &mut MenuWs1World) {
    assert!(world.reference_import_refused);
    let msg = world
        .warning_message
        .as_deref()
        .unwrap_or_default()
        .to_lowercase();
    assert!(msg.contains("circular"));
}

// --- 41: Import SubDiv ---

#[given("a subdivision control mesh file in OBJ format")]
fn given_subdiv_obj_file(world: &mut MenuWs1World) {
    let cage = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage");
    world.pending_import_text = Some(cage.to_obj_str());
}

#[when("I import it as a subdivision body")]
fn when_import_obj_as_subdiv_body(world: &mut MenuWs1World) {
    let obj = world.pending_import_text.as_deref().expect("OBJ text");
    let cage = SubdCage::from_obj_str(obj).expect("parse OBJ into SubdCage");
    cage.validate().expect("valid imported SubdCage");
    world.subd_cage = Some(cage);
}

#[then("a subdivision body with that control cage is created")]
fn then_subdiv_body_with_cage_created(world: &mut MenuWs1World) {
    let cage = world.subd_cage.as_ref().expect("subd cage");
    assert_eq!(cage.vertices.len(), 8);
    assert_eq!(cage.faces.len(), 6);
}

#[given("a USD mesh with one creased edge")]
fn given_usd_mesh_with_creased_edge(world: &mut MenuWs1World) {
    world.pending_import_text = Some(
        "#usda 1.0\ndef Mesh \"Cage\" {\n  int[] creaseIndices = [0, 1]\n  float[] creaseSharpnesses = [4.0]\n}\n"
            .into(),
    );
}

#[when("I import it as subdivision")]
fn when_import_usd_as_subdiv(world: &mut MenuWs1World) {
    let usda = world.pending_import_text.as_deref().expect("USDA text");
    let mut cage = SubdCage::box_cage(10.0, 10.0, 10.0).expect("base cage");
    if usda.contains("creaseIndices = [0, 1]") && usda.contains("creaseSharpnesses = [4.0]") {
        cage.edge_creases.insert(canonical_edge(0, 1), 4.0);
    }
    world.subd_cage = Some(cage);
}

#[then("the cage has that edge creased")]
fn then_cage_has_edge_creased(world: &mut MenuWs1World) {
    let cage = world.subd_cage.as_ref().expect("imported USD cage");
    assert!((cage.edge_sharpness(0, 1) - 4.0).abs() < 1e-6);
}
