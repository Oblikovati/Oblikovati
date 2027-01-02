// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_mesh_vec.rs` (#4304).

use super::{
    solid_files::{assert_watertight, contour_slices},
    vector_file::{deviation, paths_in_file, samples},
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_subd_body, set_viewport_orientation,
};
use crate::steps::advanced_surfacing::{
    audit::collections::add_flat_patch,
    domain_checks::{create_creased_freeform_box, query_latest_freeform_cage},
    edit_panel::set_open_choice,
    nav_pick::view_pick::pick_all,
    shared::{
        add_named_feature, click_ui_widget, create_cv_curve, create_nurbs_primitive, exec_cmd,
    },
    surfaces_ext::faces::add_box,
    tool_windows::{fill_field, fill_tool, open_tool},
};
use crate::steps::{
    camera_view::{cross, dot, unit},
    drawing::frame_probe::decode_png_rgba,
    expect,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{types::TOP_VIEW_ORIENTATION, wire::CaptureViewportArgs};
use serde_json::json;
use std::path::PathBuf;

const CONTOURS: &str = "contours.slc";
const CAGE: &str = "cage.obj";
const USD: &str = "cage.usda";
const WINDOW: &str = "window.png";

#[given(regex = r#"^(?:a closed shell model|a closed watertight model)$"#)]
fn given_closed_watertight_model(world: &mut BddWorld) {
    add_box(world, "WatertightBody", [[0.0; 3], [5.0, 4.0, 3.0]]);
    pick_body(world, "WatertightBody");
}

/// The export tools take the picked objects.
fn pick_body(world: &mut BddWorld, name: &str) {
    pick_all(world, &[name]);
}

#[when(regex = r#"^I export (?:it )?for rapid prototyping$"#)]
fn when_export_rapid_prototype(world: &mut BddWorld) {
    let path = exported_path(world, "prototype.stl");
    fill_tool(world, "Export Rapid Prototype", &[("File Name", &path)]);
}

fn exported_path(world: &mut BddWorld, name: &str) -> String {
    vector_file(world, name).to_string_lossy().into_owned()
}

/// The bytes of a file that the application wrote.
fn exported_bytes(world: &mut BddWorld, name: &str) -> Vec<u8> {
    let path = vector_file(world, name);
    let bytes = std::fs::read(&path);
    let bytes = bytes.unwrap_or_else(|e| panic!("exported file {}: {e}", path.display()));
    assert!(!bytes.is_empty(), "{}: the file is empty", path.display());
    bytes
}

#[then("a watertight mesh file is written")]
fn then_watertight_mesh_written(world: &mut BddWorld) {
    assert_watertight(&exported_bytes(world, "prototype.stl"));
}

#[given(regex = r#"^I pick surfaces that leave a gap of ([\d.]+) mm$"#)]
fn given_open_surfaces_with_gap(world: &mut BddWorld, gap_mm: f64) {
    add_flat_patch(world, "GapPatch1", [0.0, 10.0], [0.0, 10.0]);
    let start = 10.0 + gap_mm / 10.0;
    add_flat_patch(world, "GapPatch2", [start, start + 10.0], [0.0, 10.0]);
    pick_all(world, &["GapPatch1", "GapPatch2"]);
}

#[then("I am warned the shell is open and open edges are highlighted")]
fn then_warned_open_shell_edges_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["shell is open"]);
    // Two flat surfaces have four free edges each.
    let picked = picked_items(world);
    let edges = picked.iter().filter(|item| item.starts_with("edge:"));
    assert_eq!(edges.count(), 8, "highlighted items: {picked:?}");
    let path = vector_file(world, "prototype.stl");
    assert!(!path.exists(), "the application wrote an open shell");
}

fn picked_items(world: &BddWorld) -> Vec<String> {
    let client = world.client().expect("wire client");
    let picked = client.model().selection().expect("model.selection");
    picked.refs.unwrap_or_default()
}

#[when("I export it as sliced contours")]
fn when_export_sliced_contours(world: &mut BddWorld) {
    export_contours(world, "1 mm");
}

fn export_contours(world: &mut BddWorld, thickness: &str) {
    let path = exported_path(world, CONTOURS);
    let entries = [("File Name", path.as_str()), ("Thickness", thickness)];
    fill_tool(world, "Export Sliced Contours", &entries);
}

#[then("a contour file is written")]
fn then_contour_file_written(world: &mut BddWorld) {
    let slices = contour_slices(&exported_bytes(world, CONTOURS));
    // The model is 30 mm high, and a slice is in the middle of each layer of 1 mm.
    assert_eq!(slices.len(), 30, "slices {slices:?}");
    assert_eq!(slices[0], (0.5, 1), "the first slice");
}

