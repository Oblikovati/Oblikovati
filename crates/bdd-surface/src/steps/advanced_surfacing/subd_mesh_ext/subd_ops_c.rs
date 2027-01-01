// SPDX-License-Identifier: GPL-2.0-only
//! Thickness, welds, hole fill, and edge loops of subdivision bodies. The application has Thicken,
//! Merge Edges, Insert Edge and Uncrease (#4304, review of #4453).

use super::{
    cages::{BODY, Cage, add_cube_cage, add_sheet, cage_of, made_cage, made_cages, move_vertices},
    meshes::{borders, distance_to, triangles_of},
    subd_ops_a_2::{assert_edge_smooth, pick_crease_edge},
};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::{assert_bodies_finite, assert_body_topology_min},
            audit::notes::{recall, remember},
            domain_checks::latest_freeform_cage_faces,
            edit_panel::set_open_choice,
            geometry_probe::Point3,
            shared::{add_named_feature, click_ui_widget},
            tool_picks::{accept, begin, made, pick_at, pick_edge_near, pick_from_corner},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const THICKEN: &str = "Subdiv Thicken";
const TO_MESH: &str = "Subdiv to Mesh";
const UNCREASE: &str = "Freeform.Uncrease";
const UNWELD: &str = "Subdiv Unweld Edges";
const WELD: &str = "Subdiv Weld";
const FILL_HOLE: &str = "Subdiv Fill Hole";
const INSERT_EDGE: &str = "Subdiv Insert Edge";
const SECOND: &str = "SecondSubD";

#[given(regex = r"^an open (?:subdivision panel|sheet)$")]
fn given_open_subd_panel(world: &mut BddWorld) {
    add_sheet(world, BODY, 2);
}

fn thicken(world: &mut BddWorld, thickness: &str) {
    begin(world, THICKEN);
    pick_at(world, "Bodies", [1.0, 1.0, 0.0]);
    fill_field(world, "Distance", thickness);
    accept(world);
}

#[when("I thicken it by 3 mm")]
fn when_thicken_3mm(world: &mut BddWorld) {
    thicken(world, "3 mm");
}

/// Lowest and highest Z in cm of the new cages.
fn heights(world: &BddWorld) -> [f64; 2] {
    let vertices = made_cages(world).into_iter().flat_map(|cage| cage.vertices);
    let wider = |[low, high]: [f64; 2], at: Point3| [low.min(at[2]), high.max(at[2])];
    vertices.fold([f64::MAX, f64::MIN], wider)
}

#[then("a closed body 3 mm thick is created")]
fn then_closed_body_3mm(world: &mut BddWorld) {
    let [low, high] = heights(world);
    assert!(
        (high - low - 0.3).abs() < 1e-6,
        "expected 0.3 cm, got {low} to {high}"
    );
    let is_closed = made_cage(world).borders().is_empty();
    assert!(is_closed, "expected a cage without a border");
}

#[when("I thicken by -2 mm")]
fn when_thicken_neg_2mm(world: &mut BddWorld) {
    thicken(world, "-2 mm");
}

/// The normal of the sheet is +Z, thus the new shell is below it.
#[then("the new shell lies on the opposite side of the normal")]
fn then_shell_on_opposite_side(world: &mut BddWorld) {
    let [low, high] = heights(world);
    let fits = (low + 0.2).abs() < 1e-6 && high.abs() < 1e-6;
    assert!(fits, "expected -0.2 to 0 cm, got {low} to {high}");
}

#[then("a mesh approximating the limit surface is created")]
fn then_subd_mesh_created(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_body_topology_min(world, 1, 3);
}

#[given("a large subdivision body")]
fn given_large_subd_body(world: &mut BddWorld) {
    let args = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm", "level": 4 });
    add_named_feature(world, "freeformBox", args, BODY);
}

#[when("I convert at level 6")]
fn when_convert_at_level_6(world: &mut BddWorld) {
    begin(world, TO_MESH);
    pick_at(world, "Body", [1.0, 1.0, 5.0]);
    fill_field(world, "Level", "6");
    click_ui_widget(world, "OK");
}

/// Each level divides a four-sided face into four, and a mesh has two triangles for each of them.
#[then("I am asked to confirm the triangle count")]
fn then_confirm_triangle_count(world: &mut BddWorld) {
    let faces = latest_freeform_cage_faces(world);
    let triangles = faces * 4_usize.pow(6) * 2;
    expect::dialog_open(world, true);
    expect::text_shown(world, &[&format!("{triangles} triangles")]);
}

#[given("an uncreased edge")]
fn given_uncreased_edge(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
}

#[when("I uncrease it")]
fn when_uncrease_edge(world: &mut BddWorld) {
    pick_crease_edge(world, UNCREASE, "Creased Edges");
    accept(world);
}

#[then("the limit surface is smooth across the edge again")]
fn then_limit_smooth_again(world: &mut BddWorld) {
    assert_edge_smooth(world);
}

#[then("nothing changes and it is counted as skipped")]
fn then_uncrease_skipped(world: &mut BddWorld) {
    assert_edge_smooth(world);
    expect::status(world, &["1", "skipped"]);
}

