// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing operations steps for construction planes and pick CV/hull (#4304).

use crate::{
    steps::advanced_surfacing::{
        audit::{collections::body_box, drawn_panels::look_down_at},
        geometry_probe::{Point3, edge_poles},
        nav_pick::view_pick::{assert_points_picked, drag_places, pick_place_with},
        shared::{
            add_named_feature, assert_live_ui_text, create_cv_curve, ensure_part_doc, exec_cmd,
            send_key, start_named_tool, submit_line_raw,
        },
        tool_picks::{keep_features, made},
        tool_windows::fill_tool,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{WORK_PLANE_THREE_POINTS, WORK_POINT_POSITION},
    wire::{CreateSketchArgs, CreateWorkPlaneArgs, CreateWorkPointArgs},
};
use serde_json::json;

const CV_PATCH: &str = "CvPatch1";
const HULL_PATCH: &str = "Patch1";
const HULL_CURVE: &str = "NurbsCrv1";

#[when("I create a 3-Point Work Plane through three picked points")]
fn when_create_work_plane_three_points(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let mut point_refs = Vec::with_capacity(3);
    for coords in [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]] {
        let wp = client
            .work_points()
            .create(&CreateWorkPointArgs {
                kind: WORK_POINT_POSITION.0.into(),
                at: Some(coords.to_vec()),
                ..Default::default()
            })
            .expect("work_points.create");
        point_refs.push(wp.ref_);
    }
    let plane = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: WORK_PLANE_THREE_POINTS.0.into(),
            refs: Some(point_refs),
            ..Default::default()
        })
        .expect("work_planes.create(three-points)");
    assert!(
        plane.healthy,
        "expected healthy 3-point Work Plane, got {plane:?}"
    );
}

#[then(
    "a first-class Work Plane passes through the three points in the Model Browser and directly hosts 2D Sketches without a Promote Plane step"
)]
fn then_first_class_work_plane_hosts_2d_sketch(world: &mut BddWorld) {
    let plane_name = latest_user_work_plane_name(world);
    let sk = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane_name.clone(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch.create({plane_name:?}) failed: {e}"));
    assert!(sk.sketch_index >= 0);
}

fn latest_user_work_plane_name(world: &BddWorld) -> String {
    let planes = world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .expect("work_planes.list")
        .planes
        .unwrap_or_default();
    planes
        .into_iter()
        .rev()
        .find(|p| p.name.starts_with("Work Plane"))
        .map(|p| p.name)
        .expect("expected first-class Work Plane in Model Browser")
}

#[given("Creation type 3 Pt")]
fn given_creation_type_three_pt(world: &mut BddWorld) {
    exec_cmd(world, "WorkPlane.ThroughThreePoints");
}

#[when("I pick 0 0 0, 10 0 0 and 20 0 0")]
fn when_pick_collinear_points(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "0,0,0 10,0,0 20,0,0");
}

#[then(r#"no plane is created and the prompt reads "points are collinear""#)]
fn then_no_plane_and_collinear_prompt(world: &mut BddWorld) {
    assert_live_ui_text(world, "collinear");
}

/// Four curves with four points each make a flat patch with 4 x 4 CVs.
#[given("a patch with CVs displayed")]
fn given_patch_with_cvs_displayed(world: &mut BddWorld) {
    let lines = [0.0, 3.0, 6.0, 9.0];
    let grid = lines.map(|y| lines.map(|x| [x, y, 0.0]));
    add_named_feature(
        world,
        "networkSurface",
        json!({ "uCurves": grid }),
        CV_PATCH,
    );
    look_down_at(world, [5.0, 5.0, 0.0]);
    exec_cmd(world, "Surface.EditCvs");
}

/// The four CVs of the first side of the patch.
fn side_cvs(world: &BddWorld) -> Vec<Point3> {
    let poles = edge_poles(world, CV_PATCH, 0);
    poles.into_iter().take(4).collect()
}

/// The box has the four CVs of one side, and no other CV: the next ones are over 1 cm away.
#[when("I box-pick four CVs")]
fn when_box_pick_four_cvs(world: &mut BddWorld) {
    start_named_tool(world, "Pick CV");
    let [low, high] = bounds(&side_cvs(world));
    // The panel is on the left, thus the box must be on the right.
    look_down_at(world, [low[0] - 1.5, 5.0, 0.0]);
    let start = [low[0] - 0.5, high[1] + 0.5, 0.0];
    drag_places(world, start, [high[0] + 0.5, low[1] - 0.5, 0.0]);
}

