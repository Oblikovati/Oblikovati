// SPDX-License-Identifier: GPL-2.0-only
//! Wrap to Face in the Emboss panel (#4432).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected},
};
use oblikovati_command_core::{CommandSlice, InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use std::f64::consts::PI;

const RADIUS: f64 = 0.2;

/// A circle on the top of the box from (1, 0, 0) to (2, 1, 2) cm.
fn circle_on_top() -> (Fixture, String) {
    let mut part = fixture();
    part.add_box();
    let mut circle = Sketch2D::default();
    circle.add_point(SketchEntityId(101), [1.5, 0.5]).unwrap();
    circle
        .add_circle(SketchEntityId(102), SketchEntityId(101), RADIUS)
        .unwrap();
    let axes = ([0.0, 0.0, 2.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let top = SketchPlane::new(axes.0, axes.1, axes.2, SketchPlaneOptions::default());
    let sketch = part.doc.add_sketch("Circle", top.unwrap(), circle).unwrap();
    (part, format!("sketch:{}/profile/0", sketch.0))
}

#[test]
fn a_profile_follows_a_planar_face_on_its_own_plane() {
    let (mut part, circle) = circle_on_top();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let values = [
        ("profile", selected([&circle])),
        ("wrap", ON),
        ("wrap_face", selected([&top])),
    ];
    part.panel(Kind::Emboss, &values);
    part.assert_volume(2.0 + PI * RADIUS * RADIUS * 0.1);
}

#[test]
fn a_face_beside_the_sketch_is_refused_with_the_reason() {
    let side = ([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let bottom = ([1.5, 0.5, 0.0], [0.0, 0.0, -1.0]);
    for (place, normal) in [side, bottom] {
        let (mut part, circle) = circle_on_top();
        let face = part.face(place, normal);
        let values = [
            ("profile", selected([&circle])),
            ("wrap", ON),
            ("wrap_face", selected([&face])),
        ];
        part.assert_panel_refused(Kind::Emboss, &values, "on the plane of the sketch");
    }
}

#[test]
fn the_panel_shows_the_face_only_for_a_wrap() {
    let slice = PartFeatureSlice::new(Kind::Emboss);
    let mut tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let has = |tool: &dyn InteractiveTool, field: &str| {
        let panel = tool.panel_spec();
        let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
        controls.any(|control| control.id() == field)
    };
    assert!(has(&*tool, "wrap") && !has(&*tool, "wrap_face"));
    let _ = tool.on_panel_edit(
        "profile",
        PanelValue::Selection(vec!["sketch:1/profile/0".into()]),
    );
    let _ = tool.on_panel_edit("wrap", ON);
    assert!(has(&*tool, "wrap_face") && !tool.panel_spec().is_valid());
    let _ = tool.on_panel_edit("mode", chosen("FromPlane"));
    assert!(!has(&*tool, "wrap") && !has(&*tool, "wrap_face"));
}

/// The panel gave the reason of an extrusion, and nothing about the emboss.
#[test]
fn a_sketch_on_a_face_is_refused_for_an_emboss_from_the_plane() {
    let (mut part, circle) = circle_on_top();
    let values = [
        ("profile", selected([&circle])),
        ("mode", chosen("FromPlane")),
    ];
    part.assert_panel_refused(Kind::Emboss, &values, "Edit Emboss Feature Failed");
}
