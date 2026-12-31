// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::harness::oblikovati_martensite::{
    PrismFaceRole, PrismProbeDefinition, PrismProbeLoop, probe_planar_prism, retain_planar_prism,
};
fn rectangle() -> PrismProbeDefinition {
    PrismProbeDefinition {
        outer: PrismProbeLoop::polygon(
            vec![1, 2, 3, 4],
            vec![[0., 0.], [4., 0.], [4., 3.], [0., 3.]],
        ),
        holes: Vec::new(),
        displacement: [0., 0., 2.],
    }
}
#[test]
fn closed_profile_prism_has_analytic_caps_sides_and_complete_source_roles() {
    let definition = rectangle();
    let report = probe_planar_prism(&definition).unwrap();
    assert!((report.properties.volume - 24.).abs() < 1e-11);
    assert_eq!(report.faces.len(), 6);
    verify_caps(&report, 12., 1);
    for key in definition.outer.edge_keys() {
        assert!(
            report
                .faces
                .iter()
                .any(|face| face.role == PrismFaceRole::ProfileEdge(key))
        );
    }
}
#[test]
fn analytic_circle_profile_uses_one_exact_source_edge() {
    let definition = PrismProbeDefinition {
        outer: PrismProbeLoop::circle(9, [2., 3.], 2.),
        holes: Vec::new(),
        displacement: [0., 0., 5.],
    };
    let report = probe_planar_prism(&definition).unwrap();
    assert!((report.properties.volume - 20. * std::f64::consts::PI).abs() < 1e-9);
    assert_eq!(report.faces.len(), 3);
    assert!(
        report
            .faces
            .iter()
            .any(|face| face.role == PrismFaceRole::ProfileEdge(9))
    );
}
fn verify_caps(
    report: &crate::tests::harness::oblikovati_martensite::PrismProbeReport,
    area: f64,
    loops: usize,
) {
    let start = report
        .faces
        .iter()
        .find(|face| face.role == PrismFaceRole::Start)
        .unwrap();
    let end = report
        .faces
        .iter()
        .find(|face| face.role == PrismFaceRole::End)
        .unwrap();
    assert!((start.area - area).abs() < 1e-11 && (end.area - area).abs() < 1e-11);
    assert_eq!((start.loops, end.loops), (loops, loops));
}
fn with_hole() -> PrismProbeDefinition {
    let mut definition = rectangle();
    definition.holes.push(PrismProbeLoop::polygon(
        vec![11, 12, 13, 14],
        vec![[1., 1.], [1., 2.], [3., 2.], [3., 1.]],
    ));
    definition
}
#[test]
fn inner_loop_prism_uses_the_same_path_for_positive_negative_and_skew_displacements() {
    for vector in [[0., 0., 2.], [0., 0., -2.], [1., 2., 3.]] {
        let mut definition = with_hole();
        definition.displacement = vector;
        let report = probe_planar_prism(&definition).unwrap();
        assert!((report.properties.volume - 10. * vector[2].abs()).abs() < 1e-10);
        assert_eq!(report.faces.len(), 10);
        for face in &report.faces {
            assert_eq!(
                face.loops,
                if matches!(face.role, PrismFaceRole::Start | PrismFaceRole::End) {
                    2
                } else {
                    1
                }
            );
        }
    }
}
#[test]
fn malformed_profile_and_direction_inputs_are_declined_before_construction() {
    for vector in [
        [0.; 3],
        [1., 0., 0.],
        [f64::NAN, 0., 1.],
        [0., 0., f64::INFINITY],
    ] {
        let mut definition = rectangle();
        definition.displacement = vector;
        assert!(
            probe_planar_prism(&definition)
                .unwrap_err()
                .contains("displacement")
        );
    }
}
#[test]
fn malformed_profile_keys_and_loop_shapes_are_declined_before_construction() {
    for keys in [vec![1, 2], vec![0, 2, 3, 4], vec![1, 2, 1, 4]] {
        let mut definition = rectangle();
        *polygon_mut(&mut definition.outer).0 = keys;
        assert!(
            probe_planar_prism(&definition)
                .unwrap_err()
                .contains("expected")
        );
    }
    let mut definition = with_hole();
    polygon_mut(&mut definition.holes[0]).0[0] = 1;
    assert!(
        probe_planar_prism(&definition)
            .unwrap_err()
            .contains("unique")
    );
}
#[test]
fn collapsed_and_nonfinite_segments_are_refused_with_the_source_identity() {
    let mut definition = rectangle();
    let vertices = &mut polygon_mut(&mut definition.outer).1;
    vertices[1] = vertices[0];
    assert!(
        probe_planar_prism(&definition)
            .unwrap_err()
            .contains("edge 1")
    );
    polygon_mut(&mut definition.outer).1[1] = [1e-10, 0.];
    assert!(
        probe_planar_prism(&definition)
            .unwrap_err()
            .contains("collapsed")
    );
    polygon_mut(&mut definition.outer).1[1] = [f64::INFINITY, 0.];
    let error = probe_planar_prism(&definition).unwrap_err();
    assert!(error.contains("finite XY"));
}
#[path = "prism/oracle.rs"]
mod oracle;
#[test]
fn self_crossing_and_wrongly_oriented_inner_loops_are_kernel_declines() {
    let mut crossing = rectangle();
    *polygon_mut(&mut crossing.outer).1 = vec![[0., 0.], [4., 3.], [0., 3.], [4., 0.]];
    assert!(probe_planar_prism(&crossing).is_err());
    let mut wrong_hole = with_hole();
    polygon_mut(&mut wrong_hole.holes[0]).1.reverse();
    assert!(probe_planar_prism(&wrong_hole).is_err());
}
#[test]
fn separate_prism_evaluations_leave_the_owned_profile_unchanged() {
    let definition = with_hole();
    let before = definition.clone();
    let first = probe_planar_prism(&definition).unwrap();
    let mut other = rectangle();
    other.displacement = [1., 2., 4.];
    probe_planar_prism(&other).unwrap();
    assert_eq!(definition, before);
    assert_eq!(probe_planar_prism(&definition).unwrap(), first);
}
#[path = "prism/mesh.rs"]
mod mesh;
#[path = "prism/placement.rs"]
pub(crate) mod placement;
#[test]
fn native_topology_counts_unique_entities_including_inner_wires() {
    use crate::tests::harness::oblikovati_martensite::PrismTopologySummary;
    for (definition, expected) in [
        (
            rectangle(),
            PrismTopologySummary {
                solid: true,
                faces: 6,
                edges: 12,
                vertices: 8,
                shells: 1,
                wires: 6,
            },
        ),
        (
            with_hole(),
            PrismTopologySummary {
                solid: true,
                faces: 10,
                edges: 24,
                vertices: 16,
                shells: 1,
                wires: 12,
            },
        ),
    ] {
        let report = probe_planar_prism(&definition).unwrap();
        assert_eq!(report.topology, expected);
        assert_eq!(
            report.topology.wires,
            report.faces.iter().map(|face| face.loops).sum::<usize>()
        );
    }
}
#[path = "prism/physical.rs"]
mod physical;
#[test]
fn a_line_of_sight_finds_the_nearest_face_of_the_solid_and_misses_beside_it() {
    let snapshot = retain_planar_prism(&rectangle()).unwrap();
    let looking_down = |x: f64, y: f64| [[x, y, 100.], [0., 0., -1.]];
    let [x, y] = [0.5, 0.5];
    let (role, reach) = snapshot.face_on_line(looking_down(x, y)).unwrap().unwrap();
    assert_eq!(role, PrismFaceRole::End);
    assert!(reach > 0., "reach {reach}");
    assert_eq!(
        snapshot.face_on_line(looking_down(500., 500.)).unwrap(),
        None
    );
    let looking_up = [[x, y, -100.], [0., 0., 1.]];
    assert_eq!(
        snapshot.face_on_line(looking_up).unwrap().unwrap().0,
        PrismFaceRole::Start
    );
}

#[test]
fn a_ray_selects_only_forward_faces() {
    let snapshot = retain_planar_prism(&rectangle()).unwrap();
    let (role, reach) = snapshot
        .face_on_line([[1., 1., 1.], [0., 0., 1.]])
        .unwrap()
        .unwrap();
    assert_eq!(role, PrismFaceRole::End);
    assert_eq!(reach, 1.);
    assert_eq!(
        snapshot.face_on_line([[1., 1., 3.], [0., 0., 1.]]).unwrap(),
        None
    );
}

fn polygon_mut(loop_: &mut PrismProbeLoop) -> (&mut Vec<u64>, &mut Vec<[f64; 2]>) {
    let PrismProbeLoop::Polygon {
        edge_keys,
        vertices,
    } = loop_
    else {
        panic!("expected polygon test fixture");
    };
    (edge_keys, vertices)
}
