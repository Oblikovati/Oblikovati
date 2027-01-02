// SPDX-License-Identifier: GPL-2.0-only
//! Round of the edges at the corner of a cube. The application has it with the name Fillet (#4304,
//! review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::reopened_surfaces::edit_last_feature,
            domain_checks::save_close_and_reopen_active_part,
            drawn_marks::assert_red_edge,
            geometry_probe::Point3,
            joints::assert_smooth_but,
            shared::click_ui_widget,
            surfaces_ext::faces::{add_cube, assert_on_model, face_count},
            tool_picks::{accept, assert_nothing_made, begin, edge_near, made, pick_from_corner},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ROUND: &str = "Modify.Fillet";
/// The cube goes from 0 to this value in cm along each axis. The three edges meet at its end.
const CUBE_CM: f64 = 10.0;
const RADIUS_CM: f64 = 0.5;
/// The radius of each of `EDGES`.
const UNEQUAL_RADII: [&str; 3] = ["3 mm", "5 mm", "8 mm"];
/// The middle of each of the three edges.
const EDGES: [Point3; 3] = [[5.0, 10.0, 10.0], [10.0, 5.0, 10.0], [10.0, 10.0, 5.0]];

#[given("a disposable cube of six surfaces is open")]
fn given_disposable_cube(world: &mut BddWorld) {
    add_cube(world, "RoundCube1", [0.0; 3], CUBE_CM);
}

fn pick_corner_edges(world: &mut BddWorld) {
    begin(world, ROUND);
    for at in EDGES {
        pick_from_corner(world, "Edges", at);
    }
}

#[when(
    "I select the three edges meeting at one corner, set radius 5 mm and Continuity G1 Circular, and build"
)]
fn when_round_three_edges(world: &mut BddWorld) {
    pick_corner_edges(world);
    fill_field(world, "Radius", "5 mm");
    expect::field_value(world, "Cross Section", "Arc");
    accept(world);
}

/// The coordinate, along each of `axes` axes, of the middle of a round with the radius.
fn round_middle(axes: f64) -> f64 {
    CUBE_CM - RADIUS_CM + RADIUS_CM / axes.sqrt()
}

/// An arc has its middle on the bisector, at the radius from its axis.
#[then("three fillets of radius 5 mm are created along the edges")]
fn then_three_5mm_fillets(world: &mut BddWorld) {
    let at = round_middle(2.0);
    assert_on_model(world, &[[5.0, at, at], [at, 5.0, at], [at, at, 5.0]]);
}

#[then("a corner blend closes the corner where they meet")]
fn then_corner_blend_closes(world: &mut BddWorld) {
    assert_on_model(world, &[[round_middle(3.0); 3]]);
    assert_eq!(
        face_count(world, &made(world)),
        10,
        "6 sides, 3 fillets and 1 corner"
    );
}

#[then("the cube faces are trimmed to the fillet contact lines")]
fn then_faces_trimmed_to_contacts(world: &mut BddWorld) {
    let contact = CUBE_CM - RADIUS_CM;
    for near in [
        [5.0, contact, CUBE_CM],
        [contact, 5.0, CUBE_CM],
        [CUBE_CM, contact, 5.0],
    ] {
        let edge = edge_near(world, near);
        // The line goes along the axis on which the place has the middle of the cube.
        let is_across = |axis: &usize| near[*axis] != 5.0;
        let across = (0..3).filter(is_across);
        let off = across.flat_map(|i| edge.iter().map(move |at| (at[i] - near[i]).abs()));
        let gap = off.fold(0.0, f64::max);
        assert!(gap < 1e-3, "expected an edge at {near:?} cm, got {edge:?}");
    }
}

#[then("three fillets and one corner blend are created together")]
fn then_fillets_and_blend_together(world: &mut BddWorld) {
    assert_eq!(
        face_count(world, &made(world)),
        10,
        "6 sides, 3 fillets and 1 corner"
    );
}

/// Each edge is one edge set of the panel, and each set has its own radius.
#[given("the three corner edges are selected with radii 3, 5 and 8 mm")]
#[given("three cube edges meeting at a corner with radii 3, 5 and 8 mm")]
fn given_unequal_radii_selected(world: &mut BddWorld) {
    add_cube(world, "UnequalCube1", [0.0; 3], CUBE_CM);
    begin(world, ROUND);
    for (index, (at, radius)) in EDGES.into_iter().zip(UNEQUAL_RADII).enumerate() {
        if index > 0 {
            click_ui_widget(world, "Add Edge Set");
        }
        pick_from_corner(world, "Edges", at);
        fill_field(world, "Radius", radius);
    }
}

#[given("an accepted round on three cube edges with radii 3, 5 and 8 mm")]
fn given_accepted_unequal_round(world: &mut BddWorld) {
    given_unequal_radii_selected(world);
    accept(world);
}

#[when("I save the document, reopen it and choose Edit Feature on the round")]
fn when_reopen_and_edit_round(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    edit_last_feature(world);
}

/// The table has one row for each edge, and the rounds are on the edges of the first panel.
#[then("the three edge manipulators show 3, 5 and 8 mm on the edges they were set on")]
fn then_each_edge_has_its_radius(world: &mut BddWorld) {
    for radius in UNEQUAL_RADII {
        click_ui_widget(world, radius);
        expect::field_value(world, "Radius", radius);
        expect::field_value(world, "Edges", "1 (min 1)");
    }
    assert_unequal_rounds(world);
}

#[when("I build with an unequal-radius corner type")]
fn when_build_unequal_corner(world: &mut BddWorld) {
    accept(world);
}

#[then("the corner blend connects fillets of the three different radii smoothly")]
fn then_unequal_corner_smooth(world: &mut BddWorld) {
    assert_unequal_rounds(world);
    // The cube keeps 9 of its 12 edges, and each round ends at a sharp edge.
    assert_smooth_but(world, &made(world), 9 + 3);
}

fn assert_unequal_rounds(world: &mut BddWorld) {
    let radii = [0.3, 0.5, 0.8];
    let middle = |radius: f64| CUBE_CM - radius + radius / 2.0_f64.sqrt();
    let [a, b, c] = radii.map(middle);
    assert_on_model(world, &[[3.0, a, a], [b, 3.0, b], [c, c, 3.0]]);
}

#[given("one edge radius larger than its adjacent face")]
fn given_oversized_edge_radius(world: &mut BddWorld) {
    add_cube(world, "OversizedCube1", [0.0; 3], CUBE_CM);
    begin(world, ROUND);
    pick_from_corner(world, "Edges", EDGES[0]);
    fill_field(world, "Radius", "150 mm");
}

#[then("no fillet is applied and that edge is marked red")]
fn then_oversized_round_blocked(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::red_text(world, "Edges");
    assert_red_edge(world, EDGES[0], true);
    // The mark names one edge, thus the other edges of the corner keep their color.
    assert_red_edge(world, EDGES[1], false);
}
