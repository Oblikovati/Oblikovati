// SPDX-License-Identifier: GPL-2.0-only
//! Work planes and axes are visible and selectable, and a selected item has an outline (#4308).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use crate::origin_visibility::OriginItem;
use oblikovati_command_core::SelectorKind as S;
use serde_json::json;

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

fn pick(part: &mut Fixture, kind: S, x: f64, y: f64) -> Option<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let all = [([0.0, f64::INFINITY], false)];
    let line = [[x, y, 10.0], DOWN];
    let picked = evaluated.pick_item(&part.doc, kind, line, &all, [0.05, 0.0]);
    picked.expect("pick")
}

fn outline(part: &mut Fixture, item: &str) -> Result<Vec<[[f64; 3]; 2]>, String> {
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let lines = evaluated.item_outline(&part.doc, item);
    lines.map_err(|cause| cause.to_string())
}

fn length(lines: &[[[f64; 3]; 2]]) -> f64 {
    let one = |[a, b]: &[[f64; 3]; 2]| {
        let [x, y, z] = std::array::from_fn(|i| a[i] - b[i]);
        x.hypot(y).hypot(z)
    };
    lines.iter().map(one).sum()
}

fn near(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1.0e-9, "{found} != {expected}");
}

/// The box of the fixture is 1 x 1 x 2 cm.
#[test]
fn an_edge_a_face_a_body_and_a_profile_have_their_border_as_outline() {
    let mut part = fixture();
    let profile = pick(&mut part, S::Profile, 1.5, 0.5).expect("profile");
    near(length(&outline(&mut part, &profile).unwrap()), 4.0);
    part.add_box();
    let edge = pick(&mut part, S::Edge, 1.5, 0.0).expect("edge");
    near(length(&outline(&mut part, &edge).unwrap()), 1.0);
    let face = pick(&mut part, S::Face, 1.5, 0.5).expect("face");
    let lines = outline(&mut part, &face).unwrap();
    near(length(&lines), 4.0);
    assert!(
        lines
            .iter()
            .flatten()
            .all(|at| (at[2] - 2.0).abs() < 1.0e-9),
        "{lines:?}"
    );
    near(length(&outline(&mut part, "body/0").unwrap()), 16.0);
    assert_eq!(outline(&mut part, "1,2,3").unwrap(), [[[1.0, 2.0, 3.0]; 2]]);
}

/// A free surface has no second face at its sides, and its selection had no outline (#4405).
#[test]
fn a_free_surface_has_its_four_sides_as_outline() {
    let mut part = fixture();
    let plane = serde_json::json!({ "shape": "plane", "width": "4 cm", "depth": "2 cm" });
    part.add("surfacePrimitive", plane);
    let face = pick(&mut part, S::Face, 0.5, 0.5).expect("face");
    near(length(&outline(&mut part, &face).unwrap()), 12.0);
}

/// The side of a tube has a circle at each end, and its seam is not a border.
#[test]
fn an_open_tube_has_its_two_circles_as_outline() {
    let mut part = fixture();
    let tube = serde_json::json!({ "shape": "cylinder", "radius": "1 cm", "height": "5 cm" });
    part.add("surfacePrimitive", tube);
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let line = [[0.3, 10.0, 2.0], [0.0, -1.0, 0.0]];
    let all = [([0.0, f64::INFINITY], false)];
    let face = evaluated.pick_item(&part.doc, S::Face, line, &all, [0.05, 0.0]);
    let face = face.expect("pick").expect("face");
    let lines = outline(&mut part, &face).unwrap();
    assert!((length(&lines) - 4.0 * std::f64::consts::PI).abs() < 0.05);
    assert!(
        lines
            .iter()
            .flatten()
            .all(|at| at[2] < 1.0e-6 || at[2] > 5.0 - 1.0e-6)
    );
}

#[test]
fn a_curve_of_a_sketch_has_an_outline_and_an_unknown_item_is_refused() {
    let mut part = fixture();
    let curve = pick(&mut part, S::SketchEntity, 1.5, 0.0).expect("curve");
    near(length(&outline(&mut part, &curve).unwrap()), 1.0);
    for lost in ["edge:00ff", "body/7", "sketch:99/entity/1", "plane/99"] {
        assert!(outline(&mut part, lost).is_err(), "{lost}");
    }
}

