// SPDX-License-Identifier: GPL-2.0-only
//! Panel Gap through its panel, against the analytic places (#4405).
use super::{
    panel_gap::{COMMAND, PRIMARY_CURVES, SECONDARY_CURVES, is_shown, prompt},
    plate_tests::{Field, assert_edges, edges, entity, line_on, plate},
};
use crate::features::{
    PartFeatureKind as Kind,
    spec::InitialPanelValues,
    surfacing_slices::tool_prompt,
    test_args_fixture::{ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::featureargs::KIND_PANEL_GAP;
use serde_json::json;

/// Round sections of 10 mm and flanges of 10 mm on the two sides.
fn round_sides() -> Vec<Field> {
    vec![
        ("primarySectionMode", chosen("G1 Circular")),
        ("primarySpecify", chosen("Radius")),
        ("primaryRadius", typed("10 mm")),
        ("secondarySectionMode", chosen("G1 Circular")),
        ("secondarySpecify", chosen("Radius")),
        ("secondaryRadius", typed("10 mm")),
    ]
}

/// The walls are 2.5 mm on each side of the curve x = 3.
#[test]
fn a_centered_gap_divides_the_plate() {
    let (mut part, _) = plate();
    let line = line_on(&mut part, 3.0);
    let bodies = part.body_count();
    let mut fields = round_sides();
    fields.push((PRIMARY_CURVES, selected([&line])));
    fields.push(("gapPosition", chosen("Centre line")));
    fields.push(("closeoutFlanges", ON));
    part.panel(Kind::PanelGap, &fields);
    assert_edges(
        &mut part,
        [
            [1.75, 3.0, 0.0],
            [4.25, 3.0, 0.0],
            [2.75, 3.0, -1.0],
            [3.25, 3.0, -1.0],
            [2.75, 3.0, -2.0],
            [3.25, 3.0, -2.0],
        ],
    );
    assert_eq!(
        part.body_count(),
        bodies + 5,
        "two rolls, two flanges, a closeout"
    );
    assert_eq!(part.shown(SECONDARY_CURVES), selected([]));
    assert_eq!(part.shown("gapPosition"), chosen("Centre line"));
}

/// The first values of the panel: the gap goes to one side and the sections are G1.
#[test]
fn the_first_values_make_a_gap() {
    let (mut part, _) = plate();
    let line = line_on(&mut part, 3.0);
    let bodies = part.body_count();
    part.panel(Kind::PanelGap, &[(PRIMARY_CURVES, selected([&line]))]);
    assert_eq!(part.body_count(), bodies + 4, "two rolls and two flanges");
    assert_eq!(part.shown("primarySectionMode"), chosen("G1 Tangent"));
    assert_eq!(part.shown("primarySpecify"), chosen("Center radius"));
    assert_eq!(part.shown("trimType"), chosen("Automatic"));
}

/// Two plates that meet at x = 6 are two bodies, and each one gets its own trimmed edge.
#[test]
fn a_gap_between_two_plates_trims_the_two() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let first = part.edge([6.0, 3.0, 0.0]);
    part.add_surface(6.0, 0.0);
    let all = part.edges();
    let at_seam = |at: &[f64; 3]| (at[0] - 6.0).abs() < 1e-6 && (at[1] - 3.0).abs() < 1e-6;
    let second = all.iter().find(|(key, at)| at_seam(at) && *key != first);
    let mut fields = round_sides();
    fields.push((PRIMARY_CURVES, edges([&first])));
    fields.push((SECONDARY_CURVES, edges([&second.unwrap().0])));
    fields.push(("gapPosition", chosen("Centre line")));
    part.panel(Kind::PanelGap, &fields);
    assert_eq!(part.body_count(), 6, "two plates, two rolls, two flanges");
    assert_edges(
        &mut part,
        [
            [4.75, 3.0, 0.0],
            [7.25, 3.0, 0.0],
            [5.75, 3.0, -2.0],
            [6.25, 3.0, -2.0],
        ],
    );
}

#[test]
fn a_wrong_gap_is_refused() {
    let (mut part, edge) = plate();
    let line = line_on(&mut part, 3.0);
    let fields = |field, value| {
        let curves = (PRIMARY_CURVES, selected([&line]));
        [curves, (field, typed(value))]
    };
    let wanted = "radius 150 mm: expected 0.1 to 100 mm";
    part.assert_panel_refused(
        Kind::PanelGap,
        &fields("primaryCenterRadius", "150 mm"),
        wanted,
    );
    part.assert_panel_refused(
        Kind::PanelGap,
        &fields("gapDistance", "0 mm"),
        "gap distance 0 mm",
    );
    let base = json!({ PRIMARY_CURVES: entity(&edge) });
    let station =
        json!([{ "position": 0.0, "value": "5 mm" }, { "position": 1.0, "value": "5 mm" }]);
    for (key, value) in [
        ("gapStations", station.clone()),
        ("gapCheck", json!(true)),
        ("primaryFlange", json!({ "lengthStations": station })),
        ("secondarySection", json!({ "flip": true })),
    ] {
        part.assert_refused(KIND_PANEL_GAP, &base, key, value);
    }
}

#[test]
fn the_prompt_asks_for_the_next_curves() {
    let none = InitialPanelValues::new();
    let some = InitialPanelValues::from([(PRIMARY_CURVES.to_owned(), selected(["feature:3"]))]);
    assert_eq!(prompt(&none), "Select primary surface curves.");
    assert!(prompt(&some).starts_with("Select secondary surface curves"));
    assert_eq!(tool_prompt(COMMAND, &some), Some(prompt(&some)));
    assert!(!is_shown("primaryRangeStart", &none));
    assert!(is_shown("gapDistance", &none));
}
