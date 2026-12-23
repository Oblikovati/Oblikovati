// SPDX-License-Identifier: GPL-2.0-only
//! A drawing section comes from the B-rep, not from facets (#4427).
use crate::kernel::{
    DrawingProjectionFrame, TransientBrepRegistry,
    checked_shape::analytic_properties,
    edge_projection::project_edge,
    section_cut::{SectionCut, cut_in_front_of},
};
use martensite_tkbrep::topods::Shape;
use oblikovati_api::wire::CreatePrimitiveArgs;
use oblikovati_foundation::PlanarCurve;
use std::f64::consts::PI;

const TOL: f64 = crate::tolerances::PLANARITY_SEW_TOL;

/// A cylinder with a radius of 2 cm from z = 0 to z = 4 cm.
fn cylinder() -> Shape {
    let mut registry = TransientBrepRegistry::new();
    let args = CreatePrimitiveArgs {
        kind: "cylinderCone".into(),
        bottom: Some(vec![0.0; 3]),
        top: Some(vec![0.0, 0.0, 4.0]),
        bottom_radius: 2.0,
        top_radius: 2.0,
        ..Default::default()
    };
    let handle = registry.create_primitive(&args).unwrap().handle;
    registry.shape(handle).unwrap().clone()
}

fn plane(origin: [f64; 3], normal: [f64; 3], x_direction: [f64; 3]) -> DrawingProjectionFrame {
    DrawingProjectionFrame {
        origin,
        normal,
        x_direction,
    }
}

fn volume(cut: &SectionCut) -> f64 {
    let measure = |shape| analytic_properties(shape, "section test").unwrap().volume;
    cut.remaining.iter().map(measure).sum()
}

#[test]
fn a_cut_across_the_axis_has_one_exact_circle() {
    let up = plane([0.0, 0.0, 3.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let cut = cut_in_front_of(&[cylinder()], up, None).unwrap();
    assert!((volume(&cut) - 12.0 * PI).abs() < TOL);
    let map = |[x, y, _]: [f64; 3]| Ok([x, y]);
    let borders: Vec<_> = cut
        .cut_edges
        .iter()
        .map(|edge| project_edge(edge, &map, 0.01).unwrap())
        .collect();
    assert!(
        borders
            .iter()
            .all(|c| matches!(c, PlanarCurve::Arc(arc) if (arc.radii[0] - 2.0).abs() < TOL)),
        "{borders:?}"
    );
}

#[test]
fn a_depth_keeps_only_the_material_near_the_plane() {
    let up = plane([0.0, 0.0, 3.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let cut = cut_in_front_of(&[cylinder()], up, Some(1.0)).unwrap();
    assert!((volume(&cut) - 4.0 * PI).abs() < TOL);
}

#[test]
fn a_plane_without_material_behind_it_is_refused() {
    let below = plane([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let refused = cut_in_front_of(&[cylinder()], below, None).err().unwrap();
    assert!(refused.contains("material behind it"), "{refused}");
}

#[test]
fn a_plane_in_front_of_the_body_cuts_nothing() {
    let above = plane([0.0, 0.0, 9.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let cut = cut_in_front_of(&[cylinder()], above, None).unwrap();
    assert!(cut.cut_edges.is_empty());
    assert!((volume(&cut) - 16.0 * PI).abs() < TOL);
}
