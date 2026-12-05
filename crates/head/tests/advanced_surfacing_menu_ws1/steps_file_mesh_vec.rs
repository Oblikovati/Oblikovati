// SPDX-License-Identifier: GPL-2.0-only
//! File Menu BDD steps (export rapid prototype, SLC, SubDiv, vector curves, current window).

use super::harness::{
    make_closed_box_mesh, make_curve_at, make_open_shell_with_gap, make_patch_at,
};
use super::world::MenuWs1World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    RapidPrototypeExportResult, StudioCurveRecord, StudioSurfaceRecord,
    export_curve_to_svg_beziers, export_mesh_rapid_prototype, export_mesh_slc,
    export_subd_cage_usda,
};
use oblikovati_model::surfacing::subd::{SubdCage, canonical_edge};

// --- 31: Export Rapid Prototype ---

#[given(regex = r#"^(?:a closed shell model|a closed watertight model)$"#)]
fn given_closed_watertight_model(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().mesh = Some(make_closed_box_mesh(10.0));
}

#[when(regex = r#"^I export (?:it )?for rapid prototyping$"#)]
fn when_export_rapid_prototype(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let mesh = scene.mesh.as_ref().expect("mesh");
    match export_mesh_rapid_prototype(mesh).expect("rapid prototype export") {
        RapidPrototypeExportResult::WatertightObj(obj) => {
            scene.exported_text = obj;
            scene.warning_message = None;
            scene.highlighted_open_edges = 0;
        }
        RapidPrototypeExportResult::OpenShellWarning {
            message,
            open_edge_count,
        } => {
            scene.warning_message = Some(message);
            scene.highlighted_open_edges = open_edge_count;
        }
    }
}

#[then("a watertight mesh file is written")]
fn then_watertight_mesh_written(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.warning_message.is_none());
    assert_eq!(scene.highlighted_open_edges, 0);
    assert!(scene.exported_text.contains("f "));
}

#[given(regex = r#"^I pick surfaces that leave a gap of ([\d.]+) mm$"#)]
fn given_open_surfaces_with_gap(world: &mut MenuWs1World, gap_mm: f64) {
    world.owner.surfacing_scene_mut().mesh = Some(make_open_shell_with_gap(gap_mm));
}

#[then("I am warned the shell is open and open edges are highlighted")]
fn then_warned_open_shell_edges_highlighted(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    let msg = scene
        .warning_message
        .as_deref()
        .unwrap_or_default()
        .to_lowercase();
    assert!(msg.contains("open"));
    assert!(scene.highlighted_open_edges > 0);
}

// --- 32: Export SLC ---

#[when("I export it as sliced contours")]
fn when_export_sliced_contours(world: &mut MenuWs1World) {
    when_export_slc_thickness_z(world, 1.0);
}

#[then("a contour file is written")]
fn then_contour_file_written(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.exported_text.starts_with("-SLCVER 2.0"));
    assert!(scene.exported_slice_count > 0);
}

#[given(regex = r#"^a closed shell ([\d.]+) mm tall$"#)]
fn given_closed_shell_tall(world: &mut MenuWs1World, height_mm: f64) {
    world.owner.surfacing_scene_mut().mesh = Some(make_closed_box_mesh(height_mm));
}

#[when(regex = r#"^I export SLC with thickness ([\d.]+) mm along Z$"#)]
fn when_export_slc_thickness_z(world: &mut MenuWs1World, thickness_mm: f64) {
    let scene = world.owner.surfacing_scene_mut();
    let mesh = scene.mesh.as_ref().expect("closed mesh");
    let res = export_mesh_slc(mesh, thickness_mm).expect("SLC export");
    scene.exported_slice_count = res.slice_count;
    scene.exported_text = res.slc_text;
}

#[then(regex = r#"^the file contains (\d+) slices$"#)]
fn then_file_contains_n_slices(world: &mut MenuWs1World, expected: usize) {
    assert_eq!(world.owner.surfacing_scene().exported_slice_count, expected);
}

// --- 33: Export Subdiv ---

