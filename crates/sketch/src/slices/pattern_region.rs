// SPDX-License-Identifier: GPL-2.0-only
//! The closed region at a click, as a boundary for a pattern (#4430), and the lines that fill it in
//! the window. Construction geometry bounds no region.

use crate::{
    kernel::planar_curve::sketch::{
        SketchDisplayPrimitive, SketchSamplingOptionsV1, sample_sketch_display,
    },
    sketch::{Sketch2D, SketchPatternBoundaryRegion as Region},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};

/// tol:approximation — the chord distance of a curved side of the region, in centimeters.
const CHORD: f64 = 1.0e-3;
/// The fill has this number of lines from the bottom to the top of the region.
const FILL_LINES: u32 = 160;

type Path = Vec<[f64; 2]>;
type Segment = [[f64; 2]; 2];

/// The region with its outline at `point`, or the smallest closed region around it. A circle with
/// the same center inside it is a hole.
pub(super) fn region_at(sketch: &Sketch2D, (point, reach): ([f64; 2], f64)) -> Option<Region> {
    let regions = closed_regions(sketch);
    let outlines = regions.iter().map(|it| (outline_distance(it, point), it));
    let near = outlines.filter(|(distance, _)| *distance <= reach);
    let nearest = near.min_by(|(a, _), (b, _)| a.total_cmp(b));
    let around = regions.iter().filter(|region| region.contains_point(point));
    let smallest = || around.min_by(|a, b| area(a).total_cmp(&area(b)));
    let found = nearest.map(|(_, region)| region).or_else(smallest)?;
    Some(with_hole(found, &regions))
}

fn outline_distance(region: &Region, point: [f64; 2]) -> f64 {
    let from = |center: [f64; 2]| (point[0] - center[0]).hypot(point[1] - center[1]);
    match region {
        Region::Circle { center, radius } => (from(*center) - radius).abs(),
        Region::Annulus {
            center,
            outer_radius,
            inner_radius,
        } => {
            let distance = from(*center);
            let edges = [outer_radius, inner_radius].map(|radius| (distance - radius).abs());
            edges[0].min(edges[1])
        }
        Region::Polygon(corners) => {
            let distances = sides(corners).map(|side| side_distance(side, point));
            distances.fold(f64::INFINITY, f64::min)
        }
    }
}

fn side_distance([a, b]: Segment, point: [f64; 2]) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let from = [point[0] - a[0], point[1] - a[1]];
    let square = along[0] * along[0] + along[1] * along[1];
    let share = (from[0] * along[0] + from[1] * along[1]) / square;
    // Two corners at one place have no direction, and the share is then not a number.
    let share = if square > 0.0 {
        share.clamp(0.0, 1.0)
    } else {
        0.0
    };
    (from[0] - along[0] * share).hypot(from[1] - along[1] * share)
}

fn closed_regions(sketch: &Sketch2D) -> Vec<Region> {
    let bounds = |id| sketch.is_construction(id) == Ok(false);
    let circles = sketch.circles().iter().filter(|circle| bounds(circle.id));
    let circles = circles.filter_map(|circle| {
        let center = sketch.point(circle.center).ok()?.position;
        let radius = circle.radius;
        Some(Region::Circle { center, radius })
    });
    let loops = closed_loops(open_paths(sketch)).into_iter();
    circles.chain(loops.map(Region::Polygon)).collect()
}

/// The sampled curves that bound something, without the circles.
fn open_paths(sketch: &Sketch2D) -> Vec<Path> {
    let options = SketchSamplingOptionsV1 {
        working_scale: 1.0,
        deflection: CHORD,
        maximum_curve_points: 4096,
    };
    let Ok(report) = sample_sketch_display(sketch, options) else {
        return Vec::new();
    };
    let curves = report.entities.into_iter();
    let curves = curves.filter(|it| !it.construction && sketch.circle(it.entity).is_err());
    let paths = curves.filter_map(|it| match it.primitive {
        SketchDisplayPrimitive::Curve(path) if path.len() > 1 => Some(path),
        _ => None,
    });
    paths.collect()
}

/// Join the paths from end to end. A chain that does not come back to its start bounds nothing.
pub(super) fn closed_loops(mut paths: Vec<Path>) -> Vec<Path> {
    let mut loops = Vec::new();
    while let Some(mut chain) = paths.pop() {
        while !is_closed(&chain) {
            let Some(next) = take_next(&mut paths, chain[chain.len() - 1]) else {
                break;
            };
            chain.extend(next.into_iter().skip(1));
        }
        if is_closed(&chain) {
            chain.pop();
            loops.push(chain);
        }
    }
    loops
}

fn is_closed(path: &Path) -> bool {
    path.len() > 2 && is_same(path[0], path[path.len() - 1])
}

