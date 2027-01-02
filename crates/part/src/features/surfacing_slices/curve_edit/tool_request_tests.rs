// SPDX-License-Identifier: GPL-2.0-only
//! The tools that change, copy, or cut a curve through the panel of Edit Curve.
use super::super::{
    disabled, is_shown, prompt, title,
    wire_tests::{add_curve, assert_near, curves, edit, ends},
};
use crate::features::{
    PartFeatureKind as Kind,
    spec::InitialPanelValues,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

type Field = (&'static str, PanelValue);

/// Add a line and give its selection.
fn line(part: &mut Fixture, from: [f64; 3], to: [f64; 3]) -> PanelValue {
    let added = add_curve(part, &[from, to]);
    selected([format!("feature:{}", added["featureId"]).as_str()])
}

fn part_with_line() -> (Fixture, PanelValue) {
    let mut part = fixture();
    let curve = line(&mut part, [-1.0, 0.0, 0.0], [3.0, 0.0, 0.0]);
    (part, curve)
}

fn run(part: &mut Fixture, operation: &str, fields: &[Field]) {
    let all = [&[("operation", chosen(operation))], fields].concat();
    part.panel(Kind::EditCurve, &all);
}

fn text(value: &str) -> PanelValue {
    PanelValue::Text(value.into())
}

fn values(fields: &[Field]) -> InitialPanelValues {
    let owned = fields
        .iter()
        .map(|(id, value)| ((*id).to_owned(), value.clone()));
    owned.collect()
}

#[test]
fn a_stretch_goes_to_the_selected_place() {
    let (mut part, curve) = part_with_line();
    let fields = [("curve", curve), ("position", selected(["7,0,0"]))];
    run(&mut part, "Stretch", &fields);
    assert_near(ends(&curves(&part)[0])[1], [7.0, 0.0, 0.0]);
    part.assert_panel_shows_all_inputs();
    assert_eq!(part.shown("position"), selected(["7,0,0"]));
}

/// Captured: the tools that change a curve replace it, and a slice only adds its curves.
#[test]
fn a_changed_curve_replaces_its_source_when_the_user_does_not_keep_it() {
    let (mut part, curve) = part_with_line();
    let base = [("curve", curve.clone()), ("position", selected(["7,0,0"]))];
    run(&mut part, "Stretch", &base);
    assert_eq!(part.shown("keepSource"), OFF);
    let other = line(&mut part, [0.0, 1.0, 0.0], [4.0, 1.0, 0.0]);
    let kept = [("curve", other), base[1].clone(), ("keepSource", ON)];
    run(&mut part, "Stretch", &kept);
    assert_eq!(part.shown("keepSource"), ON);
    let slice = [
        ("curves", curve),
        ("sectionMode", chosen("Slice")),
        ("plane", selected(["origin/plane/yz"])),
    ];
    let all = [&[("operation", chosen("Section"))], &slice[..]].concat();
    assert!(!is_shown("keepSource", &values(&all)));
    assert!(!is_shown("keepOriginals", &values(&all)));
}

#[test]
fn a_trim_at_a_plane_keeps_the_selected_side() {
    let (mut part, curve) = part_with_line();
    let fields = [("curves", curve), ("plane", selected(["origin/plane/yz"]))];
    run(&mut part, "Section", &fields);
    assert_near(ends(&curves(&part)[0])[0], [-1.0, 0.0, 0.0]);
    assert_near(ends(&curves(&part)[0])[1], [0.0; 3]);
    assert_eq!(part.shown("sectionMode"), chosen("Trim"));
    assert_eq!(part.shown("keep"), chosen("Start"));
}

#[test]
fn a_count_of_three_makes_four_pieces_of_each_curve() {
    let (mut part, first) = part_with_line();
    let second = line(&mut part, [0.0, 1.0, 0.0], [4.0, 1.0, 0.0]);
    let (PanelValue::Selection(mut both), PanelValue::Selection(more)) = (first, second) else {
        panic!("expected selections");
    };
    both.extend(more);
    let before = part.doc.features().features().len();
    let fields = [
        ("curves", PanelValue::Selection(both)),
        ("sectionMode", chosen("Segment")),
        ("criterion", chosen("Parameter")),
        ("count", typed("3")),
    ];
    run(&mut part, "Section", &fields);
    assert_eq!(part.doc.features().features().len(), before + 2);
    assert_eq!(curves(&part).len(), 4);
    assert_eq!(part.shown("count"), typed("3"));
}

#[test]
fn a_profile_goes_to_its_rails() {
    let (mut part, curve) = part_with_line();
    let rail1 = line(&mut part, [0.0, 2.0, 0.0], [0.0, 2.0, 4.0]);
    let rail2 = line(&mut part, [2.0, 2.0, 0.0], [2.0, 2.0, 4.0]);
    let fields = [
        ("curve", curve),
        ("rail1", rail1),
        ("rail2", rail2),
        ("param1", text("0.25")),
        ("transform", chosen("Rotate_Scale")),
    ];
    run(&mut part, "Transform to Rails", &fields);
    assert_near(ends(&curves(&part)[0])[0], [0.0, 2.0, 1.0]);
    part.assert_panel_shows_all_inputs();
}

#[test]
fn project_tangent_shows_what_it_used() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 1.0);
    let curve = line(&mut part, [3.0, 3.0, 4.0], [2.0, 3.0, 1.0]);
    let fields = [
        ("curve", curve),
        ("surfaces", selected([surface.as_str()])),
        ("keepTangentLength", ON),
        ("transformControl", chosen("Curvature")),
    ];
    run(&mut part, "Project Tangent", &fields);
    assert_near(ends(&curves(&part)[0])[1], [2.0, 3.0, 1.0]);
    assert_eq!(part.shown("keepTangentLength"), ON);
    assert_eq!(part.shown("transformControl"), chosen("Curvature"));
    part.assert_panel_shows_all_inputs();
}

