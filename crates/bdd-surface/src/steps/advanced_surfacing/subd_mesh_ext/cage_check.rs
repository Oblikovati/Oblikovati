// SPDX-License-Identifier: GPL-2.0-only
//! Subdiv Check Model: its counts, its list, and its marks in the view (#4405).

use super::cages::{BODY, Cage, add_sheet, cage_of, made_cage};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::{look_down_at, pixel_of},
                notes::{recall, remember},
            },
            geometry_probe::{Point3, feature_id},
            locator_text::assert_label_at,
            shared::{add_named_feature, click_ui_widget},
            tool_picks::{begin, keep_features, new_features, pick_at},
        },
        drawing::frame_probe::pictures_at,
        expect,
        part::panel_scroll::reveal,
        shell::live_controls::eventually,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::collections::BTreeMap;

const CHECK: &str = "Subdiv Check Model";
const TRIANGLE: &str = "triangle-corners";
const TRIANGLES: &str = "triangle-count";
const STARS: &str = "star-points";
const FIVE: &str = "five-valent-vertex";
/// Half of the side in pixels of the area with the mark of a vertex or of a part of an edge.
const REACH: i16 = 11;

/// A colour that a mark has, as a test of its three channels.
type Ink = fn([u8; 3]) -> bool;

fn is_magenta([red, green, blue]: [u8; 3]) -> bool {
    red > 190 && blue > 180 && green < 110
}

fn is_yellow([red, green, blue]: [u8; 3]) -> bool {
    red > 200 && green > 170 && blue < 110
}

/// Each vertex that is not regular, with the number of its edges. A regular vertex has four edges, or
/// three at the border (FUNCTIONAL.md, "Checks": Star Points).
fn irregular_vertices(cage: &Cage) -> Vec<(usize, usize)> {
    let mut valences = BTreeMap::new();
    for end in cage.edges().into_keys().flatten() {
        *valences.entry(end).or_insert(0) += 1;
    }
    let border = cage.borders().concat();
    let regular = |vertex: &usize| if border.contains(vertex) { 3 } else { 4 };
    let valences = valences.into_iter();
    valences
        .filter(|(vertex, edges)| *edges != regular(vertex))
        .collect()
}

fn triangles(cage: &Cage) -> Vec<Vec<Point3>> {
    let three = cage.faces.iter().filter(|face| face.len() == 3);
    let corners = |face: &Vec<usize>| face.iter().map(|vertex| cage.vertices[*vertex]).collect();
    three.map(corners).collect()
}

/// Weld a border vertex of a sheet, which has three edges, to the inner one beside it, which has four.
/// The common edge goes away, thus five edges stay, and the two faces beside it get three corners.
#[given("a subdivision body containing a five-valent vertex and a triangle")]
fn given_subd_with_star_and_triangle(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
    let cage = cage_of(world, BODY);
    let welded = [[0.0, -5.0, 0.0], [0.0, -2.5, 0.0]].map(|at| cage.vertex_at(at));
    let body = format!("#{}", feature_id(world, BODY));
    keep_features(world);
    add_named_feature(
        world,
        "freeformWeldVertices",
        json!({ "body": body, "vertices": welded }),
        "WeldedSubD",
    );
    keep_cage_faults(world);
}

fn keep_cage_faults(world: &mut BddWorld) {
    let cage = made_cage(world);
    let (stars, triangles) = (irregular_vertices(&cage), triangles(&cage));
    let five = stars.iter().find(|(_, edges)| *edges == 5);
    let (five, _) = five.unwrap_or_else(|| panic!("expected a vertex with 5 edges: {cage:?}"));
    let first = triangles.first();
    let first = first.unwrap_or_else(|| panic!("expected a triangle: {cage:?}"));
    remember(world, FIVE, &cage.vertices[*five]);
    remember(world, STARS, &[stars.len() as f64]);
    remember(world, TRIANGLE, &first.concat());
    remember(world, TRIANGLES, &[triangles.len() as f64]);
}

#[given("Star Points is ticked")]
fn given_star_points_ticked(world: &mut BddWorld) {
    begin(world, CHECK);
    click_ui_widget(world, "Star Points");
    expect::widget_checked(world, &["Star Points"], true);
}

