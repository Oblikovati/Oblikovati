// SPDX-License-Identifier: GPL-2.0-only
//! Project on a closed surface and on a whole subdivision body (#4405).

use super::{
    project_curve::{PROJECT, assert_projected_along, projected_places},
    project_inputs::{SOURCE, look_along},
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::body_box,
            edit_panel::{self, set_open_choice},
            geometry_probe::{
                Point3, SAME_POINT_CM, body_edges, distance, edge_samples, feature_body,
                nearest_on_face,
            },
            shared::{create_cv_curve, create_nurbs_primitive},
            tool_picks::{accept, begin, made, pick_edge_near, pick_face_near, pick_from_corner},
        },
        expect,
        part::panel_scroll::scroll_to,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const RADIUS_CM: f64 = 5.0;
const LINE_Z: f64 = 5.0;
const BODY: &str = "ProjBody";
/// Height in cm of the source over the subdivision body.
const OVER_CM: f64 = 3.0;

#[given("a cylinder and a line crossing it perpendicular to the axis")]
fn given_cylinder_and_crossing_line(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cylinder", "CylProj1");
    let line = [-10.0, -3.0, 3.0, 10.0].map(|x| [x, 0.0, LINE_Z]);
    create_cv_curve(world, SOURCE, &line);
}

/// The tool keeps the view that it starts with, thus the later picks can use a different view.
#[when("I project the line along its view vector")]
fn when_project_line_along_view(world: &mut BddWorld) {
    look_along(world, [0.0, 1.0, 0.0], [0.0, 0.0, LINE_Z]);
    begin(world, PROJECT);
    expect::field_value(world, "Vector Options", "View");
    pick_from_corner(world, "Curve", [8.0, 0.0, LINE_Z]);
    let side = RADIUS_CM * std::f64::consts::FRAC_1_SQRT_2;
    pick_from_corner(world, "Surface", [side, side, LINE_Z]);
    accept(world);
}

#[then("two curves-on-surface are created, front and back")]
fn then_front_and_back(world: &mut BddWorld) {
    let curves = body_edges(world, feature_body(world, &made(world)), 9);
    assert_eq!(curves.len(), 2, "projected curves: {curves:?}");
    for at in curves.iter().flatten() {
        let gap = (at[0].hypot(at[1]) - RADIUS_CM)
            .abs()
            .max((at[2] - LINE_Z).abs());
        assert!(gap <= SAME_POINT_CM, "{at:?} is {gap} cm from its place");
    }
    let mut middles = [curves[0][4], curves[1][4]].map(|at| at[1]);
    middles.sort_by(f64::total_cmp);
    assert!(
        middles[0] < -1.0 && middles[1] > 1.0,
        "expected one curve on each side of the axis, got Y {middles:?}"
    );
}

#[given("a curve above a subdivision body")]
fn given_curve_above_body(world: &mut BddWorld) {
    create_nurbs_primitive(world, "box", BODY);
    let [low, high] = body_box(world, BODY);
    let [x, y] = [0, 1].map(|axis| (low[axis] + high[axis]) / 2.0);
    let z = high[2] + OVER_CM;
    let line = [(-2.0, 1.0), (-1.0, 1.5), (1.0, 1.5), (2.0, 1.0)];
    create_cv_curve(world, SOURCE, &line.map(|(dx, dy)| [x + dx, y + dy, z]));
}

#[when("I pick the whole body as the target and project the curve along Z")]
fn when_project_on_body(world: &mut BddWorld) {
    let middle = edge_samples(world, SOURCE, 0, 3)[1];
    begin(world, PROJECT);
    set_open_choice(world, "Vector Options", "Z");
    pick_edge_near(world, "Curve", middle);
    pick_face_near(
        world,
        "Surface",
        [middle[0], middle[1], middle[2] - OVER_CM],
    );
    accept(world);
}

#[then("curves-on-surface lie on the body below the curve")]
fn then_curves_on_body(world: &mut BddWorld) {
    let places = projected_places(world, &made(world));
    let level = edge_samples(world, SOURCE, 0, 2)[0][2];
    assert_projected_along(world, &places, [0.0, 0.0, 1.0], (2, level));
    for at in places {
        let gap = gap_to_body(world, at);
        assert!(gap <= SAME_POINT_CM, "{at:?} is {gap} cm off the body");
    }
}

/// The field has one item, and the line below the fields tells which object it is.
#[then("Edit Feature shows the body, not one of its surfaces, as the target")]
fn then_target_is_body(world: &mut BddWorld) {
    let projection = made(world);
    edit_panel::open(world, &projection);
    expect::field_value(world, "Surface", "1/1");
    let target = format!("Target: body {BODY}");
    scroll_to(world, &target, -2);
    expect::text_shown(world, &[&target]);
    edit_panel::close_with(world, "Cancel");
}

fn gap_to_body(world: &BddWorld, at: Point3) -> f64 {
    let body = feature_body(world, BODY);
    let faces = body.face_keys.unwrap_or_default().into_iter();
    let gaps = faces.map(|face| distance(nearest_on_face(world, &body.key, &face, at).0, at));
    gaps.fold(f64::INFINITY, f64::min)
}
