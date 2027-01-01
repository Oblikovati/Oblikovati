// SPDX-License-Identifier: GPL-2.0-only
//! Crease, cut and extraction of a subdivision body. The application has the crease only, and its
//! panel has no weight (#4304, review of #4453).

use super::{
    cages::{BODY, add_cube_cage, add_sheet, cage_of, crease_near, made_cages},
    meshes::{fold_near, nearest_corner, triangles_of},
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::pixel_of,
                notes::{recall, remember},
            },
            eval::blackbox::tap_named_key,
            geometry_probe::Point3,
            shared::click_ui_widget,
            tool_picks::{accept, begin, pick_at, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const CREASE: &str = "Freeform.Crease";
const MODIFY_CREASE: &str = "Modify Subdiv Crease";
const CUT: &str = "Subdiv Cut";
const EXTRACT: &str = "Subdiv Extract";
/// Far along +X and +Z: the cage edge of a cube that is nearest to it is one edge of its top.
const TOWARD_EDGE: Point3 = [50.0, 0.0, 50.0];
/// Angles in degrees between the two sides of an edge. The faces of a cube are at 90 degrees.
const SHARP_DEG: f64 = 30.0;
const SMOOTH_DEG: f64 = 15.0;

/// Weight from 0 to 10, as the scenarios write it, of the edge that the steps change.
fn weight(world: &BddWorld) -> f64 {
    let cage = cage_of(world, BODY);
    cage.crease_of(cage.edge_near(TOWARD_EDGE)) * 10.0
}

fn assert_weight(world: &BddWorld, expected: f64) {
    let read = weight(world);
    assert!(
        (read - expected).abs() < 1e-3,
        "crease weight {read}: expected {expected}"
    );
}

/// Angle in degrees between the two sides of the limit surface beside the edge.
fn fold(world: &BddWorld) -> f64 {
    let cage = cage_of(world, BODY);
    let limit = triangles_of(world, BODY);
    let at = nearest_corner(&limit, cage.middle(cage.edge_near(TOWARD_EDGE)));
    fold_near(&limit, at, 0.05)
}

/// The limit surface is smooth beside the edge, and the edge has no crease.
///
/// # Example
/// `assert_edge_smooth(world);`
pub(super) fn assert_edge_smooth(world: &BddWorld) {
    assert_weight(world, 0.0);
    let read = fold(world);
    assert!(
        read < SMOOTH_DEG,
        "expected a smooth surface, got an angle of {read} degrees"
    );
}

/// Start `tool`, and pick the edge into its selection `field`.
///
/// # Example
/// `pick_crease_edge(world, "Freeform.Uncrease", "Creased Edges");`
pub(super) fn pick_crease_edge(world: &mut BddWorld, tool: &str, field: &str) {
    begin(world, tool);
    let cage = cage_of(world, BODY);
    let edge = cage.middle(cage.edge_near(TOWARD_EDGE));
    pick_edge_near(world, field, edge);
}

#[given("the check window is open with triangles flagged")]
fn given_check_window_triangles_flagged(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
    begin(world, "Subdiv Check Model");
    click_ui_widget(world, "Triangles");
    expect::text_shown(world, &["Triangles: 1"]);
}

#[when("I delete a flagged triangle")]
fn when_delete_flagged_triangle(world: &mut BddWorld) {
    click_ui_widget(world, "Triangles: 1");
    tap_named_key(world, "Delete");
}

#[then("the triangle count decreases")]
fn then_triangle_count_decreases(world: &mut BddWorld) {
    expect::text_shown(world, &["Triangles: 0"]);
}

#[given("a subdivision cube with smooth edges")]
fn given_subd_cube_smooth(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
    assert_edge_smooth(world);
}

#[when("I crease one cage edge")]
fn when_crease_one_edge(world: &mut BddWorld) {
    pick_crease_edge(world, CREASE, "Edges");
    accept(world);
}

#[then("the limit surface has a sharp crease along that edge")]
fn then_limit_has_sharp_crease(world: &mut BddWorld) {
    assert_weight(world, 10.0);
    let creases = cage_of(world, BODY).creases;
    assert_eq!(creases.len(), 1, "creased edges: {creases:?}");
    let read = fold(world);
    assert!(
        read > SHARP_DEG,
        "expected a sharp edge, got an angle of {read} degrees"
    );
}

#[given(regex = r"^(?:an edge creased at 10|a crease at weight 10)$")]
#[given("a creased subdivision edge")]
fn given_edge_creased_at_10(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
    crease_near(world, BODY, TOWARD_EDGE, 1.0);
}

#[when("I drag left 50 px")]
fn when_drag_left_50_px(world: &mut BddWorld) {
    pick_crease_edge(world, CREASE, "Edges");
    let cage = cage_of(world, BODY);
    let start = pixel_of(world, cage.middle(cage.edge_near(TOWARD_EDGE)));
    let mut end = start;
    end[0] -= 50;
    let dragged = world.drag_between(start, end, 8);
    dragged.unwrap_or_else(|e| panic!("drag from {start:?} to {end:?}: {e}"));
}

#[then("its weight is 5")]
fn then_weight_is_5(world: &mut BddWorld) {
    assert_weight(world, 5.0);
}

#[when("I change the crease to a semi-sharp value")]
fn when_change_crease_semi_sharp(world: &mut BddWorld) {
    let sharp = fold(world);
    remember(world, "sharp-fold", &[sharp]);
    pick_crease_edge(world, MODIFY_CREASE, "Edges");
    fill_field(world, "Sharpness", "2");
    accept(world);
}

#[then("the crease softens accordingly")]
fn then_crease_softens(world: &mut BddWorld) {
    assert_weight(world, 2.0);
    let [before, after] = [recall(world, "sharp-fold")[0], fold(world)];
    assert!(
        after < before,
        "expected less than {before} degrees, got {after}"
    );
}

#[when("I set Sharpness 3")]
fn when_set_sharpness_3(world: &mut BddWorld) {
    pick_crease_edge(world, MODIFY_CREASE, "Edges");
    fill_field(world, "Sharpness", "3");
    accept(world);
}

#[then("the crease weight is 3")]
fn then_crease_weight_is_3(world: &mut BddWorld) {
    assert_weight(world, 3.0);
}

#[given("a subdivision face")]
fn given_subd_face(world: &mut BddWorld) {
    add_sheet(world, BODY, 1);
}

fn cut_between(world: &mut BddWorld, places: [Point3; 2]) {
    begin(world, CUT);
    for at in places {
        pick_at(world, "Cut Points", at);
    }
    accept(world);
}

#[when("I cut across it from one edge midpoint to the opposite edge midpoint")]
fn when_cut_face_midpoint_to_midpoint(world: &mut BddWorld) {
    cut_between(world, [[-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]]);
}

#[then("the face is split into two faces along the cut")]
fn then_face_split_into_two(world: &mut BddWorld) {
    let cage = cage_of(world, BODY);
    assert_eq!(cage.faces.len(), 2, "faces of the cage");
    assert_eq!(cage.middle(cage.edge_near([0.0; 3])), [0.0; 3], "the cut");
}

/// The cut starts 0.5 mm from a corner of the face.
#[given("a cut point within snap distance of an existing vertex")]
fn given_cut_point_within_snap(world: &mut BddWorld) {
    add_sheet(world, BODY, 1);
    cut_between(world, [[-4.95, -5.0, 0.0], [5.0, 0.0, 0.0]]);
}

#[then("the cut passes through that vertex")]
fn then_cut_passes_through_vertex(world: &mut BddWorld) {
    let cage = cage_of(world, BODY);
    assert_eq!(
        (cage.vertices.len(), cage.faces.len()),
        (5, 2),
        "vertices and faces"
    );
    let cut = cage.edge_near([0.0, -2.5, 0.0]);
    let starts_at_corner = cut
        .iter()
        .any(|end| cage.vertices[*end] == [-5.0, -5.0, 0.0]);
    assert!(
        starts_at_corner,
        "expected the cut from the corner, got {cut:?} of {cage:?}"
    );
}

/// Middles of the four faces of a sheet of 4 x 4 faces that are at one corner.
const CORNER_FACES: [Point3; 4] = [
    [-3.75, -3.75, 0.0],
    [-1.25, -3.75, 0.0],
    [-3.75, -1.25, 0.0],
    [-1.25, -1.25, 0.0],
];

fn preview_extract(world: &mut BddWorld, faces: &[Point3]) {
    add_sheet(world, BODY, 4);
    begin(world, EXTRACT);
    for at in faces {
        pick_at(world, "Faces", *at);
    }
}

#[given("a subdivision body with four faces selected")]
fn given_subd_four_faces_selected(world: &mut BddWorld) {
    preview_extract(world, &CORNER_FACES);
}

#[when("I extract them as a separate body")]
#[when("I extract")]
fn when_extract_as_separate_body(world: &mut BddWorld) {
    accept(world);
}

fn assert_face_counts(world: &BddWorld, expected: &[usize]) {
    let mut counts: Vec<usize> = made_cages(world)
        .iter()
        .map(|cage| cage.faces.len())
        .collect();
    counts.sort_unstable();
    assert_eq!(counts, expected, "cage faces of each body");
}

#[then("a new body contains the four faces and they are removed from the original")]
fn then_extracted_four_faces(world: &mut BddWorld) {
    assert_face_counts(world, &[4, 12]);
}

#[given("two disconnected face groups are picked")]
fn given_two_disconnected_face_groups(world: &mut BddWorld) {
    preview_extract(world, &[CORNER_FACES[0], [3.75, 3.75, 0.0]]);
}

#[then("two new bodies are created")]
fn then_two_new_bodies_created(world: &mut BddWorld) {
    assert_face_counts(world, &[1, 1, 14]);
}