fn unweld(world: &mut BddWorld, edges: &[Point3]) {
    begin(world, UNWELD);
    for at in edges {
        pick_at(world, "Edges", *at);
    }
    accept(world);
}

/// Middles of the edges at y = 0 of a sheet of 4 x 4 faces.
const LINE: [Point3; 4] = [
    [-3.75, 0.0, 0.0],
    [-1.25, 0.0, 0.0],
    [1.25, 0.0, 0.0],
    [3.75, 0.0, 0.0],
];

#[given("a subdivision body with an edge loop selected")]
#[given("an open chain of 3 interior edges")]
fn given_subd_with_interior_edges(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
}

#[when("I unweld along the loop")]
fn when_unweld_along_loop(world: &mut BddWorld) {
    unweld(world, &LINE);
}

fn parts(world: &BddWorld) -> usize {
    made_cages(world).iter().map(Cage::parts).sum()
}

#[then("the body is split into two open parts along the loop")]
fn then_split_into_two_open_parts(world: &mut BddWorld) {
    assert_eq!(parts(world), 2, "parts of the body");
    for cage in made_cages(world) {
        assert_eq!(
            (cage.faces.len(), cage.borders().len()),
            (8, 12),
            "one half"
        );
    }
}

#[when("I unweld it")]
fn when_unweld_open_chain(world: &mut BddWorld) {
    unweld(world, &LINE[..3]);
}

/// A sheet of 4 x 4 faces has 16 border edges, and each edge of the slit adds two.
#[then("the body stays one piece with a slit border")]
fn then_body_stays_one_piece_slit(world: &mut BddWorld) {
    assert_eq!(parts(world), 1, "parts of the body");
    assert_eq!(made_cage(world).borders().len(), 22, "border edges");
}

/// Two sheets of 2 x 2 faces with `gap` cm between the side of the first and the side of the second.
fn add_two_sheets(world: &mut BddWorld, gap: f64) {
    for name in [BODY, SECOND] {
        add_sheet(world, name, 2);
    }
    let all: Vec<usize> = (0..cage_of(world, SECOND).vertices.len()).collect();
    move_vertices(world, SECOND, &all, [10.0 + gap, 0.0, 0.0]);
}

fn merge_sides(world: &mut BddWorld, gap: f64, mode: &str) {
    begin(world, WELD);
    // 1 cm inside each border, because the borders are too near each other for a click on them.
    for y in [-2.5, 2.5] {
        pick_at(world, "Edges", [4.0, y, 0.0]);
    }
    for y in [-2.5, 2.5] {
        pick_at(world, "Second Edges", [6.0 + gap, y, 0.0]);
    }
    set_open_choice(world, "Weld Type", mode);
    accept(world);
}

#[given("two subdivision bodies whose border edges nearly coincide")]
fn given_two_subd_nearly_coincide(world: &mut BddWorld) {
    add_two_sheets(world, 0.01);
}

#[when("I weld one border edge to the other")]
fn when_weld_border_to_other(world: &mut BddWorld) {
    merge_sides(world, 0.01, "To Target");
}

#[then("the edges merge and the bodies become one")]
fn then_edges_merge_one_body(world: &mut BddWorld) {
    let cage = made_cage(world);
    assert_eq!(
        (cage.faces.len(), cage.vertices.len()),
        (4 + 4, 9 + 9 - 3),
        "faces and vertices"
    );
}

#[given("two border edges 2 mm apart")]
fn given_two_border_edges_2mm_apart(world: &mut BddWorld) {
    add_two_sheets(world, 0.2);
}

#[when("I weld To Midpoint")]
fn when_weld_to_midpoint(world: &mut BddWorld) {
    merge_sides(world, 0.2, "To Midpoint");
}

/// The first edge was at x = 5 cm, and the second one was at x = 5.2 cm.
#[then("the merged edge lies 1 mm from each original")]
fn then_merged_edge_1mm_from_each(world: &mut BddWorld) {
    then_edges_merge_one_body(world);
    let cage = made_cage(world);
    for y in [-5.0, 0.0, 5.0] {
        assert!(
            cage.has_vertex_at([5.1, y, 0.0]),
            "expected x = 5.1 cm in {cage:?}"
        );
    }
}

/// Make a hole: delete the cage faces at these places.
fn delete_faces(world: &mut BddWorld, faces: &[Point3]) {
    begin(world, "Subdiv Delete");
    for at in faces {
        pick_at(world, "Faces", *at);
    }
    accept(world);
}

#[given("a subdivision body with a four-sided hole")]
fn given_subd_four_sided_hole(world: &mut BddWorld) {
    add_sheet(world, BODY, 3);
    delete_faces(world, &[[0.0; 3]]);
}

/// Only the outer border stays.
#[then("the hole is closed by new faces")]
fn then_subd_hole_closed(world: &mut BddWorld) {
    let limit = triangles_of(world, &made(world));
    let loops = borders(&limit);
    assert_eq!(loops.len(), 1, "borders of the body");
    assert!(distance_to(&limit, [0.0; 3]) < 1e-2, "expected a face at 0");
}

