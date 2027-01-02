// SPDX-License-Identifier: GPL-2.0-only
//! Set Planar: a flat surface inside closed curves (#4304, #4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            geometry_probe::Point3,
            shared::{add_named_feature, click_ui_widget, create_cv_curve, ensure_part_doc},
            surfaces_ext::faces::face_count,
            tool_picks::{accept, assert_nothing_made, begin, made, pick_edge_near},
            visible_region::assert_drawn_at,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const SET_PLANAR: &str = "Surface.SetPlanar";
const LOOPS: &str = "Curves";
/// The panel of Boundary Patch changes the surface, and it has this name for the curves.
const EDITED_LOOPS: &str = "Edges or Profile";
/// A place on the curve below that no plane holds, and on the one in the fixture.
const NOT_FLAT: [Point3; 6] = [
    [0.0, 0.0, 3.0],
    [4.0, 2.0, 5.0],
    [8.0, 0.0, 2.0],
    [6.0, -3.0, 4.0],
    [0.0, -2.0, 3.0],
    [0.0, 0.0, 3.0],
];

/// The fixture of the first scenario has all curves. The other scenario names none, thus the
/// curve that it selects is made before the panel opens.
#[given("Set Planar is active")]
fn given_set_planar_active(world: &mut BddWorld) {
    ensure_part_doc(world);
    if live_bodies(world).is_empty() {
        create_cv_curve(world, "NotFlat", &NOT_FLAT);
    }
    begin(world, SET_PLANAR);
}

/// The outer rectangle is 10 x 8 cm, and the inner loop is around its middle with 12 lines.
#[when("I select the outer loop and the inner loop and confirm")]
fn when_select_outer_and_inner_loop(world: &mut BddWorld) {
    pick_edge_near(world, LOOPS, [5.0, 0.0, 0.0]);
    pick_edge_near(world, LOOPS, [6.93, 4.5, 0.0]);
    accept(world);
}

#[then("one planar surface is created with the inner loop as a hole")]
fn then_planar_with_hole(world: &mut BddWorld) {
    let planar = made(world);
    assert_eq!(face_count(world, &planar), 1, "surfaces of {planar:?}");
    let shown = [[0.3, 0.31], [9.7, 7.71], [2.7, 4.01], [7.3, 4.01]];
    let hole = [[5.0, 4.01], [3.4, 4.01], [6.6, 4.01], [5.0, 5.6]];
    assert_drawn_at(world, &planar, &shown, &hole);
}

#[when("I select a closed curve whose control points are not coplanar and confirm")]
fn when_select_non_planar_curve(world: &mut BddWorld) {
    pick_edge_near(world, LOOPS, [5.5, -1.0, 3.5]);
    expect::text_shown(world, &["1 (min 1)"]);
    click_ui_widget(world, "OK");
}

#[then("no surface is created and the prompt explains that the curves must be planar")]
fn then_non_planar_rejected(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["planar"]);
}

/// A closed square around (10, 10) with its sides `half` cm from there.
fn add_square_loop(world: &mut BddWorld, name: &str, half: f64) {
    let [low, high] = [10.0 - half, 10.0 + half];
    let corners = [
        [low, low],
        [high, low],
        [high, high],
        [low, high],
        [low, low],
    ];
    let points = corners.map(|[x, y]| [x, y, 0.0]);
    add_named_feature(
        world,
        "cvCurve",
        json!({ "points": points, "degree": 1 }),
        name,
    );
}

/// Half the side of the outer loop, of the hole, and of the island, in cm.
const HALVES: [f64; 3] = [8.0, 5.0, 2.0];

#[given("an outer loop with a hole containing an island")]
fn given_outer_hole_island(world: &mut BddWorld) {
    for (name, half) in ["OuterLoop", "HoleLoop", "IslandLoop"]
        .into_iter()
        .zip(HALVES)
    {
        add_square_loop(world, name, half);
    }
}

#[when("I set planar")]
fn when_set_planar_island(world: &mut BddWorld) {
    begin(world, SET_PLANAR);
    for half in HALVES {
        pick_edge_near(world, LOOPS, [10.0 + half, 11.0, 0.0]);
    }
    accept(world);
}

#[then("two trimmed planar surfaces are created")]
fn then_two_trimmed_planar(world: &mut BddWorld) {
    let planar = made(world);
    assert_eq!(face_count(world, &planar), 2, "surfaces of {planar:?}");
    assert_drawn_at(
        world,
        &planar,
        &[[3.0, 10.01], [10.0, 10.01]],
        &[[6.5, 10.01]],
    );
}

/// The inner loop is older than the outer one, thus the picked order is not the order of the model.
#[given("a committed planar surface built from an outer loop and an inner loop")]
fn given_planar_of_two_loops(world: &mut BddWorld) {
    let loops = [("InnerLoop", HALVES[1]), ("OuterLoop", HALVES[0])];
    for (name, half) in loops {
        add_square_loop(world, name, half);
    }
    begin(world, SET_PLANAR);
    for (_, half) in loops.into_iter().rev() {
        pick_edge_near(world, LOOPS, [10.0 + half, 11.0, 0.0]);
    }
    accept(world);
}

#[then("the outer loop and the inner loop are listed as its boundary curves in the picked order")]
fn then_loops_are_listed(world: &mut BddWorld) {
    expect::field_value(
        world,
        &format!("Picks of {EDITED_LOOPS}"),
        "OuterLoop, InnerLoop",
    );
}