#[given(regex = r#"^a closed shell ([\d.]+) mm tall$"#)]
fn given_closed_shell_tall(world: &mut BddWorld, height_mm: f64) {
    add_box(world, "TallShell", [[0.0; 3], [5.0, 5.0, height_mm / 10.0]]);
    pick_body(world, "TallShell");
}

#[when(regex = r#"^I export SLC with thickness ([\d.]+) mm along Z$"#)]
fn when_export_slc_thickness_z(world: &mut BddWorld, thickness_mm: f64) {
    export_contours(world, &format!("{thickness_mm} mm"));
}

#[then(regex = r#"^the file contains (\d+) slices$"#)]
fn then_file_contains_n_slices(world: &mut BddWorld, expected: usize) {
    let slices = contour_slices(&exported_bytes(world, CONTOURS));
    assert_eq!(slices.len(), expected, "slices {slices:?}");
    expect::text_shown(world, &[&format!("{expected} slices")]);
}

#[given("a picked subdivision body")]
fn given_picked_subdiv_body(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
    pick_body(world, "BaseSubD");
}

#[when("I export it as a subdivision file")]
fn when_export_subdiv_file(world: &mut BddWorld) {
    let path = exported_path(world, CAGE);
    fill_tool(world, "Export Active as Subdiv", &[("File Name", &path)]);
}

#[then("the file contains its control cage")]
fn then_file_contains_control_cage(world: &mut BddWorld) {
    let bytes = exported_bytes(world, CAGE);
    let text = String::from_utf8_lossy(&bytes);
    let count = |mark| text.lines().filter(|line| line.starts_with(mark)).count();
    let cage = query_latest_freeform_cage(world);
    let expected = [
        cage.vertices.map(|it| it.len()),
        cage.faces.map(|it| it.len()),
    ];
    assert_eq!([Some(count("v ")), Some(count("f "))], expected, "{text}");
}

#[given("a subdivision cage with a creased edge")]
fn given_subdiv_cage_with_creased_edge(world: &mut BddWorld) {
    create_creased_freeform_box(world, "BaseSubD", 1.0);
    pick_body(world, "BaseSubD");
}

#[when("I export as USD with Cage representation")]
fn when_export_usd_cage(world: &mut BddWorld) {
    let path = exported_path(world, USD);
    open_tool(world, "Export Active as Subdiv");
    set_open_choice(world, "Format", "USD");
    set_open_choice(world, "Representation", "Cage");
    fill_field(world, "File Name", &path);
    click_ui_widget(world, "OK");
}

#[then("the file records the edge crease sharpness")]
fn then_file_records_crease_sharpness(world: &mut BddWorld) {
    let bytes = exported_bytes(world, USD);
    let text = String::from_utf8_lossy(&bytes);
    // The step before made the edge between the corners 0 and 1 fully sharp.
    for row in [
        "creaseIndices = [0, 1]",
        "creaseLengths = [2]",
        "creaseSharpnesses = [10]",
    ] {
        assert!(text.contains(row), "expected {row:?} in {USD:?}: {text}");
    }
}

/// Two cubic Bézier curves in the XZ plane, which the top view shows at full size, in cm.
const VECTOR_CURVES: [(&str, [[f64; 3]; 4]); 2] = [
    (
        "VecExportCrv1",
        [
            [0.0, 0.0, 0.0],
            [3.0, 0.0, 2.0],
            [7.0, 0.0, 2.0],
            [10.0, 0.0, 0.0],
        ],
    ),
    (
        "VecExportCrv2",
        [
            [0.0, 0.0, 5.0],
            [3.0, 0.0, 7.0],
            [7.0, 0.0, 7.0],
            [10.0, 0.0, 5.0],
        ],
    ),
];

const DEGREE_7_CVS: [[f64; 3]; 8] = [
    [0.0, 0.0, 0.0],
    [1.5, 0.5, 0.0],
    [3.0, 1.0, 0.0],
    [4.5, 1.2, 0.0],
    [6.0, 1.2, 0.0],
    [7.5, 1.0, 0.0],
    [9.0, 0.5, 0.0],
    [10.0, 0.0, 0.0],
];

/// The control points, in mm, to the right and up in the live view. A projection along the view
/// keeps a Bézier curve a Bézier curve of its projected points.
fn in_view(world: &BddWorld, cvs: &[[f64; 3]]) -> Vec<[f64; 2]> {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.camera");
    let (eye, target, up) = (camera.eye, camera.target, camera.up);
    let ahead = [target.x - eye.x, target.y - eye.y, target.z - eye.z];
    let right = cross(ahead, [up.x, up.y, up.z]);
    let right = unit(right, "right").expect("the direction to the right");
    let up = unit(cross(right, ahead), "up").expect("the direction up");
    let shown = |cv: &[f64; 3]| [right, up].map(|axis| 10.0 * dot(*cv, axis));
    cvs.iter().map(shown).collect()
}

