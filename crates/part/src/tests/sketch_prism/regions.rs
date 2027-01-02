// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::tests::harness::oblikovati_martensite::{PrismResolution, certified_sketch_regions};
use crate::tests::harness::oblikovati_model::sketch::SketchEntityId;
fn resolution() -> PrismResolution {
    PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 1e-3,
        display_angular: 0.1,
        maximum_tolerance: 1e-5,
    }
}
fn kernel_resolution() -> martensite_tkbo::profile_extrusion::Resolution {
    martensite_tkbo::profile_extrusion::Resolution::new(
        1e-6,
        1e-7,
        1e-9,
        martensite_tkbo::profile_extrusion::DisplayTolerance {
            chordal: 1e-3,
            angular: 0.1,
        },
        martensite_tkbo::profile_extrusion::ToleranceCap::Refuse(1e-5),
    )
}
fn ids(
    boundary: &[crate::tests::harness::oblikovati_martensite::SketchRegionCurveUse],
) -> Vec<u64> {
    let mut ids: Vec<_> = boundary.iter().map(|edge| edge.curve.0).collect();
    ids.sort_unstable();
    ids
}
#[test]
fn closed_sketch_regions_preserve_boundary_curves_and_nested_holes() {
    let mut document = selected_sketch_document();
    let regions = certified_sketch_regions(&document, SKETCH, resolution()).unwrap();
    assert_eq!(regions.len(), 1);
    assert_eq!(ids(&regions[0].outer), [101, 102, 103, 104]);
    assert!(regions[0].holes.is_empty());
    let selection = regions[0]
        .line_selection(document.sketches.get(SKETCH).unwrap().geometry())
        .unwrap();
    let definition = crate::tests::harness::oblikovati_model::feature::sketch_prism::SketchPrismDefinition::new(
        SKETCH,
        selection,
        [0., 0., 2.].map(crate::tests::harness::oblikovati_model::feature::work_geometry::DatumLength::Constant),
    )
    .unwrap();
    let body = crate::tests::harness::oblikovati_martensite::retain_certified_sketch_prism(
        &document,
        &definition,
        kernel_resolution(),
    )
    .unwrap();
    assert_analytic_scalar(body.body.report().properties.volume, 24.);
    add_fixed_sketch_hole(&mut document);
    solve_selected_sketches(&mut document);
    let regions = certified_sketch_regions(&document, SKETCH, resolution()).unwrap();
    assert_eq!(regions.len(), 2);
    let ring = regions
        .iter()
        .find(|region| !region.holes.is_empty())
        .unwrap();
    assert_eq!(ids(&ring.outer), [101, 102, 103, 104]);
    assert_eq!(ids(&ring.holes[0]), [111, 112, 113, 114]);
}
#[test]
fn construction_curves_are_excluded_and_a_spline_on_a_side_adds_no_region() {
    let mut document = selected_sketch_document();
    add_fixed_sketch_hole(&mut document);
    let mut sketch = document.sketches.get(SKETCH).unwrap().geometry().clone();
    sketch
        .set_curve_construction(&[111, 112, 113, 114].map(SketchEntityId), true)
        .unwrap();
    document.sketches.replace_geometry(SKETCH, sketch).unwrap();
    solve_selected_sketches(&mut document);
    assert_eq!(
        certified_sketch_regions(&document, SKETCH, resolution())
            .unwrap()
            .len(),
        1
    );
    let mut sketch = document.sketches.get(SKETCH).unwrap().geometry().clone();
    sketch
        .add_control_spline(200, vec![SketchEntityId(1), SketchEntityId(2)], false)
        .unwrap();
    document.sketches.replace_geometry(SKETCH, sketch).unwrap();
    solve_selected_sketches(&mut document);
    // The straight spline lies on the line between the same points (#4405).
    let regions = certified_sketch_regions(&document, SKETCH, resolution()).unwrap();
    assert_eq!(regions.len(), 1);
    let mut boundary = ids(&regions[0].outer);
    boundary.sort_unstable();
    assert_eq!(boundary, [101, 102, 103, 104]);
}

