// SPDX-License-Identifier: GPL-2.0-only
//! The three setback distances of a corner in the Fillet panel (#4405).
use crate::{
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
    },
    kernel::body_queries::hex_key,
};

/// The reference of the corner of the box at (1, 0, 2) cm.
fn corner(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let is_there = |key: &Vec<u8>| {
        let point = body.resolve_topology_point(scope, guid, key);
        point.is_ok_and(|at| (at[0] - 1.0).hypot(at[1]).hypot(at[2] - 2.0) < 1e-4)
    };
    let keys = body.subentity_reference_keys(scope, guid).unwrap();
    let found = keys.into_iter().find(is_there);
    format!("vertex:{}", hex_key(&found.expect("a vertex at (1, 0, 2)")))
}

fn with_minimal_setback() -> Fixture {
    let mut part = fixture();
    part.add_box();
    let middles = [[1.0, 0.0, 1.0], [1.5, 0.0, 2.0], [1.0, 0.5, 2.0]];
    let [a, b, c] = middles.map(|at| format!("edge:{}", part.edge(at)));
    let vertex = corner(&mut part);
    let values = [
        ("edges", selected([&a, &b, &c])),
        ("radius", typed("2 mm")),
        ("type", chosen("Corner Setback")),
        ("setback_vertex", selected([&vertex])),
        ("setback_minimal", ON),
        ("chain", OFF),
    ];
    part.panel(Kind::Fillet, &values);
    part
}

/// The three fields had the parameter of the radius, thus a change of one field changed the other
/// two fields and the radius.
#[test]
fn a_distance_after_minimal_does_not_change_the_other_distances() {
    let mut part = with_minimal_setback();
    let id = part.doc.features().features().last().unwrap().id();
    let changes = [
        ("setback_minimal".to_owned(), OFF),
        ("setback_edge_1".to_owned(), typed("3 mm")),
    ];
    let edited =
        PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &changes.into());
    assert_eq!(edited, Ok(true));
    let fields = [
        "setback_edge_1",
        "setback_edge_2",
        "setback_edge_3",
        "radius",
    ];
    let sizes = ["3 mm", "2 mm", "2 mm", "2 mm"];
    assert_eq!(fields.map(|field| part.shown(field)), sizes.map(typed));
}