fn vector_file(world: &mut BddWorld, name: &str) -> PathBuf {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    folder.join(name)
}

fn export_vector_file(world: &mut BddWorld, name: &str) {
    let path = vector_file(world, name).to_string_lossy().into_owned();
    fill_tool(world, "Export Illustrator", &[("File Name", &path)]);
}

fn written_paths(world: &mut BddWorld, name: &str) -> Vec<Vec<[f64; 2]>> {
    let paths = paths_in_file(&vector_file(world, name));
    assert!(!paths.is_empty(), "no curve in the file {name:?}");
    paths
}

#[given("curves visible in a top view")]
fn given_curves_visible_top_view(world: &mut BddWorld) {
    for (name, cvs) in VECTOR_CURVES {
        create_cv_curve(world, name, &cvs);
    }
    set_viewport_orientation(world, TOP_VIEW_ORIENTATION);
}

#[when("I export them as vector illustration")]
fn when_export_vector_illustration(world: &mut BddWorld) {
    export_vector_file(world, "projected_curves.svg");
}

#[then("a vector file containing the projected curves is written")]
fn then_vector_file_written(world: &mut BddWorld) {
    let written = written_paths(world, "projected_curves.svg");
    for (name, cvs) in VECTOR_CURVES {
        let source = samples(&in_view(world, &cvs));
        let gaps = written.iter().map(|path| deviation(&source, path));
        let gap = gaps.fold(f64::INFINITY, f64::min);
        assert!(
            gap < 0.01,
            "{name}: no written path is nearer than {gap} mm"
        );
    }
}

#[given("a degree 7 curve")]
fn given_degree_7_curve(world: &mut BddWorld) {
    let payload = json!({ "points": DEGREE_7_CVS, "degree": 7 });
    add_named_feature(world, "cvCurve", payload, "Deg7ExportCrv");
}

#[when("I export it as SVG")]
fn when_export_svg(world: &mut BddWorld) {
    export_vector_file(world, "deg7_curve.svg");
}

#[then("the written Béziers deviate less than 0.01 mm")]
fn then_beziers_deviate_less_than_tol(world: &mut BddWorld) {
    let written = written_paths(world, "deg7_curve.svg").concat();
    let source = samples(&in_view(world, &DEGREE_7_CVS));
    // Both directions, because the written curve must also have the full length.
    let gap = deviation(&written, &source).max(deviation(&source, &written));
    assert!(gap < 0.01, "the written curve deviates {gap} mm");
}

#[given(regex = r#"^(?:a shaded view|the active window shows a shaded part)$"#)]
fn given_shaded_view(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ShownPart");
    exec_cmd(world, "View.ZoomAll");
}

#[when("I export the current window as an image")]
fn when_export_current_window(world: &mut BddWorld) {
    let path = exported_path(world, WINDOW);
    let client = world.client().expect("wire client");
    let saved = client.view().capture(&CaptureViewportArgs { path });
    saved.expect("view.capture");
}

#[then("an image of the window is saved")]
fn then_window_image_saved(world: &mut BddWorld) {
    let bytes = exported_bytes(world, WINDOW);
    let size = png_size(&bytes);
    assert!(
        size.iter().all(|side| *side > 100),
        "size of the image: {size:?}"
    );
}

/// Width and height in the header of a PNG file.
fn png_size(bytes: &[u8]) -> [u32; 2] {
    let is_png = bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.len() > 24;
    assert!(is_png, "expected a PNG file of {} bytes", bytes.len());
    [16, 20].map(|at| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]))
}

#[when("I export the window as PNG with Transparent background")]
fn when_export_window_png_transparent(world: &mut BddWorld) {
    let path = exported_path(world, WINDOW);
    open_tool(world, "Export Current Window");
    fill_field(world, "File Name", &path);
    set_open_choice(world, "Background", "Transparent");
    click_ui_widget(world, "OK");
    expect::text_shown(world, &[&format!("Exported {path}")]);
}

#[then("background pixels have zero alpha")]
fn then_background_pixels_zero_alpha(world: &mut BddWorld) {
    let picture = decode_png_rgba(&vector_file(world, WINDOW));
    let alpha = |x: u32, y: u32| picture.pixels[((y * picture.width + x) * 4 + 3) as usize];
    let [right, bottom] = [picture.width - 1, picture.height - 1];
    let corners = [[0, 0], [right, 0], [0, bottom], [right, bottom]].map(|[x, y]| alpha(x, y));
    assert_eq!(
        corners, [0; 4],
        "alpha of the corners, which are background"
    );
    // The part must stay: an empty picture also has a clear background.
    let pixels = picture.pixels.as_chunks::<4>().0;
    let solid = pixels.iter().filter(|pixel| pixel[3] == 255).count();
    assert!(
        solid > 1000,
        "expected the opaque part, got {solid} opaque pixels"
    );
}