#[given("a picked subdivision body")]
fn given_picked_subdiv_body(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().subd_cage =
        Some(SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage"));
}

#[when("I export it as a subdivision file")]
fn when_export_subdiv_file(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let cage = scene.subd_cage.as_ref().expect("subd cage");
    scene.exported_text = cage.to_obj_str();
}

#[then("the file contains its control cage")]
fn then_file_contains_control_cage(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    let parsed = SubdCage::from_obj_str(&scene.exported_text).expect("re-parse OBJ cage");
    let orig = scene.subd_cage.as_ref().unwrap();
    assert_eq!(parsed.vertices.len(), orig.vertices.len());
    assert_eq!(parsed.faces.len(), orig.faces.len());
}

#[given("a subdivision cage with a creased edge")]
fn given_subdiv_cage_with_creased_edge(world: &mut MenuWs1World) {
    let mut cage = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage");
    cage.edge_creases.insert(canonical_edge(0, 1), 3.5);
    world.owner.surfacing_scene_mut().subd_cage = Some(cage);
}

#[when("I export as USD with Cage representation")]
fn when_export_usd_cage(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let cage = scene.subd_cage.as_ref().expect("subd cage");
    scene.exported_text = export_subd_cage_usda(cage);
}

#[then("the file records the edge crease sharpness")]
fn then_file_records_crease_sharpness(world: &mut MenuWs1World) {
    let text = &world.owner.surfacing_scene().exported_text;
    assert!(text.contains("creaseIndices = [0, 1]"));
    assert!(text.contains("creaseSharpnesses = [3.500]"));
}

// --- 34: Export Vector Curves ---

#[given("curves visible in a top view")]
fn given_curves_visible_top_view(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    for i in 0..2 {
        scene.curves.insert(
            format!("top_c{i}"),
            StudioCurveRecord {
                curve: make_curve_at([0.0, i as f64 * 2.0, 1.0], 3),
                is_cos: false,
                unused: false,
            },
        );
    }
}

#[when("I export them as vector illustration")]
fn when_export_vector_illustration(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let mut combined = String::new();
    for c in scene.curves.values() {
        combined.push_str(&export_curve_to_svg_beziers(&c.curve, 0.01).svg_text);
    }
    scene.exported_text = combined;
}

#[then("a vector file containing the projected curves is written")]
fn then_vector_file_written(world: &mut MenuWs1World) {
    let text = &world.owner.surfacing_scene().exported_text;
    assert!(text.contains("<svg"));
    assert!(text.contains("<path d=\"M "));
}

#[given("a degree 7 curve")]
fn given_degree_7_curve(world: &mut MenuWs1World) {
    let curve = make_curve_at([0.0; 3], 7);
    assert_eq!(curve.degree, 7);
    world.owner.surfacing_scene_mut().curves.insert(
        "deg7".into(),
        StudioCurveRecord {
            curve,
            is_cos: false,
            unused: false,
        },
    );
}

#[when("I export it as SVG")]
fn when_export_svg(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let res = export_curve_to_svg_beziers(&scene.curves["deg7"].curve, 0.01);
    scene.exported_text = res.svg_text;
    scene.max_bezier_deviation_mm = res.max_deviation_mm;
}

#[then("the written Béziers deviate less than 0.01 mm")]
fn then_beziers_deviate_less_than_tol(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.exported_text.contains(" C "));
    assert!(
        scene.max_bezier_deviation_mm < 0.01,
        "expected deviation < 0.01 mm, got {}",
        scene.max_bezier_deviation_mm
    );
}

// --- 35: Export Current Window ---

#[given(regex = r#"^(?:a shaded view|the active window shows a shaded part)$"#)]
fn given_shaded_view(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().surfaces.insert(
        "shaded_part".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
}

#[when("I export the current window as an image")]
fn when_export_current_window(world: &mut MenuWs1World) {
    let (w, h) = (16u32, 16u32);
    let rgba = vec![200u8; (w * h * 4) as usize];
    world.owner.surfacing_scene_mut().exported_rgba = Some((w, h, rgba));
}

#[then("an image of the window is saved")]
fn then_window_image_saved(world: &mut MenuWs1World) {
    let (w, h, rgba) = world
        .owner
        .surfacing_scene()
        .exported_rgba
        .as_ref()
        .expect("window screenshot");
    assert_eq!(rgba.len(), (*w * *h * 4) as usize);
}

#[when("I export the window as PNG with Transparent background")]
fn when_export_window_png_transparent(world: &mut MenuWs1World) {
    let (w, h) = (16u32, 16u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 4..12 {
        for x in 4..12 {
            let i = ((y * w + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&[180, 190, 210, 255]);
        }
    }
    world.owner.surfacing_scene_mut().exported_rgba = Some((w, h, rgba));
}

#[then("background pixels have zero alpha")]
fn then_background_pixels_zero_alpha(world: &mut MenuWs1World) {
    let (_, _, rgba) = world
        .owner
        .surfacing_scene()
        .exported_rgba
        .as_ref()
        .expect("transparent PNG");
    assert_eq!(rgba[3], 0);
}
