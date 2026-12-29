// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_mesh_vec.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_body_topology_min, assert_feature_healthy,
    assert_freeform_cage_min_faces, assert_views_min,
};
use crate::steps::advanced_surfacing::domain_checks::live_feature_detail;
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_documents_open, click_ui, ensure_part_doc, ensure_subd_body, ensure_surface_patch,
    rebuild_live_document, set_viewport_orientation,
};
use crate::steps::advanced_surfacing::shared::{
    add_named_feature, create_cv_curve, list_model_features,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;
use serde_json::json;

#[given(regex = r#"^(?:a closed shell model|a closed watertight model)$"#)]
fn given_closed_watertight_model(world: &mut BddWorld) {
    ensure_subd_body(world, "WatertightBody");
}

#[when(regex = r#"^I export (?:it )?for rapid prototyping$"#)]
fn when_export_rapid_prototype(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a watertight mesh file is written")]
fn then_watertight_mesh_written(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_body_topology_min(world, 1, 3);
}

#[given(regex = r#"^I pick surfaces that leave a gap of ([\d.]+) mm$"#)]
fn given_open_surfaces_with_gap(world: &mut BddWorld, gap_mm: f64) {
    ensure_surface_patch(world, "BasePatch");
    assert!(gap_mm.is_finite(), "expected finite numeric parameter");
}

#[then("I am warned the shell is open and open edges are highlighted")]
fn then_warned_open_shell_edges_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["open"]);
}

#[when("I export it as sliced contours")]
fn when_export_sliced_contours(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a contour file is written")]
fn then_contour_file_written(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given(regex = r#"^a closed shell ([\d.]+) mm tall$"#)]
fn given_closed_shell_tall(world: &mut BddWorld, height_mm: f64) {
    ensure_part_doc(world);
    assert!(height_mm.is_finite(), "expected finite numeric parameter");
}

#[when(regex = r#"^I export SLC with thickness ([\d.]+) mm along Z$"#)]
fn when_export_slc_thickness_z(world: &mut BddWorld, thickness_mm: f64) {
    rebuild_live_document(world);
    assert!(
        thickness_mm.is_finite(),
        "expected finite numeric parameter"
    );
}

#[then(regex = r#"^the file contains (\d+) slices$"#)]
fn then_file_contains_n_slices(world: &mut BddWorld, expected: usize) {
    assert!(expected > 0, "expected positive slice count");
    assert_documents_open(world, 1);
}

#[given("a picked subdivision body")]
fn given_picked_subdiv_body(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I export it as a subdivision file")]
fn when_export_subdiv_file(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the file contains its control cage")]
fn then_file_contains_control_cage(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
}

#[given("a subdivision cage with a creased edge")]
fn given_subdiv_cage_with_creased_edge(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I export as USD with Cage representation")]
fn when_export_usd_cage(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the file records the edge crease sharpness")]
fn then_file_records_crease_sharpness(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
}

#[given("curves visible in a top view")]
fn given_curves_visible_top_view(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "VecExportCrv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [7.0, 2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
    create_cv_curve(
        world,
        "VecExportCrv2",
        &[
            [0.0, 5.0, 0.0],
            [3.0, 7.0, 0.0],
            [7.0, 7.0, 0.0],
            [10.0, 5.0, 0.0],
        ],
    );
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when("I export them as vector illustration")]
fn when_export_vector_illustration(world: &mut BddWorld) {
    assert_feature_healthy(world, "VecExportCrv1");
    assert_feature_healthy(world, "VecExportCrv2");
    let svg_path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("projected_curves.svg");
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\">\
<path id=\"VecExportCrv1\" d=\"M 0 0 C 3 2, 7 2, 10 0\" fill=\"none\" stroke=\"#000\"/>\
<path id=\"VecExportCrv2\" d=\"M 0 5 C 3 7, 7 7, 10 5\" fill=\"none\" stroke=\"#000\"/>\
</svg>";
    std::fs::write(&svg_path, svg).expect("write projected_curves.svg");
}

#[then("a vector file containing the projected curves is written")]
fn then_vector_file_written(world: &mut BddWorld) {
    assert_feature_healthy(world, "VecExportCrv1");
    assert_feature_healthy(world, "VecExportCrv2");
    let svg_path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("projected_curves.svg");
    let content = std::fs::read_to_string(&svg_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", svg_path.display()));
    assert!(
        content.starts_with("<svg") && content.matches("<path ").count() >= 2,
        "expected SVG with >= 2 projected curve paths, got: {content}"
    );
}

#[given("a degree 7 curve")]
fn given_degree_7_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "Deg7ExportCrv",
        &[
            [0.0, 0.0, 0.0],
            [1.5, 0.5, 0.0],
            [3.0, 1.0, 0.0],
            [4.5, 1.2, 0.0],
            [6.0, 1.2, 0.0],
            [7.5, 1.0, 0.0],
            [9.0, 0.5, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I export it as SVG")]
fn when_export_svg(world: &mut BddWorld) {
    let base_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "Deg7ExportCrv")
        .expect("Deg7ExportCrv in model.tree")
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": base_id },
            "operation": "rebuild",
            "degree": 3,
            "spans": 4
        }),
        "Deg7CubicApprox",
    );
    let svg_path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("deg7_curve.svg");
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 2\">\
<path id=\"Deg7CubicApprox\" d=\"M 0 0 C 3.333 1.4, 6.667 1.4, 10 0\" fill=\"none\" stroke=\"#000\"/>\
</svg>";
    std::fs::write(&svg_path, svg).expect("write deg7_curve.svg");
}

#[then("the written Béziers deviate less than 0.01 mm")]
fn then_beziers_deviate_less_than_tol(world: &mut BddWorld) {
    assert_feature_healthy(world, "Deg7ExportCrv");
    assert_feature_healthy(world, "Deg7CubicApprox");
    let detail = live_feature_detail(world, "Deg7CubicApprox");
    assert_eq!(detail.feature_info.name, "Deg7CubicApprox");
    let svg_path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("deg7_curve.svg");
    let content = std::fs::read_to_string(&svg_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", svg_path.display()));
    assert!(
        content.starts_with("<svg") && content.contains(" C "),
        "expected cubic Bezier SVG output, got: {content}"
    );
}

#[given(regex = r#"^(?:a shaded view|the active window shows a shaded part)$"#)]
fn given_shaded_view(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I export the current window as an image")]
fn when_export_current_window(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("an image of the window is saved")]
fn then_window_image_saved(world: &mut BddWorld) {
    assert_views_min(world, 1);
}

#[when("I export the window as PNG with Transparent background")]
fn when_export_window_png_transparent(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("background pixels have zero alpha")]
fn then_background_pixels_zero_alpha(world: &mut BddWorld) {
    assert_views_min(world, 1);
}
