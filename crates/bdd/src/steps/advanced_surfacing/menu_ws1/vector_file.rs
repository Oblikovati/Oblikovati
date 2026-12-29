// SPDX-License-Identifier: GPL-2.0-only
//! Reads the curves of an SVG file, one unit for each millimetre, that the application wrote.

use std::path::Path;

const SAMPLES: usize = 200;

/// The points, in mm, on the cubic Bézier segments of each path in the file at `path`.
///
/// # Example
/// `let paths = paths_in_file(Path::new("curves.svg"));`
pub(super) fn paths_in_file(path: &Path) -> Vec<Vec<[f64; 2]>> {
    let text = std::fs::read_to_string(path);
    let text = text.unwrap_or_else(|e| panic!("vector file {}: {e}", path.display()));
    paths_in(&text)
}

fn paths_in(svg: &str) -> Vec<Vec<[f64; 2]>> {
    let parts = svg.split(" d=\"").skip(1);
    let data = parts.map(|part| part.split('"').next().unwrap_or_default());
    data.map(points_of_path).collect()
}

/// The path has absolute M and C commands only; the y axis of SVG points down.
fn points_of_path(data: &str) -> Vec<[f64; 2]> {
    let is_mark = |c: char| c.is_whitespace() || matches!(c, ',' | 'M' | 'C');
    let words = data.split(is_mark).filter(|word| !word.is_empty());
    let number = |word: &str| -> f64 {
        let parsed = word.parse();
        parsed.unwrap_or_else(|e| panic!("path {data:?}: number {word:?}: {e}"))
    };
    let numbers: Vec<f64> = words.map(number).collect();
    let poles: Vec<[f64; 2]> = numbers
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[x, y]| [*x, y.abs()])
        .collect();
    let starts = (0..poles.len().saturating_sub(3)).step_by(3);
    let segments = starts.map(|start| &poles[start..start + 4]);
    segments.flat_map(samples).collect()
}

/// Points at equal parameters on the Bézier curve of `poles`, of any degree.
///
/// # Example
/// `let points = samples(&[[0.0, 0.0], [10.0, 0.0]]);`
pub(super) fn samples(poles: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let at = |index: usize| bezier_point(poles, index as f64 / SAMPLES as f64);
    (0..=SAMPLES).map(at).collect()
}

fn bezier_point(poles: &[[f64; 2]], t: f64) -> [f64; 2] {
    let mut row = poles.to_vec();
    while row.len() > 1 {
        let mix = |pair: &[[f64; 2]]| [0, 1].map(|i| pair[0][i] * (1.0 - t) + pair[1][i] * t);
        row = row.windows(2).map(mix).collect();
    }
    row[0]
}

/// The largest distance from a point of `curve` to the line through the points of `other`.
///
/// # Example
/// `assert!(deviation(&written, &source) < 0.01);`
pub(super) fn deviation(curve: &[[f64; 2]], other: &[[f64; 2]]) -> f64 {
    let nearest = |point: &[f64; 2]| {
        let gaps = other
            .windows(2)
            .map(|part| segment_gap(*point, part[0], part[1]));
        gaps.fold(f64::INFINITY, f64::min)
    };
    curve.iter().map(nearest).fold(0.0, f64::max)
}

fn segment_gap(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let [dx, dy] = [end[0] - start[0], end[1] - start[1]];
    let [px, py] = [point[0] - start[0], point[1] - start[1]];
    let length = dx * dx + dy * dy;
    let along = if length > 0.0 {
        (px * dx + py * dy) / length
    } else {
        0.0
    };
    let along = along.clamp(0.0, 1.0);
    (px - along * dx).hypot(py - along * dy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_path_of_the_file_gives_the_points_of_its_segments() {
        let svg = r#"<svg><path d="M 0 0 C 3 -2, 7 -2, 10 0"/><path d="M0,0 C1,0 2,0 3,0"/></svg>"#;
        let paths = paths_in(svg);
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0][SAMPLES / 2], [5.0, 1.5]);
        assert_eq!(paths[1].last(), Some(&[3.0, 0.0]));
    }

    #[test]
    fn the_deviation_is_the_distance_to_the_other_curve() {
        let line = samples(&[[0.0, 0.0], [10.0, 0.0]]);
        let raised = samples(&[[2.0, 0.5], [8.0, 0.5]]);
        assert!((deviation(&raised, &line) - 0.5).abs() < 1e-12);
        assert!(deviation(&line, &line) < 1e-12);
    }
}
