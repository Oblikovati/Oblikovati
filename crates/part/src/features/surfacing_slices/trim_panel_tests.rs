// SPDX-License-Identifier: GPL-2.0-only
//! The trim panel: region points, trim stages and the projection limit (#4405).
use super::*;
use crate::features::{
    PartFeatureKind as Kind,
    panel_input::point_of_text,
    test_args_fixture::{Fixture, fixture, identity_in, selected, typed},
};

fn stage(tool: &str, points: (usize, &str)) -> InitialPanelValues {
    panel_map([
        ("tool", selected([tool])),
        (POINTS[points.0], selected([points.1])),
    ])
}

/// Trim the flat surface from 0 to 6 cm at the plane x = 0 and at the plane x = 2 cm.
fn trim(part: &mut Fixture, stages: Vec<InitialPanelValues>) -> Result<Value, String> {
    let surface = part.add_surface(0.0, 0.0);
    let mut values = panel_map([("surfaces", selected([&surface]))]);
    let (active, steps) = (0, stages);
    STAGES.show("stages", &mut values, &Steps { active, steps });
    let values = values
        .iter()
        .map(|(id, value)| (id.as_str(), value.clone()));
    part.try_panel(Kind::Trim, &values.collect::<Vec<_>>())
}

fn plane_at(part: &mut Fixture, distance: &str) -> String {
    let values = [
        ("base_plane", selected(["origin/plane/yz"])),
        ("distance", typed(distance)),
    ];
    let made = part.panel(Kind::WorkPlaneOffset, &values);
    format!("plane/{}", identity_in(&made))
}

#[test]
fn the_points_come_back_at_the_same_place_with_the_same_action() {
    let mut part = fixture();
    let tool = plane_at(&mut part, "20 mm");
    trim(&mut part, vec![stage(&tool, (1, "1,3,0"))]).unwrap();
    assert_eq!(part.span_x(), [2.0, 6.0]);
    let PanelValue::Selection(shown) = part.shown(POINTS[1]) else {
        panic!("{:?}", part.shown(POINTS[1]));
    };
    let place = point_of_text(&shown[0]).unwrap();
    assert!(
        crate::vec3::dist(place, [1.0, 3.0, 0.0]) < 1e-9,
        "{place:?}"
    );
    assert_eq!(part.shown(POINTS[0]), selected([]));
    part.assert_panel_shows_all_inputs();
}

#[test]
fn each_stage_has_its_own_tool_and_points() {
    let mut part = fixture();
    let (first, second) = (plane_at(&mut part, "20 mm"), plane_at(&mut part, "40 mm"));
    let stages = vec![stage(&first, (0, "5,1,0")), stage(&second, (1, "5,1,0"))];
    trim(&mut part, stages).unwrap();
    assert_eq!(part.span_x(), [2.0, 4.0]);
    part.assert_panel_shows_all_inputs();
    let (shown, doc) = (part.last(), &part.doc);
    let shown = STAGES.steps("stages", &hydrate_trim(shown, doc)).steps;
    assert_eq!(shown[1]["tool"], selected([&second]));
}

#[test]
fn a_later_stage_follows_its_own_plane() {
    let mut part = fixture();
    let (first, second) = (plane_at(&mut part, "20 mm"), plane_at(&mut part, "40 mm"));
    let stages = vec![stage(&first, (0, "5,1,0")), stage(&second, (1, "5,1,0"))];
    trim(&mut part, stages).unwrap();
    let id: u64 = second.trim_start_matches("plane/").parse().unwrap();
    let edit = json!({ "id": id, "scalars": [{ "index": 0, "value": "3 cm" }] });
    part.request("features.edit", &edit).unwrap();
    assert_eq!(part.span_x(), [2.0, 3.0]);
}

/// The two planes divide the surface at 2 cm and at 4 cm.
#[test]
fn a_later_stage_takes_more_tools_and_the_first_one_does_not() {
    let mut part = fixture();
    let planes = ["0 mm", "20 mm", "40 mm"].map(|distance| plane_at(&mut part, distance));
    let mut later = stage(&planes[1], (0, "3,1,0"));
    later.insert(MORE_TOOLS.into(), selected([&planes[2]]));
    let error = trim(&mut part, vec![later.clone()]).unwrap_err();
    assert!(error.contains(MORE_TOOLS), "{error}");
    let first = plane_at(&mut part, "50 mm");
    trim(&mut part, vec![stage(&first, (0, "3,1,0")), later]).unwrap();
    assert_eq!(part.span_x(), [2.0, 4.0]);
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_later_stage_without_a_point_is_refused() {
    let mut part = fixture();
    let tool = plane_at(&mut part, "20 mm");
    let empty = panel_map([("tool", selected([&tool]))]);
    let error = trim(&mut part, vec![stage(&tool, (0, "5,1,0")), empty]).unwrap_err();
    assert!(error.contains(POINTS[0]), "{error}");
}

#[test]
fn the_list_tells_what_each_stage_has() {
    let shown = stage_summary(&stage("plane/1", (2, "1,1,0")));
    assert_eq!(shown, ["1 cutting tool", "1 divide"]);
}