#[test]
fn line_recipe_refuses_a_curved_region_with_a_named_decline() {
    let mut sketch = crate::tests::harness::oblikovati_model::sketch::Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch
        .add_circle(SketchEntityId(2), SketchEntityId(1), 2.)
        .unwrap();
    let region = crate::tests::harness::oblikovati_martensite::SketchRegionBoundary {
        outer: vec![
            crate::tests::harness::oblikovati_martensite::SketchRegionCurveUse {
                curve: SketchEntityId(2),
                reversed: false,
            },
        ],
        holes: vec![],
    };
    let error = region.line_selection(&sketch).unwrap_err();
    assert_eq!(
        error.kind(),
        crate::tests::harness::oblikovati_martensite::EvaluationFailureKind::Unsupported
    );
    assert!(error.to_string().contains("SketchEntityId(2)"));
}

#[test]
fn profile_extent_follows_solved_parameters_and_refuses_stale_geometry() {
    let mut document = selected_sketch_document();
    let extent =
        crate::tests::harness::oblikovati_martensite::sketch_profile_extent(&document, SKETCH)
            .unwrap();
    assert_eq!(
        (extent.minimum, extent.maximum, extent.diagonal),
        ([0., 0.], [4., 3.], 5.)
    );
    document.parameters.set_expression(1, "6 cm").unwrap();
    let error =
        crate::tests::harness::oblikovati_martensite::sketch_profile_extent(&document, SKETCH)
            .unwrap_err();
    assert_eq!(error.sketch(), Some(SKETCH));
    solve_selected_sketches(&mut document);
    let resized =
        crate::tests::harness::oblikovati_martensite::sketch_profile_extent(&document, SKETCH)
            .unwrap();
    assert_analytic_scalar(resized.diagonal, 6_f64.hypot(3.));
}

#[test]
fn profile_extent_excludes_distant_construction_curves() {
    let mut document = selected_sketch_document();
    let mut sketch = document.sketches.get(SKETCH).unwrap().geometry().clone();
    for (point, position) in [(201, [100., 100.]), (202, [200., 200.])] {
        let id = SketchEntityId(point);
        sketch.add_point(id, position).unwrap();
        sketch.add_fix_constraint(point, id, position).unwrap();
    }
    sketch
        .add_line(
            SketchEntityId(203),
            [SketchEntityId(201), SketchEntityId(202)],
        )
        .unwrap();
    sketch
        .set_curve_construction(&[SketchEntityId(203)], true)
        .unwrap();
    document.sketches.replace_geometry(SKETCH, sketch).unwrap();
    solve_selected_sketches(&mut document);
    let extent =
        crate::tests::harness::oblikovati_martensite::sketch_profile_extent(&document, SKETCH)
            .unwrap();
    assert_eq!(
        (extent.minimum, extent.maximum, extent.diagonal),
        ([0., 0.], [4., 3.], 5.)
    );
}

