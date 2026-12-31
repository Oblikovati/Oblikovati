// SPDX-License-Identifier: GPL-2.0-only
//! The colors of the zebra and of the curvature map, read from the picture of the window (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::drawn_panels::{area_at, look_down_at, pixel_of},
            eval::{
                align::{open_align, pick_sides},
                blackbox::ensure_part_doc,
            },
            geometry_probe::{Point3, gaussian_near},
            shared::add_named_feature,
            tool_picks::accept,
        },
        drawing::frame_probe::pictures_at,
        shell::live_controls::eventually,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DiagnosticShadingArgs;
use serde_json::json;

/// Stripes from one side of a sphere to the other. P1 is almost flat, and the usual number shows
/// only one edge of a stripe on it.
const STRIPES: i64 = 40;
/// Probes along a line on a patch.
const PROBES: usize = 160;
/// The shared edge of the two patches of the fixture, in cm.
const EDGE_X: f64 = 10.0;
/// Distance in cm from the edge to the lines that show if the stripes pass it.
const NEAR_EDGE_CM: f64 = 0.1;
/// The part of a line near the edge where the two sides can have different colors: a stripe that
/// goes across at an angle has moved a little between the two lines.
const PASSING_PART: f64 = 0.1;
/// Height in cm of the bowl at 1 cm from its middle.
const BOWL: f64 = 0.1;
/// The last value of the map, in 1/cm2. The curvature in the middle of the bowl is 0.02.
const GREATEST: f64 = 0.03;
const LEGEND: &str = "Gaussian Curvature [1/cm^2]";

fn shade(world: &BddWorld, args: &DiagnosticShadingArgs) {
    let client = world.client().expect("wire client");
    let shown = client.inspect().set_diagnostic_shading(args);
    let shown = shown.unwrap_or_else(|e| panic!("inspect.setDiagnosticShading({args:?}): {e}"));
    assert!(shown.active, "{args:?}: {shown:?}");
}

/// The colors on the straight line between two places, as the camera looks now.
fn colors_between(world: &mut BddWorld, from: Point3, to: Point3) -> Vec<[u8; 3]> {
    let [start, end] = [from, to].map(|at| pixel_of(world, at).map(f64::from));
    let place = |index: usize| {
        let part = index as f64 / (PROBES - 1) as f64;
        let at = |axis: usize| (start[axis] + (end[axis] - start[axis]) * part).round() as i16;
        [at(0), at(1), 1, 1]
    };
    let places: Vec<_> = (0..PROBES).map(place).collect();
    pictures_at(world, &places, 1).concat()
}

/// Which probes are on a dark stripe.
fn stripes(colors: &[[u8; 3]]) -> Vec<bool> {
    let light = |color: &[u8; 3]| color.iter().map(|it| u32::from(*it)).sum::<u32>();
    let lights: Vec<u32> = colors.iter().map(light).collect();
    let ends = [lights.iter().min(), lights.iter().max()].map(|it| it.copied().unwrap_or_default());
    lights.iter().map(|it| 2 * it < ends[0] + ends[1]).collect()
}

/// The part of the probes that have another stripe on the other side of the edge.
fn part_that_breaks(world: &mut BddWorld) -> f64 {
    let side = |world: &mut BddWorld, x: f64| {
        stripes(&colors_between(world, [x, 1.0, 0.0], [x, 9.0, 0.0]))
    };
    let first = side(world, EDGE_X - NEAR_EDGE_CM);
    let second = side(world, EDGE_X + NEAR_EDGE_CM);
    let pairs = first.iter().zip(&second);
    pairs.filter(|(a, b)| a != b).count() as f64 / PROBES as f64
}

#[when("I enable zebra diagnostic shading on P1 and P2")]
fn when_enable_zebra_on_p1_p2(world: &mut BddWorld) {
    let args = DiagnosticShadingArgs {
        mode: "zebra".into(),
        stripe_count: STRIPES,
        ..Default::default()
    };
    shade(world, &args);
    look_down_at(world, [EDGE_X, 5.0, 0.0]);
}

/// A patch without stripes has one color, thus no step between dark and bright.
#[then("stripes are displayed on both patches in the viewport")]
fn then_stripes_displayed_on_both_patches(world: &mut BddWorld) {
    for start in [1.0, 11.0] {
        eventually("the stripes of a patch", || {
            let line = colors_between(world, [start, 1.0, 0.0], [start + 8.0, 9.0, 0.0]);
            let steps = stripes(&line)
                .windows(2)
                .filter(|it| it[0] != it[1])
                .count();
            let message = || format!("patch at x = {start} cm: {steps} edges of stripes, {line:?}");
            (steps >= 4).then_some(()).ok_or_else(message)
        });
    }
}

#[then("the stripes break across the shared edge, indicating a tangent discontinuity")]
fn then_stripes_break_across_shared_edge(world: &mut BddWorld) {
    let part = part_that_breaks(world);
    assert!(part > PASSING_PART, "only {part} of the edge has a break");
}