/// The window is open already, and a second start keeps its options.
#[when("I run Subdiv Check Model")]
fn when_run_subdiv_check_model(world: &mut BddWorld) {
    begin(world, CHECK);
}

#[then("the five-valent vertex and the triangle are highlighted")]
fn then_star_and_triangle_highlighted(world: &mut BddWorld) {
    let [stars, triangles] = [STARS, TRIANGLES].map(|note| recall(world, note)[0]);
    let counts = [
        format!("Star Points: {stars}"),
        format!("Triangles: {triangles}"),
    ];
    expect::text_shown(world, &counts.each_ref().map(String::as_str));
    let five = place_of(&recall(world, FIVE));
    look_down_at(world, five);
    assert_mark(world, five, is_magenta);
    let problem = "Star Point with 5 edges";
    // The list is below the options of the window.
    reveal(world, problem);
    click_ui_widget(world, problem);
    assert_label_at(world, problem, five);
    let corners = recall(world, TRIANGLE);
    let side: Point3 = std::array::from_fn(|axis| (corners[axis] + corners[axis + 3]) / 2.0);
    assert_mark(world, side, is_yellow);
}

fn place_of(values: &[f64]) -> Point3 {
    values.try_into().expect("three coordinates")
}

/// The view has a mark of this colour at the place.
fn assert_mark(world: &mut BddWorld, at: Point3, is_ink: Ink) {
    let [x, y] = pixel_of(world, at);
    let side = 2 * REACH;
    let area = [x - REACH, y - REACH, side, side];
    let colours = pictures_at(world, &[area], side as usize).swap_remove(0);
    let count = colours.iter().filter(|colour| is_ink(**colour)).count();
    assert!(count >= 4, "expected a mark at {at:?} cm, got {colours:?}");
}

/// A cube has no triangle, thus the body has a weld (FUNCTIONAL.md, "Checks": Triangles is on at the
/// start, and a click on it would switch it off).
#[given("the check window is open with triangles flagged")]
fn given_check_window_triangles_flagged(world: &mut BddWorld) {
    given_subd_with_star_and_triangle(world);
    begin(world, CHECK);
    expect::widget_checked(world, &["Triangles"], true);
    let count = recall(world, TRIANGLES)[0];
    expect::text_shown(world, &[&format!("Triangles: {count}")]);
}

/// The window of the check stays open, thus the end of the tool is its new feature.
#[when("I delete a flagged triangle")]
fn when_delete_flagged_triangle(world: &mut BddWorld) {
    let corners = recall(world, TRIANGLE);
    let middle =
        std::array::from_fn(|axis| (0..3).map(|it| corners[3 * it + axis]).sum::<f64>() / 3.0);
    begin(world, "Subdiv Delete");
    pick_at(world, "Faces", middle);
    click_ui_widget(world, "OK");
    eventually("the body without the triangle", || {
        let made = new_features(world);
        (made.len() == 1)
            .then_some(())
            .ok_or_else(|| format!("new features: {made:?}"))
    });
}

#[then("the triangle count decreases")]
fn then_triangle_count_decreases(world: &mut BddWorld) {
    let count = recall(world, TRIANGLES)[0] - 1.0;
    expect::text_shown(world, &[&format!("Triangles: {count}")]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pyramid: four triangles on a square. Its top has four edges, and each other vertex three.
    #[test]
    fn a_pyramid_has_four_triangles_and_four_star_points() {
        let cage = Cage {
            vertices: vec![[0.0; 3]; 5],
            faces: vec![
                vec![0, 3, 2, 1],
                vec![0, 1, 4],
                vec![1, 2, 4],
                vec![2, 3, 4],
                vec![3, 0, 4],
            ],
            creases: Vec::new(),
        };
        assert_eq!(irregular_vertices(&cage), [(0, 3), (1, 3), (2, 3), (3, 3)]);
        assert_eq!(triangles(&cage).len(), 4);
    }

    #[test]
    fn each_ink_takes_only_its_own_mark() {
        assert!(is_magenta([242, 51, 230]) && !is_magenta([250, 217, 26]));
        assert!(is_yellow([250, 217, 26]) && !is_yellow([128, 128, 128]));
    }
}