/// Lowest and highest corner of the box around `places`.
fn bounds(places: &[Point3]) -> [Point3; 2] {
    let along = |axis: usize| places.iter().map(move |place| place[axis]);
    [
        std::array::from_fn(|axis| along(axis).fold(f64::INFINITY, f64::min)),
        std::array::from_fn(|axis| along(axis).fold(f64::NEG_INFINITY, f64::max)),
    ]
}

/// A transform of the picked CVs changes the box of the patch.
#[then("those four CVs are picked and can be transformed")]
fn then_four_cvs_picked_and_transformed(world: &mut BddWorld) {
    let cvs = side_cvs(world);
    assert_eq!(cvs.len(), 4, "CVs on one side of the patch");
    assert_points_picked(world, &cvs, &[]);
    let before = body_box(world, CV_PATCH);
    keep_features(world);
    fill_tool(world, "Move CV", &[("Z", "10 mm")]);
    // The patch is now the input of the feature that moved its CVs.
    let after = body_box(world, &made(world));
    assert_eq!(
        after[1][2] - before[1][2],
        1.0,
        "height in cm of the moved CVs"
    );
}

/// CV (2,3) of a patch is the third one along U and the fourth one along V.
fn grid_cv(world: &BddWorld, along_u: usize, along_v: usize) -> Point3 {
    let along = |axis: usize, index: usize| {
        let sides = (0..4).map(|side| edge_poles(world, CV_PATCH, side));
        let mut sides =
            sides.filter(|poles| (poles[0][1 - axis] - poles[1][1 - axis]).abs() < 1e-6);
        let mut poles = sides.next().expect("a side of the patch along each axis");
        poles.sort_by(|a, b| a[axis].total_cmp(&b[axis]));
        let count = poles.len();
        let pole = poles.get(index);
        pole.unwrap_or_else(|| panic!("CV {index}: expected below {count}"))[axis]
    };
    [along(0, along_u), along(1, along_v), 0.0]
}

#[given("CV (2,3) is picked on a surface")]
fn given_cv_2_3_picked_on_surface(world: &mut BddWorld) {
    given_patch_with_cvs_displayed(world);
    let at = grid_cv(world, 2, 3);
    pick_place_with(world, "Pick CV", at);
    assert_points_picked(world, &[at], &[]);
}

#[when("I press Right")]
fn when_press_right_arrow(world: &mut BddWorld) {
    send_key(world, "Right");
}

#[then("CV (3,3) is picked instead")]
fn then_cv_3_3_picked_instead(world: &mut BddWorld) {
    let [before, after] = [2, 3].map(|along_u| grid_cv(world, along_u, 3));
    assert_points_picked(world, &[after], &[before]);
}

/// Click between the first two CVs of the first hull line.
fn click_hull_line(world: &mut BddWorld, name: &str) {
    let poles = edge_poles(world, name, 0);
    let between = std::array::from_fn(|axis| (poles[0][axis] + poles[1][axis]) / 2.0);
    pick_place_with(world, "Pick Hull", between);
}

/// The binding of "a patch with hulls displayed" in `shared_steps.rs` makes this surface.
#[when("I click a hull line")]
fn when_click_hull_line(world: &mut BddWorld) {
    click_hull_line(world, HULL_PATCH);
}

#[then("all CVs on that hull row are picked")]
fn then_all_cvs_on_hull_row_picked(world: &mut BddWorld) {
    let row = edge_poles(world, HULL_PATCH, 0);
    assert_points_picked(world, &row, &[]);
}

#[given("a NURBS curve")]
fn given_nurbs_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        HULL_CURVE,
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, -1.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I pick its hull")]
fn when_pick_curve_hull(world: &mut BddWorld) {
    click_hull_line(world, HULL_CURVE);
}

#[then("all of its CVs are picked")]
fn then_all_curve_cvs_picked(world: &mut BddWorld) {
    let cvs = edge_poles(world, HULL_CURVE, 0);
    assert_points_picked(world, &cvs, &[]);
}
