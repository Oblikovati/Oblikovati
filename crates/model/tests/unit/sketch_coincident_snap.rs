// SPDX-License-Identifier: GPL-2.0-only
use crate::parameter::ParameterCollection;
use crate::sketch::{
    DistanceMeasure, LineContactSide, PlanarConstraint, Sketch2D, SketchConstraintId,
    SketchEntityId,
};
use crate::units::UnitsOfMeasure;
use oblikovati_api::types::MODEL_PARAM;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

fn pt(sketch: &mut Sketch2D, id: u64, pos: [f64; 2]) -> SketchEntityId {
    let entity = SketchEntityId(id);
    sketch.add_point(entity, pos).unwrap();
    entity
}

fn add_coincident(sketch: &mut Sketch2D, cid: u64, a: u64, b: u64) {
    sketch
        .add_constraint(
            SketchConstraintId(cid),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(a), SketchEntityId(b)],
            },
        )
        .unwrap();
}

#[test]
fn coincident_solver_noise_snaps_to_lowest_identity_root() {
    let mut sketch = Sketch2D::default();
    let root = pt(&mut sketch, 28, [2.8, -2.6391]);
    let other = pt(&mut sketch, 56, [2.8, -2.6391]);
    add_coincident(&mut sketch, 1, 56, 28);

    // Simulate ~2.5e-13 solver residual between coincident endpoints.
    let candidate = sketch
        .candidate_values(&[
            2.800_000_062_114_695_4,
            -2.639_100_000_009_42,
            2.800_000_062_114_948,
            -2.639_100_000_009_483,
        ])
        .unwrap();

    let p_root = candidate.point(root).unwrap().position;
    let p_other = candidate.point(other).unwrap().position;
    assert_eq!(
        p_root.map(f64::to_bits),
        [2.800_000_062_114_695_4_f64, -2.639_100_000_009_42_f64].map(f64::to_bits)
    );
    assert_eq!(p_other.map(f64::to_bits), p_root.map(f64::to_bits));
}

#[test]
fn coincident_genuine_gap_is_left_unchanged() {
    let mut sketch = Sketch2D::default();
    let root = pt(&mut sketch, 1, [0.0, 0.0]);
    let other = pt(&mut sketch, 2, [0.0, 0.0]);
    add_coincident(&mut sketch, 1, 1, 2);

    // 1e-6 exceeds the 1e-9 relative solver noise tolerance and must not be snapped.
    let candidate = sketch.candidate_values(&[0.0, 0.0, 1e-6, 0.0]).unwrap();
    assert_eq!(candidate.point(root).unwrap().position, [0.0, 0.0]);
    assert_eq!(candidate.point(other).unwrap().position, [1e-6, 0.0]);
}

#[test]
fn unrelated_nearby_points_are_never_merged() {
    let mut sketch = Sketch2D::default();
    let a = pt(&mut sketch, 1, [1.0, 2.0]);
    let b = pt(&mut sketch, 2, [1.0, 2.0]);

    let noisy_x = 1.0 + 1e-13;
    let candidate = sketch.candidate_values(&[1.0, 2.0, noisy_x, 2.0]).unwrap();
    assert_eq!(candidate.point(a).unwrap().position, [1.0, 2.0]);
    assert_eq!(
        candidate.point(b).unwrap().position[0].to_bits(),
        noisy_x.to_bits()
    );
}

