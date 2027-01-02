// SPDX-License-Identifier: GPL-2.0-only
//! Geometric Orientation on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_api::wire::METHOD_MODEL_TREE;
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const COMMAND: &str = "Surface.GeometricOrientation";

/// A flat surface of 1 x 1 cm. The order of its curves along Y gives the side of its normal.
fn runtime_with_surface(ys: [f64; 3]) -> Runtime {
    let mut rt = runtime_over_rectangle();
    let rows = ys.map(|y| [0.0, 0.5, 1.0].map(|x| [x, y, 0.0]));
    let add = json!({ "kind": "networkSurface", "args": { "uCurves": rows } });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    rt
}

fn click(rt: &mut Runtime) {
    let pixel = rt
        .badge_pixel([0.5, 0.5, 0.0])
        .expect("a place in the view");
    assert!(rt.try_route_evaluation_click(pixel, false));
    frame(rt);
}

fn normal_z(rt: &mut Runtime) -> f64 {
    let pixel = rt
        .badge_pixel([0.5, 0.5, 0.0])
        .expect("a place in the view");
    let hit = rt.pick_surface_at(pixel).unwrap().expect("a surface");
    rt.parameter_normal(&hit).unwrap()[2]
}

fn feature_count(rt: &mut Runtime) -> usize {
    let list = call_wire(rt, METHOD_MODEL_TREE, json!({}));
    list["features"].as_array().map_or(0, Vec::len)
}

#[test]
fn only_a_surface_that_faces_away_is_reversed() {
    let _lease = crate::test_context::acquire();
    for (ys, expected) in [([1.0, 0.5, 0.0], -1.0), ([0.0, 0.5, 1.0], 1.0)] {
        let mut rt = runtime_with_surface(ys);
        assert!((normal_z(&mut rt) - expected).abs() < 1e-9);
        let before = feature_count(&mut rt);
        rt.start_command(COMMAND).unwrap();
        frame(&mut rt);
        click(&mut rt);
        assert!(
            (normal_z(&mut rt) - 1.0).abs() < 1e-9,
            "{}",
            rt.status_message()
        );
        let made = usize::from(expected < 0.0);
        assert_eq!(feature_count(&mut rt), before + made);
        click(&mut rt);
        assert_eq!(feature_count(&mut rt), before + made, "a second click");
    }
}

#[test]
fn a_surface_that_is_edge_on_tells_no_side() {
    let down = [0.0, 0.0, -2.0];
    assert_eq!(points_away([0.0, 0.0, -1.0], down), Some(true));
    assert_eq!(points_away([0.0, 0.0, 1.0], down), Some(false));
    assert_eq!(points_away([1.0, 0.0, 0.009], down), None);
}
