// SPDX-License-Identifier: GPL-2.0-only
//! Merge, offset, patch, and repair of meshes, and curves on them. The application has the offset
//! and the hole fill in the Edit Mesh panel (#4304, review of #4453).

use super::meshes::{Triangle, add_mesh, borders, distance_to, fold_near, grid, triangles_of};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::add_flat_patch,
            edit_panel::set_open_choice,
            geometry_probe::Point3,
            nav_pick::view_pick::pick_all,
            shared::{click_ui_widget, list_model_features},
            tool_picks::{accept, assert_nothing_made, begin, made, pick_at},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

/// Time in which the preview of a repair tells its problems.
const PROBLEMS_COME: Duration = Duration::from_secs(5);

const MERGE: &str = "Mesh Merge";
const OFFSET: &str = "Surface.MeshOffset";
const FILL: &str = "Surface.MeshHoleFill";
const FOLDS: &str = "Check folded edges";
const POSITIONING: &str = "Mesh Positioning";
const REPAIR: &str = "Mesh Repair";
const STITCH: &str = "Mesh Stitch";
const MESH: &str = "WorkMesh";
/// Largest distance in cm of a place from the mesh that it is on.
const ON_CM: f64 = 1e-3;

/// A flat square mesh with a side of 4 cm that starts at `x` cm.
fn piece(x: f64) -> Vec<Triangle> {
    grid([x, 0.0], [x + 4.0, 4.0], 4, |_, _| 0.0, |_, _| true)
}

#[given("three mesh pieces")]
fn given_three_mesh_pieces(world: &mut BddWorld) {
    for index in 0..3 {
        add_mesh(
            world,
            &format!("Piece{index}"),
            &piece(5.0 * f64::from(index)),
        );
    }
}

#[when("I merge them")]
fn when_merge_meshes(world: &mut BddWorld) {
    begin(world, MERGE);
    for x in [1.4, 6.4, 11.4] {
        pick_at(world, "Meshes", [x, 1.6, 0.0]);
    }
    accept(world);
}

#[then("one mesh object contains all three pieces")]
fn then_one_mesh_contains_three(world: &mut BddWorld) {
    let merged = triangles_of(world, &made(world));
    let counts = (merged.len(), borders(&merged).len());
    assert_eq!(counts, (3 * piece(0.0).len(), 3), "triangles and borders");
}

#[given("one mesh is picked")]
fn given_one_mesh_picked(world: &mut BddWorld) {
    add_mesh(world, MESH, &piece(0.0));
    pick_all(world, &[MESH]);
    begin(world, MERGE);
}

#[then("Merge is disabled")]
fn then_merge_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Merge"], false);
}

#[given(regex = r"^an open mesh(?: panel)?$")]
fn given_open_mesh_panel(world: &mut BddWorld) {
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [10.0; 2], 8, |_, _| 0.0, |_, _| true),
    );
}

#[when("I offset it by 2 mm as a closed shell")]
#[when("I offset 2 mm with Output Solid")]
fn when_offset_closed_shell_2mm(world: &mut BddWorld) {
    begin(world, OFFSET);
    pick_at(world, "Mesh or Surface", [4.6, 5.4, 0.0]);
    fill_field(world, "Distance", "2 mm");
    set_open_choice(world, "Output", "Solid");
    accept(world);
}

#[then("a closed mesh 2 mm thick is created")]
fn then_closed_mesh_2mm_created(world: &mut BddWorld) {
    then_result_no_boundary_edges(world);
    let mesh = triangles_of(world, &made(world));
    let heights = mesh.iter().flatten().map(|at| at[2]);
    let [low, high] = heights.fold([f64::MAX, f64::MIN], |[a, b], z| [a.min(z), b.max(z)]);
    assert!(
        (high - low - 0.2).abs() < ON_CM,
        "expected 0.2 cm, got {low} to {high}"
    );
}

#[then("the result has no boundary edges")]
fn then_result_no_boundary_edges(world: &mut BddWorld) {
    let loops = borders(&triangles_of(world, &made(world)));
    assert!(
        loops.is_empty(),
        "expected a closed mesh, got {} borders",
        loops.len()
    );
}

/// A dome with a radius of 20 cm. The hole is in its middle.
fn dome(x: f64, y: f64) -> f64 {
    (400.0 - (x - 5.0).powi(2) - (y - 5.0).powi(2)).sqrt() - 20.0
}

/// The middle of the edge between two corners of the mesh, which is below the dome.
fn edge_middle([a, b]: [[f64; 2]; 2]) -> Point3 {
    let [a, b] = [a, b].map(|[x, y]| [x, y, dome(x, y)]);
    std::array::from_fn(|axis| f64::midpoint(a[axis], b[axis]))
}

