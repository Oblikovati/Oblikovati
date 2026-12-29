// SPDX-License-Identifier: GPL-2.0-only
//! The direction and the two angles in the Revolve panel (#4425).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    revolve::{ASYMMETRIC, COMMAND},
    shown_fields::is_shown,
    spec::panel_map,
    test_args_fixture::{chosen, fixture, selected, typed},
};
use oblikovati_command_core::{
    CommandSlice, InteractiveTool, PanelValue, ToolLaunchMode, ToolStepOutcome,
};
use std::f64::consts::PI;

type Field = (&'static str, PanelValue);

/// The square from 1 to 2 cm beside the axis, thus a full turn has 3 pi cm3.
const FULL_VOLUME: f64 = 3.0 * PI;

fn revolve_tool() -> Box<dyn InteractiveTool> {
    let tool = PartFeatureSlice::new(Kind::Revolve).start_tool(ToolLaunchMode::Create);
    tool.into_option().expect("the tool of a revolve")
}

fn turned(more: &[Field]) -> Vec<Field> {
    let mut fields = vec![
        ("profile", selected(["sketch:2/profile/0"])),
        ("axis", selected(["sketch:2/entity/9"])),
    ];
    fields.extend(more.iter().cloned());
    fields
}

fn volume_of(more: &[Field]) -> f64 {
    let mut part = fixture();
    part.panel(Kind::Revolve, &turned(more));
    part.volume()
}

fn assert_turn(more: &[Field], degrees: f64) {
    let (volume, expected) = (volume_of(more), FULL_VOLUME * degrees / 360.0);
    assert!((volume - expected).abs() < 1e-4, "{volume} != {expected}");
}

#[test]
fn each_direction_turns_by_the_first_angle() {
    for direction in ["Default", "Flipped", "Symmetric"] {
        let fields = [("direction", chosen(direction)), ("angle", typed("90 deg"))];
        assert_turn(&fields, 90.0);
    }
}

#[test]
fn a_surface_has_its_own_name() {
    let name_of = |surface| {
        let mut part = fixture();
        let output = [("surface", PanelValue::Toggle(surface))];
        let reply = part.panel(Kind::Revolve, &turned(&output));
        reply["name"].as_str().expect("a name").to_owned()
    };
    assert!(name_of(true).starts_with("RevolutionSrf"));
    assert!(!name_of(false).contains("Srf"));
}

#[test]
fn an_asymmetric_turn_has_an_angle_for_each_side() {
    let first = [
        ("direction", chosen(ASYMMETRIC)),
        ("angle", typed("90 deg")),
    ];
    assert_turn(&first, 135.0);
    let [direction, angle] = first;
    assert_turn(&[direction, angle, ("angle2", typed("30 deg"))], 120.0);
}

#[test]
fn the_flipped_turn_is_on_the_other_side() {
    let middle = |direction: &str| {
        let mut part = fixture();
        let fields = [("direction", chosen(direction)), ("angle", typed("90 deg"))];
        part.panel(Kind::Revolve, &turned(&fields));
        let edges = part.edges();
        edges.iter().map(|(_, point)| point[2]).sum::<f64>()
    };
    let (first, flipped) = (middle("Default"), middle("Flipped"));
    assert!((first + flipped).abs() < 1e-6, "{first} and {flipped}");
    assert!(first.abs() > 0.1, "{first}");
}

#[test]
fn only_an_asymmetric_turn_shows_the_second_angle() {
    let shown = |direction| {
        is_shown(
            COMMAND,
            "angle2",
            &panel_map([("direction", chosen(direction))]),
        )
    };
    assert!(shown(ASYMMETRIC));
    assert!(!shown("Default") && !shown("Flipped") && !shown("Symmetric"));
}

#[test]
fn the_panel_refuses_an_angle_out_of_range() {
    let mut tool = revolve_tool();
    for angle in ["0 deg", "-10 deg", "361 deg", "720"] {
        let outcome = tool.on_panel_edit("angle", typed(angle));
        let ToolStepOutcome::Rejected { reason } = outcome else {
            panic!("{angle}: {outcome:?}");
        };
        assert!(reason.contains("Out of Range"), "{angle}: {reason}");
    }
    let outcome = tool.on_panel_edit("angle", typed("360 deg"));
    assert!(
        matches!(outcome, ToolStepOutcome::Continue { .. }),
        "{outcome:?}"
    );
}

#[test]
fn the_panel_marks_the_refused_angle() {
    let mut tool = revolve_tool();
    assert!(tool.panel_spec().refused_fields.is_empty());
    tool.on_panel_edit("angle", typed("720"));
    let refused = tool.panel_spec().refused_fields;
    assert_eq!(refused.into_iter().collect::<Vec<_>>(), ["angle"]);
}

#[test]
fn the_full_turn_button_sets_one_full_turn() {
    let mut tool = revolve_tool();
    tool.on_panel_edit("direction", chosen(ASYMMETRIC));
    tool.on_panel_edit("angle", typed("90 deg"));
    tool.on_panel_edit("full", PanelValue::Toggle(true));
    let values = tool.commit_values();
    assert_eq!(values["angle"], typed("360 deg"));
    assert_eq!(values["direction"], chosen("Default"));
}

#[test]
fn the_to_extent_shows_from_and_to_and_requires_a_face() {
    let mut tool = revolve_tool();
    let shown_to = |field| is_shown(COMMAND, field, &panel_map([("extent", chosen("To"))]));
    assert!(shown_to("from") && shown_to("to_face"));
    assert!(!shown_to("angle") && !shown_to("angle2") && !shown_to("direction"));
    tool.on_panel_edit("extent", chosen("To"));
    let spec = tool.panel_spec();
    assert!(!spec.is_valid(), "empty To face must disable OK");
    assert!(spec.refused_fields.contains("to_face"));
    tool.on_panel_edit("extent", chosen("Angle"));
    assert!(!tool.panel_spec().refused_fields.contains("to_face"));
}