#[test]
fn transitive_coincident_group_of_three_snaps_to_lowest_identity_root() {
    let mut sketch = Sketch2D::default();
    let p5 = pt(&mut sketch, 5, [3.0, 4.0]);
    let p2 = pt(&mut sketch, 2, [3.0, 4.0]);
    let p9 = pt(&mut sketch, 9, [3.0, 4.0]);
    // Transitive chain: 5 == 9 and 9 == 2 -> lowest-identity root is 2.
    add_coincident(&mut sketch, 1, 5, 9);
    add_coincident(&mut sketch, 2, 9, 2);

    let root_pos = [3.000_000_000_000_1, 4.000_000_000_000_2];
    let candidate = sketch
        .candidate_values(&[
            root_pos[0] + 2e-13,
            root_pos[1] - 1e-13,
            root_pos[0],
            root_pos[1],
            root_pos[0] - 3e-13,
            root_pos[1] + 2e-13,
        ])
        .unwrap();

    let expected = root_pos.map(f64::to_bits);
    assert_eq!(
        candidate.point(p2).unwrap().position.map(f64::to_bits),
        expected
    );
    assert_eq!(
        candidate.point(p5).unwrap().position.map(f64::to_bits),
        expected
    );
    assert_eq!(
        candidate.point(p9).unwrap().position.map(f64::to_bits),
        expected
    );
}

