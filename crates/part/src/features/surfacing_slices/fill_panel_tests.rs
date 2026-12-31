// SPDX-License-Identifier: GPL-2.0-only
//! Each edge of a fill keeps its own continuity (#4405).
use super::*;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, ON, chosen, fixture},
};

/// Four flat surfaces around a square opening, in the order east, north, west, south.
fn ring(part: &mut Fixture) -> PanelValue {
    let turn = |[x, y]: [f64; 2], quarter: usize| match quarter {
        0 => [x, y, 0.0],
        1 => [-y, x, 0.0],
        2 => [-x, -y, 0.0],
        _ => [y, -x, 0.0],
    };
    let mut keys = Vec::new();
    for quarter in 0..4 {
        let row = |x: f64| [[x, -x], [x, x]].map(|at| turn(at, quarter));
        part.add("networkSurface", json!({ "uCurves": [row(1.0), row(3.0)] }));
        let id = part.doc.features().features().last().unwrap().id().0;
        keys.push(format!("body:{id}"));
    }
    PanelValue::Selection(keys)
}

#[test]
fn an_edge_can_have_another_continuity_than_the_others() {
    let mut part = fixture();
    let around = ring(&mut part);
    let values = [
        ("surfaces", around),
        (PER_EDGE, ON),
        (EDGES[1], chosen("G0")),
        (EDGES[2], chosen("G2")),
    ];
    part.panel(Kind::FillSurface, &values);
    let names = EDGES.iter().take(4).map(|edge| part.shown(edge));
    let expected = ["G1", "G0", "G2", "G1"].map(chosen);
    assert_eq!(names.collect::<Vec<_>>(), expected);
    assert_eq!(part.shown(PER_EDGE), ON);
    part.assert_panel_shows_all_inputs();
}

#[test]
fn one_continuity_is_for_all_edges() {
    let mut part = fixture();
    let around = ring(&mut part);
    let values = [("surfaces", around), ("continuity", chosen("G2"))];
    part.panel(Kind::FillSurface, &values);
    assert_eq!(part.shown("continuity"), chosen("G2"));
    assert_eq!(part.shown(PER_EDGE), PanelValue::Toggle(false));
}

#[test]
fn the_list_of_continuities_has_one_name_for_each_surface() {
    let mut part = fixture();
    let around = ring(&mut part);
    part.panel(Kind::FillSurface, &[("surfaces", around)]);
    let PanelValue::Selection(keys) = part.shown("surfaces") else {
        unreachable!("the field is a selection");
    };
    let args = json!({ "sides": 4, "surfaceKeys": keys, "boundaryContinuities": ["g0"] });
    let error = part.try_add(KIND_FILL_SURFACE, args).unwrap_err();
    assert!(error.contains("one for each surface"), "{error}");
}

#[test]
fn the_panel_shows_one_field_for_each_selected_surface() {
    let picks = PanelValue::Selection(vec!["a".into(), "b".into(), "c".into()]);
    let values = panel_map([("surfaces", picks), (PER_EDGE, ON)]);
    let shown = ["continuity", EDGES[0], EDGES[2], EDGES[3]].map(|id| is_shown(id, &values));
    assert_eq!(shown, [false, true, true, false]);
}
