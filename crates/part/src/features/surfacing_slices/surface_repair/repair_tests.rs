// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// Two triangles side by side, and a fin on their common side.
fn fin() -> TriangleMesh {
    TriangleMesh {
        vertices: vec![
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.5, 0.5, 1.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3], [0, 2, 4]],
    }
}

fn lines(only_check: bool) -> Vec<String> {
    let inputs = MeshToolInputs {
        only_check,
        ..MeshToolInputs::default()
    };
    result_lines(&fin(), &inputs)
}

#[test]
fn a_check_tells_the_problems_and_a_repair_tells_what_it_did() {
    let checked = lines(true);
    assert_eq!(checked[0], "Number of triangles: 3");
    assert!(checked.contains(&"Manifold: No".into()), "{checked:?}");
    assert!(checked.contains(&"Non-manifold edges: 1".into()));
    let repaired = lines(false);
    assert!(repaired.contains(&"Manifold: Yes".into()), "{repaired:?}");
    assert!(repaired.contains(&"Non-manifold edges: 1 repaired".into()));
}

#[test]
fn a_problem_that_stays_has_its_number() {
    let line = |counts| problem_line("Folded edges", counts, false);
    assert_eq!(line([2, 1]).unwrap(), "Folded edges: 1 not repaired");
    assert_eq!(line([0, 0]), None);
}

#[test]
fn the_buttons_select_the_stage() {
    let mut values = InitialPanelValues::new();
    for (id, is_done) in [("repair", true), ("check", false)] {
        let button = ROWS.iter().find_map(|row| match row {
            FieldBlueprint::Button { id: own, press, .. } if *own == id => Some(press),
            _ => None,
        });
        button.expect("a button")(&mut values);
        assert_eq!(is_repaired(&values), is_done);
    }
}