#[then("after aligning P2 to P1 at G2 the stripes pass the edge without a break or kink")]
fn then_after_align_g2_stripes_pass_without_break_or_kink(world: &mut BddWorld) {
    open_align(world, "G2");
    pick_sides(world);
    accept(world);
    look_down_at(world, [EDGE_X, 5.0, 0.0]);
    then_stripes_displayed_on_both_patches(world);
    let part = part_that_breaks(world);
    assert!(part <= PASSING_PART, "{part} of the edge has a break");
}

fn bowl_point(x: f64, y: f64) -> Point3 {
    let from_middle = (x - 5.0).powi(2) + (y - 5.0).powi(2);
    [x, y, BOWL * from_middle]
}

#[given("diagnostic shading is set to a Gaussian curvature map with a chosen range")]
fn given_gaussian_curvature_map_with_range(world: &mut BddWorld) {
    ensure_part_doc(world);
    let steps = [0.0, 5.0, 10.0];
    let rows = steps.map(|y| steps.map(|x| bowl_point(x, y)));
    add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), "Bowl1");
    let args = DiagnosticShadingArgs {
        mode: "gaussianCurvature".into(),
        min_value: Some(Box::new(0.0)),
        max_value: Some(Box::new(GREATEST)),
        ..Default::default()
    };
    shade(world, &args);
    look_down_at(world, [5.0, 5.0, 0.0]);
}

/// The light of a channel from 0 to 1. The colors of the map are in sequence with the light, not with
/// the bytes of the picture.
fn light_of(byte: u8) -> f64 {
    let value = f64::from(byte) / 255.0;
    if value <= 0.04045 {
        return value / 12.92;
    }
    ((value + 0.055) / 1.055).powf(2.4)
}

/// The part of the range, from blue over cyan, green, and yellow to red, that has this color.
fn part_of_range(color: [u8; 3]) -> f64 {
    let [red, green, blue] = color.map(light_of);
    let (low, high) = (red.min(green).min(blue), red.max(green).max(blue));
    let share = |value: f64| (value - low) / (high - low).max(1e-3);
    if blue >= green && blue >= red {
        return share(green) / 4.0;
    }
    if red >= green {
        return 1.0 - share(green) / 4.0;
    }
    0.5 + (share(red) - share(blue)) / 4.0
}

#[then("each surface point is coloured by its curvature value within that range")]
fn then_each_point_coloured_by_curvature(world: &mut BddWorld) {
    let places = [[5.0, 5.0], [6.5, 5.0], [5.0, 7.5], [8.5, 5.0], [9.0, 9.0]];
    let places = places.map(|[x, y]| bowl_point(x, y));
    let (places, curvatures) = gaussian_near(world, "Bowl1", &places);
    let real: Vec<f64> = curvatures.iter().map(|it| it / GREATEST).collect();
    let areas: Vec<_> = places.iter().map(|at| area_at(world, *at)).collect();
    eventually("the colors of the curvature map", || {
        let pictures = pictures_at(world, &areas, 1);
        let shown = pictures.iter().map(|colors| part_of_range(colors[0]));
        let pairs = shown.zip(real.iter().copied());
        let pairs: Vec<(f64, f64)> = pairs.collect();
        let is_right = pairs
            .iter()
            .all(|(shown, real)| (shown - real).abs() < 0.06);
        let message = || format!("(shown, real) parts of the range: {pairs:?}, {pictures:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

/// The bar of the legend is below its title. The greatest value is at the top.
#[then("a legend maps colours to curvature values")]
fn then_legend_maps_colours_to_curvature_values(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let title = nodes.iter().find(|node| node.name == LEGEND);
    let bounds = title.and_then(|node| node.bounds);
    let [left, top, _, height] = bounds.unwrap_or_else(|| panic!("no legend {LEGEND:?}"));
    let bar = [left + 10, top + height, 1, 400];
    let colors = pictures_at(world, &[bar], bar[3] as usize).remove(0);
    let column = colors.into_iter().step_by(bar[3] as usize);
    let is_colored =
        |color: &[u8; 3]| color.iter().max() > Some(&200) && color.iter().min() < Some(&60);
    let parts: Vec<f64> = column.filter(is_colored).map(part_of_range).collect();
    let ends = [parts.first(), parts.last()].map(|it| it.copied().unwrap_or(0.5));
    assert!(
        ends[0] > 0.97 && ends[1] < 0.03,
        "ends of the bar: {ends:?}"
    );
    assert!(
        parts.is_sorted_by(|a, b| a >= b),
        "the bar is not in sequence: {parts:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dark_color_has_the_same_part_of_the_range() {
        for (color, part) in [
            ([0, 0, 200], 0.0),
            ([0, 100, 100], 0.25),
            ([0, 90, 0], 0.5),
            ([120, 120, 0], 0.75),
            ([80, 0, 0], 1.0),
            ([0, 255, 188], 0.375),
        ] {
            assert!((part_of_range(color) - part).abs() < 2e-3, "{color:?}");
        }
    }

    #[test]
    fn a_dark_stripe_is_nearer_to_the_darkest_color() {
        let colors = [[10; 3], [240; 3], [60; 3], [200; 3]];
        assert_eq!(stripes(&colors), [true, false, true, false]);
    }
}
