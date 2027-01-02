// SPDX-License-Identifier: GPL-2.0-only
//! Bevel, cage visibility and check of a subdivision body (#4304, review of #4453).

use super::cages::{BODY, Cage, add_cube_cage, cage_of, made_cage};
use crate::{
    a11y::find_widget_by_name,
    steps::{
        advanced_surfacing::{
            audit::notes::{recall, remember},
            eval::blackbox::click_ui,
            geometry_probe::{Point3, distance},
            shared::click_ui_widget,
            tool_picks::{accept, begin, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
        sketch3d::shared_live::viewport_offset,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const BEVEL: &str = "Subdiv Bevel";

#[given("a subdivision cube")]
fn given_subd_cube(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
}

/// The edge of the cube at the top, on the side with the largest X.
fn top_edge(cage: &Cage) -> Point3 {
    cage.middle(cage.edge_near([50.0, 0.0, 50.0]))
}

#[when("I bevel one edge with an offset of 2 mm")]
fn when_bevel_edge_2mm(world: &mut BddWorld) {
    let edge = top_edge(&cage_of(world, BODY));
    remember(world, "bevel-edge", &edge);
    begin(world, BEVEL);
    pick_edge_near(world, "Edges", edge);
    // The side of the cube has two edges. The loop is both of them, from corner to corner.
    click_ui_widget(world, "Edge Loop");
    fill_field(world, "Distance", "2 mm");
    accept(world);
}

#[then("two new edge loops lie 2 mm either side of the edge and the edge looks tighter")]
fn then_bevel_two_loops(world: &mut BddWorld) {
    let edge = recall(world, "bevel-edge");
    let cage = made_cage(world);
    let before = cage_of(world, BODY).faces.len();
    assert_eq!(cage.faces.len(), before + 2, "faces of the cage");
    for at in [
        [edge[0] - 0.2, edge[1], edge[2]],
        [edge[0], edge[1], edge[2] - 0.2],
    ] {
        let near = cage.middle(cage.edge_near(at));
        assert!(
            distance(near, at) < 1e-3,
            "expected an edge at {at:?} cm, got {near:?}"
        );
    }
}

#[given("Segments is 1")]
fn given_segments_is_1(world: &mut BddWorld) {
    begin(world, BEVEL);
    fill_field(world, "Divisions", "1");
}

#[then("Crown is disabled")]
fn then_crown_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Crown"], false);
}

#[given("a subdivision body with its cage displayed")]
fn given_subd_cage_displayed(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
}

/// Accessible labels a real cage-visibility control would expose in the live UI.
const HIDE_CAGE_LABELS: &[&str] = &["Hide Cage", "Toggle Cage", "Cage Display"];

#[given("a body with a hidden cage")]
fn given_body_hidden_cage(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let label = HIDE_CAGE_LABELS
        .iter()
        .find(|l| find_widget_by_name(&nodes, l).is_some())
        .unwrap_or_else(|| {
            panic!(
                "cannot hide the SubD cage: no live widget labelled any of {HIDE_CAGE_LABELS:?} \
                 in {} AccessKit node(s), and the host wire exposes no cage-visibility method \
                 (freeform.* offers getCage/setLevel/moveVertices/creaseEdges/convertToNurbs only)",
                nodes.len()
            )
        });
    click_ui(world, label);
}

#[when("I box-select CVs over it")]
fn when_box_select_cvs(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    client
        .model()
        .clear_selection()
        .expect("model.clearSelection");
    let from = viewport_offset(world, -160, -120);
    let to = viewport_offset(world, 160, 120);
    world
        .drag_between(from, to, 8)
        .unwrap_or_else(|e| panic!("native box-select drag {from:?} -> {to:?}: {e}"));
}

#[then("no CVs are picked")]
fn then_no_cvs_picked(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert_eq!(
        sel.count, 0,
        "expected 0 picked CVs after a native box-select over a hidden cage, got {}",
        sel.count
    );
}
