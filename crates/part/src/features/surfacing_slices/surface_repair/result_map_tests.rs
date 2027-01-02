// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::mesh_tools::tests::{add_mesh, values},
    *,
};
use crate::{
    features::{
        PartFeatureKind, PartFeatureSlice,
        test_args_fixture::{Fixture, fixture, typed},
    },
    surfacing::mesh::test_sheets::sheet,
};

/// The display of the preview: the feature is in a copy of the part.
fn display(part: &Fixture, all: Vec<(&str, PanelValue)>) -> Option<ShownLocator> {
    let mut copy = part.clone_of();
    copy.panel(PartFeatureKind::EditMesh, &all);
    let evaluated = copy.eval.evaluate(&mut copy.doc).unwrap();
    let all = all
        .into_iter()
        .map(|(field, value)| (field.to_owned(), value));
    PartFeatureSlice::result_display(&copy.doc, &evaluated, None, &all.collect())
}

/// A third triangle at the middle edge of two triangles.
fn fin() -> TriangleMesh {
    let mut mesh = sheet(1, |_, _| 0.0);
    mesh.vertices.push([5.0, 5.0, 4.0]);
    mesh.triangles.push([0, 3, 4]);
    mesh
}

#[test]
fn a_check_shows_the_place_of_the_problem_and_a_repair_removes_it() {
    let mut part = fixture();
    let mesh = add_mesh(&mut part, &fin());
    let checked = display(&part, values("Repair", &[&mesh], &[])).unwrap();
    let expected = ([5.0, 5.0, 0.0], Some("Non-manifold edge".to_owned()));
    assert_eq!(checked.stations, [expected]);
    let on = PanelValue::Toggle(true);
    let repaired = display(&part, values("Repair", &[&mesh], &[("isRepaired", on)]));
    assert!(repaired.unwrap().stations.is_empty());
    let off = [("showProblems", PanelValue::Toggle(false))];
    assert_eq!(display(&part, values("Repair", &[&mesh], &off)), None);
}

#[test]
fn the_map_has_a_color_for_each_corner_of_the_result() {
    let mut part = fixture();
    let waves = sheet(6, |x, y| 0.2 * ((x * 2.0).sin() + (y * 2.0).sin()));
    let mesh = add_mesh(&mut part, &waves);
    assert_eq!(display(&part, values("Smooth", &[&mesh], &[])), None);
    let on = [
        (SHOW, PanelValue::Toggle(true)),
        ("preserveFeatures", PanelValue::Toggle(false)),
    ];
    let map = display(&part, values("Smooth", &[&mesh], &on))
        .unwrap()
        .paint;
    assert_eq!(map.triangles.len(), 72);
    let colors = || map.triangles.iter().flatten().map(|(_, color)| *color);
    let first = colors().next().unwrap();
    assert!(colors().any(|it| it != first));
    assert_eq!(map.legend.as_ref().unwrap().limits[2].1, "0.1 mm");
    let fixed = [
        &on[..],
        &[
            (AUTO_RAMP, PanelValue::Toggle(false)),
            (RAMP, typed("3 mm")),
        ],
    ]
    .concat();
    let map = display(&part, values("Smooth", &[&mesh], &fixed))
        .unwrap()
        .paint;
    assert_eq!(map.legend.unwrap().limits[0].1, "3 mm");
}

#[test]
fn a_ramp_in_the_acceptable_zone_gives_no_map() {
    assert!(MapRamp::of_sizes(0.1, 0.1).is_err());
}
