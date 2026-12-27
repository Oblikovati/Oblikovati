// SPDX-License-Identifier: GPL-2.0-only
//! The creation method in the Mirror panel (#4432).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    shown_fields::is_shown,
    spec::panel_map,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_command_core::{CommandSlice, InteractiveTool, PanelValue, ToolLaunchMode};

type Field = (&'static str, PanelValue);

/// A box with one chamfer, and the panel fields of the mirror of that chamfer.
fn chamfered() -> (Fixture, Vec<Field>) {
    let mut part = fixture();
    part.add_box();
    let edge = format!("edge:{}", part.edges().swap_remove(0).0);
    let values = [("edges", selected([&edge])), ("distance", typed("1 mm"))];
    let source = format!("feature:{}", part.panel(Kind::Chamfer, &values)["id"]);
    let fields = vec![
        ("sources", selected([&source])),
        ("mirror_plane", selected(["origin/plane/yz"])),
        ("mode", chosen("Features")),
    ];
    (part, fields)
}

#[test]
fn the_panel_gives_its_creation_method_to_the_mirror() {
    let (mut part, mut fields) = chamfered();
    fields.push(("creation_method", chosen("Adjust")));
    // The kernel has no adjustment of a mirrored feature, thus the reason names the option.
    part.assert_panel_refused(Kind::Mirror, &fields, "Edit Mirror Pattern Failure");
}

#[test]
fn only_a_mirror_of_features_has_a_creation_method() {
    let shown = |mode| {
        is_shown(
            "Pattern.Mirror",
            "creation_method",
            &panel_map([("mode", chosen(mode))]),
        )
    };
    assert!(shown("Features") && !shown("Solid"));
}

fn mirror_tool() -> Box<dyn InteractiveTool> {
    let tool = PartFeatureSlice::new(Kind::Mirror).start_tool(ToolLaunchMode::Create);
    tool.into_option().expect("the tool of a mirror")
}

/// A click on Features after the selection of a feature took the feature away (#4402).
#[test]
fn a_new_panel_mirrors_features() {
    let mut tool = mirror_tool();
    tool.on_panel_edit("sources", selected(["feature:3"]));
    tool.on_panel_edit("mode", chosen("Features"));
    assert_eq!(tool.commit_values()["sources"], selected(["feature:3"]));
}

/// The solid of the first mode is not a feature, thus the other mode must not keep it.
#[test]
fn another_mode_starts_without_sources_and_keeps_the_plane() {
    let mut tool = mirror_tool();
    tool.on_panel_edit("mode", chosen("Solid"));
    tool.on_panel_edit("sources", selected(["body:0"]));
    tool.on_panel_edit("mirror_plane", selected(["origin/plane/yz"]));
    tool.on_panel_edit("mode", chosen("Solid"));
    assert_eq!(tool.commit_values()["sources"], selected(["body:0"]));
    tool.on_panel_edit("mode", chosen("Features"));
    let values = tool.commit_values();
    assert_eq!(values["sources"], PanelValue::Selection(Vec::new()));
    assert_eq!(values["mirror_plane"], selected(["origin/plane/yz"]));
    assert!(!tool.panel_spec().is_valid());
}

/// The mirror of a solid also copies the surfaces that the user adds (#4402).
#[test]
fn a_mirror_of_a_solid_can_include_a_surface() {
    let mut part = fixture();
    part.add_box();
    let solid = part.doc.features().features().last().unwrap().id().0;
    let surface = part.add_surface(4.0, 1.0).replace("body:", "feature:");
    let mut fields = vec![
        ("mode", chosen("Solid")),
        ("sources", selected([&format!("feature:{solid}")])),
        ("mirror_plane", selected(["origin/plane/yz"])),
    ];
    let mut alone = part.clone_of();
    alone.panel(Kind::Mirror, &fields);
    fields.push(("surfaces", selected([&surface])));
    part.panel(Kind::Mirror, &fields);
    assert_eq!(part.body_count(), alone.body_count() + 1);
}

#[test]
fn only_a_mirror_of_a_solid_has_surfaces() {
    let shown = |mode| {
        let values = panel_map([("mode", chosen(mode))]);
        is_shown("Pattern.Mirror", "surfaces", &values)
    };
    assert!(shown("Solid") && !shown("Features"));
}
