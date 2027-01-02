// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::mesh_tools::tests::{add_mesh, newest_mesh, values},
    *,
};
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{chosen, fixture, typed},
    },
    surfacing::mesh::test_sheets::sheet,
};

/// 128 triangles in one plane, thus two triangles have the same shape.
#[test]
fn each_mode_has_its_limit() {
    for (more, expected) in [
        (vec![], 2),
        (vec![("maxDeviation", typed("0.2 mm"))], 2),
        (
            vec![("reduceMode", chosen(FRACTION)), ("percent", typed("25"))],
            32,
        ),
        (
            vec![("reduceMode", chosen(COUNT)), ("triangles", typed("20"))],
            20,
        ),
    ] {
        let mut part = fixture();
        let mesh = add_mesh(&mut part, &sheet(8, |_, _| 0.0));
        part.panel(Kind::EditMesh, &values("Reduce", &[&mesh], &more));
        let count = newest_mesh(&mut part).triangles.len();
        assert!(
            count <= expected && count * 2 > expected,
            "{more:?}: {count}"
        );
    }
}

#[test]
fn the_deviation_is_a_limit_for_the_fraction_too() {
    let mut part = fixture();
    let waves = sheet(12, |x, y| (x * 0.9).sin() * (y * 0.9).cos());
    let mesh = add_mesh(&mut part, &waves);
    let fraction = [("reduceMode", chosen(FRACTION)), ("percent", typed("5"))];
    part.panel(Kind::EditMesh, &values("Reduce", &[&mesh], &fraction));
    let reduced = newest_mesh(&mut part);
    assert!(mesh_deviation(&waves, &reduced) <= 0.005 + 1e-6);
    let wrong = [("reduceMode", chosen(FRACTION)), ("percent", typed("100"))];
    let refused = values("Reduce", &[&mesh], &wrong);
    part.assert_panel_refused(Kind::EditMesh, &refused, "1 to 99");
}

#[test]
fn a_typed_number_selects_its_mode_and_the_panel_shows_the_limit_again() {
    let mut values = InitialPanelValues::new();
    follow_edit(TRIANGLES, &mut values);
    assert!(is_shown(TRIANGLES, &values) && !is_shown(DEVIATION, &values));
    follow_edit(PERCENT, &mut values);
    assert!(is_shown(PERCENT, &values) && is_shown(DEVIATION, &values));
    assert_eq!(shown((40, 0.0), 0)[MODE], mode(COUNT));
    assert_eq!(shown((0, 0.01), 0)[MODE], mode(CHORDAL));
    assert_eq!(shown((0, 0.01), 30)[PERCENT], number(30.0));
}

#[test]
fn the_rows_tell_the_size_and_the_deviation() {
    let lines = result_lines(
        &sheet(2, |_, _| 0.0),
        &MeasuredMesh {
            mesh: sheet(1, |_, _| 0.01),
            deviation: None,
        },
    );
    let expected = [
        "Num Triangles: 2",
        "Num Vertices: 4",
        "Deviation: 0.1000 mm",
    ];
    assert_eq!(lines, expected);
}

#[test]
fn the_settings_of_the_map_are_available_only_with_the_map() {
    let mut values = InitialPanelValues::new();
    assert!(disabled(&values).contains(&result_map::RAMP));
    values.insert(result_map::SHOW.into(), PanelValue::Toggle(true));
    assert_eq!(disabled(&values).len(), RESULTS);
}

/// A size without a link did not follow its parameter, and each add built the feature two times.
#[test]
fn the_deviation_follows_its_parameter_and_the_panel_shows_the_name() {
    let mut part = fixture();
    part.doc.add_user_parameter("gap", "0.2 mm").unwrap();
    let waves = sheet(12, |x, y| (x * 0.9).sin() * (y * 0.9).cos());
    let mesh = add_mesh(&mut part, &waves);
    let limit = [("maxDeviation", typed("gap"))];
    part.panel(Kind::EditMesh, &values("Reduce", &[&mesh], &limit));
    assert_eq!(part.shown(DEVIATION), typed("gap"));
    let fine = newest_mesh(&mut part).triangles.len();
    part.doc.set_parameter_expression("gap", "4 mm").unwrap();
    let coarse = newest_mesh(&mut part).triangles.len();
    assert!(coarse < fine, "{coarse} of {fine} triangles");
}