#[test]
fn solved_tangent_arc_and_line_loop_has_bit_identical_coincident_endpoints() {
    // Reproduces issue #4209: closed 8-curve loop (2 lines, 4 corner arcs, 2 large arcs)
    // fully constrained to DOF 0 with coincident arc/line endpoints (coordinates in cm).
    let mut sketch = Sketch2D::default();
    let origin = pt(&mut sketch, 27, [0.0, 0.0]);
    sketch
        .add_constraint(
            SketchConstraintId(100),
            PlanarConstraint::Fix {
                point: origin,
                position: [0.0, 0.0],
            },
        )
        .unwrap();

    // Right and left vertical lines.
    let p28 = pt(&mut sketch, 28, [2.8, -2.6391]);
    let p29 = pt(&mut sketch, 29, [2.8, 2.6391]);
    let l30 = SketchEntityId(30);
    sketch.add_line(l30, [p28, p29]).unwrap();

    let p31 = pt(&mut sketch, 31, [-2.8, 2.6391]);
    let p32 = pt(&mut sketch, 32, [-2.8, -2.6391]);
    let l33 = SketchEntityId(33);
    sketch.add_line(l33, [p31, p32]).unwrap();

    // Six CCW arcs: two large top/bottom arcs (R=4.31 cm) and four corner arcs (R=2.0 cm).
    let add_ccw_arc = |s: &mut Sketch2D,
                       cid: u64,
                       sid: u64,
                       eid: u64,
                       aid: u64,
                       c: [f64; 2],
                       st: [f64; 2],
                       en: [f64; 2]| {
        let cp = pt(s, cid, c);
        let sp = pt(s, sid, st);
        let ep = pt(s, eid, en);
        let arc = SketchEntityId(aid);
        s.add_arc(arc, cp, [sp, ep], true).unwrap();
        arc
    };
    let a37 = add_ccw_arc(
        &mut sketch,
        34,
        35,
        36,
        37,
        [0.0, 0.0],
        [2.65, 3.3991],
        [-2.65, 3.3991],
    );
    let a41 = add_ccw_arc(
        &mut sketch,
        38,
        39,
        40,
        41,
        [0.0, 0.0],
        [-2.65, -3.3991],
        [2.65, -3.3991],
    );
    let a45 = add_ccw_arc(
        &mut sketch,
        42,
        43,
        44,
        45,
        [0.8, 2.6391],
        [2.8, 2.6391],
        [2.65, 3.3991],
    );
    let a49 = add_ccw_arc(
        &mut sketch,
        46,
        47,
        48,
        49,
        [-0.8, 2.6391],
        [-2.65, 3.3991],
        [-2.8, 2.6391],
    );
    let a53 = add_ccw_arc(
        &mut sketch,
        50,
        51,
        52,
        53,
        [-0.8, -2.6391],
        [-2.8, -2.6391],
        [-2.65, -3.3991],
    );
    let a57 = add_ccw_arc(
        &mut sketch,
        54,
        55,
        56,
        57,
        [0.8, -2.6391],
        [2.65, -3.3991],
        [2.8, -2.6391],
    );

    let coincident_pairs = [
        (34, 27),
        (38, 27),
        (29, 43),
        (44, 35),
        (36, 47),
        (48, 31),
        (32, 51),
        (52, 39),
        (40, 55),
        (56, 28),
    ];
    let mut next_cid = 1_u64;
    for (a, b) in coincident_pairs {
        add_coincident(&mut sketch, next_cid, a, b);
        next_cid += 1;
    }
    for curves in [[a45, a49], [a45, a53], [a45, a57], [a37, a41]] {
        sketch
            .add_constraint(
                SketchConstraintId(next_cid),
                PlanarConstraint::EqualRadius { curves },
            )
            .unwrap();
        next_cid += 1;
    }
    for (line, curve) in [(l30, a45), (l33, a49)] {
        sketch
            .add_constraint(
                SketchConstraintId(next_cid),
                PlanarConstraint::LineTangent {
                    line,
                    curve,
                    side: LineContactSide::Left,
                },
            )
            .unwrap();
        next_cid += 1;
    }
    for pair in [[32, 50], [28, 54], [29, 31]] {
        sketch
            .add_constraint(
                SketchConstraintId(next_cid),
                PlanarConstraint::Horizontal {
                    points: [SketchEntityId(pair[0]), SketchEntityId(pair[1])],
                },
            )
            .unwrap();
        next_cid += 1;
    }

    let mut params = ParameterCollection::new(UnitsOfMeasure::default());
    let mut add_length = |id: u64, name: &str, expr: &str| -> u64 {
        params
            .insert_expression(id, name, MODEL_PARAM, expr)
            .unwrap();
        id
    };
    let p_r_large = add_length(1, "d0", "43.1 mm");
    let p_r_corner = add_length(2, "d1", "20 mm");
    let p_diag_top = add_length(3, "d2", "38.477070 mm");
    let p_diag_bot = add_length(4, "d3", "38.477070 mm");
    let p_width = add_length(5, "d4", "56 mm");
    let p_height = add_length(6, "d5", "52.782 mm");

    for rel in [
        PlanarConstraint::Radius {
            curve: a37,
            parameter: p_r_large,
        },
        PlanarConstraint::Radius {
            curve: a45,
            parameter: p_r_corner,
        },
        PlanarConstraint::Distance {
            points: [SketchEntityId(27), SketchEntityId(29)],
            parameter: p_diag_top,
            measure: DistanceMeasure::Aligned,
        },
        PlanarConstraint::Distance {
            points: [SketchEntityId(27), SketchEntityId(28)],
            parameter: p_diag_bot,
            measure: DistanceMeasure::Aligned,
        },
        PlanarConstraint::Distance {
            points: [SketchEntityId(29), SketchEntityId(31)],
            parameter: p_width,
            measure: DistanceMeasure::Aligned,
        },
        PlanarConstraint::Distance {
            points: [SketchEntityId(29), SketchEntityId(28)],
            parameter: p_height,
            measure: DistanceMeasure::Aligned,
        },
    ] {
        sketch
            .add_constraint(SketchConstraintId(next_cid), rel)
            .unwrap();
        next_cid += 1;
    }

    let outcome = sketch
        .solve(&params, SolveOptions::default(), || false)
        .unwrap();
    assert_eq!(
        outcome.numerical().termination,
        SolveTermination::Converged,
        "expected tangent-arc loop to converge"
    );
    let solved = outcome.into_candidate();
    for (a, b) in coincident_pairs {
        let pa = solved.point(SketchEntityId(a)).unwrap().position;
        let pb = solved.point(SketchEntityId(b)).unwrap().position;
        assert_eq!(
            pa.map(f64::to_bits),
            pb.map(f64::to_bits),
            "coincident pair ({a}, {b}) must be bit-identical after solve: {pa:?} vs {pb:?}"
        );
    }
}
