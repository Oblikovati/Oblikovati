// SPDX-License-Identifier: GPL-2.0-only
//! Tools on the cages of several bodies (#4405).
use super::*;

/// Two sheets of 2 x 2 faces, 1 cm from each other.
fn sheets() -> [SubdCage; 2] {
    let sheet = SubdCage::plane_grid(2, 2, 2.0, 2.0).unwrap();
    let mut other = sheet.clone();
    other.vertices.iter_mut().for_each(|at| at[0] += 3.0);
    [sheet, other]
}

fn using(tool: CageTool) -> CageToolUse {
    CageToolUse {
        tool,
        picks_loops: false,
        piece: None,
    }
}

/// The number of the edge with its middle at `at`.
fn edge_at(cage: &SubdCage, at: [f64; 3]) -> usize {
    (0..)
        .find(|number| {
            let [a, b] = cage.edges_numbered(&[*number]).unwrap()[0];
            crate::vec3::lerp(cage.vertices[a], cage.vertices[b], 0.5) == at
        })
        .unwrap()
}

#[test]
fn a_bridge_reads_the_edges_of_two_bodies() {
    let cages = sheets();
    let sides = [(0, 1.0), (1, 2.0)].map(|(body, x)| {
        let edges = [-0.5, 0.5].map(|y| [body, edge_at(&cages[body], [x, y, 0.0])]);
        edges.to_vec()
    });
    let made = using(CageTool::BridgeEdges {
        sides,
        rows: 1,
        form: BridgeForm::default(),
    });
    let made = made.changed(&cages, &CageTargets::default()).unwrap();
    assert_eq!((made.faces.len(), made.pieces().len()), (10, 1));
}

#[test]
fn one_piece_of_the_result_is_a_body() {
    let cages = sheets();
    let line = [-0.5, 0.5].map(|x| [0, edge_at(&cages[0], [x, 0.0, 0.0])]);
    let whole = using(CageTool::Unweld {
        edges: vec![line[0]],
    });
    // One edge from the border to the middle opens a slit.
    assert_eq!(
        whole
            .changed(&cages[..1], &CageTargets::default())
            .unwrap()
            .pieces()
            .len(),
        1
    );
    let mut part = CageToolUse {
        picks_loops: true,
        piece: Some(1),
        ..whole
    };
    assert_eq!(
        part.changed(&cages[..1], &CageTargets::default())
            .unwrap()
            .faces
            .len(),
        2
    );
    part.piece = Some(2);
    let reason = part
        .changed(&cages[..1], &CageTargets::default())
        .unwrap_err()
        .to_string();
    assert!(reason.contains("piece 2, expected less than 2"), "{reason}");
}

#[test]
fn faces_of_the_second_body_come_after_those_of_the_first() {
    let faces = vec![[1, 0], [1, 1]];
    let made = using(CageTool::Extract {
        faces: faces.clone(),
    });
    let made = made.changed(&sheets(), &CageTargets::default()).unwrap();
    assert!(made.vertices.iter().all(|at| at[0] >= 2.0));
    let wrong = using(CageTool::Delete {
        faces: vec![[1, 4]],
    });
    assert!(wrong.changed(&sheets(), &CageTargets::default()).is_err());
    let wrong = using(CageTool::Delete {
        faces: vec![[2, 0]],
    });
    assert!(wrong.changed(&sheets(), &CageTargets::default()).is_err());
}

#[test]
fn a_crease_keeps_the_other_creases() {
    let [mut sheet, _] = sheets();
    sheet.edge_creases.insert((0, 1), 0.5);
    let edges = vec![[0, edge_at(&sheet, [0.0, 0.5, 0.0])]];
    let made = using(CageTool::Crease {
        edges,
        sharpness: 1.0,
    });
    let made = made.changed(&[sheet], &CageTargets::default()).unwrap();
    assert_eq!(made.edge_creases.len(), 2);
}
