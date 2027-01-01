// SPDX-License-Identifier: GPL-2.0-only
//! Alignment, bevel, cage visibility and check of a subdivision body. The application has the
//! alignment only, with the name Match Edge (#4304, review of #4453).

use super::{
    cages::{BODY, Cage, add_cube_cage, add_sheet, cage_of, made_cage},
    meshes::{distance_to, triangles_of},
};
use crate::{
    a11y::find_widget_by_name,
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_level_patch,
                notes::{recall, remember},
            },
            edit_panel::set_open_choice,
            eval::blackbox::click_ui,
            geometry_probe::{Point3, distance, edge_samples},
            shared::{click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, pick_at, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
        sketch3d::shared_live::viewport_offset,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ALIGN_TO_CURVE: &str = "Subdiv Align to Curve";
const ALIGN_TO_SURFACE: &str = "Freeform.MatchEdge";
const BEVEL: &str = "Subdiv Bevel";
const CHECK: &str = "Subdiv Check Model";
const CURVE: &str = "TargetCurve";
const PATCH: &str = "TargetPatch";
/// The middle of the side of the sheet that a tool aligns. The sheet goes from -5 to 5 cm.
const SIDE: Point3 = [5.0, 0.0, 0.0];

/// A sheet of 4 x 4 faces has five CVs along each side. The curve is an arch beside one side.
#[given(
    regex = r"^(?:a subdivision body and a free curve near one of its edge loops|a row of 5 cage CVs and a target curve)$"
)]
fn given_subd_and_target_curve(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
    let arch = [
        [6.0, -5.0, 0.0],
        [6.5, -2.0, 0.6],
        [6.5, 2.0, 0.6],
        [6.0, 5.0, 0.0],
    ];
    create_cv_curve(world, CURVE, &arch);
}

#[when(regex = r"^I align (?:the edge loop's CVs to the curve|with Limit Surface)$")]
fn when_align_subd_to_curve(world: &mut BddWorld) {
    begin(world, ALIGN_TO_CURVE);
    pick_edge_near(world, "Edges", SIDE);
    pick_edge_near(world, "Curve", [6.5, 0.0, 0.5]);
    accept(world);
}

#[then("the body's limit surface edge follows the curve")]
#[then("the limit points of that row lie on the curve within 0.01 mm")]
fn then_limit_edge_follows_curve(world: &mut BddWorld) {
    assert_limit_at(world, &edge_samples(world, CURVE, 0, 9));
}

/// The limit surface goes through `places`.
fn assert_limit_at(world: &BddWorld, places: &[Point3]) {
    let limit = triangles_of(world, BODY);
    for at in places {
        let gap = distance_to(&limit, *at);
        assert!(gap <= 1e-3, "the limit surface is {gap} cm from {at:?}");
    }
}

/// The patch is level, and it starts 5 mm to the side of the sheet and 3 mm above it.
fn add_target_patch(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
    add_level_patch(world, PATCH, [[5.5, 15.5], [-5.0, 5.0]], 0.3);
}

fn match_edge(world: &mut BddWorld, continuity: &str) {
    begin(world, ALIGN_TO_SURFACE);
    pick_edge_near(world, "Freeform Edge", SIDE);
    pick_edge_near(world, "Target", [5.5, 0.0, 0.3]);
    set_open_choice(world, "Continuity", continuity);
    accept(world);
}

#[given("a subdivision body next to a NURBS patch")]
fn given_subd_next_to_nurbs_patch(world: &mut BddWorld) {
    add_target_patch(world);
}

#[when("I align the body's border edges to the patch edge with tangency")]
fn when_align_border_to_patch_tangency(world: &mut BddWorld) {
    match_edge(world, "Tangent");
}

/// The patch is level, thus the cage row beside the border has the height of the patch.
#[then("the body's limit surface meets the patch edge tangentially")]
fn then_limit_meets_patch_tangentially(world: &mut BddWorld) {
    assert_limit_at(world, &[-4.0, 0.0, 4.0].map(|y| [5.5, y, 0.3]));
    let row = rows_from_side(&cage_of(world, BODY)).swap_remove(1);
    let is_level = row.iter().all(|at| (at[2] - 0.3).abs() < 1e-3);
    assert!(
        is_level,
        "expected the second row at z = 0.3 cm, got {row:?}"
    );
}

/// The CV rows of a sheet of 4 x 4 faces, the row with the largest X first.
fn rows_from_side(cage: &Cage) -> Vec<Vec<Point3>> {
    let mut vertices = cage.vertices.clone();
    vertices.sort_by(|a, b| b[0].total_cmp(&a[0]));
    vertices.chunks(5).map(<[Point3]>::to_vec).collect()
}

#[given("a border row aligned to a surface with Cubic continuity")]
fn given_border_row_cubic_continuity(world: &mut BddWorld) {
    add_target_patch(world);
    let before = rows_from_side(&cage_of(world, BODY)).concat().concat();
    remember(world, "cage-rows", &before);
    match_edge(world, "Cubic");
}

#[then("the first two interior rows have moved")]
fn then_first_two_interior_rows_moved(world: &mut BddWorld) {
    let before = recall(world, "cage-rows");
    let (before, _) = before.as_chunks::<3>();
    let after = rows_from_side(&cage_of(world, BODY)).concat();
    let moved = |row: usize| (5 * row..5 * row + 5).any(|i| distance(before[i], after[i]) > 1e-4);
    assert_eq!([1, 2].map(moved), [true, true], "interior rows that moved");
}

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

/// Five faces around one vertex, and one of the five has three corners.
#[given("a subdivision body containing a five-valent vertex and a triangle")]
fn given_subd_with_star_and_tri(world: &mut BddWorld) {
    add_cube_cage(world, BODY);
    begin(world, "Subdiv Cut");
    let top = top_edge(&cage_of(world, BODY));
    pick_edge_near(world, "Cut Points", top);
    pick_at(world, "Cut Points", [top[0] - 10.0, 5.0, top[2]]);
    accept(world);
}

#[given("Star Points is ticked")]
fn given_star_points_ticked(world: &mut BddWorld) {
    begin(world, CHECK);
    click_ui_widget(world, "Star Points");
    expect::widget_checked(world, &["Star Points"], true);
}

#[when("I run Subdiv Check Model")]
fn when_run_subdiv_check_model(world: &mut BddWorld) {
    click_ui_widget(world, "Check");
}

#[then("the five-valent vertex and the triangle are highlighted")]
fn then_star_and_tri_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["Star Points: 1", "Triangles: 1"]);
}
