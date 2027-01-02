// SPDX-License-Identifier: GPL-2.0-only
//! A region of a mesh that becomes a mesh of its own (#4405).

use super::meshes::{add_mesh, grid, triangles_of};
use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::set_open_choice,
            geometry_probe::live_faces,
            shared::click_ui_widget,
            tool_picks::{accept, begin, new_features, pick_at},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SUBSET: &str = "Mesh Subset";
const MESH: &str = "WorkMesh";

/// A mesh with 5000 triangles.
#[given("a large scanned mesh")]
fn given_large_scanned_mesh(world: &mut BddWorld) {
    let flat = grid([0.0; 2], [10.0; 2], 50, |_, _| 0.0, |_, _| true);
    add_mesh(world, MESH, &flat);
}

/// The brush takes the triangles around the clicked place.
#[when("I select a region and subset it")]
fn when_select_and_subset(world: &mut BddWorld) {
    begin(world, SUBSET);
    pick_at(world, "Mesh", [8.1, 8.1, 0.0]);
    set_open_choice(world, "Selection Mode", "Brush");
    fill_field(world, "Brush Radius", "10 mm");
    pick_at(world, "Region", [3.1, 3.05, 0.0]);
    accept(world);
}

/// The subset is the first new feature, and the rest of the mesh is the second one. They take the
/// place of the source, thus no triangle is there two times.
fn assert_subset(world: &BddWorld, all: usize, expected: Option<usize>) {
    let counts = new_features(world);
    let counts = counts.iter().map(|name| triangles_of(world, name).len());
    let counts: Vec<usize> = counts.collect();
    let [subset, rest] = counts[..] else {
        panic!("expected a subset and the rest of the mesh, got triangles {counts:?}");
    };
    assert_eq!(subset + rest, all, "triangles of both meshes");
    assert_eq!(live_faces(world).len(), all, "triangles in the part");
    let is_part = expected.map_or(subset > 0 && rest > 0, |count| subset == count);
    assert!(
        is_part,
        "expected {expected:?} triangles in the subset, got {subset}"
    );
}

#[then("the region becomes a separate mesh object")]
fn then_region_separate_mesh(world: &mut BddWorld) {
    assert_subset(world, 5000, None);
}

/// The cells have a side of 1 cm. The flat corner has 5 x 10 cells, thus 100 triangles, and a fold
/// is between it and the other cells. One click selects it with Normal Angle.
#[given("100 triangles of a mesh are selected")]
fn given_100_tris_selected(world: &mut BddWorld) {
    let slope = |x: f64, y: f64| (x - 5.0).max(0.0) + (y - 10.0).max(0.0);
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [20.0; 2], 20, slope, |_, _| true),
    );
    begin(world, SUBSET);
    pick_at(world, "Mesh", [3.3, 3.2, 0.0]);
    pick_at(world, "Region", [2.3, 5.2, 0.0]);
    reveal(world, "Selected triangles");
    expect::field_value(world, "Selected triangles", "100");
}

#[when("I click Subset")]
fn when_click_subset(world: &mut BddWorld) {
    click_ui_widget(world, "Subset");
    expect::dialog_open(world, false);
}

#[then("a new mesh with 100 triangles exists and the source lost them")]
fn then_new_mesh_100_tris(world: &mut BddWorld) {
    assert_subset(world, 800, Some(100));
}
