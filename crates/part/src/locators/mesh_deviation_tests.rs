// SPDX-License-Identifier: GPL-2.0-only
use super::{
    pick::ShownLocator,
    tests::{DOWN, Model},
};
use crate::kernel::body_queries::hex_key;
use serde_json::{Value, json};
use std::{fmt::Write, time::Instant};

/// A mesh of a grid with `cells` cells along each side of 10 cm.
fn mesh(cells: usize, height: impl Fn(f64, f64) -> f64) -> Value {
    let corner = |i: usize, j: usize| {
        let [x, y] = [i, j].map(|step| 10.0 * step as f64 / cells as f64);
        [x, y, height(x, y)]
    };
    let mut text = String::from("solid mesh\n");
    for (i, j) in (0..cells).flat_map(|i| (0..cells).map(move |j| (i, j))) {
        let [a, b, c, d] = [
            corner(i, j),
            corner(i + 1, j),
            corner(i + 1, j + 1),
            corner(i, j + 1),
        ];
        for facet in [[a, b, c], [a, c, d]] {
            text.push_str("facet normal 0 0 0\nouter loop\n");
            for [x, y, z] in facet {
                writeln!(text, "vertex {x:.9} {y:.9} {z:.9}").unwrap();
            }
            text.push_str("endloop\nendfacet\n");
        }
    }
    json!({ "path": text + "endsolid mesh\n", "solid": false })
}

/// A surface that rises to 2 cm in its middle.
fn hill() -> Value {
    let row = |y: f64, top: f64| [[-1.0, y, 0.0], [5.0, y, top], [11.0, y, 0.0]];
    json!({ "uCurves": [row(-1.0, 0.0), row(5.0, 2.0), row(11.0, 0.0)] })
}

/// The keys of the bodies, and a locator from the mesh, which is the first body, to the surface.
fn measure(model: &mut Model) -> Result<u64, String> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let mut bodies = evaluated.evaluation().ordered_bodies();
    let mut face = || {
        let keys = bodies
            .next()?
            .face_reference_keys(evaluated.scope(), evaluated.document_guid());
        Some(hex_key(&keys.unwrap()[0]))
    };
    let [mesh, surface] = [face().unwrap(), face().unwrap()];
    let anchors = [
        evaluated.mesh_anchor(&mesh)?.to_string(),
        format!("face:{surface}"),
    ];
    let added = model
        .doc
        .add_locator("Inspect.MeshDeviation", &anchors, &[], DOWN);
    added.map_err(|cause| cause.to_string())
}

/// The surface z = 0 from `low` to `high` along both axes.
fn level(low: f64, high: f64) -> Value {
    let middle = 0.5 * (low + high);
    let row = |y: f64| [low, middle, high].map(|x| [x, y, 0.0]);
    json!({ "uCurves": [row(low), row(middle), row(high)] })
}

fn compared(mesh: &Value, surface: &Value) -> ShownLocator {
    let mut model = Model::with("mesh", mesh);
    model.add("networkSurface", surface);
    measure(&mut model).unwrap();
    model.reopen();
    model.shown()
}

#[test]
fn the_limits_are_at_corners_of_the_mesh() {
    let shown = compared(&mesh(10, |x, _| 0.1 + 0.02 * x), &level(-1.0, 11.0));
    assert_eq!(shown.problem, None);
    let texts: Vec<_> = shown.labels.iter().map(|label| label.1.as_str()).collect();
    assert_eq!(texts, ["Min: 1 mm", "Max: 3 mm"]);
    assert!(
        shown.details.contains(&"Needles: 121".to_owned()),
        "{:?}",
        shown.details
    );
}

#[test]
fn a_narrow_peak_of_the_mesh_is_found() {
    let peak = |x: f64, y: f64| if [x, y] == [3.4, 7.3] { 0.25 } else { 0.1 };
    let shown = compared(&mesh(100, peak), &level(-1.0, 11.0));
    assert_eq!(shown.labels[1].1, "Max: 2.5 mm");
}

/// The corners beyond the border have a larger distance, which is no deviation.
#[test]
fn corners_beyond_the_border_do_not_count() {
    let shown = compared(&mesh(20, |_, _| 0.1), &level(2.25, 7.25));
    let texts: Vec<_> = shown.labels.iter().map(|label| label.1.as_str()).collect();
    assert_eq!(texts, ["Min: 1 mm", "Max: 1 mm"]);
    assert!(
        shown.details.contains(&"Needles: 100".to_owned()),
        "{:?}",
        shown.details
    );
}

#[test]
fn a_mesh_far_from_the_surface_has_no_overlap() {
    let shown = compared(&mesh(4, |_, _| 3.0), &level(-1.0, 11.0));
    let problem = shown.problem.unwrap();
    assert!(problem.contains("No overlap"), "{problem}");
}

#[test]
fn a_surface_is_not_a_mesh() {
    let mut model = Model::with("networkSurface", &level(0.0, 4.0));
    model.add("networkSurface", &level(6.0, 9.0));
    let refused = measure(&mut model).unwrap_err();
    assert!(refused.contains("not a mesh"), "{refused}");
}

/// The time of the search with 200,000 triangles, for `architecture/rust-port` reports. It builds a
/// large body, thus it runs only on request.
#[test]
#[ignore = "a measurement of the time and not a check"]
fn time_with_200_000_triangles() {
    let shapes: [fn(f64, f64) -> f64; 2] = [|_, _| 0.1, |x, y| 0.1 + 0.01 * (x + y).sin()];
    for height in shapes {
        for surface in [level(-1.0, 11.0), hill()] {
            let mut model = Model::with("mesh", &mesh(316, height));
            model.add("networkSurface", &surface);
            model.eval.evaluate(&mut model.doc).unwrap();
            let start = Instant::now();
            measure(&mut model).unwrap();
            let picked = start.elapsed();
            let shown = model.shown();
            let texts: Vec<_> = shown.labels.iter().map(|label| &label.1).collect();
            eprintln!(
                "pick {picked:?}, all {:?}: {texts:?} {:?}",
                start.elapsed(),
                shown.problem
            );
        }
    }
}