fn is_same(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) <= GEOMETRIC_COINCIDENCE_TOL
}

/// The path that starts at `end`, turned around when only its last point is there.
fn take_next(paths: &mut Vec<Path>, end: [f64; 2]) -> Option<Path> {
    let touches = |path: &Path| is_same(path[0], end) || is_same(path[path.len() - 1], end);
    let mut next = paths.swap_remove(paths.iter().position(touches)?);
    if !is_same(next[0], end) {
        next.reverse();
    }
    Some(next)
}

pub(super) fn area(region: &Region) -> f64 {
    let disk = |radius: f64| std::f64::consts::PI * radius * radius;
    match region {
        Region::Circle { radius, .. } => disk(*radius),
        Region::Annulus {
            outer_radius,
            inner_radius,
            ..
        } => disk(*outer_radius) - disk(*inner_radius),
        Region::Polygon(corners) => turned_area(corners).abs(),
    }
}

/// The area, more than zero when the corners go counterclockwise.
pub(super) fn turned_area(corners: &[[f64; 2]]) -> f64 {
    let double: f64 = sides(corners).map(|[a, b]| a[0] * b[1] - a[1] * b[0]).sum();
    double / 2.0
}

fn sides(corners: &[[f64; 2]]) -> impl Iterator<Item = Segment> + '_ {
    let next = corners.iter().cycle().skip(1);
    corners.iter().zip(next).map(|(a, b)| [*a, *b])
}

fn with_hole(outer: &Region, regions: &[Region]) -> Region {
    let Region::Circle { center, radius } = *outer else {
        return outer.clone();
    };
    let holes = regions.iter().filter_map(|region| match region {
        Region::Circle {
            center: inner,
            radius: small,
        } if is_same(center, *inner) && *small < radius => Some(*small),
        _ => None,
    });
    match holes.max_by(f64::total_cmp) {
        Some(hole) => ring(center, [radius, hole]),
        None => outer.clone(),
    }
}

pub(super) fn ring(center: [f64; 2], [outer_radius, inner_radius]: [f64; 2]) -> Region {
    Region::Annulus {
        center,
        outer_radius,
        inner_radius,
    }
}

/// Parallel lines that cover the region; the renderer of the sketches draws only lines.
pub(super) fn fill_lines(region: &Region) -> Vec<Segment> {
    let [bottom, top] = height_range(region);
    let step = (top - bottom) / f64::from(FILL_LINES);
    let heights = (0..FILL_LINES).map(|line| bottom + (f64::from(line) + 0.5) * step);
    heights.flat_map(|y| lines_at(region, y)).collect()
}

fn height_range(region: &Region) -> [f64; 2] {
    match region {
        Region::Circle { center, radius } => [center[1] - radius, center[1] + radius],
        Region::Annulus {
            center,
            outer_radius,
            ..
        } => [center[1] - outer_radius, center[1] + outer_radius],
        Region::Polygon(corners) => {
            let start = [f64::INFINITY, f64::NEG_INFINITY];
            let widen = |[low, high]: [f64; 2], at: &[f64; 2]| [low.min(at[1]), high.max(at[1])];
            corners.iter().fold(start, widen)
        }
    }
}

/// The parts of the horizontal line at `y` that are in the region.
fn lines_at(region: &Region, y: f64) -> Vec<Segment> {
    let mut crossings = crossings(region, y);
    crossings.sort_by(f64::total_cmp);
    let (pairs, _) = crossings.as_chunks::<2>();
    pairs.iter().map(|[a, b]| [[*a, y], [*b, y]]).collect()
}

/// Where the horizontal line at `y` crosses the edge of the region.
fn crossings(region: &Region, y: f64) -> Vec<f64> {
    match region {
        Region::Circle { center, radius } => disk_crossings(*center, *radius, y),
        Region::Annulus {
            center,
            outer_radius,
            inner_radius,
        } => {
            let outer = disk_crossings(*center, *outer_radius, y);
            [outer, disk_crossings(*center, *inner_radius, y)].concat()
        }
        Region::Polygon(corners) => {
            let crossed = sides(corners).filter(|[a, b]| (a[1] > y) != (b[1] > y));
            let at = |[a, b]: Segment| a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            crossed.map(at).collect()
        }
    }
}

fn disk_crossings(center: [f64; 2], radius: f64, y: f64) -> Vec<f64> {
    let height = y - center[1];
    let square = radius * radius - height * height;
    if square <= 0.0 {
        return Vec::new();
    }
    let half = square.sqrt();
    vec![center[0] - half, center[0] + half]
}

#[cfg(test)]
#[path = "pattern_region_tests.rs"]
mod tests;
