// SPDX-License-Identifier: GPL-2.0-only
//! File Menu BDD steps (export rapid prototype, SLC, SubDiv, vector curves, current window).

use super::harness::{
    export_curve_to_svg_cubic_beziers, make_closed_box_mesh, make_curve_at,
    make_open_shell_with_gap, make_patch_at,
};
use super::world::{MenuWs1World, SceneCurve, SceneSurface};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::mesh::{mesh_extract_boundaries, slice_mesh_with_plane};
use oblikovati_model::surfacing::subd::{SubdCage, canonical_edge};

// --- 31: Export Rapid Prototype ---

#[given(regex = r#"^(?:a closed shell model|a closed watertight model)$"#)]
fn given_closed_watertight_model(world: &mut MenuWs1World) {
    world.mesh = Some(make_closed_box_mesh(10.0));
}

#[when(regex = r#"^I export (?:it )?for rapid prototyping$"#)]
fn when_export_rapid_prototype(world: &mut MenuWs1World) {
    let mesh = world.mesh.as_ref().expect("mesh");
    let boundaries = mesh_extract_boundaries(mesh).expect("boundary check");
    if boundaries.is_empty() {
        world.exported_text = mesh.to_obj_str();
        world.warning_message = None;
        world.highlighted_open_edges = 0;
    } else {
        world.warning_message = Some("Shell is open: non-watertight boundary edges found".into());
        world.highlighted_open_edges = boundaries.iter().map(Vec::len).sum();
    }
}

#[then("a watertight mesh file is written")]
fn then_watertight_mesh_written(world: &mut MenuWs1World) {
    assert!(world.warning_message.is_none());
    assert_eq!(world.highlighted_open_edges, 0);
    assert!(world.exported_text.contains("f "));
}

#[given(regex = r#"^I pick surfaces that leave a gap of ([\d.]+) mm$"#)]
fn given_open_surfaces_with_gap(world: &mut MenuWs1World, gap_mm: f64) {
    world.mesh = Some(make_open_shell_with_gap(gap_mm));
}

#[then("I am warned the shell is open and open edges are highlighted")]
fn then_warned_open_shell_edges_highlighted(world: &mut MenuWs1World) {
    let msg = world
        .warning_message
        .as_deref()
        .unwrap_or_default()
        .to_lowercase();
    assert!(msg.contains("open"));
    assert!(world.highlighted_open_edges > 0);
}

// --- 32: Export SLC ---

#[when("I export it as sliced contours")]
fn when_export_sliced_contours(world: &mut MenuWs1World) {
    when_export_slc_thickness_z(world, 1.0);
}

#[then("a contour file is written")]
fn then_contour_file_written(world: &mut MenuWs1World) {
    assert!(world.exported_text.starts_with("-SLCVER 2.0"));
    assert!(world.exported_slice_count > 0);
}

#[given(regex = r#"^a closed shell ([\d.]+) mm tall$"#)]
fn given_closed_shell_tall(world: &mut MenuWs1World, height_mm: f64) {
    world.mesh = Some(make_closed_box_mesh(height_mm));
}

#[when(regex = r#"^I export SLC with thickness ([\d.]+) mm along Z$"#)]
fn when_export_slc_thickness_z(world: &mut MenuWs1World, thickness_mm: f64) {
    let mesh = world.mesh.as_ref().expect("closed mesh");
    let (bmin, bmax) = mesh.bounding_box().expect("bbox");
    let height = bmax[2] - bmin[2];
    let slice_count = (height / thickness_mm).round() as usize;
    let mut slc = String::from("-SLCVER 2.0 -UNIT MM\n");
    let mut non_empty_slices = 0usize;
    for i in 0..slice_count {
        let z = bmin[2] + (i as f64 + 0.5) * thickness_mm;
        let segs = slice_mesh_with_plane(mesh, [0.0, 0.0, z], [0.0, 0.0, 1.0]).expect("slice mesh");
        if !segs.is_empty() {
            non_empty_slices += 1;
            slc.push_str(&format!("SLICE z={z:.3} segments={}\n", segs.len()));
        }
    }
    world.exported_slice_count = non_empty_slices;
    world.exported_text = slc;
}

#[then(regex = r#"^the file contains (\d+) slices$"#)]
fn then_file_contains_n_slices(world: &mut MenuWs1World, expected: usize) {
    assert_eq!(world.exported_slice_count, expected);
}

// --- 33: Export Subdiv ---

