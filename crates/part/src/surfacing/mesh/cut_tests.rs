// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::mesh::border_loops;

/// A square of `cells` x `cells` cells with a side of 10 cm. `height` gives Z.
fn sheet(cells: usize, height: impl Fn(f64, f64) -> f64) -> TriangleMesh {
    let count = cells + 1;
    let step = 10.0 / cells as f64;
    let vertices = (0..count * count).map(|index| {
        let [x, y] = [index / count, index % count].map(|at| at as f64 * step);
        [x, y, height(x, y)]
    });
    let corners = (0..cells * cells).map(|cell| (cell / cells) * count + cell % cells);
    let triangles =
        corners.flat_map(|a| [[a, a + count, a + count + 1], [a, a + count + 1, a + 1]]);
    TriangleMesh::new(vertices.collect(), triangles.collect()).unwrap()
}

fn square(low: f64, high: f64) -> Vec<Vec3> {
    let corners = [
        [low, low],
        [high, low],
        [high, high],
        [low, high],
        [low, low],
    ];
    corners.map(|[x, y]| [x, y, 0.0]).to_vec()
}

fn areas(pieces: &[TriangleMesh; 2]) -> [f64; 2] {
    [pieces[0].surface_area(), pieces[1].surface_area()]
}

/// The square goes through cells, and then along the sides of cells.
#[test]
fn a_closed_curve_gives_the_region_inside_and_the_rest() {
    for (low, high) in [(3.0, 7.0), (2.5, 7.5), (3.1, 6.3)] {
        let pieces = cut_mesh(&sheet(4, |_, _| 0.0), &square(low, high)).unwrap();
        let inside = (high - low) * (high - low);
        let [first, second] = areas(&pieces);
        assert!((first - inside).abs() < 1e-9, "{low} to {high}: {first}");
        assert!((second - (100.0 - inside)).abs() < 1e-9, "{second}");
        let borders = pieces.map(|piece| border_loops(&piece).unwrap().len());
        assert_eq!(borders, [1, 2]);
    }
}

#[test]
fn the_direction_of_the_curve_tells_which_region_is_first() {
    let mut curve = square(3.0, 7.0);
    curve.reverse();
    let [first, second] = areas(&cut_mesh(&sheet(4, |_, _| 0.0), &curve).unwrap());
    assert!((first - 84.0).abs() < 1e-9 && (second - 16.0).abs() < 1e-9);
}

#[test]
fn a_curve_from_border_to_border_divides_a_mesh_that_is_not_flat() {
    let roof = |x: f64, _: f64| -(x - 5.0).abs();
    let mesh = sheet(8, roof);
    let line = [[0.0, 4.2, -5.0], [5.0, 4.2, 0.0], [10.0, 4.2, -5.0]];
    let [first, second] = areas(&cut_mesh(&mesh, &line).unwrap());
    let slope = std::f64::consts::SQRT_2 * 10.0;
    assert!((first - 5.8 * slope).abs() < 1e-9, "{first}");
    assert!((second - 4.2 * slope).abs() < 1e-9, "{second}");
}

#[test]
fn a_curve_that_does_not_divide_the_mesh_is_refused() {
    let mesh = sheet(4, |_, _| 0.0);
    let cases: [(Vec<Vec3>, &str); 3] = [
        (vec![[1.0, 1.0, 0.0], [6.0, 4.0, 0.0]], "divides the mesh"),
        (
            square(3.0, 7.0)
                .iter()
                .map(|[x, y, _]| [*x, *y, 1.0])
                .collect(),
            "on the mesh",
        ),
        (vec![[2.0, 2.0, 0.0]], "divides the mesh"),
    ];
    for (curve, expected) in cases {
        let refusal = cut_mesh(&mesh, &curve).unwrap_err().to_string();
        assert!(refusal.contains(expected), "{refusal}");
    }
}
