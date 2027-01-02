// SPDX-License-Identifier: GPL-2.0-only
//! Surfaces from meshes and scans, and mesh borders, bridges, collars, and cuts. The application
//! has Fit Surface, the borders, and the cuts (#4304, review of #4453).

use super::meshes::{Triangle, add_mesh, borders, distance_to, grid, triangles_of};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_flat_patch,
                notes::{recall, remember},
            },
            geometry_probe::{Point3, edge_degree, edge_samples, nearest_on_surface},
            shared::{add_named_feature, assert_live_ui_text, click_ui_widget, create_cv_curve},
            surfaces_ext::faces::edges_of,
            tool_picks::{
                accept, assert_nothing_made, begin, made, new_features, pick_at, pick_edge_near,
            },
            tool_windows::{fill_field, set_checked},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const DISPLACEMENT: &str = "Displacement Map to Mesh";
const FIT_SCAN: &str = "Fit Scan";
const FIT_SURFACE: &str = "Surface.FitSurface";
const BOUNDARIES: &str = "Mesh Boundaries";
const BRIDGE: &str = "Mesh Bridge";
const COLLAR: &str = "Mesh Collar";
const CUT: &str = "Mesh Cut";
const MESH: &str = "WorkMesh";
const PATCH: &str = "MapPatch";
/// Largest distance in cm of a place from the mesh that it is on.
const ON_CM: f64 = 1e-3;

/// A flat square mesh from 0 to 10 cm with the cells that `has_cell` keeps.
fn flat(cells: usize, has_cell: impl Fn(f64, f64) -> bool) -> Vec<Triangle> {
    grid([0.0; 2], [10.0; 2], cells, |_, _| 0.0, has_cell)
}

/// The texture moves the surface by 2 mm where the picture is white.
#[given("a patch with a displacement texture")]
fn given_patch_with_displacement(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    begin(world, "Displacement Texture");
    pick_at(world, "Surface", [5.0, 5.0, 0.0]);
    fill_field(world, "Height", "2 mm");
    accept(world);
}

#[given("a surface without a displacement texture")]
fn given_surface_without_displacement(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
}

#[when("I convert the displacement to a mesh")]
#[when("I run Displacement Map to Mesh")]
fn when_convert_displacement(world: &mut BddWorld) {
    begin(world, DISPLACEMENT);
    pick_at(world, "Surfaces", [5.0, 5.0, 0.0]);
    click_ui_widget(world, "OK");
}

#[then("a mesh with the displaced relief is created")]
fn then_displaced_relief_mesh_created(world: &mut BddWorld) {
    let corners = triangles_of(world, &made(world)).concat();
    let high = corners.iter().map(|at| at[2].abs()).fold(0.0, f64::max);
    assert!(
        (high - 0.2).abs() < ON_CM,
        "expected a relief of 0.2 cm, got {high}"
    );
}

#[then("it is skipped with a message")]
fn then_skipped_with_message(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["skipped"]);
}

/// Places in cm along Y of the sections.
const SECTIONS_Y: [f64; 3] = [0.0, 5.0, 10.0];

/// The points of one section: an arch that is higher in the middle section.
fn section(y: f64) -> [Point3; 4] {
    let height = 1.0 + y * (10.0 - y) / 25.0;
    [
        [0.0, y, 0.0],
        [3.0, y, height],
        [7.0, y, height],
        [10.0, y, 0.0],
    ]
}

#[given("a set of section curves from a scan")]
fn given_scan_section_curves(world: &mut BddWorld) {
    for (index, y) in SECTIONS_Y.into_iter().enumerate() {
        create_cv_curve(world, &format!("Section{index}"), &section(y));
    }
}

#[when("I fit a surface to them")]
fn when_fit_surface_to_sections(world: &mut BddWorld) {
    begin(world, FIT_SCAN);
    for y in SECTIONS_Y {
        pick_edge_near(world, "Scan Data", [5.0, y, 1.0]);
    }
    accept(world);
}

