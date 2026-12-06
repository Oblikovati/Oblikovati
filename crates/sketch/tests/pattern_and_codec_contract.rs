// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for circular/rectangular pattern boundaries, slot/rectangle placement
//! recipes, closed spline regions, and real Go `.obk` legacy sketch import via `SketchCodec`.

use crate::martensite_compat::{
    planar_curve::sketch::{SketchSamplingOptionsV1, sample_placement_preview},
    sketch_region::sketch_region_pick_near_excluding,
};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;
use oblikovati_sketch::legacy::sketch::{
    SketchCircularPatternDefinition, SketchEntityId, SketchPatternBoundary,
    SketchPatternBoundaryInclusion, SketchPatternBoundaryMode, SketchPatternBoundaryRegion,
    SketchPlacementRecipe, SketchRectangularPatternBoundary, SketchSpline2D, SketchSplineKind,
    compute_boundary_excluded, detect_boundary_region,
};
use oblikovati_sketch::{Sketch2D, SketchCodec};
use oblikovati_storage::RawDocumentPackage;
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[test]
fn circular_and_rectangular_patterns_with_boundaries_and_slot_recipes() {
    let mut sketch = Sketch2D::default();
    let (p0, p1, c_id, l_id) = (
        SketchEntityId(1),
        SketchEntityId(2),
        SketchEntityId(3),
        SketchEntityId(4),
    );
    sketch.add_point(p0, [5.0, 0.0]).unwrap();
    sketch.add_point(p1, [7.0, 0.0]).unwrap();
    sketch.add_line(l_id, [p0, p1]).unwrap();
    sketch.add_circle(c_id, p0, 1.0).unwrap();

    // Boundary square + circle for rectangular boundary tests.
    let (b0, b1, b2, b3) = (
        SketchEntityId(10),
        SketchEntityId(11),
        SketchEntityId(12),
        SketchEntityId(13),
    );
    sketch.add_point(b0, [-20.0, -20.0]).unwrap();
    sketch.add_point(b1, [20.0, -20.0]).unwrap();
    sketch.add_point(b2, [20.0, 20.0]).unwrap();
    sketch.add_point(b3, [-20.0, 20.0]).unwrap();
    sketch.add_line(SketchEntityId(14), [b0, b1]).unwrap();
    sketch.add_line(SketchEntityId(15), [b1, b2]).unwrap();
    sketch.add_line(SketchEntityId(16), [b2, b3]).unwrap();
    sketch.add_line(SketchEntityId(17), [b3, b0]).unwrap();
    let region = detect_boundary_region(&sketch, SketchEntityId(14)).unwrap();
    assert_eq!(region.len(), 4);
    assert!(detect_boundary_region(&sketch, c_id).is_some());

    for inc in [
        SketchPatternBoundaryInclusion::Geometry,
        SketchPatternBoundaryInclusion::Centroids,
        SketchPatternBoundaryInclusion::OccurrenceBasePoints,
    ] {
        let rect_b = SketchRectangularPatternBoundary {
            regions: vec![region.clone()],
            inclusion: inc,
            base_point: Some([5.0, 0.0]),
            base_point_entity: None,
        };
        let excluded = compute_boundary_excluded(
            &sketch,
            &[l_id],
            &rect_b,
            &[([0, 0], [0.0, 0.0]), ([1, 0], [50.0, 0.0])],
        );
        assert!(excluded.contains(&[1, 0]));
        assert!(!excluded.contains(&[0, 0]));
    }

    let mut next_id = 100u64;
    let mut alloc = || {
        next_id += 1;
        Ok(SketchEntityId(next_id))
    };
    let circ_def = SketchCircularPatternDefinition {
        seed: vec![l_id],
        center: [0.0, 0.0],
        count: 6,
        sweep_radians: TAU,
        suppressed: BTreeSet::from([2]),
        count_value: Some(6.0),
        fitted: true,
        reverse: false,
        symmetric: false,
        boundary: Some(SketchPatternBoundary {
            region: SketchPatternBoundaryRegion::Annulus {
                center: [0.0, 0.0],
                outer_radius: 10.0,
                inner_radius: 2.0,
            },
            mode: SketchPatternBoundaryMode::Geometry,
            base_point: Some([5.0, 0.0]),
        }),
    };
    assert_eq!(circ_def.effective_count(), 6);
    assert_eq!(circ_def.display_count(), 6.0);
    assert_eq!(circ_def.occurrence_angles().len(), 5);
    assert!(!circ_def.is_boundary_excluded(&sketch, FRAC_PI_2));
    assert!(circ_def.is_skipped(&sketch, 2, PI / 3.0));

    let pat = sketch
        .add_circular_pattern(SketchEntityId(90), circ_def.clone(), &mut alloc)
        .unwrap();
    assert_eq!(sketch.circular_patterns().len(), 1);
    assert!(!pat.members.is_empty());

    let mut edited_def = circ_def.clone();
    edited_def.symmetric = true;
    edited_def.reverse = true;
    edited_def.fitted = false;
    edited_def.sweep_radians = FRAC_PI_2;
    edited_def.boundary = Some(SketchPatternBoundary {
        region: SketchPatternBoundaryRegion::Polygon(vec![
            [-15.0, -15.0],
            [15.0, -15.0],
            [15.0, 15.0],
            [-15.0, 15.0],
        ]),
        mode: SketchPatternBoundaryMode::Centroids,
        base_point: None,
    });
    sketch
        .edit_circular_pattern(SketchEntityId(90), edited_def.clone(), true, &mut alloc)
        .unwrap();
    edited_def.boundary = Some(SketchPatternBoundary {
        region: SketchPatternBoundaryRegion::Circle {
            center: [0.0, 0.0],
            radius: 12.0,
        },
        mode: SketchPatternBoundaryMode::BasePoint,
        base_point: Some([5.0, 0.0]),
    });
    let copies = sketch
        .add_circular_pattern_nonassociative(&edited_def, &mut alloc)
        .unwrap();
    assert!(!copies.is_empty());

    // Placement recipes: all slot & rectangle variants + preview sampling.
    let opts = SketchSamplingOptionsV1 {
        working_scale: 1.0,
        deflection: 0.05,
        maximum_curve_points: 4096,
    };
    let recipes = [
        SketchPlacementRecipe::center_to_center_slot([[0.0, 0.0], [10.0, 0.0]], [5.0, 2.0])
            .unwrap(),
        SketchPlacementRecipe::overall_slot([[0.0, 0.0], [14.0, 0.0]], [7.0, 2.0]).unwrap(),
        SketchPlacementRecipe::center_point_slot([5.0, 0.0], [10.0, 0.0], [5.0, 2.0]).unwrap(),
        SketchPlacementRecipe::center_point_arc_slot(
            [0.0, 0.0],
            [[10.0, 0.0], [0.0, 10.0]],
            [12.0, 0.0],
            true,
        )
        .unwrap(),
        SketchPlacementRecipe::three_point_arc_slot(
            [0.0, 0.0],
            [[10.0, 0.0], [0.0, 10.0]],
            4.0,
            true,
        )
        .unwrap(),
        SketchPlacementRecipe::rectangle([[0.0, 0.0], [8.0, 4.0]]).unwrap(),
        SketchPlacementRecipe::center_rectangle([0.0, 0.0], [4.0, 2.0]).unwrap(),
        SketchPlacementRecipe::three_point_rectangle([[0.0, 0.0], [8.0, 0.0]], [0.0, 4.0]).unwrap(),
        SketchPlacementRecipe::three_point_center_rectangle([[0.0, 0.0], [4.0, 0.0]], [0.0, 2.0])
            .unwrap(),
    ];
    for r in &recipes {
        let preview = sample_placement_preview(r, opts).unwrap();
        assert!(!preview.is_empty());
    }
}