#[test]
fn the_other_tools_read_their_fields() {
    let (mut part, curve) = part_with_line();
    let next = line(&mut part, [3.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
    let points = [
        ("curve", curve.clone()),
        ("points", selected(["4,1,0", "6,1,0"])),
    ];
    run(&mut part, "Add Points", &points);
    assert_near(ends(&curves(&part)[0])[1], [6.0, 1.0, 0.0]);
    let chain = [("curve", curve.clone()), ("moreCurves", next)];
    run(&mut part, "Fit", &chain);
    assert_near(ends(&curves(&part)[0])[1], [5.0, 0.0, 0.0]);
    run(&mut part, "Duplicate", &[("curves", curve)]);
    assert_near(ends(&curves(&part)[0])[1], [3.0, 0.0, 0.0]);
}

#[test]
fn an_option_without_a_function_is_refused() {
    let (mut part, curve) = part_with_line();
    let base = [("operation", chosen("Section")), ("curves", curve)];
    let wrong = [
        (
            vec![("criterion", chosen("Distance"))],
            "Trim has no function",
        ),
        (
            vec![
                ("sectionMode", chosen("Slice")),
                ("sliceOutput", chosen("Insert Points")),
            ],
            "Insert Points",
        ),
        (
            vec![
                ("sectionMode", chosen("Segment")),
                ("criterion", chosen("Parameter")),
                ("cutParameter", text("half")),
            ],
            "numbers with commas",
        ),
    ];
    for (more, expected) in wrong {
        let all = [base.to_vec(), more].concat();
        part.assert_panel_refused(Kind::EditCurve, &all, expected);
    }
}

#[test]
fn a_copy_shows_the_curve_inside_its_surface() {
    let mut part = fixture();
    let face = part.add_surface(0.0, 1.0).replace("body:", "#");
    let key = json!({ "referenceKey": format!("iso:v:0.3:{face}") });
    edit(&mut part, &key, "duplicate", json!({}));
    let PanelValue::Selection(shown) = part.shown("curves") else {
        panic!("expected a selection");
    };
    assert!(shown[0].starts_with("iso:v:0.3:"), "{shown:?}");
    part.assert_panel_shows_all_inputs();
}

#[test]
fn each_tool_shows_only_its_own_fields() {
    let stretch = values(&[("operation", chosen("Stretch"))]);
    assert!(is_shown("position", &stretch) && is_shown("curve", &stretch));
    assert!(!is_shown("rail1", &stretch) && !is_shown("curves", &stretch));
    let section = values(&[("operation", chosen("Section"))]);
    assert!(is_shown("keep", &section) && is_shown("plane", &section));
    assert!(!is_shown("count", &section) && !is_shown("curve", &section));
    assert_eq!(disabled(&section), ["sliceOutput"]);
    assert_eq!(title(&section), Some("Curve Section Options"));
    assert_eq!(prompt(&stretch), Some("Select curve to stretch."));
    let trim = values(&[("operation", chosen("Trim"))]);
    assert!(!is_shown("plane", &trim) && title(&trim).is_none());
}