#[then("a surface passing close to all sections is created and its deviation can be checked")]
fn then_surface_close_to_sections(world: &mut BddWorld) {
    let surface = made(world);
    for index in 0..SECTIONS_Y.len() {
        let places = edge_samples(world, &format!("Section{index}"), 0, 9);
        let (gap, _) = nearest_on_surface(world, &surface, &places);
        assert!(gap < 0.01, "section {index} is {gap} cm from the surface");
    }
}

/// The template has one tenth of its length over the scan.
#[given("a template surface mostly outside the scan")]
fn given_template_outside_scan(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(10, |_, _| true));
    add_flat_patch(world, "Template", [9.0, 19.0], [0.0, 10.0]);
}

#[when("I update the fit with Proximity limit 1")]
fn when_update_fit_proximity_1(world: &mut BddWorld) {
    begin(world, FIT_SCAN);
    pick_at(world, "Scan Data", [4.6, 5.2, 0.0]);
    pick_at(world, "Template Surface", [15.0, 5.0, 0.0]);
    fill_field(world, "Proximity limit", "1");
    click_ui_widget(world, "Update");
}

#[then(expr = "the build fails with {string} and the last valid result stays dotted")]
fn then_build_fails_dotted(world: &mut BddWorld, reason: String) {
    assert_live_ui_text(world, &reason);
    assert_nothing_made(world);
}

/// Height in cm of the scanned panel.
fn panel_height(x: f64, y: f64) -> f64 {
    0.5 * (x * std::f64::consts::PI / 10.0).sin() * (y * std::f64::consts::PI / 10.0).sin()
}

#[given("a disposable scene contains a scanned mesh of a gently curved panel")]
fn given_curved_panel_mesh(world: &mut BddWorld) {
    let scan = grid([0.0; 2], [10.0; 2], 10, panel_height, |_, _| true);
    add_mesh(world, MESH, &scan);
}

#[when("I select a region of the mesh and create a degree 5 x 5 surface with Deviation Check on")]
fn when_surface_from_mesh_deg5(world: &mut BddWorld) {
    begin(world, FIT_SURFACE);
    pick_at(world, "Mesh or Surface", [4.6, 5.2, 0.5]);
    fill_field(world, "Degree", "5");
    click_ui_widget(world, "Deviation Check");
    expect::widget_checked(world, &["Deviation Check"], true);
    accept(world);
}

#[then("a surface fitted to the region is created")]
fn then_surface_fitted_created(world: &mut BddWorld) {
    let surface = made(world);
    assert_eq!(edge_degree(world, &surface, 0), 5, "degree of the surface");
    let steps = [2.0, 4.0, 6.0, 8.0];
    let places = steps
        .iter()
        .flat_map(|x| steps.map(|y| [*x, y, panel_height(*x, y)]));
    let (gap, _) = nearest_on_surface(world, &surface, &places.collect::<Vec<Point3>>());
    assert!(gap < 0.01, "the mesh is {gap} cm from the surface");
}

#[then("deviation indicators show the distance between the surface and the mesh")]
fn then_deviation_indicators_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Deviation", "mm"]);
}

/// Two triangles have four corners.
#[given("a mesh region of 4 vertices")]
fn given_mesh_region_4_verts(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(1, |_, _| true));
}

#[when("I fit a degree-3 surface")]
fn when_fit_deg3_surface(world: &mut BddWorld) {
    begin(world, FIT_SURFACE);
    pick_at(world, "Mesh or Surface", [6.0, 3.0, 0.0]);
    fill_field(world, "Degree", "3");
    click_ui_widget(world, "OK");
}

#[then(expr = "the build fails with {string}")]
fn then_build_fails_with(world: &mut BddWorld, reason: String) {
    assert_live_ui_text(world, &reason);
}

#[given("an open mesh with one border")]
fn given_open_mesh_one_border(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(5, |_, _| true));
}

#[when(regex = r"^I extract its boundar(?:y|ies)$")]
fn when_extract_mesh_boundaries(world: &mut BddWorld) {
    begin(world, BOUNDARIES);
    pick_at(world, "Meshes", [0.6, 0.4, 0.0]);
    accept(world);
}

