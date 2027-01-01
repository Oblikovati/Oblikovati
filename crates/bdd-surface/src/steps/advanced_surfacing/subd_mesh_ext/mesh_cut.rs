// SPDX-License-Identifier: GPL-2.0-only
//! A mesh cut that follows its curve after the document is open again (#4405).

use super::{
    mesh_ops_a::{cut_mesh_along_curve, given_mesh_with_closed_curve},
    meshes::{Triangle, triangles_of},
};
use crate::{
    steps::advanced_surfacing::{
        audit::notes::{recall, remember},
        domain_checks::save_close_and_reopen_active_part,
        geometry_probe::edit_arguments,
        shared::list_model_features,
        tool_picks::new_features,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

/// Distance in cm that the curve moves along X. The curve is a square with a side of 4 cm.
const ALONG_CM: f64 = 2.0;
const PIECES: &str = "pieces-of-the-cut";
/// Largest error in cm2 of the area of a region.
const AREA_CM2: f64 = 1e-3;

#[given("a mesh cut along a closed curve with Keep intersection history on")]
fn given_cut_mesh_with_history(world: &mut BddWorld) {
    given_mesh_with_closed_curve(world);
    cut_mesh_along_curve(world);
    assert_regions(world, &new_features(world), 3.0);
    // The names stay in the file, but the list of the features before the tool is for one document.
    let features = list_model_features(world);
    let names = new_features(world);
    let places = features.iter().enumerate();
    let places = places.filter(|(_, feature)| names.contains(&feature.name));
    let places: Vec<f64> = places.map(|(index, _)| index as f64).collect();
    remember(world, PIECES, &places);
}

#[when("I save the document, reopen it and move the curve")]
fn when_reopen_and_move_curve(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    let [low, high] = [3.0 + ALONG_CM, 7.0 + ALONG_CM];
    let corners = [[low, 3.0], [high, 3.0], [high, 7.0], [low, 7.0], [low, 3.0]];
    let points = corners.map(|[x, y]| [x, y, 0.0]);
    edit_arguments(world, "CutCurve", &json!({ "points": points, "degree": 1 }));
}

/// The two regions fill the original mesh again, and the inner one is at the new place.
#[then("the cut is redone on the original mesh along the new position of the curve")]
fn then_cut_follows_curve(world: &mut BddWorld) {
    let features = list_model_features(world);
    let places = recall(world, PIECES);
    let names = places
        .iter()
        .map(|index| features[*index as usize].name.clone());
    assert_regions(world, &names.collect::<Vec<_>>(), 3.0 + ALONG_CM);
}

/// One region is the square with its low side at `x` cm, and the other one is the rest of the mesh.
fn assert_regions(world: &BddWorld, names: &[String], x: f64) {
    let regions = names.iter().map(|name| triangles_of(world, name));
    let mut regions: Vec<[f64; 3]> = regions.map(|region| area_and_span(&region)).collect();
    regions.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let expected = [[16.0, x, x + 4.0], [84.0, 0.0, 10.0]];
    let is_same = |(found, wanted): (&[f64; 3], &[f64; 3])| {
        found
            .iter()
            .zip(wanted)
            .all(|(a, b)| (a - b).abs() < AREA_CM2)
    };
    assert!(
        regions.len() == 2 && regions.iter().zip(&expected).all(is_same),
        "expected area, low X and high X {expected:?}, got {regions:?}"
    );
}

/// The area of flat triangles in cm2, and their lowest and highest X in cm.
fn area_and_span(triangles: &[Triangle]) -> [f64; 3] {
    let twice = |[a, b, c]: &Triangle| {
        ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()
    };
    let area = triangles.iter().map(twice).sum::<f64>() / 2.0;
    let places = triangles.iter().flatten().map(|at| at[0]);
    let low = places.clone().fold(f64::MAX, f64::min);
    [area, low, places.fold(f64::MIN, f64::max)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_area_and_the_span_are_of_all_triangles() {
        let corners = [
            [1.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [1.0, 2.0, 0.0],
        ];
        let [a, b, c, d] = corners;
        assert_eq!(area_and_span(&[[a, b, c], [a, d, c]]), [4.0, 1.0, 3.0]);
    }
}
