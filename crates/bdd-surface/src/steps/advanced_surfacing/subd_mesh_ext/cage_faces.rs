// SPDX-License-Identifier: GPL-2.0-only
//! Bridge between subdivision bodies, and extrusion of their faces. The application has the bridge
//! in the Freeform panels (#4304, review of #4453).

use super::cages::{BODY, add_sheet, cage_of, cages, move_vertices};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::notes::{recall, remember},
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

const BRIDGE: &str = "Freeform.Bridge";
const EXTRUDE: &str = "Subdiv Extrude";
const OTHER: &str = "OtherSubD";
const PICKED: Point3 = [0.0, 0.0, 0.0];

/// Two sheets of 10 x 10 cm, one 12 cm beside the other.
#[given("two subdivision bodies with open border loops facing each other")]
fn given_two_subd_bodies_with_open_loops(world: &mut BddWorld) {
    add_sheet(world, BODY, 2);
    add_sheet(world, OTHER, 2);
    let all: Vec<usize> = (0..cage_of(world, OTHER).vertices.len()).collect();
    move_vertices(world, OTHER, &all, [12.0, 0.0, 0.0]);
}

#[when("I bridge the two loops")]
fn when_bridge_the_two_loops(world: &mut BddWorld) {
    begin(world, BRIDGE);
    pick_edge_near(world, "Side1", [5.0, 2.5, 0.0]);
    pick_edge_near(world, "Side2", [7.0, 2.5, 0.0]);
    accept(world);
}

/// Each sheet has four faces.
#[then("new faces connect the loops into one body")]
fn then_new_faces_connect_into_one_body(world: &mut BddWorld) {
    let bodies = cages(world);
    let shape: Vec<_> = bodies
        .iter()
        .map(|cage| (cage.parts(), cage.faces.len() > 8))
        .collect();
    assert_eq!(
        shape,
        [(1, true)],
        "parts of each body, and if it has new faces"
    );
}

fn keep_cage(world: &mut BddWorld) {
    let places = cage_of(world, BODY).vertices.concat();
    remember(world, "cage-before", &places);
}

/// The sheet has 4 x 4 faces, and two rows of its edges are away from the border.
#[given("I pick interior edges")]
fn given_pick_interior_edges(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
    keep_cage(world);
    begin(world, BRIDGE);
    pick_edge_near(world, "Side1", [-2.5, 1.25, 0.0]);
    pick_edge_near(world, "Side2", [2.5, 1.25, 0.0]);
}

/// Accept the open bridge panel. A step that expects a refusal reads the panel.
///
/// # Example
/// `bridge_picked_edges(world);`
pub(crate) fn bridge_picked_edges(world: &mut BddWorld) {
    click_ui_widget(world, "OK");
}

#[then("the bridge is refused")]
fn then_bridge_is_refused(world: &mut BddWorld) {
    expect::text_shown(world, &["border"]);
    let cage = cage_of(world, BODY);
    assert_eq!(cage.faces.len(), 16, "faces of the cage");
    assert_eq!(
        cage.vertices.concat(),
        recall(world, "cage-before"),
        "places of the cage"
    );
}

/// The middle of the nine faces of the sheet is the picked one.
#[given("a subdivision plane with one face selected")]
#[given("a picked face")]
fn given_subd_plane_with_face_selected(world: &mut BddWorld) {
    add_sheet(world, BODY, 3);
    begin(world, EXTRUDE);
    pick_at(world, "Faces", PICKED);
}

#[when("I extrude the face by 10 mm")]
#[when("I extrude and type 10")]
fn when_extrude_face_by_10_mm(world: &mut BddWorld) {
    fill_field(world, "Distance", "10 mm");
    accept(world);
}

/// The face has four new sides, and each of its corners is 1 cm above the sheet.
#[then("a new box-like protrusion 10 mm high is created on that face")]
#[then("the face moves 10 mm along its normal with new side faces")]
fn then_box_protrusion_10_mm_created(world: &mut BddWorld) {
    let cage = cage_of(world, BODY);
    assert_eq!(cage.faces.len(), 9 + 4, "faces of the cage");
    let half = 5.0 / 3.0;
    for (x, y) in [(half, half), (-half, half), (half, -half), (-half, -half)] {
        let at = [x, y, 1.0];
        assert!(
            cage.has_vertex_at(at),
            "no vertex at {at:?} cm: {:?}",
            cage.vertices
        );
    }
}