#[given(regex = r"^a hole (?:in|on) a curved mesh(?: region)?$")]
fn given_hole_in_curved_mesh(world: &mut BddWorld) {
    let is_hole = |x: f64, y: f64| (x - 5.0).abs() < 1.5 && (y - 5.0).abs() < 1.5;
    let mesh = grid([0.0; 2], [10.0; 2], 20, dome, |x, y| !is_hole(x, y));
    add_mesh(world, MESH, &mesh);
}

#[when(regex = r"^I patch (?:the hole|it)$")]
fn when_patch_hole(world: &mut BddWorld) {
    begin(world, FILL);
    pick_at(world, "Mesh or Surface", [2.1, 5.2, dome(2.1, 5.2)]);
    accept(world);
}

/// A flat fill is 0.6 mm below the top of the dome.
#[then("the fill follows the surrounding curvature without a flat spot")]
fn then_fill_follows_curvature(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    for at in [[5.0, 5.0], [4.2, 5.4], [5.9, 4.3]] {
        let gap = distance_to(&mesh, [at[0], at[1], dome(at[0], at[1])]);
        assert!(gap < 0.01, "the fill is {gap} cm from the dome at {at:?}");
    }
}

/// The triangles of the dome are 5 mm wide, thus the dome itself turns 1.4 degrees from one
/// triangle to the next one. The fill must not add more than 1 degree.
#[then("the patch meets the surrounding triangles with normal deviation under 1 degree")]
fn then_patch_normal_dev_under_1_deg(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    let own = fold_near(&mesh, edge_middle([[2.0, 5.0], [2.0, 5.5]]), ON_CM);
    let sides = [
        [[3.5, 5.0], [3.5, 5.5]],
        [[6.5, 5.0], [6.5, 5.5]],
        [[5.0, 3.5], [5.5, 3.5]],
        [[5.0, 6.5], [5.5, 6.5]],
    ];
    for side in sides {
        let fold = fold_near(&mesh, edge_middle(side), ON_CM);
        assert!(
            fold > 0.0 && fold < own + 1.0,
            "{fold} degrees at {side:?} cm, {own} on the dome"
        );
    }
}

/// The scan is the reference, moved 3 cm along Y and 1 cm along Z, and turned by 20 degrees.
#[given("a scan mesh offset and rotated from a reference surface")]
#[given("three collinear point pairs")]
fn given_scan_mesh_offset(world: &mut BddWorld) {
    add_flat_patch(world, "Reference", [0.0, 10.0], [0.0, 10.0]);
    let scan = grid([0.0; 2], [10.0; 2], 5, |_, _| 0.0, |_, _| true);
    let scan: Vec<Triangle> = scan.iter().map(|triangle| triangle.map(moved)).collect();
    add_mesh(world, MESH, &scan);
}

fn moved([x, y, _]: Point3) -> Point3 {
    let (sin, cos) = 20.0_f64.to_radians().sin_cos();
    [x * cos - y * sin + 20.0, x * sin + y * cos + 3.0, 1.0]
}

fn align_pairs(world: &mut BddWorld, places: [Point3; 3]) {
    begin(world, POSITIONING);
    for at in places {
        pick_at(world, "Source Points", moved(at));
        pick_at(world, "Target Points", at);
    }
    click_ui_widget(world, "Align");
}

#[when("I pick three corresponding point pairs and align")]
fn when_align_three_pairs(world: &mut BddWorld) {
    align_pairs(world, [[2.0, 2.0, 0.0], [8.0, 2.0, 0.0], [2.0, 8.0, 0.0]]);
}

#[then("the scan mesh is moved onto the reference with a reported residual error")]
fn then_scan_moved_with_residual(world: &mut BddWorld) {
    expect::text_shown(world, &["Residual"]);
    let mesh = triangles_of(world, MESH);
    let worst = mesh
        .iter()
        .flatten()
        .map(|at| at[2].abs())
        .fold(0.0, f64::max);
    assert!(worst < ON_CM, "the scan is {worst} cm from the reference");
}

#[then("the alignment is refused")]
fn then_alignment_refused(world: &mut BddWorld) {
    align_pairs(world, [[2.0, 2.0, 0.0], [4.0, 4.0, 0.0], [8.0, 8.0, 0.0]]);
    expect::text_shown(world, &["collinear"]);
    let stays = triangles_of(world, MESH)
        .iter()
        .flatten()
        .all(|at| (at[2] - 1.0).abs() < ON_CM);
    assert!(stays, "expected the scan at z = 1 cm");
}

