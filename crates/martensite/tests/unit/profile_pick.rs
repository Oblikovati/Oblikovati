// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    history::DocumentSnapshot,
    parameter::ParameterCollection,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
    units::UnitsOfMeasure,
};

fn test_policy() -> crate::PrismResolutionPolicy {
    crate::PrismResolutionPolicy::ModelRelative {
        reference: crate::PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 0.002,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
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
        parameters: ParameterCollection::new(UnitsOfMeasure::default()),
        work_geometry: Default::default(),
        assets: Default::default(),
        assembly: None,
        drawing: None,
        model_states: None,
        ipart_factory: None,
        body_names: Default::default(),
        origin_visibility: Default::default(),
        export_objects: Default::default(),
        design_views: Default::default(),
        part_design_views: None,
        sketch_settings: None,
        properties: Default::default(),
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
    };
    snapshot.sketches = snapshot
        .sketches
        .solve_pending(&snapshot.parameters, Default::default(), || false)
        .candidate;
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
        crate::PrismMeshOptions {
            chord_error: 0.01,
            angular_error: 0.2,
        },
    )
    .unwrap();
    assert!(!triangles.is_empty());

    let boundaries =
        crate::certified_sketch_regions_with_policy(&snapshot, DocumentSketchId(1), policy)
            .unwrap();
    let circle_selections: Vec<_> = circle_regions
        .iter()
        .map(|&index| boundaries[index].selection())
        .collect();
    for selection in &circle_selections {
        oblikovati_model::feature::sketch_prism::SketchPrismDefinition::new(
            DocumentSketchId(1),
            selection.clone(),
            [
                oblikovati_model::feature::work_geometry::DatumLength::Constant(0.),
                oblikovati_model::feature::work_geometry::DatumLength::Constant(0.),
                oblikovati_model::feature::work_geometry::DatumLength::Constant(1.),
            ],
        )
        .unwrap();
    }
    let (profile, _) =
        super::super::regions::input::profile(resolved().sketch.geometry(), resolved().plane)
            .unwrap();
    let res = policy.for_sketch(&resolved()).unwrap();
    let prisms = crate::retain_certified_profile_prisms(
        &profile,
        &circle_selections,
        [0., 0., 1.],
        res.kernel(),
    )
    .unwrap();
    assert_eq!(prisms.len(), circle_regions.len());
}