/// Fill the hole at the middle of the sheet.
///
/// # Example
/// `fill_cage_hole(world);`
pub(crate) fn fill_cage_hole(world: &mut BddWorld) {
    begin(world, FILL_HOLE);
    pick_edge_near(world, "Edges", [0.0, 5.0 / 3.0, 0.0]);
    accept(world);
}

/// Make a sheet of 3 x 3 faces whose middle face has five sides. An edge that ends at a hole with four
/// sides gives the hole a fifth one, and Single Face then fills it.
///
/// # Example
/// `add_sheet_with_pentagon(world);`
pub(crate) fn add_sheet_with_pentagon(world: &mut BddWorld) {
    given_subd_four_sided_hole(world);
    begin(world, INSERT_EDGE);
    pick_edge_near(world, "Edges", [0.0, 5.0, 0.0]);
    set_open_choice(world, "Insert Mode", "Perpendicular");
    fill_field(world, "Parameter", "0.5");
    accept(world);
    fill_single_face(world, [0.0, -5.0 / 3.0, 0.0]);
    assert_one_face_with(world, 5, 10);
}

/// Two faces side by side have six edges around them.
#[given("a six-sided hole")]
fn given_six_sided_hole(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
    delete_faces(world, &[[-1.25, 1.25, 0.0], [1.25, 1.25, 0.0]]);
}

#[when("I fill with Single Face")]
fn when_fill_single_face(world: &mut BddWorld) {
    fill_single_face(world, [-1.25, 2.5, 0.0]);
}

/// Close the hole that has an edge at `edge` with one face.
fn fill_single_face(world: &mut BddWorld, edge: Point3) {
    begin(world, FILL_HOLE);
    pick_edge_near(world, "Edges", edge);
    set_open_choice(world, "Fill Hole Mode", "Single Face");
    accept(world);
}

#[then("one hexagonal face closes it")]
fn then_hexagonal_face_closes_it(world: &mut BddWorld) {
    assert_one_face_with(world, 6, 15);
}

/// The cage has `count` faces, and one of them has `sides` sides.
fn assert_one_face_with(world: &BddWorld, sides: usize, count: usize) {
    let cage = made_cage(world);
    let sizes: Vec<usize> = cage.faces.iter().map(Vec::len).collect();
    let found = sizes.iter().filter(|size| **size == sides).count();
    assert_eq!(
        (sizes.len(), found),
        (count, 1),
        "faces, and faces with {sides} sides"
    );
}

#[given("a subdivision cylinder")]
#[given("a curved body")]
fn given_subd_cylinder(world: &mut BddWorld) {
    let args = json!({
        "radius": "5 cm", "height": "10 cm", "facesAround": 8, "facesAlong": 1
    });
    add_named_feature(world, "freeformCylinder", args, BODY);
    let faces = cage_of(world, BODY).faces.len() as f64;
    remember(world, "faces-before", &[faces]);
}

fn insert_loop(world: &mut BddWorld) {
    let cage = cage_of(world, BODY);
    let upright = cage.middle(cage.edge_near([50.0, 50.0, 5.0]));
    begin(world, INSERT_EDGE);
    pick_from_corner(world, "Edges", upright);
    set_open_choice(world, "Insert Mode", "Perpendicular");
    fill_field(world, "Parameter", "0.5");
}

#[when("I insert an edge loop around its middle")]
fn when_insert_edge_loop_middle(world: &mut BddWorld) {
    insert_loop(world);
    accept(world);
}

/// Each of the eight faces around the cylinder becomes two.
#[then("a new loop of edges circles the cylinder")]
fn then_new_loop_circles_cylinder(world: &mut BddWorld) {
    let before = recall(world, "faces-before")[0] as usize;
    let cage = made_cage(world);
    assert_eq!(cage.faces.len(), before + 8, "faces of the cage");
    let is_between = |at: &&Point3| at[2] > 1.0 && at[2] < 9.0;
    let ring: Vec<&Point3> = cage.vertices.iter().filter(is_between).collect();
    let is_level = ring.iter().all(|at| (at[2] - ring[0][2]).abs() < 1e-6);
    assert!(ring.len() == 8 && is_level, "the new loop: {ring:?}");
}

#[when("I insert an edge loop with Edge Flow")]
fn when_insert_edge_loop_edge_flow(world: &mut BddWorld) {
    let places: Vec<f64> = triangles_of(world, BODY).concat().concat();
    remember(world, "limit-before", &places);
    insert_loop(world);
    click_ui_widget(world, "Edge Flow");
    accept(world);
}

#[then("the limit surface deviation is under 0.01 mm")]
fn then_limit_dev_under_0_01(world: &mut BddWorld) {
    then_new_loop_circles_cylinder(world);
    let before = recall(world, "limit-before");
    let (before, _) = before.as_chunks::<3>();
    let limit = triangles_of(world, &made(world));
    let gaps = before.iter().step_by(5).map(|at| distance_to(&limit, *at));
    let worst = gaps.fold(0.0, f64::max);
    assert!(worst < 1e-3, "the limit surface moved {worst} cm");
}
