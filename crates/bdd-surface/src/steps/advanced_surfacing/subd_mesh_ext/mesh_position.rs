// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Positioning: a scan goes to a surface by pairs of points (#4405).
use super::meshes::{Triangle, add_mesh, grid, triangles_of};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::add_flat_patch,
            geometry_probe::Point3,
            shared::click_ui_widget,
            tool_picks::{assert_nothing_made, begin, made, pick_at},
        },
        expect,
        part::panel_scroll::reveal,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const POSITIONING: &str = "Mesh Positioning";
const SCAN: &str = "WorkMesh";
/// Time in which the preview tells the distances.
const PREVIEW_COMES: Duration = Duration::from_secs(5);
/// Largest distance in cm of the scan from its place.
const ON_CM: f64 = 1e-3;

/// The height of each vertex of the scan in cm, one up and the next one down.
const ROUGH_CM: f64 = 0.02;

/// The scan is the rough reference, moved by 20, 3 and 1 cm, and turned by 20 degrees.
#[given("a scan mesh offset and rotated from a reference surface")]
fn given_moved_scan(world: &mut BddWorld) {
    add_flat_patch(world, "Reference", [0.0, 10.0], [0.0, 10.0]);
    let rough = |x: f64, y: f64| match ((x + y) / 2.0).round() as i32 % 2 {
        0 => ROUGH_CM,
        _ => -ROUGH_CM,
    };
    let scan = grid([0.0; 2], [10.0; 2], 5, rough, |_, _| true);
    let scan: Vec<Triangle> = scan.iter().map(|triangle| triangle.map(moved)).collect();
    add_mesh(world, SCAN, &scan);
}

fn moved([x, y, z]: Point3) -> Point3 {
    let (sin, cos) = 20.0_f64.to_radians().sin_cos();
    [x * cos - y * sin + 20.0, x * sin + y * cos + 3.0, z + 1.0]
}

fn pick_pairs(world: &mut BddWorld, places: [Point3; 3]) {
    begin(world, POSITIONING);
    pick_at(world, "Pick Mesh", moved([5.5, 5.0, 0.0]));
    pick_at(world, "Pick Destination", [5.5, 5.0, 0.0]);
    for at in places {
        for (field, at) in [("Source Points", moved(at)), ("Target Points", at)] {
            reveal(world, field);
            pick_at(world, field, at);
        }
    }
}

#[when("I pick three corresponding point pairs and align")]
fn when_align_three_pairs(world: &mut BddWorld) {
    pick_pairs(world, [[2.5, 2.0, 0.0], [8.5, 2.0, 0.0], [2.5, 8.0, 0.0]]);
    reveal(world, "Deviation Maximum");
    for (row, size) in [
        ("Deviation Average", 0.2),
        ("Standard Deviation", 0.0),
        ("Deviation Maximum", 0.2),
    ] {
        let is_near = || (expect::number_in_field(world, row) - size).abs() < 0.01;
        let found = wait_for(PREVIEW_COMES, || is_near().then_some(()));
        assert!(found.is_some(), "{row}: expected {size} mm");
    }
    reveal(world, "Go");
    click_ui_widget(world, "Go");
}

/// The pairs tell the turn too, thus a corner of the scan is at the corner of the reference. A click
/// has an error of one pixel.
#[then("the scan mesh is moved onto the reference with a reported residual error")]
fn then_scan_is_on_reference(world: &mut BddWorld) {
    const PIXEL_CM: f64 = 0.1;
    let mesh = triangles_of(world, &made(world));
    let places = || mesh.iter().flatten();
    let worst = places().map(|at| at[2].abs()).fold(0.0, f64::max);
    assert!(
        worst < ROUGH_CM + ON_CM,
        "the scan is {worst} cm from the reference"
    );
    let corner = places()
        .map(|at| at[0].hypot(at[1]))
        .fold(f64::MAX, f64::min);
    assert!(
        corner < PIXEL_CM,
        "the corner is {corner} cm from its place"
    );
}

#[given("three collinear point pairs")]
fn given_collinear_pairs(world: &mut BddWorld) {
    given_moved_scan(world);
    pick_pairs(world, [[2.5, 2.0, 0.0], [4.5, 4.0, 0.0], [8.5, 8.0, 0.0]]);
}

#[then("the alignment is refused")]
fn then_alignment_refused(world: &mut BddWorld) {
    expect::text_shown(world, &["collinear"]);
    assert_nothing_made(world);
    let scan = triangles_of(world, SCAN);
    let stays = scan
        .iter()
        .flatten()
        .all(|at| (at[2] - 1.0).abs() < ROUGH_CM + ON_CM);
    assert!(stays, "expected the scan at z = 1 cm");
}
