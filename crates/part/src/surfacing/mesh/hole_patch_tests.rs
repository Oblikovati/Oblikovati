// SPDX-License-Identifier: GPL-2.0-only
//! A hole in a dome, in a sheet, and in a box, before and after the fill (#4405).

use super::super::{PatchShape, TriangleMesh, fill_boundary_holes, repair::HoleFillReport};

/// A square sheet of 20 x 20 cells of 5 mm, without the cells for which `is_hole` is true.
fn sheet(height: impl Fn(f64, f64) -> f64, is_hole: impl Fn(f64, f64) -> bool) -> TriangleMesh {
    let at = |index: usize| index as f64 * 0.5;
    let vertices = (0..441).map(|i| (at(i % 21), at(i / 21)));
    let vertices = vertices.map(|(x, y)| [x, y, height(x, y)]).collect();
    let cells = (0..400).map(|i| (i % 20, i / 20));
    let kept = cells.filter(|&(x, y)| !is_hole(at(x) + 0.25, at(y) + 0.25));
    let triangles = kept.flat_map(|(x, y)| {
        let low = y * 21 + x;
        [[low, low + 1, low + 22], [low, low + 22, low + 21]]
    });
    let mesh = TriangleMesh::new(vertices, triangles.collect()).expect("a sheet");
    super::super::weld_duplicate_vertices(&mesh, 1e-6).expect("a sheet without doubles")
}

fn in_middle(x: f64, y: f64) -> bool {
    (x - 5.0).abs() < 1.5 && (y - 5.0).abs() < 1.5
}

/// A dome with a radius of 20 cm.
fn dome(x: f64, y: f64) -> f64 {
    (400.0 - (x - 5.0).powi(2) - (y - 5.0).powi(2)).sqrt() - 20.0
}

fn filled(mesh: &TriangleMesh) -> HoleFillReport {
    fill_boundary_holes(mesh, usize::MAX, PatchShape::Faired).expect("a report")
}

/// The flat patch from before #4405 was 1.1 mm below the dome.
#[test]
fn the_patch_of_a_dome_continues_the_dome() {
    let mesh = sheet(dome, in_middle);
    let report = filled(&mesh);
    assert_eq!(report.holes_filled, 1, "{:?}", report.holes_refused);
    let added = &report.mesh.vertices[mesh.vertices.len()..];
    assert!(added.len() > 10, "{} points in the patch", added.len());
    let gaps = added.iter().map(|&[x, y, z]| (z - dome(x, y)).abs());
    let worst = gaps.fold(0.0, f64::max);
    assert!(worst < 1e-3, "{worst} cm from the dome");
}

/// A patch on the outer border makes a second, flat side behind the sheet.
#[test]
fn the_outer_border_of_a_sheet_stays_open() {
    let report = filled(&sheet(|_, _| 0.0, in_middle));
    assert_eq!((report.holes_filled, report.holes_refused.len()), (1, 1));
    assert!(report.holes_refused[0].contains("outer border"));
    assert!((report.mesh.surface_area() - 100.0).abs() < 1e-9);
}

/// The sides of the box are at a right angle to the patch, thus they give it no curve.
#[test]
fn the_open_side_of_a_box_gets_a_flat_patch() {
    let mut mesh = sheet(|_, _| 0.0, |_, _| false);
    let low = mesh.vertices.len();
    let border: Vec<usize> = (0..low)
        .filter(|&at| {
            mesh.vertices[at][..2]
                .iter()
                .any(|v| *v == 0.0 || *v == 10.0)
        })
        .collect();
    let below = |at: usize| low + border.iter().position(|b| *b == at).expect("on the border");
    let sides: Vec<[usize; 3]> = border_edges(&mesh)
        .into_iter()
        .flat_map(|(a, b)| [[b, a, below(a)], [b, below(a), below(b)]])
        .collect();
    let down = border.iter().map(|&at| mesh.vertices[at]);
    let down: Vec<_> = down.map(|[x, y, _]| [x, y, -3.0]).collect();
    mesh.vertices.extend(down);
    mesh.triangles.extend(sides);
    let report = filled(&mesh);
    assert_eq!(report.holes_filled, 1, "{:?}", report.holes_refused);
    assert_eq!(report.mesh.vertices.len(), mesh.vertices.len());
    assert!((report.mesh.surface_area() - 320.0).abs() < 1e-9);
}

/// The edges with one triangle, in the direction of that triangle.
fn border_edges(mesh: &TriangleMesh) -> Vec<(usize, usize)> {
    let sides = |[a, b, c]: &[usize; 3]| [(*a, *b), (*b, *c), (*c, *a)];
    let all: std::collections::BTreeSet<_> = mesh.triangles.iter().flat_map(sides).collect();
    let is_open = |edge: &&(usize, usize)| !all.contains(&(edge.1, edge.0));
    all.iter().filter(is_open).copied().collect()
}
