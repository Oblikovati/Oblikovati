// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of work features follow a parameter, also after an edit (#4432).
use super::super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use crate::feature::FeatureId;
use oblikovati_api::wire::{
    METHOD_FEATURES_EDIT, METHOD_WORK_AXES_CREATE, METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE, METHOD_WORK_POINTS_CREATE,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const XY: &str = "origin/plane/xy";

fn with_width() -> Fixture {
    let mut part = fixture();
    part.doc.add_user_parameter("width", "4 cm").unwrap();
    part
}

fn set_width(part: &mut Fixture, text: &str) {
    part.doc.set_parameter_expression("width", text).unwrap();
}

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

fn sources(part: &Fixture) -> Vec<String> {
    let ids = part.doc.size_parameters(newest(part)).into_iter();
    let sheet = part.doc.parameters();
    ids.map(|id| sheet.get(id).unwrap().source.clone())
        .collect()
}

fn height(part: &mut Fixture) -> f64 {
    let id = newest(part);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    evaluated.datum_plane(id).unwrap().recipe().origin[2]
}

fn edit(part: &mut Fixture, field: &str, text: &str) {
    let values = [(field.to_owned(), typed(text))].into();
    let id = newest(part);
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values).unwrap();
}

#[test]
fn the_offset_of_a_plane_follows_a_parameter_through_each_edit() {
    let mut part = with_width();
    let flip = PanelValue::Choice("Flip".into());
    let values = [
        ("base_plane", selected([XY])),
        ("distance", typed("width / 2")),
        ("direction", flip),
    ];
    part.panel(Kind::WorkPlaneOffset, &values);
    assert_eq!(height(&mut part), -2.0);
    set_width(&mut part, "6 cm");
    assert_eq!(height(&mut part), -3.0);
    edit(&mut part, "distance", "width * 2");
    // The panel shows the direction, and a new distance does not change it.
    assert_eq!(height(&mut part), -12.0);
    let id = newest(&part);
    let own = part.doc.size_parameters(id);
    let scalars = json!({"id": id.0, "scalars": [{"index": 0, "value": "width / 3"}]});
    part.request(METHOD_FEATURES_EDIT, &scalars).unwrap();
    assert_eq!(height(&mut part), 2.0);
    let redefine = json!({"index": 3, "scalars": [{"index": 0, "value": "width / 6"}]});
    part.request(METHOD_WORK_PLANES_REDEFINE, &redefine)
        .unwrap();
    set_width(&mut part, "12 cm");
    assert_eq!(height(&mut part), 2.0);
    assert_eq!(sources(&part), ["width / 6"]);
    assert_eq!(part.doc.size_parameters(id), own, "the same parameter");
}