/// Two triangles are folded over the mesh, and one side has three triangles.
#[given("a mesh with folded triangles and a non-manifold edge")]
fn given_mesh_folded_non_manifold(world: &mut BddWorld) {
    let mut mesh = grid([0.0; 2], [10.0; 2], 4, |_, _| 0.0, |_, _| true);
    mesh.push([[2.5, 2.5, 0.0], [5.0, 2.5, 0.0], [3.0, 2.6, 0.01]]);
    mesh.push([[5.0, 5.0, 0.0], [5.0, 7.5, 0.0], [5.0, 6.0, 3.0]]);
    add_mesh(world, MESH, &mesh);
}

/// The search for folds is off in a new panel, thus the user turns it on.
#[when("I run mesh repair")]
#[when("I check and repair")]
fn when_run_mesh_repair(world: &mut BddWorld) {
    begin(world, REPAIR);
    pick_at(world, "Mesh", [0.8, 0.6, 0.0]);
    reveal(world, FOLDS);
    click_ui_widget(world, FOLDS);
    expect::widget_checked(world, &[FOLDS], true);
    reveal(world, "Repair");
    click_ui_widget(world, "Check");
    click_ui_widget(world, "Repair");
}

/// The panel has a line that starts with `text`. The lines of the problems are below the fields, thus
/// a user scrolls to them.
fn show_problem(world: &mut BddWorld, text: &str) {
    let line = wait_for(PROBLEMS_COME, || {
        let shown = world.query_widgets().ok()?.into_iter();
        let mut lines = shown.filter(|node| node.name.contains(": "));
        lines.find(|node| node.name.starts_with(text))
    });
    let line = line.unwrap_or_else(|| panic!("expected a problem {text:?}, found none"));
    let shown = world.scroll_into_view(line);
    shown.unwrap_or_else(|cause| panic!("scroll to the problem {text:?}: {cause}"));
    expect::text_shown(world, &[text]);
}

/// The repair removes the two added triangles.
#[then("the problems are reported and repaired")]
fn then_problems_reported_and_repaired(world: &mut BddWorld) {
    show_problem(world, "Folded");
    show_problem(world, "Non-manifold");
    accept(world);
    let features = list_model_features(world);
    let last = features.last().expect("a mesh").name.clone();
    let mesh = triangles_of(world, &last);
    assert_eq!(
        (mesh.len(), borders(&mesh).len()),
        (32, 1),
        "triangles and borders"
    );
}

/// Three separate meshes have the corner (5, 5, 0).
#[given("a mesh with a non-manifold vertex shared by three shells")]
fn given_non_manifold_vertex_three_shells(world: &mut BddWorld) {
    let corner = [5.0, 5.0, 0.0];
    let shells = [
        [corner, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0]],
        [corner, [10.0, 4.0, 0.0], [10.0, 8.0, 0.0]],
        [corner, [4.0, 10.0, 0.0], [0.0, 10.0, 0.0]],
    ];
    add_mesh(world, MESH, &shells);
}

#[then("defects not fixed remain listed with their count")]
fn then_unfixed_defects_listed(world: &mut BddWorld) {
    show_problem(world, "Non-manifold vertices: 1");
}

/// Two flat pieces with `gap` cm between them.
fn add_two_pieces(world: &mut BddWorld, gap: f64) {
    add_mesh(world, MESH, &[piece(0.0), piece(4.0 + gap)].concat());
}

#[given("two mesh components separated by a 0.2 mm gap")]
fn given_two_meshes_0_2mm_gap(world: &mut BddWorld) {
    add_two_pieces(world, 0.02);
}

#[given("a seam gap of 1 mm and Tolerance 0.5")]
fn given_seam_gap_1mm_tol_0_5(world: &mut BddWorld) {
    add_two_pieces(world, 0.1);
}

#[when(regex = r"^I stitch(?: them)?$")]
fn when_stitch_meshes(world: &mut BddWorld) {
    begin(world, STITCH);
    pick_at(world, "Meshes", [1.4, 1.6, 0.0]);
    fill_field(world, "Tolerance", "0.5 mm");
    click_ui_widget(world, "OK");
}

#[then("the gap is closed and the components share vertices")]
fn then_gap_closed_shared_verts(world: &mut BddWorld) {
    let loops = borders(&triangles_of(world, &made(world)));
    assert_eq!(loops.len(), 1, "borders of the stitched mesh");
}

#[then("the seam remains open and is highlighted")]
fn then_seam_remains_open(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::text_shown(world, &["open"]);
    assert_eq!(
        borders(&triangles_of(world, MESH)).len(),
        2,
        "borders of the mesh"
    );
}