fn free_rectangle_document() -> crate::tests::harness::oblikovati_model::history::DocumentSnapshot {
    let mut document = selected_sketch_document();
    let mut recipe = document.sketches.get(SKETCH).unwrap().geometry().recipe();
    recipe.constraints.clear();
    document
        .sketches
        .replace_geometry(
            SKETCH,
            crate::tests::harness::oblikovati_model::sketch::Sketch2D::from_recipe(&recipe)
                .unwrap(),
        )
        .unwrap();
    solve_selected_sketches(&mut document);
    document
}
fn free_rectangle_definition(
    document: &crate::tests::harness::oblikovati_model::history::DocumentSnapshot,
) -> crate::tests::harness::oblikovati_model::feature::sketch_prism::SketchPrismDefinition {
    let regions = certified_sketch_regions(document, SKETCH, resolution()).unwrap();
    assert_eq!(regions.len(), 1);
    assert_eq!(ids(&regions[0].outer), [101, 102, 103, 104]);
    let geometry = document.sketches.get(SKETCH).unwrap().geometry();
    let selection = regions[0].line_selection(geometry).unwrap();
    crate::tests::harness::oblikovati_model::feature::sketch_prism::SketchPrismDefinition::new(
        SKETCH,
        selection,
        [0., 0., 2.].map(
            crate::tests::harness::oblikovati_model::feature::work_geometry::DatumLength::Constant,
        ),
    )
    .unwrap()
}
#[test]
fn converged_free_rectangle_keeps_source_topology_for_regions_and_extrusion() {
    let document = free_rectangle_document();
    let sketch = document.require_converged_resolved_sketch(SKETCH).unwrap();
    assert!(sketch.verification.structure.degrees_of_freedom > 0);
    let before = sketch.sketch.geometry().recipe();
    let definition = free_rectangle_definition(&document);
    let body = crate::tests::harness::oblikovati_martensite::retain_certified_sketch_prism(
        &document,
        &definition,
        kernel_resolution(),
    )
    .unwrap();
    assert_analytic_scalar(body.body.report().properties.volume, 24.);
    assert_eq!(
        document.sketches.get(SKETCH).unwrap().geometry().recipe(),
        before
    );
}

#[test]
fn free_open_profile_does_not_discover_a_bounded_region() {
    let mut document = selected_sketch_document();
    let mut recipe = document.sketches.get(SKETCH).unwrap().geometry().recipe();
    recipe.constraints.clear();
    recipe.lines.pop();
    document
        .sketches
        .replace_geometry(
            SKETCH,
            crate::tests::harness::oblikovati_model::sketch::Sketch2D::from_recipe(&recipe)
                .unwrap(),
        )
        .unwrap();
    solve_selected_sketches(&mut document);
    let error = certified_sketch_regions(&document, SKETCH, resolution()).unwrap_err();
    assert_eq!(error.sketch(), Some(SKETCH));
    assert!(error.to_string().contains("OpenProfile"));
}

#[test]
fn rounded_profile_offset_preserves_requested_spans_in_sketch_coordinates() {
    use crate::tests::harness::oblikovati_martensite::{
        PrismResolutionPolicy, offset_sketch_profile,
    };

    let mut document = selected_sketch_document();
    document
        .sketches
        .replace_plane(SKETCH, SketchPlane::yz())
        .unwrap();
    let policy = PrismResolutionPolicy::Fixed(resolution());
    let outside = offset_sketch_profile(&document, SKETCH, policy, 0, 0.25, 16).unwrap();
    let inside = offset_sketch_profile(&document, SKETCH, policy, 0, -0.25, 8).unwrap();
    let unchanged = offset_sketch_profile(&document, SKETCH, policy, 0, 0., 8).unwrap();

    check_contour(&outside, 68, [[-0.25, -0.25], [4.25, 3.25]]);
    check_contour(&inside, 4, [[0.25, 0.25], [3.75, 2.75]]);
    check_contour(&unchanged, 4, [[0., 0.], [4., 3.]]);
    assert!(offset_sketch_profile(&document, SKETCH, policy, 0, -5., 8).is_err());
    assert!(offset_sketch_profile(&document, SKETCH, policy, 1, 0.25, 8).is_err());
}

fn check_contour(loops: &[Vec<[f64; 2]>], count: usize, bounds: [[f64; 2]; 2]) {
    assert_eq!(loops.len(), 1);
    let contour = &loops[0];
    assert_eq!(contour.len(), count);
    for (axis, [minimum, maximum]) in [0, 1]
        .into_iter()
        .map(|axis| (axis, [bounds[0][axis], bounds[1][axis]]))
    {
        let low = contour
            .iter()
            .map(|point| point[axis])
            .fold(f64::INFINITY, f64::min);
        let high = contour
            .iter()
            .map(|point| point[axis])
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (low - minimum).abs() < 1e-8,
            "offset min {low}, expected {minimum}"
        );
        assert!(
            (high - maximum).abs() < 1e-8,
            "offset max {high}, expected {maximum}"
        );
    }
}