#[test]
fn closed_spline_region_and_legacy_go_obk_codec_import() {
    let mut sketch = Sketch2D::default();
    let pts = [
        (1, [5.0, 0.0]),
        (2, [0.0, 5.0]),
        (3, [-5.0, 0.0]),
        (4, [0.0, -5.0]),
    ];
    for (id, pos) in pts {
        sketch.add_point(SketchEntityId(id), pos).unwrap();
    }
    let spline = SketchSpline2D::new(
        SketchEntityId(10),
        vec![
            SketchEntityId(1),
            SketchEntityId(2),
            SketchEntityId(3),
            SketchEntityId(4),
        ],
        true,
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SMOOTH,
        },
    )
    .unwrap();
    sketch.add_spline(spline).unwrap();
    let picked = sketch_region_pick_near_excluding(&sketch, [0.0, 0.0], 0.1, &[])
        .unwrap()
        .expect("closed spline encloses origin");
    assert!(picked.measure.area > 50.0);

    // Real Go `.obk` legacy sketch import via SketchCodec on RawDocumentPackage.
    let go_cube = include_bytes!(
        "../../../architecture/rust-port/receipts/2026-11-14-go-cube-fixture/go-cube.obk"
    );
    let center_pts = include_bytes!(
        "../../../architecture/rust-port/receipts/2026-11-16-go-center-points-3882/center-points.obk"
    );
    for raw_bytes in [go_cube.as_slice(), center_pts.as_slice()] {
        let raw = RawDocumentPackage::decode(raw_bytes).unwrap();
        let cand = SketchCodec::prepare_legacy_sketch_candidate(&raw).unwrap();
        assert!(!cand.sketches.sketches().is_empty());
        let saved = SketchCodec::with_sketches(
            &RawDocumentPackage::empty_container(),
            &cand.sketches,
            10,
            100,
        )
        .unwrap();
        let restored = SketchCodec::restore_sketches(&saved).unwrap();
        assert_eq!(
            restored.sketches.sketches().len(),
            cand.sketches.sketches().len()
        );
    }
}
