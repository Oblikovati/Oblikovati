// SPDX-License-Identifier: GPL-2.0-only
//! The planes of a group of cross sections (#4405).
use super::*;

const BOX: [[f64; 3]; 2] = [[-5.0, 0.0, 0.0], [5.0, 4.0, 1.0]];

fn read(text: &str, dimension: Dimension) -> Result<f64, String> {
    let (number, unit) = text.split_once(' ').ok_or("expected a unit")?;
    let number: f64 = number.parse().map_err(|_| format!("{text:?}"))?;
    match (unit, dimension) {
        ("mm", Dimension::Length) => Ok(number / 10.0),
        ("deg", Dimension::Angle) => Ok(number.to_radians()),
        _ => Err(format!("{text:?}: expected {dimension:?}")),
    }
}

fn group() -> SectionGroup {
    SectionGroup::named("G".into(), Vec::new())
}

fn places(group: &SectionGroup, axis: usize) -> Vec<f64> {
    let planes = group.planes(BOX, &read).unwrap();
    let own = planes.iter().filter(|[_, normal]| normal[axis] == 1.0);
    own.map(|[origin, _]| origin[axis]).collect()
}

#[test]
fn each_axis_has_its_own_step_inside_the_box() {
    let mut group = group();
    group.axes[0].step = "20 mm".into();
    group.axes[1].enabled = true;
    group.axes[1].step = "10 mm".into();
    assert_eq!(places(&group, 0), [-4.0, -2.0, 0.0, 2.0, 4.0]);
    assert_eq!(places(&group, 1), [1.0, 2.0, 3.0], "no plane at a side");
    assert!(places(&group, 2).is_empty());
}

#[test]
fn a_typed_range_replaces_the_box() {
    let mut group = group();
    group.axes[0] = AxisSections {
        enabled: true,
        step: "10 mm".into(),
        automatic: false,
        start: "-25 mm".into(),
        end: "-5 mm".into(),
    };
    assert_eq!(places(&group, 0), [-2.5, -1.5, -0.5]);
    group.axes[0].end = "-30 mm".into();
    assert!(group.planes(BOX, &read).unwrap_err().contains("range"));
}

#[test]
fn a_wrong_step_is_named() {
    let mut group = group();
    for step in ["0 mm", "0.001 mm", "x mm"] {
        group.axes[0].step = step.into();
        let cause = group.planes(BOX, &read).unwrap_err();
        assert!(cause.starts_with("X Sections: "), "{cause}");
    }
}

#[test]
fn radial_planes_share_the_axis_and_no_plane_comes_back() {
    let mut group = group();
    group.axes[0].enabled = false;
    group.radial.enabled = true;
    group.radial.origin[0] = "10 mm".into();
    let planes = group.planes(BOX, &read).unwrap();
    assert_eq!(planes.len(), 6, "a full turn of 30 degrees has 6 planes");
    for [origin, normal] in planes {
        assert_eq!(origin, [1.0, 0.0, 0.0]);
        assert_eq!(normal[2], 0.0);
        assert!((Vec3::norm(normal) - 1.0).abs() < 1e-12);
    }
}

#[test]
fn a_second_pick_takes_the_plane_away() {
    let mut group = group();
    group.axes[0].enabled = false;
    let plane = [[0.0, 0.0, 2.0], [0.0, 0.0, 1.0]];
    group.pick(plane);
    assert_eq!(group.planes(BOX, &read).unwrap(), [plane]);
    group.pick(plane);
    assert!(group.planes(BOX, &read).unwrap().is_empty());
}

#[test]
fn the_text_of_the_document_keeps_each_value() {
    let mut first = group();
    first.pick([[1.0, 2.0, 3.0], [0.0, 1.0, 0.0]]);
    first.curvature_scale = "2".into();
    let groups = vec![first, SectionGroup::named("H".into(), vec!["4f".into()])];
    let text = text_of_groups(&groups).unwrap().unwrap();
    assert_eq!(read_groups(&text).unwrap(), groups);
    assert_eq!(text_of_groups(&[]).unwrap(), None);
    assert!(read_groups("{").is_err());
}

#[test]
fn names_are_unique() {
    let mut groups = vec![group(), group()];
    assert!(check_names(&groups).unwrap_err().contains("\"G\""));
    groups[1].name = free_name(&groups);
    assert_eq!(groups[1].name, "Section Group 1");
    check_names(&groups).unwrap();
    assert_eq!(free_name(&groups), "Section Group 2");
}

#[test]
fn a_comb_needs_a_scale_and_samples() {
    let mut group = group();
    assert_eq!(group.comb(), Ok(None));
    group.shows_curvature = true;
    assert_eq!(group.comb(), Ok(Some((1.0, 20))));
    group.curvature_samples = "1".into();
    assert!(group.comb().unwrap_err().contains("Curvature Samples"));
    group.curvature_scale = "0".into();
    assert!(group.comb().unwrap_err().contains("Curvature Scale"));
}
