// SPDX-License-Identifier: GPL-2.0-only
//! The Body Name field of the panels that make a body (#4424, #4425).
use crate::feature::FeatureId;
use crate::features::{
    PartFeatureKind as Kind, PartFeatureSlice,
    spec::{InitialPanelValues, panel_map},
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use oblikovati_command_core::PanelValue;

const PROFILE: &str = "sketch:2/profile/0";
const EXTRUDE: &str = "Create.Extrude";

fn named(name: &str) -> PanelValue {
    PanelValue::Text(name.into())
}

fn names(part: &mut Fixture) -> Vec<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let rows = PartFeatureSlice::body_rows(&part.doc, &evaluated).unwrap();
    rows.into_iter().map(|row| row.name).collect()
}

fn shown(
    part: &mut Fixture,
    panel: (&str, Option<FeatureId>),
    values: &InitialPanelValues,
) -> Option<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    PartFeatureSlice::shown_body_name(&part.doc, &evaluated, panel, values)
}

fn block(name: &str) -> [(&str, PanelValue); 4] {
    [
        ("profiles", selected([PROFILE])),
        ("distance", typed("8 mm")),
        ("boolean", chosen("New Solid")),
        ("body_name", named(name)),
    ]
}

#[test]
fn a_new_body_gets_the_name_in_the_panel() {
    let mut part = fixture();
    part.panel(Kind::Extrude, &block("Solid1"));
    part.panel(Kind::Extrude, &block("b"));
    assert_eq!(names(&mut part), ["Solid1", "b"]);
    assert_eq!(part.doc.body_names().len(), 1, "a number is not a name");
}

#[test]
fn a_body_that_joins_another_one_keeps_the_old_name() {
    let mut part = fixture();
    part.panel(Kind::Extrude, &block("base"));
    let mut fields = block("b");
    fields[2].1 = chosen("Join");
    part.panel(Kind::Extrude, &fields);
    assert_eq!(names(&mut part), ["base"]);
}

#[test]
fn the_panel_shows_the_name_of_the_next_body() {
    let mut part = fixture();
    part.add_box();
    let new = panel_map([("boolean", chosen("New Solid"))]);
    let panel = (EXTRUDE, None);
    assert_eq!(shown(&mut part, panel, &new).as_deref(), Some("Solid2"));
    assert_eq!(shown(&mut part, panel, &panel_map([])), None, "a join");
    let surface = panel_map([("surface", ON), ("body_name", named("Solid2"))]);
    let panel = ("Create.Revolve", None);
    assert_eq!(shown(&mut part, panel, &surface).as_deref(), Some("Srf1"));
    let typed = panel_map([("body_name", named("Shaft"))]);
    assert_eq!(shown(&mut part, panel, &typed), None, "the user has a name");
}

#[test]
fn an_edit_shows_and_changes_the_name_and_not_the_feature() {
    let mut part = fixture();
    let id = part.panel(Kind::Extrude, &block("b"))["id"]
        .as_u64()
        .unwrap();
    let id = FeatureId(id);
    let before = part.last().clone();
    let empty = panel_map([("boolean", chosen("New Solid"))]);
    let panel = (EXTRUDE, Some(id));
    assert_eq!(shown(&mut part, panel, &empty).as_deref(), Some("b"));
    let mut edit = |name: &str| {
        let values = panel_map([("body_name", named(name))]);
        PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values).unwrap()
    };
    assert!(!edit("b"), "the same name is no change");
    assert!(edit("c"));
    assert_eq!(names(&mut part), ["c"]);
    assert_eq!(*part.last(), before);
}