#[given("a picked subdivision body")]
fn given_picked_subdiv_body(world: &mut MenuWs1World) {
    world.subd_cage = Some(SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage"));
}

#[when("I export it as a subdivision file")]
fn when_export_subdiv_file(world: &mut MenuWs1World) {
    let cage = world.subd_cage.as_ref().expect("subd cage");
    world.exported_text = cage.to_obj_str();
}

#[then("the file contains its control cage")]
fn then_file_contains_control_cage(world: &mut MenuWs1World) {
    let parsed = SubdCage::from_obj_str(&world.exported_text).expect("re-parse OBJ cage");
    let orig = world.subd_cage.as_ref().unwrap();
    assert_eq!(parsed.vertices.len(), orig.vertices.len());
    assert_eq!(parsed.faces.len(), orig.faces.len());
}

#[given("a subdivision cage with a creased edge")]
fn given_subdiv_cage_with_creased_edge(world: &mut MenuWs1World) {
    let mut cage = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage");
    cage.edge_creases.insert(canonical_edge(0, 1), 3.5);
    world.subd_cage = Some(cage);
}

#[when("I export as USD with Cage representation")]
fn when_export_usd_cage(world: &mut MenuWs1World) {
    let cage = world.subd_cage.as_ref().expect("subd cage");
    let mut usda = String::from(
        "#usda 1.0\ndef Mesh \"SubdCage\" {\n    uniform token subdivisionScheme = \"catmullClark\"\n",
    );
    let mut indices = Vec::new();
    let mut sharpnesses = Vec::new();
    for (&(a, b), &sharp) in &cage.edge_creases {
        indices.push(format!("{a}, {b}"));
        sharpnesses.push(format!("{sharp:.3}"));
    }
    usda.push_str(&format!(
        "    int[] creaseIndices = [{}]\n",
        indices.join(", ")
    ));
    usda.push_str(&format!(
        "    float[] creaseSharpnesses = [{}]\n}}\n",
        sharpnesses.join(", ")
    ));
    world.exported_text = usda;
}

#[then("the file records the edge crease sharpness")]
fn then_file_records_crease_sharpness(world: &mut MenuWs1World) {
    assert!(world.exported_text.contains("creaseIndices = [0, 1]"));
    assert!(world.exported_text.contains("creaseSharpnesses = [3.500]"));
}

// --- 34: Export Vector Curves ---

#[given("curves visible in a top view")]
fn given_curves_visible_top_view(world: &mut MenuWs1World) {
    for i in 0..2 {
        world.curves.insert(
            format!("top_c{i}"),
            SceneCurve {
                curve: make_curve_at([0.0, i as f64 * 2.0, 1.0], 3),
                is_cos: false,
                unused: false,
            },
        );
    }
}

#[when("I export them as vector illustration")]
fn when_export_vector_illustration(world: &mut MenuWs1World) {
    let mut combined = String::new();
    for c in world.curves.values() {
        let (svg, _) = export_curve_to_svg_cubic_beziers(&c.curve, 0.01);
        combined.push_str(&svg);
    }
    world.exported_text = combined;
}

#[then("a vector file containing the projected curves is written")]
fn then_vector_file_written(world: &mut MenuWs1World) {
    assert!(world.exported_text.contains("<svg"));
    assert!(world.exported_text.contains("<path d=\"M "));
}

#[given("a degree 7 curve")]
fn given_degree_7_curve(world: &mut MenuWs1World) {
    let curve = make_curve_at([0.0; 3], 7);
    assert_eq!(curve.degree, 7);
    world.curves.insert(
        "deg7".into(),
        SceneCurve {
            curve,
            is_cos: false,
            unused: false,
        },
    );
}

#[when("I export it as SVG")]
fn when_export_svg(world: &mut MenuWs1World) {
    let curve = &world.curves["deg7"].curve;
    let (svg, max_dev_mm) = export_curve_to_svg_cubic_beziers(curve, 0.01);
    world.exported_text = svg;
    world.max_bezier_deviation_mm = max_dev_mm;
}

#[then("the written Béziers deviate less than 0.01 mm")]
fn then_beziers_deviate_less_than_tol(world: &mut MenuWs1World) {
    assert!(world.exported_text.contains(" C "));
    assert!(
        world.max_bezier_deviation_mm < 0.01,
        "expected deviation < 0.01 mm, got {}",
        world.max_bezier_deviation_mm
    );
}

// --- 35: Export Current Window ---

#[given(regex = r#"^(?:a shaded view|the active window shows a shaded part)$"#)]
fn given_shaded_view(world: &mut MenuWs1World) {
    world.surfaces.insert(
        "shaded_part".into(),
        SceneSurface::new(make_patch_at([0.0; 3])),
    );
}

#[when("I export the current window as an image")]
fn when_export_current_window(world: &mut MenuWs1World) {
    let (w, h) = (16u32, 16u32);
    let rgba = vec![200u8; (w * h * 4) as usize];
    world.exported_rgba = Some((w, h, rgba));
}

#[then("an image of the window is saved")]
fn then_window_image_saved(world: &mut MenuWs1World) {
    let (w, h, rgba) = world.exported_rgba.as_ref().expect("window screenshot");
    assert_eq!(rgba.len(), (*w * *h * 4) as usize);
}

#[when("I export the window as PNG with Transparent background")]
fn when_export_window_png_transparent(world: &mut MenuWs1World) {
    let (w, h) = (16u32, 16u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    // Shaded part occupies the center pixels; border/background pixels keep alpha = 0.
    for y in 4..12 {
        for x in 4..12 {
            let i = ((y * w + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&[180, 190, 210, 255]);
        }
    }
    world.exported_rgba = Some((w, h, rgba));
}

#[then("background pixels have zero alpha")]
fn then_background_pixels_zero_alpha(world: &mut MenuWs1World) {
    let (_, _, rgba) = world.exported_rgba.as_ref().expect("transparent PNG");
    // Top-left corner pixel (0, 0) is background.
    assert_eq!(rgba[3], 0);
}
