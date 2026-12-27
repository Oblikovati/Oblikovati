// SPDX-License-Identifier: GPL-2.0-only
//! `brep.sectionWithPlane` gives one wire for each loop, in walking order (#4416).
use crate::kernel::TransientBrepRegistry;
use oblikovati_api::wire::{CreatePrimitiveArgs, WirePolyline};
use std::f64::consts::PI;

const LENGTH: f64 = 1.0e-2; // tol:display — a sampled arc is a little shorter than its curve

struct Bench(TransientBrepRegistry);

impl Bench {
    fn block(&mut self, min: [f64; 3], max: [f64; 3]) -> i64 {
        self.primitive(CreatePrimitiveArgs {
            kind: "block".into(),
            min: Some(min.to_vec()),
            max: Some(max.to_vec()),
            ..Default::default()
        })
    }

    fn rod(&mut self, [x, y]: [f64; 2], radius: f64) -> i64 {
        self.primitive(CreatePrimitiveArgs {
            kind: "cylinderCone".into(),
            bottom: Some(vec![x, y, -1.0]),
            top: Some(vec![x, y, 3.0]),
            bottom_radius: radius,
            top_radius: radius,
            ..Default::default()
        })
    }

    fn primitive(&mut self, args: CreatePrimitiveArgs) -> i64 {
        self.0.create_primitive(&args).unwrap().handle
    }

    fn combine(&mut self, blank: i64, tool: i64, operation: &str) -> i64 {
        let result = self.0.boolean_with_handle(blank, tool, operation);
        result.unwrap().handle
    }

    /// The wires at z = 1; each is checked for the start and the end of its walk.
    fn section(&mut self, body: i64) -> Vec<WirePolyline> {
        let (origin, normal) = ([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        let cut = self
            .0
            .section_with_plane(body, Some(&origin), Some(&normal));
        let cut = cut.unwrap();
        let wires = cut.wires.unwrap_or_default();
        let stored = self
            .0
            .ruled_surface(cut.handle, wires.len() as i64, cut.handle, 0);
        assert!(stored.unwrap_err().contains("out of range"));
        wires
    }
}

fn bench() -> Bench {
    Bench(TransientBrepRegistry::new())
}

fn points(wire: &WirePolyline) -> &[[f64; 3]] {
    wire.points.as_ref().unwrap().as_chunks::<3>().0
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// The walked length; a step in the wrong direction or order makes it longer.
fn length(wire: &WirePolyline) -> f64 {
    let steps = points(wire).windows(2);
    steps.map(|pair| distance(pair[0], pair[1])).sum()
}

fn assert_loop(wire: &WirePolyline, expected: f64, label: &str) {
    assert!(wire.closed, "{label}");
    let ends = points(wire);
    let gap = distance(ends[0], ends[ends.len() - 1]);
    assert!(gap < LENGTH, "{label}: gap {gap}");
    let walked = length(wire);
    assert!(
        (walked - expected).abs() < 2.0 * LENGTH,
        "{label}: {walked}"
    );
}

#[test]
fn a_block_gives_one_closed_loop() {
    let mut bench = bench();
    let block = bench.block([0.0; 3], [6.0, 4.0, 2.0]);
    let wires = bench.section(block);
    assert_eq!(wires.len(), 1);
    assert_eq!(points(&wires[0]).len(), 5);
    assert_loop(&wires[0], 20.0, "block");
}

#[test]
fn a_hole_gives_a_second_loop() {
    let mut bench = bench();
    let block = bench.block([0.0; 3], [6.0, 4.0, 2.0]);
    let rod = bench.rod([3.0, 2.0], 1.0);
    let plate = bench.combine(block, rod, "difference");
    let mut wires = bench.section(plate);
    wires.sort_by(|a, b| length(a).total_cmp(&length(b)));
    assert_eq!(wires.len(), 2);
    assert_loop(&wires[0], 2.0 * PI, "hole");
    assert_loop(&wires[1], 20.0, "outside");
}

#[test]
fn lines_and_an_arc_make_one_loop() {
    let mut bench = bench();
    let block = bench.block([0.0; 3], [6.0, 4.0, 2.0]);
    let rod = bench.rod([6.0, 4.0], 1.0);
    let notched = bench.combine(block, rod, "difference");
    let wires = bench.section(notched);
    assert_eq!(wires.len(), 1);
    assert_loop(&wires[0], 18.0 + PI / 2.0, "notch");
}

#[test]
fn two_blocks_that_touch_at_an_edge_keep_two_loops() {
    let mut bench = bench();
    let low = bench.block([0.0; 3], [1.0, 1.0, 2.0]);
    let high = bench.block([1.0, 1.0, 0.0], [2.0, 2.0, 2.0]);
    let pair = bench.combine(low, high, "union");
    let wires = bench.section(pair);
    assert_eq!(wires.len(), 2);
    wires.iter().for_each(|wire| assert_loop(wire, 4.0, "pair"));
}

#[test]
fn a_surface_with_a_gap_gives_one_open_wire() {
    let mut bench = bench();
    let block = bench.block([0.0; 3], [6.0, 4.0, 2.0]);
    bench
        .0
        .delete_faces(block, &["face:0".into()], false)
        .unwrap();
    let wires = bench.section(block);
    assert_eq!(wires.len(), 1);
    assert!(!wires[0].closed);
    assert_eq!(points(&wires[0]).len(), 4);
    assert!((length(&wires[0]) - 16.0).abs() < LENGTH);
}