/// Each new curve has degree 1, is closed, and goes through the corners of one mesh border.
fn assert_border_curves(world: &BddWorld, count: usize) {
    let curves = new_features(world);
    assert_eq!(curves.len(), count, "curves that the tool made: {curves:?}");
    let mesh = triangles_of(world, MESH);
    assert_eq!(borders(&mesh).len(), count, "borders of the mesh");
    for curve in curves {
        let places = edges_of(world, &curve).concat();
        let worst = places
            .iter()
            .map(|at| distance_to(&mesh, *at))
            .fold(0.0, f64::max);
        assert!(worst < ON_CM, "{curve:?} is {worst} cm from the mesh");
        assert_eq!(edge_degree(world, &curve, 0), 1, "degree of {curve:?}");
    }
}

#[then("a closed degree 1 curve follows the mesh border")]
fn then_closed_deg1_border_curve(world: &mut BddWorld) {
    assert_border_curves(world, 1);
}

#[given("a mesh with two holes and an outer border")]
fn given_mesh_two_holes(world: &mut BddWorld) {
    let is_hole = |x: f64, y: f64| {
        (4.0..6.0).contains(&y) && [2.0..4.0, 6.0..8.0].iter().any(|hole| hole.contains(&x))
    };
    add_mesh(world, MESH, &flat(10, |x, y| !is_hole(x, y)));
}

#[then("three closed curves are created")]
fn then_three_closed_curves(world: &mut BddWorld) {
    assert_border_curves(world, 3);
}

/// The gap goes from x = 1 to x = 9 cm, and it is 1 cm wide.
#[given("a mesh with a long narrow gap")]
fn given_mesh_long_narrow_gap(world: &mut BddWorld) {
    let is_gap = |x: f64, y: f64| (1.0..9.0).contains(&x) && (5.0..6.0).contains(&y);
    add_mesh(world, MESH, &flat(10, |x, y| !is_gap(x, y)));
}

#[when("I add two bridges across the gap")]
fn when_add_two_bridges(world: &mut BddWorld) {
    for x in [3.5, 6.5] {
        begin(world, BRIDGE);
        set_checked(world, "Extend to corners", false);
        pick_edge_near(world, "First Border", [x, 5.0, 0.0]);
        pick_edge_near(world, "Second Border", [x, 6.0, 0.0]);
        accept(world);
    }
}

/// The outer border and three holes.
#[then("the gap is divided into three smaller holes")]
fn then_gap_divided_into_three_holes(world: &mut BddWorld) {
    let loops = borders(&triangles_of(world, &made(world)));
    assert_eq!(loops.len(), 4, "borders of the mesh");
}

/// Two strips with 5 and 8 sides, thus with 6 and 9 corners, along the gap from y = 4 to y = 6 cm.
#[given("boundary runs with 6 and 9 vertices")]
fn given_mismatched_boundary_runs(world: &mut BddWorld) {
    let strip = |low: f64, high: f64, cells: usize| {
        grid([0.0, low], [10.0, high], cells, |_, _| 0.0, |_, _| true)
    };
    let both = [strip(0.0, 4.0, 5), strip(6.0, 10.0, 8)].concat();
    add_mesh(world, MESH, &both);
    remember(world, "triangles-before", &[both.len() as f64]);
}

/// Bridge the two runs of the mesh that are on the two sides of its gap.
///
/// # Example
/// `bridge_runs(world);`
pub(crate) fn bridge_runs(world: &mut BddWorld) {
    begin(world, BRIDGE);
    pick_edge_near(world, "First Border", [5.0, 4.0, 0.0]);
    pick_edge_near(world, "Second Border", [5.6, 6.0, 0.0]);
    accept(world);
}

/// A strip between 6 and 9 corners has one triangle for each of the 5 + 8 sides, and it makes one
/// border from the two.
#[then("the bridge is a manifold triangle strip joining all vertices")]
fn then_bridge_is_manifold_strip(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    let added = mesh.len() - recall(world, "triangles-before")[0] as usize;
    assert_eq!(
        (added, borders(&mesh).len()),
        (13, 1),
        "new triangles, and borders"
    );
}

#[given("a mesh with an open border")]
fn given_mesh_open_border(world: &mut BddWorld) {
    let scan = grid([0.0; 2], [10.0; 2], 10, panel_height, |_, _| true);
    add_mesh(world, MESH, &scan);
}

