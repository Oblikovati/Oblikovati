// SPDX-License-Identifier: GPL-2.0-only
//! The direction and the two distances in the Extrude panel (#4424).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    extrude::COMMAND,
    shown_fields::is_shown,
    spec::panel_map,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_command_core::{
    CommandSlice, PanelControlSpec, PanelValue, ToolLaunchMode, ToolStepOutcome,
};

const ASYMMETRIC: &str = "Asymmetric";

type Field = (&'static str, PanelValue);

/// The square with a side of 1 cm, 20 mm deep in this direction.
fn extruded(direction: &str, more: &[Field]) -> Fixture {
    let mut part = fixture();
    let mut fields = vec![
        ("profiles", selected(["sketch:2/profile/0"])),
        ("direction", chosen(direction)),
        ("distance", typed("20 mm")),
    ];
    fields.extend(more.iter().cloned());
    part.panel(Kind::Extrude, &fields);
    part
}

/// The body has its two ends at these heights, in centimeters.
fn assert_ends(mut part: Fixture, low: f64, high: f64) {
    part.face([1.5, 0.5, high], [0.0, 0.0, 1.0]);
    part.face([1.5, 0.5, low], [0.0, 0.0, -1.0]);
    part.assert_volume(high - low);
}

#[test]
fn each_direction_has_its_side_of_the_sketch() {
    assert_ends(extruded("Default", &[]), 0.0, 2.0);
    assert_ends(extruded("Flipped", &[]), -2.0, 0.0);
    assert_ends(extruded("Symmetric", &[]), -1.0, 1.0);
}

#[test]
fn an_asymmetric_extrusion_has_a_distance_for_each_side() {
    assert_ends(extruded(ASYMMETRIC, &[]), -1.0, 2.0);
    let second = [("distance2", typed("5 mm"))];
    assert_ends(extruded(ASYMMETRIC, &second), -0.5, 2.0);
}

#[test]
fn a_cut_through_all_can_go_to_the_other_side() {
    // The cut removes the side above or below the sketch, and the other side stays.
    for (direction, kept) in [("Default", -1.0), ("Flipped", 1.0)] {
        let mut part = extruded(ASYMMETRIC, &[("distance2", typed("20 mm"))]);
        let cut = [
            ("profiles", selected(["sketch:2/profile/0"])),
            ("extent", chosen("Through All")),
            ("direction", chosen(direction)),
            ("boolean", chosen("Cut")),
        ];
        part.panel(Kind::Extrude, &cut);
        part.face([1.5, 0.5, 2.0 * kept], [0.0, 0.0, kept]);
        part.assert_volume(2.0);
    }
}

#[test]
fn the_reverse_button_changes_the_sign_of_the_taper() {
    let slice = PartFeatureSlice::new(Kind::Extrude);
    let tool = slice.start_tool(ToolLaunchMode::Create).into_option();
    let mut tool = tool.expect("the tool of an extrusion");
    for (taper, reversed) in [
        ("5 deg", "-5 deg"),
        ("-5 deg", "5 deg"),
        ("2 deg + 3 deg", "-1 * (2 deg + 3 deg)"),
    ] {
        tool.on_panel_edit("taper", typed(taper));
        let outcome = tool.on_panel_edit("reverse_taper", PanelValue::Toggle(true));
        assert!(matches!(outcome, ToolStepOutcome::Continue { .. }));
        assert_eq!(tool.commit_values()["taper"], typed(reversed));
        assert!(tool.panel_spec().diagnostics.is_empty(), "{reversed}");
    }
}

#[test]
fn the_panel_shows_only_the_fields_of_the_choices() {
    let shown = |field, extent, direction| {
        let values = [("extent", chosen(extent)), ("direction", chosen(direction))];
        is_shown(COMMAND, field, &panel_map(values))
    };
    assert!(shown("distance2", "Distance", ASYMMETRIC));
    assert!(!shown("distance2", "Distance", "Default"));
    assert!(shown("distance2", "Through All", ASYMMETRIC));
    assert!(shown("distance", "Distance", "Default"));
    assert!(!shown("distance", "To Face", "Default"));
    assert!(shown("to_face", "To Face", "Default"));
    assert!(!shown("to_face", "Distance", "Default"));
}

#[test]
fn the_extent_to_a_face_waits_for_the_face() {
    let tool = PartFeatureSlice::new(Kind::Extrude).start_tool(ToolLaunchMode::Create);
    let mut tool = tool.into_option().expect("the tool of an extrude");
    tool.on_panel_edit("profiles", selected(["sketch:2/profile/0"]));
    assert!(tool.panel_spec().is_valid());
    tool.on_panel_edit("extent", chosen("To Face"));
    let waiting = tool.panel_spec();
    assert!(waiting.refused_fields.contains("to_face"));
    assert!(!waiting.is_valid());
    let mut controls = waiting.sections.iter().flat_map(|it| &it.controls);
    let needs_an_item = |control: &PanelControlSpec| matches!(control, PanelControlSpec::Selector { id, min_count: 1, .. } if id == "to_face");
    assert!(controls.any(needs_an_item), "{waiting:?}");
    tool.on_panel_edit("to_face", selected(["body/0/face/2"]));
    assert!(tool.panel_spec().is_valid());
}
