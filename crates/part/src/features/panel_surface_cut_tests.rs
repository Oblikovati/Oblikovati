// SPDX-License-Identifier: GPL-2.0-only
//! The trim, extend, and stitch panels use the geometry that the user selects (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    shown_fields::{disabled_fields, is_shown},
    spec::InitialPanelValues,
    test_args_fixture::{Fixture, chosen, fixture, identity_in, selected, typed},
};
use crate::feature::{
    part::PartFeatureDefinition as Definition, surfacing_feature::SurfacingOperation,
};
use crate::kernel::body_queries::hex_key;
use oblikovati_api::wire::{EDGE_EVAL_POINT, METHOD_FEATURES_EDIT};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

impl Fixture {
    /// The lowest and the highest x of the newest body, to a tenth of a micrometer.
    pub(super) fn span_x(&mut self) -> [f64; 2] {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let slots = part.evaluation().ordered_body_slots();
        let (_, solid) = slots.last().unwrap();
        let (scope, guid) = (part.scope(), part.document_guid());
        let mut span = [f64::INFINITY, f64::NEG_INFINITY];
        for raw in solid.edge_reference_keys(scope, guid).unwrap() {
            let key = hex_key(&raw);
            let range = solid.body_edge_evaluate(scope, guid, &key, EDGE_EVAL_POINT, &[]);
            let ends = range.unwrap().param_range;
            let points = solid.body_edge_evaluate(scope, guid, &key, EDGE_EVAL_POINT, &ends);
            for point in points.unwrap().points.unwrap().chunks(3) {
                span = [span[0].min(point[0]), span[1].max(point[0])];
            }
        }
        span.map(|x| (x * 1e5).round() / 1e5)
    }
}

/// A surface from x = 0 to 6 cm and a work plane that cuts it at x = 2 cm.
fn surface_and_plane() -> (Fixture, String, u64) {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("base_plane", selected(["origin/plane/yz"])),
        ("distance", typed("20 mm")),
    ];
    let plane = identity_in(&part.panel(Kind::WorkPlaneOffset, &values));
    (part, surface, plane)
}

#[test]
fn a_trim_follows_its_work_plane() {
    let (mut part, surface, plane) = surface_and_plane();
    let tool = format!("plane/{plane}");
    let values = [
        ("surfaces", selected([&surface])),
        ("tool", selected([&tool])),
    ];
    part.panel(Kind::Trim, &values);
    assert_eq!(part.span_x(), [0.0, 2.0]);
    let edit = json!({ "id": plane, "scalars": [{ "index": 0, "value": "4 cm" }] }).to_string();
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &edit).unwrap();
    assert_eq!(part.span_x(), [0.0, 4.0]);
}

#[test]
fn a_trim_keeps_the_selected_region() {
    for (keep, span) in [("KeepInside", [0.0, 2.0]), ("KeepOutside", [2.0, 6.0])] {
        let (mut part, surface, plane) = surface_and_plane();
        let tool = format!("plane/{plane}");
        let values = [
            ("surfaces", selected([&surface])),
            ("tool", selected([&tool])),
            ("trimMode", chosen(keep)),
        ];
        part.panel(Kind::Trim, &values);
        assert_eq!(part.span_x(), span, "{keep}");
    }
}

#[test]
fn a_sketch_curve_can_trim_a_surface() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let mut line = Sketch2D::default();
    line.add_point(SketchEntityId(51), [2.0, 0.0]).unwrap();
    line.add_point(SketchEntityId(52), [2.0, 6.0]).unwrap();
    line.add_line(SketchEntityId(53), [SketchEntityId(51), SketchEntityId(52)])
        .unwrap();
    let sketch = part.doc.add_sketch("Cut", SketchPlane::xy(), line).unwrap();
    let tool = format!("sketch:{}/entity/53", sketch.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("tool", selected([&tool])),
    ];
    part.panel(Kind::Trim, &values);
    assert_eq!(part.span_x(), [0.0, 2.0]);
}

#[test]
fn an_extension_moves_the_selected_edge() {
    let sides = [
        ([0.0, 3.0, 0.0], [-2.0, 3.0, 0.0]),
        ([6.0, 3.0, 0.0], [8.0, 3.0, 0.0]),
        ([3.0, 0.0, 0.0], [3.0, -2.0, 0.0]),
        ([3.0, 6.0, 0.0], [3.0, 8.0, 0.0]),
    ];
    for (picked, moved) in sides {
        let mut part = fixture();
        part.add_surface(0.0, 0.0);
        let edge = part.edge(picked);
        let values = [("edges", selected([&edge])), ("distance", typed("20 mm"))];
        part.panel(Kind::Extend, &values);
        part.edge(moved);
    }
}

/// The surface is 6 cm long, thus 50 % is 3 cm. A new number stays a percentage.
#[test]
fn a_percentage_extends_by_a_part_of_the_surface() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let edge = part.edge([6.0, 3.0, 0.0]);
    let values = [
        ("edges", selected([&edge])),
        ("extent", chosen("Percentage")),
        ("percent", typed("50")),
    ];
    let made = part.panel(Kind::Extend, &values);
    assert_eq!(part.span_x(), [6.0, 9.0]);
    assert_eq!(part.shown("extent"), chosen("Percentage"));
    let edit = json!({ "id": made["id"], "scalars": [{ "index": 0, "value": "25" }] });
    part.request(METHOD_FEATURES_EDIT, &edit).unwrap();
    assert_eq!(part.span_x(), [6.0, 7.5]);
}

