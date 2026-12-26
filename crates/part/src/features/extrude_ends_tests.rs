// SPDX-License-Identifier: GPL-2.0-only
//! The start, the ends, and the tapers of the two sides in the Extrude panel (#4424, #4425).
//! The profile is a square with a side of 1 cm; the box goes from z = 0 to z = 2 cm.
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_command_core::{CommandSlice, PanelValue, ToolLaunchMode};

const ASYMMETRIC: &str = "Asymmetric";

type Field = (&'static str, PanelValue);

const TOP: ([f64; 3], [f64; 3]) = ([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);

fn extrude(part: &mut Fixture, more: &[Field]) {
    let mut fields = vec![
        ("profiles", selected(["sketch:2/profile/0"])),
        ("boolean", chosen("New Solid")),
    ];
    fields.extend(more.iter().cloned());
    part.panel(Kind::Extrude, &fields);
}

/// The volume of the solid that these fields make in an empty part. An edit that changes nothing
/// must find the same feature again.
fn alone(more: &[Field]) -> f64 {
    let mut part = fixture();
    extrude(&mut part, more);
    part.assert_panel_shows_all_inputs();
    part.volume()
}

fn beside_box(fields: impl Fn(&mut Fixture) -> Vec<Field>) -> f64 {
    let mut part = fixture();
    part.add_box();
    let fields = fields(&mut part);
    extrude(&mut part, &fields);
    part.assert_panel_shows_all_inputs();
    part.volume() - 2.0
}

/// The volume over the square when its sides lean outward by `degrees`.
fn leaning(depth: f64, degrees: f64) -> f64 {
    let lean = 2.0 * degrees.to_radians().tan();
    depth + lean * depth.powi(2) + lean.powi(2) * depth.powi(3) / 3.0
}

fn assert_near(volume: f64, expected: f64) {
    assert!((volume - expected).abs() < 1e-6, "{volume} != {expected}"); // tol:metric
}

#[test]
fn each_side_of_an_asymmetric_extrusion_leans_from_the_sketch() {
    let both = |first, second| {
        alone(&[
            ("direction", chosen(ASYMMETRIC)),
            ("distance", typed("8 mm")),
            ("distance2", typed("4 mm")),
            ("taper", typed(first)),
            ("taper2", typed(second)),
        ])
    };
    let expected = leaning(0.8, 5.0) + leaning(0.4, -3.0);
    assert_near(both("5 deg", "-3 deg"), expected);
    assert_near(both("5 deg", "0 deg"), leaning(0.8, 5.0) + 0.4);
    assert_near(both("0 deg", "-3 deg"), 0.8 + leaning(0.4, -3.0));
}

#[test]
fn a_symmetric_extrusion_has_one_taper_for_its_two_sides() {
    let symmetric = [
        ("direction", chosen("Symmetric")),
        ("distance", typed("8 mm")),
        ("taper", typed("5 deg")),
    ];
    assert_near(alone(&symmetric), 2.0 * leaning(0.4, 5.0));
}

#[test]
fn a_cut_with_two_tapers_removes_the_leaning_solid() {
    let mut part = fixture();
    part.add_box();
    let cut = [
        ("boolean", chosen("Cut")),
        ("direction", chosen(ASYMMETRIC)),
        ("distance", typed("5 mm")),
        ("distance2", typed("5 mm")),
        ("taper", typed("-5 deg")),
        ("taper2", typed("5 deg")),
    ];
    extrude(&mut part, &cut);
    assert_near(part.volume(), 2.0 - leaning(0.5, -5.0));
}

#[test]
fn an_extrusion_can_start_at_a_plane() {
    let start = beside_box(|part| {
        let top = part.face(TOP.0, TOP.1);
        vec![
            ("start", chosen("Reference")),
            ("from_face", selected([&top])),
            ("distance", typed("8 mm")),
        ]
    });
    assert_near(start, 0.8);
    let between = beside_box(|part| {
        let top = part.face(TOP.0, TOP.1);
        vec![
            ("start", chosen("Reference")),
            ("from_face", selected(["origin/plane/xy"])),
            ("extent", chosen("To Face")),
            ("to_face", selected([&top])),
        ]
    });
    assert_near(between, 2.0);
}

#[test]
fn a_reference_or_a_point_ends_the_extrusion() {
    let offset = |is_reversed| {
        beside_box(|part| {
            let top = part.face(TOP.0, TOP.1);
            vec![
                ("extent", chosen("Offset From Face")),
                ("to_face", selected([&top])),
                ("offset", typed("5 mm")),
                ("reverse_offset", PanelValue::Toggle(is_reversed)),
            ]
        })
    };
    assert_near(offset(false), 1.5);
    assert_near(offset(true), 2.5);
    let point = [
        ("extent", chosen("To Face")),
        ("to_face", selected(["9,9,0.5"])),
    ];
    assert_near(alone(&point), 0.5);
}

#[test]
fn each_side_has_its_own_end() {
    let ends = beside_box(|part| {
        let top = part.face(TOP.0, TOP.1);
        vec![
            ("extent", chosen("To Face")),
            ("to_face", selected([&top])),
            ("direction", chosen(ASYMMETRIC)),
            ("distance2", typed("4 mm")),
        ]
    });
    assert_near(ends, 2.4);
    let other = [
        ("direction", chosen(ASYMMETRIC)),
        ("distance", typed("8 mm")),
        ("extent2", chosen("To Face")),
        ("to_face2", selected(["9,9,-0.5"])),
    ];
    assert_near(alone(&other), 1.3);
}

#[test]
fn a_start_without_a_plane_waits_for_it() {
    let tool = PartFeatureSlice::new(Kind::Extrude).start_tool(ToolLaunchMode::Create);
    let mut tool = tool.into_option().expect("the tool of an extrude");
    tool.on_panel_edit("profiles", selected(["sketch:2/profile/0"]));
    tool.on_panel_edit("start", chosen("Reference"));
    tool.on_panel_edit("extent", chosen("To Face"));
    let refused = tool.panel_spec().refused_fields;
    assert!(
        refused.contains("from_face") && refused.contains("to_face"),
        "{refused:?}"
    );
    tool.on_panel_edit("start", chosen("Sketch Plane"));
    tool.on_panel_edit("extent", chosen("Distance"));
    assert!(tool.panel_spec().is_valid());
}

#[test]
fn the_button_swaps_the_two_sides() {
    let tool = PartFeatureSlice::new(Kind::Extrude).start_tool(ToolLaunchMode::Create);
    let mut tool = tool.into_option().expect("the tool of an extrude");
    for (field, value) in [
        ("direction", chosen(ASYMMETRIC)),
        ("distance", typed("8 mm")),
        ("distance2", typed("6 mm")),
        ("taper", typed("5 deg")),
        ("taper2", typed("-3 deg")),
        ("swap_sides", PanelValue::Toggle(true)),
    ] {
        tool.on_panel_edit(field, value);
    }
    let values = tool.commit_values();
    let expected = [
        ("distance", "6 mm"),
        ("distance2", "8 mm"),
        ("taper", "-3 deg"),
        ("taper2", "5 deg"),
    ];
    for (field, text) in expected {
        assert_eq!(values[field], typed(text), "{field}");
    }
}