#[test]
fn a_work_plane_is_drawn_and_selected_only_while_it_is_visible() {
    let mut part = fixture();
    let values = [
        ("base_plane", selected(["origin/plane/xy"])),
        ("distance", typed("30 mm")),
    ];
    part.panel(Kind::WorkPlaneOffset, &values);
    let id = part.doc.features().features().last().unwrap().id();
    let name = format!("plane/{}", id.0);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let shown = evaluated.shown_datums(&part.doc);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!((shown[0].0.as_str(), shown[0].1.len()), (name.as_str(), 4));
    assert!(
        shown[0]
            .1
            .iter()
            .all(|corner| (corner[2] - 3.0).abs() < 1.0e-9)
    );
    assert_eq!(pick(&mut part, S::WorkPlane, 1.0, 1.0), Some(name.clone()));
    assert_eq!(pick(&mut part, S::WorkPlane, 40.0, 1.0), None);
    part.doc.set_datum_visible(id, false).unwrap();
    assert_eq!(pick(&mut part, S::WorkPlane, 1.0, 1.0), None);
}

/// Without this rule a big work plane in front of the model would take each click on a face.
#[test]
fn a_face_wins_over_the_inner_area_of_a_plane_and_the_border_wins_over_a_face() {
    let mut part = fixture();
    part.add_box();
    part.doc.set_origin_visible(OriginItem::XyPlane, true);
    let face = pick(&mut part, S::WorkPlane, 1.5, 0.5).expect("face");
    assert!(face.starts_with("face:"), "{face}");
    let plane = pick(&mut part, S::WorkPlane, 6.0, 0.5);
    assert_eq!(plane.as_deref(), Some("origin/plane/xy"));
    let inner = pick(&mut part, S::WorkPlane, 3.0, 0.5);
    assert_eq!(inner.as_deref(), Some("origin/plane/xy"));
}

/// The area of a work plane took the click on a cylinder behind it, thus Measure had no diameter
/// (#4432).
#[test]
fn a_curved_face_is_selected_through_the_area_of_a_work_plane() {
    let mut part = fixture();
    let tube = serde_json::json!({ "shape": "cylinder", "radius": "1 cm", "height": "5 cm" });
    part.add("surfacePrimitive", tube);
    let values = [
        ("base_plane", selected(["origin/plane/yz"])),
        ("offset", typed("3 cm")),
    ];
    part.panel(Kind::WorkPlaneOffset, &values);
    let plane = part.doc.features().features().last().unwrap().id().0;
    let plane = format!("plane/{plane}");
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let (_, border) = evaluated.shown_datums(&part.doc).pop().expect("the plane");
    let all = [([0.0, f64::INFINITY], false)];
    let at = |kind, [_, y, z]: [f64; 3]| {
        let line = [[10.0, y, z], [-1.0, 0.0, 0.0]];
        let picked = evaluated.pick_item(&part.doc, kind, line, &all, [0.05, 0.0]);
        picked.expect("pick").expect("an item")
    };
    let middle = [0.0, 0.3, 2.0];
    for kind in [S::AnyEntity, S::Boundary] {
        let face = at(kind, middle);
        assert!(face.starts_with("face:"), "{kind:?}: {face}");
        assert_eq!(at(kind, border[0]), plane, "the border of the plane");
    }
    assert_eq!(at(S::WorkPlane, middle), plane, "a field for a plane");
}

/// A click used a rectangle of 10 cm, but the window drew the plane around the model (#4432).
#[test]
fn a_click_finds_an_origin_item_at_the_size_that_the_view_shows() {
    let mut part = fixture();
    let long =
        serde_json::json!({ "kind": "block", "min": [0.0, 0.0, -2.0], "max": [20.0, 1.0, -1.0] });
    part.add_primitive(&long);
    let (plane, axis) = (OriginItem::XyPlane, OriginItem::XAxis);
    part.doc.set_origin_visible(plane, true);
    part.doc.set_origin_visible(axis, true);
    for (automatic, wide, narrow) in [(true, true, false), (false, false, true)] {
        part.doc.set_origin_auto_resize(plane, automatic);
        part.doc.set_origin_auto_resize(axis, automatic);
        let at = |part: &mut Fixture, x| pick(part, S::WorkPlane, x, 3.0).is_some();
        assert_eq!(at(&mut part, 21.9), wide, "a plane of 22 cm");
        assert!(at(&mut part, 5.9), "each plane has 6 cm or more");
        let ends = outline(&mut part, "origin/axis/x").unwrap();
        assert_eq!((length(&ends) - 12.0).abs() < 1.0e-9, narrow, "{ends:?}"); // tol:display
    }
}

#[test]
fn a_visible_axis_and_a_visible_center_point_are_selected() {
    let mut part = fixture();
    assert_ne!(
        pick(&mut part, S::Axis, 0.5, 0.0).as_deref(),
        Some("origin/axis/x")
    );
    part.doc.set_origin_visible(OriginItem::XAxis, true);
    part.doc.set_origin_visible(OriginItem::CenterPoint, true);
    assert_eq!(
        pick(&mut part, S::Axis, 0.5, 0.0).as_deref(),
        Some("origin/axis/x")
    );
    assert_eq!(
        pick(&mut part, S::Vertex, 0.0, 0.0).as_deref(),
        Some("origin/point/center")
    );
    let ends = outline(&mut part, "origin/axis/x").unwrap();
    assert!(
        length(&ends) > 1.0,
        "the axis is longer than the empty model: {ends:?}"
    );
}

