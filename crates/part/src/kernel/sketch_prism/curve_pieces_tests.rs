// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbo::profile_extrusion::{
    ProfileCurve, ProfilePlane, ProfileVertex, ProfileVertexId,
};

fn vertex(id: u64, point: [f64; 2]) -> ProfileVertex {
    let id = ProfileVertexId(id);
    ProfileVertex { id, point }
}

fn line(id: u64, start: u64, end: u64) -> ProfileCurve {
    ProfileCurve::Line {
        id: ProfileCurveId(id),
        start: ProfileVertexId(start),
        end: ProfileVertexId(end),
    }
}

/// The second line lies on one half of the first line.
#[test]
fn a_common_piece_belongs_to_the_first_curve() {
    let profile = SketchProfile {
        plane: ProfilePlane {
            origin: [0.0; 3],
            x_direction: [1.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        vertices: vec![
            vertex(1, [0.0, 0.0]),
            vertex(2, [2.0, 0.0]),
            vertex(3, [1.0, 0.0]),
        ],
        curves: vec![line(7, 1, 2), line(8, 3, 2)],
    };
    let split = SplitCurves::new(&profile).unwrap();
    assert_eq!((split.edges.extent(), split.pieces.len()), (2, 3));
    for number in 1..=2 {
        let edge = split.edges.find_key(number).unwrap();
        assert_eq!(split.curve_of(edge), Some(ProfileCurveId(7)));
    }
    assert_eq!(split.curve_of(&Shape::default()), None);
}
