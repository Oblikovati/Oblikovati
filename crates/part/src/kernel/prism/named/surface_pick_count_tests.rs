// SPDX-License-Identifier: GPL-2.0-only
//! A pick makes an exact intersection only for the faces near the view line (#4482).
use super::*;
use crate::features::test_args_fixture::{
    Fixture, fixture,
    topology_name_tests::{mesh_part, sheet},
};

const CELLS: usize = 60;
const ALL: [f64; 2] = [0.0, f64::INFINITY];

/// Give the one body of `part` with its owner to `read`.
fn with_body<T>(part: &mut Fixture, read: impl Fn(&NamedSolid, Owner<'_>) -> T) -> T {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let owner: Owner<'_> = (evaluated.scope(), evaluated.document_guid());
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    read(body, owner)
}

type Owner<'a> = (&'a DocumentEditHistory, DocumentGuid);

/// The answer of an exact intersection with each face.
fn of_all_faces(
    body: &NamedSolid,
    owner: Owner<'_>,
    line: [[f64; 3]; 2],
) -> Option<NamedSurfaceHit> {
    let sight = super::super::snapshot::sight_line(line[0], line[1]).unwrap();
    let mut best: Option<NamedSurfaceHit> = None;
    for key in body.face_reference_keys(owner.0, owner.1).unwrap() {
        let face = body.native_face(owner.0, owner.1, &key).unwrap();
        let hit = face_hit(face, &sight, ALL, &key).unwrap();
        if let Some(hit) = hit.filter(|hit| hit.is_nearer(best.as_ref())) {
            best = Some(hit);
        }
    }
    best
}

#[test]
fn a_pick_of_a_mesh_intersects_only_the_near_triangles() {
    let mut part = mesh_part(&sheet(CELLS, 0.0, |_, _| false));
    with_body(&mut part, |body, owner| {
        assert_eq!(
            body.face_reference_keys(owner.0, owner.1).unwrap().len(),
            2 * CELLS * CELLS
        );
        // Inside a triangle, on a side, and on a corner where six triangles meet.
        for (at, most) in [([30.7, 20.2], 2), ([30.5, 20.5], 2), ([30.0, 20.0], 8)] {
            let line = [[at[0], at[1], 10.0], [0.0, 0.0, -1.0]];
            let (hit, tests) = body.counted_surface_hit(owner, line, ALL).unwrap();
            assert!(
                hit.is_some() && tests <= most,
                "{at:?}: {tests} intersections"
            );
        }
        let beside = [[-5.0, 20.0, 10.0], [0.0, 0.0, -1.0]];
        assert_eq!(
            body.counted_surface_hit(owner, beside, ALL).unwrap(),
            (None, 0)
        );
    });
}

#[test]
fn the_answer_is_that_of_all_triangles_also_on_a_side_and_a_corner() {
    let mut part = mesh_part(&sheet(6, 0.0, |_, _| false));
    with_body(&mut part, |body, owner| {
        for (x, y) in [
            (2.7, 3.2),
            (2.5, 3.5),
            (2.0, 3.0),
            (0.0, 0.0),
            (6.0, 2.5),
            (6.1, 2.5),
        ] {
            for direction in [[0.0, 0.0, -1.0], [0.6, 0.0, -0.8], [0.0, 1.0, 0.0]] {
                let [dx, dy, dz] = direction;
                let line = [[x - 5.0 * dx, y - 5.0 * dy, -5.0 * dz], direction];
                let found = body.counted_surface_hit(owner, line, ALL).unwrap().0;
                assert_eq!(found, of_all_faces(body, owner, line), "{line:?}");
            }
        }
    });
}

#[test]
fn a_pick_of_a_box_has_the_lower_key_on_an_edge_of_two_faces() {
    // The box goes from (1, 0, 0) to (2, 1, 2).
    let corner: [f64; 3] = [2.0, 1.0, 2.0];
    let mut part = fixture();
    part.add_box();
    with_body(&mut part, |body, owner| {
        for line in [
            [[corner[0], corner[1] - 0.5, 9.0], [0.0, 0.0, -1.0]],
            [[corner[0] - 0.5, corner[1] - 0.5, 9.0], [0.0, 0.0, -1.0]],
            [corner.map(|part| part + 3.0), [-1.0, -1.0, -1.0]],
        ] {
            let found = body.counted_surface_hit(owner, line, ALL).unwrap().0;
            assert_eq!(found, of_all_faces(body, owner, line), "{line:?}");
            assert!(found.is_some(), "{line:?}");
        }
    });
}
