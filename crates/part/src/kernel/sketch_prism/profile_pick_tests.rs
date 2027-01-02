// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    history::DocumentSnapshot,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

fn test_resolution() -> crate::kernel::PrismResolution {
    crate::kernel::PrismResolution {
        version: 1,
        weld: 1e-9,
        sew: 1e-4,
        angular: 1e-9,
        display_chordal: 0.002,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    }
}

fn test_policy() -> crate::kernel::PrismResolutionPolicy {
    crate::kernel::PrismResolutionPolicy::ModelRelative {
        reference: test_resolution(),
        reference_size: 1.,
        minimum_size: 1e-9,
    }
}

fn intersecting_sketches() -> DocumentSketches {
    let mut sketch = Sketch2D::default();
    let mut next_id = 1_u64;
    let mut alloc = || {
        let id = SketchEntityId(next_id);
        next_id += 1;
        id
    };
    let mut add_rect = |[x0, y0]: [f64; 2], [x1, y1]: [f64; 2]| {
        let p0 = alloc();
        let p1 = alloc();
        let p2 = alloc();
        let p3 = alloc();
        sketch.add_point(p0, [x0, y0]).unwrap();
        sketch.add_point(p1, [x1, y0]).unwrap();
        sketch.add_point(p2, [x1, y1]).unwrap();
        sketch.add_point(p3, [x0, y1]).unwrap();
        let l0 = alloc();
        let l1 = alloc();
        let l2 = alloc();
        let l3 = alloc();
        sketch.add_line(l0, [p0, p1]).unwrap();
        sketch.add_line(l1, [p1, p2]).unwrap();
        sketch.add_line(l2, [p2, p3]).unwrap();
        sketch.add_line(l3, [p3, p0]).unwrap();
    };
    add_rect([0., 0.], [1., 1.27]);
    add_rect([0.8, -0.3], [1.82, 0.605]);
    let center = alloc();
    sketch.add_point(center, [1.05, 0.78]).unwrap();
    let circle = alloc();
    sketch.add_circle(circle, center, 0.6).unwrap();
    let mut sketches = DocumentSketches::default();
    sketches
        .add(DocumentSketchId(1), "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    sketches
}

fn ray_at(x: f64, y: f64) -> [[f64; 3]; 2] {
    [[x, y, 5.], [0., 0., -1.]]
}

#[test]
fn intersecting_regions_and_closed_loop_perimeters_pick_accurately() {
    let mut snapshot = DocumentSnapshot {
        sketches: intersecting_sketches(),
        ..Default::default()
    };
    let limits = crate::eval_source::SketchSolveLimits::default();
    snapshot.sketches = snapshot
        .sketches
        .solve_pending_with_limits(
            &snapshot.parameters,
            limits.max_iterations,
            limits.max_trial_steps,
            limits.relative_tolerance,
            limits.rank_tolerance,
            || false,
            |_| Ok(Vec::new()),
        )
        .0;
    let resolved = || {
        snapshot
            .require_converged_resolved_sketch(DocumentSketchId(1))
            .unwrap()
    };
    let policy = test_policy();
    let region_a = pick_sketch_profile(resolved(), policy, ray_at(0.73, 0.87), 0.04)
        .unwrap()
        .expect("region at (7.3, 8.7) mm");
    let region_b = pick_sketch_profile(resolved(), policy, ray_at(0.9, 0.31), 0.04)
        .unwrap()
        .expect("region at (9, 3.1) mm");
    let SketchProfilePickTarget::Region { index: idx_a } = region_a else {
        panic!("expected interior region, got {region_a:?}");
    };
    let SketchProfilePickTarget::Region { index: idx_b } = region_b else {
        panic!("expected adjacent interior region, got {region_b:?}");
    };
    assert_ne!(idx_a, idx_b);

    let rect_loop = pick_sketch_profile(resolved(), policy, ray_at(0., 0.6), 0.04)
        .unwrap()
        .expect("first rectangle perimeter");
    let SketchProfilePickTarget::Loop {
        curves: rect_curves,
        regions: rect_regions,
    } = rect_loop
    else {
        panic!("expected loop pick on first rectangle perimeter, got {rect_loop:?}");
    };
    assert_eq!(rect_curves.len(), 4);
    assert!(rect_regions.len() >= 3, "rect regions: {rect_regions:?}");
    assert!(rect_regions.contains(&idx_a));
    assert!(rect_regions.contains(&idx_b));

    let circle_loop = pick_sketch_profile(resolved(), policy, ray_at(1.65, 0.78), 0.04)
        .unwrap()
        .expect("circle perimeter");
    let SketchProfilePickTarget::Loop {
        curves: circle_curves,
        regions: circle_regions,
    } = circle_loop
    else {
        panic!("expected loop pick on circle perimeter, got {circle_loop:?}");
    };
    assert_eq!(circle_curves.len(), 1);
    assert!(
        circle_regions.len() >= 3,
        "circle regions: {circle_regions:?}"
    );
    assert!(circle_regions.contains(&idx_a));
    assert!(circle_regions.contains(&idx_b));

    let triangles = sketch_profile_region_triangles(
        resolved(),
        policy,
        &[idx_a],
        crate::kernel::PrismMeshOptions {
            chord_error: 0.01,
            angular_error: 0.2,
        },
    )
    .unwrap();
    assert!(!triangles.is_empty());

    let boundaries =
        crate::kernel::certified_sketch_regions_with_policy(&snapshot, DocumentSketchId(1), policy)
            .unwrap();
    let circle_selections: Vec<_> = circle_regions
        .iter()
        .map(|&index| boundaries[index].selection())
        .collect();
    for selection in &circle_selections {
        crate::feature::sketch_prism::SketchPrismDefinition::new(
            DocumentSketchId(1),
            selection.clone(),
            [
                crate::feature::work_geometry::DatumLength::Constant(0.),
                crate::feature::work_geometry::DatumLength::Constant(0.),
                crate::feature::work_geometry::DatumLength::Constant(1.),
            ],
        )
        .unwrap();
    }
    let (profile, _) =
        super::super::regions::input::profile(resolved().sketch.geometry(), resolved().plane)
            .unwrap();
    let res = policy.for_sketch(&resolved()).unwrap();
    let prisms = crate::kernel::retain_certified_profile_prisms(
        &profile,
        &circle_selections,
        [0., 0., 1.],
        res.kernel(),
    )
    .unwrap();
    assert_eq!(prisms.len(), circle_regions.len());
}

/// A spline is a side of a loop as each other curve. The first proof version of the kernel needs
/// seconds for some splines; the proof of an extrude does not.
#[test]
fn a_loop_with_splines_has_the_proof_of_an_extrude() {
    use martensite_tkbo::profile_extrusion::PlanarProofVersion::GeometricCompositeV6;
    let mut sketch = Sketch2D::default();
    let points = [
        [0.0, 0.0],
        [1.0, 0.4],
        [2.0, -0.2],
        [3.0, 0.5],
        [3.0, 2.0],
        [0.0, 2.0],
    ];
    let ids: Vec<_> = (1..=6).map(SketchEntityId).collect();
    for (id, at) in ids.iter().zip(points) {
        sketch.add_point(*id, at).unwrap();
    }
    sketch
        .add_interpolation_spline(7, ids[..4].to_vec(), false, "sweet")
        .unwrap();
    for (line, ends) in [(8, [3, 4]), (9, [4, 5]), (10, [5, 0])] {
        let ends = ends.map(|end: usize| ids[end]);
        sketch.add_line(SketchEntityId(line), ends).unwrap();
    }
    let spline = SketchEntityId(7);
    let found = build_closed_loop_regions(&sketch, SketchPlane::xy(), spline, test_resolution());
    let (curves, regions) = found.unwrap().unwrap();
    assert_eq!((curves.len(), regions.regions().len()), (4, 1));
    let version = regions.proof_version();
    assert!(
        matches!(version, GeometricCompositeV6 { .. }),
        "{version:?}"
    );
}
