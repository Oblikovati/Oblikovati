// SPDX-License-Identifier: GPL-2.0-only
//! The seam of a half subdivision body on the symmetry plane (#4304, #4405).

use super::cages::{BODY, add_sheet, cage_of, made_cage, move_vertices};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::{body_keys, create_collection},
                notes::{recall, remember},
            },
            edit_panel,
            eval::blackbox::set_live_symmetry,
            geometry_probe::{Point3, minus},
            tool_picks::{accept, begin, made, pick_at},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SYMMETRY_ALIGN: &str = "Subdiv Symmetry Align";
const TOLERANCE: &str = "Welding Tolerance";
/// Largest distance in cm of a CV from the line that it is on.
const ON_CM: f64 = 1e-3;

/// A half sheet whose side is near the plane Y = 0, which is the symmetry plane of a
/// new part.
fn add_half_sheet(world: &mut BddWorld, gap: f64) {
    add_sheet(world, BODY, 4);
    let all: Vec<usize> = (0..cage_of(world, BODY).vertices.len()).collect();
    move_vertices(world, BODY, &all, [0.0, 5.0 + gap, 0.0]);
}

#[given("a half subdivision body with layer symmetry on")]
fn given_half_subd_symmetry_on(world: &mut BddWorld) {
    add_half_sheet(world, 0.0);
    // The row beside the seam is higher, thus the two halves meet at an angle.
    let cage = cage_of(world, BODY);
    let seam: Vec<usize> = (0..cage.vertices.len())
        .filter(|index| cage.vertices[*index][1].abs() < ON_CM)
        .collect();
    move_vertices(world, BODY, &seam, [0.0, 0.0, 1.0]);
    set_live_symmetry(world, true);
}

#[given("seam CVs within 0.5 mm of the symmetry plane and tolerance 1")]
fn given_seam_cvs_within_0_5mm(world: &mut BddWorld) {
    add_half_sheet(world, 0.05);
    set_live_symmetry(world, true);
    begin(world, SYMMETRY_ALIGN);
    fill_field(world, TOLERANCE, "1 mm");
}

#[when("I apply symmetry align")]
fn when_apply_symmetry_align(world: &mut BddWorld) {
    begin(world, SYMMETRY_ALIGN);
    align_seam(world);
}

#[when("I align")]
fn when_symmetry_align(world: &mut BddWorld) {
    align_seam(world);
}

fn align_seam(world: &mut BddWorld) {
    pick_at(world, "Bodies", [1.0, 3.0, 0.0]);
    accept(world);
}

/// The CV rows of the half sheet, from the seam.
fn rows_from_seam(world: &BddWorld) -> Vec<Vec<Point3>> {
    let mut vertices = made_cage(world).vertices;
    vertices.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
    vertices.chunks(5).map(<[Point3]>::to_vec).collect()
}

#[then("they lie on the plane")]
fn then_seam_on_plane(world: &mut BddWorld) {
    let seam = rows_from_seam(world).swap_remove(0);
    assert!(
        seam.iter().all(|at| at[1].abs() < 1e-6),
        "seam CVs: {seam:?}"
    );
}

/// The mirrored half is tangent when the first cage edges are square to the plane Y = 0.
#[then("the limit surface is tangent continuous across the symmetry plane")]
fn then_symmetry_aligned(world: &mut BddWorld) {
    then_seam_on_plane(world);
    let rows = rows_from_seam(world);
    for (seam, inner) in rows[0].iter().zip(&rows[1]) {
        let along = minus(*inner, *seam);
        let is_square = along[0].abs() < ON_CM && along[2].abs() < ON_CM;
        assert!(
            is_square,
            "expected an edge along Y, got {seam:?} to {inner:?}"
        );
    }
}

#[given("a half subdivision body on a layer with symmetry on")]
fn given_half_subd_on_layer(world: &mut BddWorld) {
    add_half_sheet(world, 0.05);
    let keys = body_keys(world, &[BODY]);
    create_collection(world, "body", None, Some(keys));
    set_live_symmetry(world, true);
}

#[given("symmetry align is on for the body with Welding Tolerance 1")]
fn given_symmetry_align_on(world: &mut BddWorld) {
    begin(world, SYMMETRY_ALIGN);
    fill_field(world, TOLERANCE, "1 mm");
    align_seam(world);
    then_seam_on_plane(world);
    remember(
        world,
        "aligned-rows",
        &rows_from_seam(world).concat().concat(),
    );
}

#[then("symmetry align is still on for the body with Welding Tolerance 1")]
fn then_symmetry_align_still_on(world: &mut BddWorld) {
    let feature = made(world);
    edit_panel::open(world, &feature);
    expect::field_value(world, TOLERANCE, "1 mm");
    edit_panel::close_with(world, "Cancel");
}

/// The seam is on the plane Y = 0 of the layer, and no CV moved.
#[then("it still uses the symmetry plane of the same layer")]
fn then_same_symmetry_plane(world: &mut BddWorld) {
    then_seam_on_plane(world);
    let rows = rows_from_seam(world).concat().concat();
    assert_eq!(rows, recall(world, "aligned-rows"), "CVs of the body");
}
