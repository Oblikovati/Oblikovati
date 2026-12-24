// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4357 (multi-segment/arc/spline/3D sweep paths) and #4358 (3D helix sweep).
use crate::tests::harness::{
    document_snapshot,
    oblikovati_martensite::{
        PrismResolution, PrismResolutionPolicy, certified_sketch_regions_with_policy,
        sweep::build_sweep,
    },
    oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::sketch_sweep::{SketchSweepDefinition, resolve_sweep_path_by_index},
        history::DocumentSnapshot,
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
        spatial_sketch::SpatialSketch,
    },
};
use serde_json::json;
use std::f64::consts::{FRAC_PI_2, PI};

fn policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

fn sweep_by_index(
    snapshot: &DocumentSnapshot,
    profile_sketch: DocumentSketchId,
    path_sketch: DocumentSketchId,
    path_index: i64,
) -> (f64, [f64; 3]) {
    let regions = certified_sketch_regions_with_policy(snapshot, profile_sketch, policy()).unwrap();
    assert_eq!(regions.len(), 1);
    let path_sketch_index = snapshot.sketches.path_index(path_sketch).unwrap();
    let (path_sketch, traversal) =
        resolve_sweep_path_by_index(snapshot, path_sketch_index, path_index).unwrap();
    let def = SketchSweepDefinition::new(
        profile_sketch,
        regions[0].selection(),
        path_sketch,
        traversal,
    )
    .unwrap();
    let datums = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .unwrap();
    let part_snap = snapshot.part_eval_snapshot();
    let resolved = def.resolve(&part_snap, &datums).unwrap();
    let candidate = build_sweep(resolved, policy()).unwrap();
    let props = candidate.properties().unwrap();
    (props.volume, props.centroid)
}

fn add_circle_profile(
    snapshot: &mut DocumentSnapshot,
    id: DocumentSketchId,
    plane: SketchPlane,
    center: [f64; 2],
    radius: f64,
) {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(2), center).unwrap();
    sketch
        .add_circle(SketchEntityId(3), SketchEntityId(2), radius)
        .unwrap();
    snapshot.sketches.add(id, "Profile", plane, sketch).unwrap();
}

#[test]
fn sweep_along_single_planar_arc_builds_valid_solid() {
    let mut snapshot = document_snapshot::empty_snapshot();
    let r = 0.2;
    let arc_r = 2.0;
    add_circle_profile(
        &mut snapshot,
        DocumentSketchId(1),
        SketchPlane::xy(),
        [0.0, 0.0],
        r,
    );
    // Path in XZ plane: 90 deg arc from (0,0) around center (2,0) to (2,2), tangent to +Z at (0,0).
    let path_plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        Default::default(),
    )
    .unwrap();
    let mut path = Sketch2D::default();
    let (c, s, e) = (SketchEntityId(10), SketchEntityId(11), SketchEntityId(12));
    path.add_point(c, [arc_r, 0.0]).unwrap();
    path.add_point(s, [0.0, 0.0]).unwrap();
    path.add_point(e, [arc_r, arc_r]).unwrap();
    path.add_arc(SketchEntityId(13), c, [s, e], false).unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "ArcPath", path_plane, path)
        .unwrap();
    solve(&mut snapshot);

    let (vol, _) = sweep_by_index(&snapshot, DocumentSketchId(1), DocumentSketchId(2), 0);
    let expected = PI * r * r * (FRAC_PI_2 * arc_r);
    assert!(
        (vol - expected).abs() < 1e-3,
        "arc sweep volume {vol} vs expected {expected}"
    );
}

#[test]
fn sweep_along_line_plus_tangent_arc_builds_valid_solid() {
    let mut snapshot = document_snapshot::empty_snapshot();
    let r = 0.2;
    let len = 3.0;
    let arc_r = 2.0;
    add_circle_profile(
        &mut snapshot,
        DocumentSketchId(1),
        SketchPlane::xy(),
        [0.0, 0.0],
        r,
    );
    let path_plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        Default::default(),
    )
    .unwrap();
    let mut path = Sketch2D::default();
    let (p0, p1, c, p2) = (
        SketchEntityId(10),
        SketchEntityId(11),
        SketchEntityId(12),
        SketchEntityId(13),
    );
    path.add_point(p0, [0.0, 0.0]).unwrap();
    path.add_point(p1, [0.0, len]).unwrap();
    path.add_point(c, [arc_r, len]).unwrap();
    path.add_point(p2, [arc_r, len + arc_r]).unwrap();
    path.add_line(SketchEntityId(20), [p0, p1]).unwrap();
    path.add_arc(SketchEntityId(21), c, [p1, p2], false)
        .unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "LineArcPath", path_plane, path)
        .unwrap();
    solve(&mut snapshot);

    let (vol, _) = sweep_by_index(&snapshot, DocumentSketchId(1), DocumentSketchId(2), 0);
    let expected = PI * r * r * (len + FRAC_PI_2 * arc_r);
    assert!(
        (vol - expected).abs() < 1e-3,
        "line+arc sweep volume {vol} vs expected {expected}"
    );
}