fn build_collar(world: &mut BddWorld, border: Point3, width: &str) {
    begin(world, COLLAR);
    pick_edge_near(world, "Border", border);
    fill_field(world, "Width", width);
    accept(world);
}

#[when("I create a collar along the border")]
fn when_create_collar(world: &mut BddWorld) {
    build_collar(world, [5.0, 0.0, 0.0], "2.5 mm");
}

#[then("a NURBS strip surface fitted to the mesh along the border is created")]
fn then_collar_nurbs_created(world: &mut BddWorld) {
    let collar = made(world);
    let places = [1.0, 5.0, 9.0].map(|x| [x, 0.0, 0.0]);
    let (gap, _) = nearest_on_surface(world, &collar, &places);
    assert!(gap < 0.01, "the border is {gap} cm from the collar");
}

/// A strip of 5 mm has a border on each side.
#[given("a border 5 mm from another border")]
fn given_border_5mm_from_border(world: &mut BddWorld) {
    let strip = grid([0.0; 2], [10.0, 0.5], 10, |_, _| 0.0, |_, _| true);
    add_mesh(world, MESH, &strip);
}

#[when("I build a collar with Width 10")]
fn when_build_collar_width_10(world: &mut BddWorld) {
    build_collar(world, [5.0, 0.0, 0.0], "10 mm");
}

#[then("the collar width is clamped and a warning is shown")]
fn then_collar_clamped_warning(world: &mut BddWorld) {
    let places = edges_of(world, &made(world)).concat();
    let far = places.iter().map(|at| at[1]).fold(0.0, f64::max);
    assert!(
        far <= 0.5 + ON_CM,
        "expected a collar in the strip of 0.5 cm, got {far} cm"
    );
    expect::text_shown(world, &["width"]);
}

/// Places inside and outside the closed curve, which is a square from 3 to 7 cm.
const INSIDE: Point3 = [5.2, 4.8, 0.0];
const OUTSIDE: Point3 = [1.2, 1.4, 0.0];

#[given(
    regex = r"^(?:a mesh with a closed degree 1 curve on it|a closed curve projected inside a mesh)$"
)]
pub(super) fn given_mesh_with_closed_curve(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(4, |_, _| true));
    let corners = [
        [3.0, 3.0, 0.0],
        [7.0, 3.0, 0.0],
        [7.0, 7.0, 0.0],
        [3.0, 7.0, 0.0],
        [3.0, 3.0, 0.0],
    ];
    add_named_feature(
        world,
        "cvCurve",
        json!({ "points": corners, "degree": 1 }),
        "CutCurve",
    );
}

#[when(regex = r"^I cut(?: along the curve)?$")]
fn when_cut_mesh(world: &mut BddWorld) {
    cut_mesh_along_curve(world);
}

/// Cut the mesh of `given_mesh_with_closed_curve` along its curve.
///
/// # Example
/// `cut_mesh_along_curve(world);`
pub(super) fn cut_mesh_along_curve(world: &mut BddWorld) {
    begin(world, CUT);
    pick_at(world, "Meshes", OUTSIDE);
    // The sides of the mesh are edges too, thus the place is away from them.
    pick_at(world, "Curves", [4.1, 3.0, 0.0]);
    accept(world);
}

/// One of the pieces has the place inside the curve, and the other one has the place outside it.
#[then(
    regex = r"^the mesh is split into (?:the region inside and the region outside the curve|an inner and an outer piece)$"
)]
fn then_mesh_split_two_pieces(world: &mut BddWorld) {
    let pieces: Vec<_> = new_features(world)
        .iter()
        .map(|name| triangles_of(world, name))
        .collect();
    assert_eq!(pieces.len(), 2, "pieces of the mesh");
    let has = |at: Point3| {
        pieces
            .iter()
            .map(move |piece| distance_to(piece, at) < ON_CM)
    };
    let owners: Vec<[bool; 2]> = has(INSIDE).zip(has(OUTSIDE)).map(|(a, b)| [a, b]).collect();
    assert!(
        owners.contains(&[true, false]) && owners.contains(&[false, true]),
        "{owners:?}"
    );
}