#[test]
fn a_plane_of_the_api_has_a_parameter_for_its_offset_and_its_angle() {
    let mut part = with_width();
    let offset = json!({"refs": [XY], "offset": "width"});
    let offset = with_kind(offset, &oblikovati_api::types::WORK_PLANE_OFFSET.0);
    part.request(METHOD_WORK_PLANES_CREATE, &offset).unwrap();
    assert!(sources(&part).is_empty(), "the plane reads width itself");
    let refs = ["origin/axis/x", XY];
    let angle = json!({"refs": refs, "angle": "30 deg"});
    let angle = with_kind(angle, &oblikovati_api::types::WORK_PLANE_LINE_PLANE_ANGLE.0);
    part.request(METHOD_WORK_PLANES_CREATE, &angle).unwrap();
    assert_eq!(sources(&part), ["30 deg"]);
    let redefine = json!({"index": 4, "scalars": [{"index": 0, "value": "45"}]});
    part.request(METHOD_WORK_PLANES_REDEFINE, &redefine)
        .unwrap();
    let listed = part.request(METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    assert_eq!(listed["planes"][4]["healthy"], true, "{listed}");
    assert_eq!(sources(&part), ["45 deg"]);
}

fn with_kind(mut body: serde_json::Value, kind: &str) -> serde_json::Value {
    body["kind"] = json!(kind);
    body
}

#[test]
fn the_coordinates_of_a_point_and_an_axis_follow_a_parameter() {
    let mut part = with_width();
    let place = [("x", typed("width / 4")), ("z", typed("5 mm"))];
    part.panel(Kind::WorkPointCoordinates, &place);
    let point = newest(&part);
    let place = [("origin_y", typed("width"))];
    part.panel(Kind::WorkAxisLine, &place);
    set_width(&mut part, "8 cm");
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(evaluated.datum_point(point).unwrap(), [2.0, 0.0, 0.5]);
    let line = evaluated.datum_axis(newest(&part)).unwrap();
    assert_eq!((line.origin()[1], line.direction()), (8.0, [0.0, 0.0, 1.0]));
    edit(&mut part, "origin_y", "width / 8");
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let line = evaluated.datum_axis(newest(&part)).unwrap();
    assert_eq!(line.origin()[1], 1.0);
}

/// The parameter `width` is 4 cm in `with_width`.
#[test]
fn an_expression_of_the_api_follows_its_parameter() {
    let mut part = with_width();
    let offset = with_kind(
        json!({"refs": [XY], "offset": "width + 5 mm"}),
        &oblikovati_api::types::WORK_PLANE_OFFSET.0,
    );
    part.request(METHOD_WORK_PLANES_CREATE, &offset).unwrap();
    assert_eq!(height(&mut part), 4.5);
    set_width(&mut part, "6 cm");
    assert_eq!(height(&mut part), 6.5);
    let flip = json!({"id": newest(&part).0, "args": {"direction": "Flip"}});
    part.request(METHOD_FEATURES_EDIT, &flip).unwrap();
    set_width(&mut part, "1 cm");
    assert_eq!(height(&mut part), -1.5);
}

#[test]
fn an_edit_of_a_plane_that_reads_a_parameter_keeps_a_link() {
    let mut part = with_width();
    let offset = with_kind(
        json!({"refs": [XY], "offset": "width"}),
        &oblikovati_api::types::WORK_PLANE_OFFSET.0,
    );
    part.request(METHOD_WORK_PLANES_CREATE, &offset).unwrap();
    let id = newest(&part).0;
    let flip = json!({"id": id, "args": {"direction": "Flip"}});
    part.request(METHOD_FEATURES_EDIT, &flip).unwrap();
    set_width(&mut part, "2 cm");
    assert_eq!(height(&mut part), -2.0);
    let scalars = json!({"id": id, "scalars": [{"index": 0, "value": "width * 3"}]});
    part.request(METHOD_FEATURES_EDIT, &scalars).unwrap();
    set_width(&mut part, "1 cm");
    assert_eq!(height(&mut part), 3.0);
}

#[test]
fn an_edit_gives_a_point_and_an_axis_of_numbers_an_expression() {
    let mut part = with_width();
    let place = json!({"at": [1.0, 2.0, 3.0]});
    part.request(METHOD_WORK_POINTS_CREATE, &place).unwrap();
    let point = newest(&part);
    let axis = json!({"kind": "", "origin": [0.0, 0.0, 0.0], "direction": [0.0, 0.0, 1.0]});
    let axis = with_kind(axis, &oblikovati_api::types::WORK_AXIS_LINE.0);
    part.request(METHOD_WORK_AXES_CREATE, &axis).unwrap();
    let axis = newest(&part);
    for id in [point, axis] {
        let scalars = [json!({"index": 1, "value": "width - 5 mm"})];
        let edit = json!({"id": id.0, "scalars": scalars});
        part.request(METHOD_FEATURES_EDIT, &edit).unwrap();
    }
    set_width(&mut part, "8 cm");
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(evaluated.datum_point(point).unwrap(), [1.0, 7.5, 3.0]);
    assert_eq!(
        evaluated.datum_axis(axis).unwrap().origin(),
        [0.0, 7.5, 0.0]
    );
}