/// The selected row of a UCS gave the error "expected existing body" in the status bar (#4432).
#[test]
fn the_row_of_a_coordinate_system_has_its_axes_as_outline() {
    let mut part = fixture();
    part.add_box();
    let origin = [1.0, 2.0, 3.0];
    part.add("ucs", serde_json::json!({ "origin": origin }));
    let id = part.doc.features().features().last().unwrap().id().0;
    let axes = outline(&mut part, &format!("feature:{id}")).unwrap();
    assert_eq!(axes.len(), 3, "{axes:?}");
    assert!(axes.iter().all(|[start, _]| *start == origin), "{axes:?}");
    assert!(outline(&mut part, "feature:9999").is_err());
}

/// The view did not show which work axis the selected row was, and the status bar had an error.
#[test]
fn the_row_of_a_work_feature_has_the_outline_of_its_item() {
    let mut part = fixture();
    part.add_box();
    let base = [("base_plane", selected(["origin/plane/xy"]))];
    let planes = [("planes", selected(["origin/plane/xy", "origin/plane/xz"]))];
    let place = [("x", typed("1 cm"))];
    let made = [
        (Kind::WorkPlaneOffset, &base[..], "plane"),
        (Kind::WorkAxisFromGeometry, &planes[..], "axis"),
        (Kind::WorkPointCoordinates, &place[..], "point"),
    ];
    for (kind, values, name) in made {
        part.panel(kind, values);
        let id = part.doc.features().features().last().unwrap().id().0;
        let row = outline(&mut part, &format!("feature:{id}")).unwrap();
        assert_eq!(row, outline(&mut part, &format!("{name}/{id}")).unwrap());
    }
}

#[test]
fn a_browser_row_becomes_the_item_that_a_field_takes() {
    let mut part = fixture();
    part.add_box();
    let values = [("base_plane", selected(["origin/plane/xy"]))];
    part.panel(Kind::WorkPlaneOffset, &values);
    let plane = part.doc.features().features().last().unwrap().id().0;
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let item = |kind, row: &str| {
        let item = evaluated.row_item(&part.doc, kind, row);
        item.map_err(|cause| cause.to_string())
    };
    let row = format!("feature:{plane}");
    assert_eq!(item(S::WorkPlane, &row).unwrap(), format!("plane/{plane}"));
    assert!(
        item(S::Body, &row)
            .unwrap_err()
            .contains("a body or a feature")
    );
    assert_eq!(
        item(S::Vertex, "origin/point/center").unwrap(),
        "origin/point/center"
    );
    assert_eq!(item(S::Body, "body/0").unwrap(), "body/0");
    let sketches = part.doc.sketches().sketches();
    let row = format!("sketch:{}", sketches[0].id().0);
    assert_eq!(item(S::Profile, &row).unwrap(), format!("{row}/profile/0"));
    assert_eq!(item(S::SketchEntity, &row).unwrap(), row);
    assert!(item(S::Edge, &row).unwrap_err().contains("an edge"));
    let lines = evaluated
        .item_outline(&part.doc, &row)
        .expect("whole sketch");
    // The square and the construction line beside it.
    near(length(&lines), 5.0);
}

/// A click gives Align Form a vertex of the form, and the view then showed an error (#4405).
#[test]
fn a_part_of_a_form_has_an_outline_also_after_a_tool_changed_the_form() {
    let mut part = fixture();
    part.add("freeformBox", json!({}));
    let form = part.doc.features().features().last().unwrap().id().0;
    let vertex = outline(&mut part, &format!("freeform/{form}/vertex/0")).unwrap();
    assert_eq!(vertex[0][0], vertex[0][1]);
    let edge = outline(&mut part, &format!("freeform/{form}/edge/0")).unwrap();
    assert!(length(&edge) > 0.0);
    part.add(
        "freeformSubdivide",
        json!({ "body": format!("#{form}"), "faces": [0], "length": 2, "width": 2 }),
    );
    let made = part.doc.features().features().last().unwrap().id().0;
    assert_eq!(
        outline(&mut part, &format!("freeform/{made}/face/0"))
            .unwrap()
            .len(),
        4
    );
    let missing = outline(&mut part, &format!("freeform/{form}/vertex/999"));
    let reason = missing.unwrap_err();
    assert!(reason.contains("vertex/999"), "{reason}");
}
