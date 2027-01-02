// SPDX-License-Identifier: GPL-2.0-only
//! Attach through its panel: two curves, and two surfaces, that become one (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            domain_checks::create_keypoint_line,
            edit_panel::set_open_choice,
            geometry_probe::{Point3, SAME_POINT_CM, body_edges, distance, edge_samples},
            shared::{add_named_feature, click_ui_widget},
            tool_picks::{
                accept, assert_nothing_made, begin, made, pick_edge_near, pick_face_near,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const TOOL: &str = "Attach";
const LENGTH_CM: f64 = 10.0;
/// The curves are 0.05 mm apart across their direction, which is less than the limit of 0.1 mm.
const SMALL_GAP_CM: f64 = 0.005;
const LARGE_GAP_CM: f64 = 0.1;
const POINTS: usize = 9;

/// Two lines with `gap` between the end of the first and the start of the second.
fn create_lines(world: &mut BddWorld, gap: f64) {
    create_keypoint_line(world, "JoinA", [0.0; 3], [LENGTH_CM, 0.0, 0.0]);
    let start = [LENGTH_CM, gap, 0.0];
    create_keypoint_line(world, "JoinB", start, [2.0 * LENGTH_CM, gap, 0.0]);
}

#[given("two curves whose ends nearly meet")]
fn given_near_curves(world: &mut BddWorld) {
    create_lines(world, SMALL_GAP_CM);
}

#[given("two curves whose ends are 1 mm apart and Position 0.1")]
fn given_curves_with_gap(world: &mut BddWorld) {
    create_lines(world, LARGE_GAP_CM);
}

/// Straight lines have no curvature to blend, thus the type is Connect.
#[when("I attach them")]
fn when_attach_curves(world: &mut BddWorld) {
    begin(world, TOOL);
    pick_edge_near(world, "Curves", [5.0, 0.0, 0.0]);
    pick_edge_near(world, "Curves", [15.0, 0.0, 0.0]);
    set_open_choice(world, "Type", "Connect");
    expect::field_value(world, "Position", "0.1 mm");
    click_ui_widget(world, "OK");
}

#[then("one curve replaces them and passes through the joined end points")]
fn then_one_curve(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    let name = made(world);
    assert_eq!(live_bodies(world).len(), 1, "one curve and no source");
    let points = edge_samples(world, &name, 0, POINTS);
    // The lines have equal lengths, thus the joint is the middle point.
    let middle = [LENGTH_CM, 0.5 * SMALL_GAP_CM, 0.0];
    let end = [2.0 * LENGTH_CM, SMALL_GAP_CM, 0.0];
    let expected = [(0, [0.0; 3]), (POINTS / 2, middle), (POINTS - 1, end)];
    for (index, place) in expected {
        let gap = distance(points[index], place);
        assert!(
            gap <= SAME_POINT_CM,
            "{name}: {points:?}, expected {place:?}"
        );
    }
}

#[then(regex = r#"^no join is made and the prompt reads "([^"]+)"$"#)]
fn then_no_join(world: &mut BddWorld, prompt: String) {
    expect::status(world, &[&prompt]);
    expect::dialog_open(world, true);
    assert_nothing_made(world);
    assert_eq!(live_bodies(world).len(), 2, "both curves stay");
}

fn add_patch(world: &mut BddWorld, name: &str, start: f64) {
    let row = |y: f64| [0.0, 5.0, 10.0].map(|x| [start + x, y, 0.0]);
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, name);
}

#[given("two untrimmed patches sharing an edge")]
fn given_two_patches(world: &mut BddWorld) {
    add_patch(world, "AttachP1", 0.0);
    add_patch(world, "AttachP2", LENGTH_CM);
}

#[when("I attach the patches")]
fn when_attach_patches(world: &mut BddWorld) {
    begin(world, TOOL);
    pick_face_near(world, "Surfaces", [5.0, 5.0, 0.0]);
    pick_face_near(world, "Surfaces", [15.0, 5.0, 0.0]);
    accept(world);
}

#[then("a single surface replaces the two patches")]
fn then_single_surface(world: &mut BddWorld) {
    made(world);
    let [body] = <[_; 1]>::try_from(live_bodies(world)).expect("one surface and no source");
    assert_eq!((body.faces, body.edges), (1, 4), "one untrimmed surface");
    let edges = body_edges(world, body, POINTS);
    assert!(has_outline(&edges), "expected 20 x 10 cm, got {edges:?}");
}

/// The four edges are the outline of both patches together.
fn has_outline(edges: &[Vec<Point3>]) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= SAME_POINT_CM;
    let is_on = |edge: &Vec<Point3>, axis: usize, at: f64| edge.iter().all(|p| near(p[axis], at));
    let sides = [(0, 0.0), (0, 2.0 * LENGTH_CM), (1, 0.0), (1, LENGTH_CM)];
    let has = |(axis, at): (usize, f64)| edges.iter().any(|edge| is_on(edge, axis, at));
    sides.into_iter().all(has)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_patch_has_not_the_outline_of_two() {
        let outline = |right: f64| {
            let corners = [
                [0.0; 3],
                [right, 0.0, 0.0],
                [right, 10.0, 0.0],
                [0.0, 10.0, 0.0],
            ];
            [0, 1, 2, 3].map(|at| vec![corners[at], corners[(at + 1) % 4]])
        };
        assert!(has_outline(&outline(20.0)));
        assert!(!has_outline(&outline(10.0)));
    }
}