#[test]
fn sweep_along_two_connected_lines_builds_valid_solid() {
    let mut snapshot = document_snapshot::empty_snapshot();
    let r = 0.2;
    add_circle_profile(
        &mut snapshot,
        DocumentSketchId(1),
        SketchPlane::xy(),
        [0.0, 0.0],
        r,
    );
    let path_plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        Default::default(),
    )
    .unwrap();
    let mut path = Sketch2D::default();
    let (p0, p1, p2) = (SketchEntityId(10), SketchEntityId(11), SketchEntityId(12));
    path.add_point(p0, [0.0, 0.0]).unwrap();
    path.add_point(p1, [0.0, 3.0]).unwrap();
    path.add_point(p2, [3.0, 3.0]).unwrap();
    path.add_line(SketchEntityId(20), [p0, p1]).unwrap();
    path.add_line(SketchEntityId(21), [p1, p2]).unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "TwoLines", path_plane, path)
        .unwrap();
    solve(&mut snapshot);

    let (vol, _) = sweep_by_index(&snapshot, DocumentSketchId(1), DocumentSketchId(2), 0);
    assert!(vol > 0.5 && vol < 1.0, "two-line sweep volume {vol}");
}

#[test]
fn sweep_along_planar_spline_builds_valid_solid() {
    let mut snapshot = document_snapshot::empty_snapshot();
    let r = 0.2;
    add_circle_profile(
        &mut snapshot,
        DocumentSketchId(1),
        SketchPlane::xy(),
        [0.0, 0.0],
        r,
    );
    let path_plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        Default::default(),
    )
    .unwrap();
    let recipe = serde_json::from_value(json!({
        "version": 10,
        "points": [
            {"id": 10, "position": [0.0, 0.0]},
            {"id": 11, "position": [0.5, 2.0]},
            {"id": 12, "position": [1.5, 4.0]}
        ],
        "lines": [],
        "circles": [],
        "arcs": [],
        "ellipses": [],
        "constraints": [],
        "entity_order": [10, 11, 12, 20],
        "construction_curves": [],
        "centerlines": [],
        "dimension_placements": [],
        "reference_dimensions": [],
        "dimension_limits": [],
        "splines": [{
            "id": 20,
            "points": [10, 11, 12],
            "closed": false,
            "kind": "Control"
        }],
        "offset_splines": []
    }))
    .unwrap();
    let path = Sketch2D::from_recipe(&recipe).unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "SplinePath", path_plane, path)
        .unwrap();
    solve(&mut snapshot);

    let (vol, _) = sweep_by_index(&snapshot, DocumentSketchId(1), DocumentSketchId(2), 0);
    assert!(vol > 0.4, "planar spline sweep volume {vol}");
}

fn helix_sweep_for_position(
    plane: SketchPlane,
    center: [f64; 2],
    clockwise: bool,
    start_angle_radians: f64,
) -> (f64, [f64; 3]) {
    let mut snapshot = document_snapshot::empty_snapshot();
    add_circle_profile(&mut snapshot, DocumentSketchId(1), plane, center, 0.05);
    let recipe = serde_json::from_value(json!({
        "id": 2,
        "name": "3D Helix",
        "points": [],
        "lines": [],
        "helices": [{
            "id": 10,
            "axis_start": [0.0, 0.0, 0.0],
            "axis_end": [0.0, 0.0, 1.0],
            "start_point": [0.0, 1.0, 0.0],
            "diameter": 2.0,
            "pitch": 0.8,
            "revolutions": 0.25,
            "taper_radians": 0.0,
            "clockwise": clockwise,
            "start_angle_radians": start_angle_radians,
            "construction": false
        }]
    }))
    .unwrap();
    let spatial = SpatialSketch::from_recipe(&recipe).unwrap();
    snapshot.sketches.add_spatial(spatial).unwrap();
    solve(&mut snapshot);
    sweep_by_index(&snapshot, DocumentSketchId(1), DocumentSketchId(2), 0)
}

#[test]
fn helix_sweep_matches_across_all_four_meridian_positions_4358() {
    let xz = SketchPlane::xz();
    let yz = SketchPlane::yz();
    let expected_vol = PI * 0.05_f64.powi(2) * (FRAC_PI_2 * 1.0);
    let cases = [
        ("+X", xz, [1.0, 0.0]),
        ("-X", xz, [-1.0, 0.0]),
        ("+Y", yz, [1.0, 0.0]),
        ("-Y", yz, [-1.0, 0.0]),
    ];
    for (label, plane, center) in cases {
        let (vol, centroid) = helix_sweep_for_position(plane, center, false, 0.0);
        assert!(
            (vol - expected_vol).abs() < 3e-4,
            "{label}: volume {vol} vs expected {expected_vol}"
        );
        assert!(
            (centroid[2] - 0.1).abs() < 5e-3,
            "{label}: centroid.z {} expected ~+0.10 cm (+1.00 mm)",
            centroid[2]
        );
    }
}

#[test]
fn helix_sweep_clockwise_reverses_handedness_4358() {
    let yz = SketchPlane::yz();
    let (v_ccw, c_ccw) = helix_sweep_for_position(yz, [1.0, 0.0], false, 0.0);
    let (v_cw, c_cw) = helix_sweep_for_position(yz, [1.0, 0.0], true, 0.0);
    assert!((v_ccw - v_cw).abs() < 3e-4, "v_ccw={v_ccw} v_cw={v_cw}");
    assert!((c_ccw[2] - 0.1).abs() < 5e-3, "c_ccw={c_ccw:?}");
    assert!((c_cw[2] - 0.1).abs() < 5e-3, "c_cw={c_cw:?}");
    assert!(
        c_ccw[0] < -0.5 && c_cw[0] > 0.5,
        "expected opposite X sweep directions: ccw={c_ccw:?}, cw={c_cw:?}"
    );
}
