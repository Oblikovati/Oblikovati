// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbo::profile_extrusion::{ProfilePlane, ProfileVertex};

#[test]
fn pair_unavailable_reason_resolves_sketch_entity_ids_and_join_position() {
    let profile = SketchProfile {
        plane: ProfilePlane::world_xy(),
        vertices: vec![
            ProfileVertex {
                id: ProfileVertexId(1),
                point: [0.275, -2.2205024],
            },
            ProfileVertex {
                id: ProfileVertexId(2),
                point: [1.85, 0.6],
            },
            ProfileVertex {
                id: ProfileVertexId(3),
                point: [-0.275, -2.2205024],
            },
        ],
        curves: vec![
            ProfileCurve::Arc {
                id: ProfileCurveId(41),
                start: ProfileVertexId(1),
                end: ProfileVertexId(2),
                center: [1.85, -1.25],
                sense: ArcSense::CounterClockwise,
            },
            ProfileCurve::Line {
                id: ProfileCurveId(42),
                start: ProfileVertexId(3),
                end: ProfileVertexId(1),
            },
        ],
    };
    // Arc 41 sweeps 238.36 deg -> 3 quarter-turn pieces (RegionSourceId 1..=3); Line 42 is piece 4.
    let reason = "Joins: PairUnavailable { sources: [RegionSourceId(1), RegionSourceId(4)] }";
    let (curves, position) = resolve_unavailable_pair(&profile, None, reason)
        .expect("should map RegionSourceId pair back to sketch entity IDs");
    assert_eq!(curves, [ProfileCurveId(41), ProfileCurveId(42)]);
    assert_eq!(position, Some([0.275, -2.2205024]));
    let msg = format_pair_message(
        "join pair unavailable",
        SketchEntityId(curves[0].0),
        SketchEntityId(curves[1].0),
        position,
    );
    assert!(msg.contains("SketchEntityId(41)") && msg.contains("SketchEntityId(42)"));
    assert!(msg.contains("0.275000, -2.220502"));
}