#[test]
fn an_extension_has_a_distance_or_a_percentage() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let both = json!({ "edgeRef": "uMax", "distance": "1 cm", "percent": "50" });
    let zero = json!({ "edgeRef": "uMax", "percent": "0" });
    for args in [both, zero] {
        let error = part.try_add("extend", args).unwrap_err();
        assert!(error.contains("extend.percent"), "{error}");
    }
}

#[test]
fn the_percentage_field_is_disabled_for_a_distance() {
    let command = "Surface.Extend";
    let values = |extent: &str| InitialPanelValues::from([("extent".into(), chosen(extent))]);
    assert_eq!(
        disabled_fields(command, &InitialPanelValues::new()),
        ["percent"]
    );
    assert_eq!(disabled_fields(command, &values("Distance")), ["percent"]);
    assert!(disabled_fields(command, &values("Percentage")).is_empty());
    assert!(is_shown(command, "percent", &values("Distance")));
}

#[test]
fn an_extension_refuses_what_it_cannot_do() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let args = json!({ "edgeRefs": ["uMin", "uMax"], "distance": "1 cm" });
    let error = part.try_add("extend", args).unwrap_err();
    assert!(error.contains("one edge"), "{error}");
    let args = json!({ "edgeRef": "uMin", "distance": "1 cm", "targetRef": "plane/1" });
    let error = part.try_add("extend", args).unwrap_err();
    assert!(error.contains("targetRef"), "{error}");
}

#[test]
fn a_stitch_joins_the_selected_surfaces_and_not_a_third_one() {
    let mut part = fixture();
    let first = part.add_surface(0.0, 0.0);
    let second = part.add_surface(6.0, 0.0);
    part.add_surface(0.0, 20.0);
    let values = [
        ("surfaces", selected([&first, &second])),
        ("tolerance", typed("0.02 cm")),
    ];
    part.panel(Kind::Stitch, &values);
    let Definition::Stitch(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(
        (made.surfaces().len(), made.maintain_as_surface()),
        (2, true)
    );
    assert!((made.maximum_tolerance_mm() - 0.2).abs() < 1e-9);
}

#[test]
fn a_trim_with_an_unknown_plane_makes_nothing() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("tool", selected(["plane/99"])),
    ];
    assert!(part.try_panel(Kind::Trim, &values).is_err());
    let Definition::Surfacing(last) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert!(!matches!(
        last.operation(),
        SurfacingOperation::TrimSurface { .. }
    ));
}

/// The cut had 95 edges on one line, thus each later step read all of them (#4405).
#[test]
fn a_trimmed_square_has_four_edges() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let args = json!({ "origin": [2.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] });
    part.add("trim", args);
    assert_eq!(part.edges().len(), 4);
}

#[test]
fn keep_positive_keeps_the_side_that_the_normal_points_to() {
    for (keep, span) in [(true, [2.0, 6.0]), (false, [0.0, 2.0])] {
        let mut part = fixture();
        part.add_surface(0.0, 0.0);
        let (origin, normal) = ([2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let args = json!({ "origin": origin, "normal": normal, "keepPositive": keep });
        part.add("trim", args);
        assert_eq!(part.span_x(), span, "{keep}");
    }
}

#[test]
fn a_new_surface_tool_does_not_read_the_features_behind_the_marker() {
    let (mut part, surface, plane) = surface_and_plane();
    let tool = selected([&format!("plane/{plane}")]);
    part.panel(
        Kind::Trim,
        &[("surfaces", selected([&surface])), ("tool", tool)],
    );
    part.doc.set_end_of_part(Some(2)).unwrap();
    let values = [
        ("surfaces", selected([&surface])),
        ("distance", typed("10 mm")),
    ];
    part.try_panel(Kind::SurfaceOffset, &values).unwrap();
    assert_eq!(part.span_x(), [0.0, 6.0]);
}

#[test]
fn a_trim_keeps_its_sketch_curve_when_the_sketch_gets_a_new_line() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let mut lines = Sketch2D::default();
    for (id, at) in [
        (51, [2.0, 0.0]),
        (52, [2.0, 6.0]),
        (61, [5.0, 0.0]),
        (62, [5.0, 6.0]),
    ] {
        lines.add_point(SketchEntityId(id), at).unwrap();
    }
    let ends = |a, b| [SketchEntityId(a), SketchEntityId(b)];
    lines.add_line(SketchEntityId(63), ends(61, 62)).unwrap();
    lines.add_line(SketchEntityId(53), ends(51, 52)).unwrap();
    let sketch = part
        .doc
        .add_sketch("Cut", SketchPlane::xy(), lines)
        .unwrap();
    let tool = format!("sketch:{}/entity/53", sketch.0);
    part.panel(
        Kind::Trim,
        &[
            ("surfaces", selected([&surface])),
            ("tool", selected([&tool])),
        ],
    );
    let Definition::Surfacing(trim) = part.last() else {
        panic!("{:?}", part.last());
    };
    let curves = format!("{:?}", trim.input_refs().sketch_curve_refs);
    assert!(curves.contains("entity/53"), "{curves}");
    assert_eq!(part.span_x(), [0.0, 2.0]);
}
