// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Hole panel that depend on each other, and the panel of an existing hole.
use super::fields::{bore_note, is_shown, refusal};
use crate::{
    feature::{hole::HoleRecipe, part::PartFeatureDefinition},
    features::{
        PartFeatureKind as Kind,
        panel_edit::shown_values,
        spec::InitialPanelValues,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
};
use oblikovati_command_core::PanelValue;

type Given<'a> = &'a [(&'a str, PanelValue)];

fn values(given: Given<'_>) -> InitialPanelValues {
    let given = given.iter().cloned();
    given.map(|(id, value)| (id.to_owned(), value)).collect()
}

fn hole(given: Given<'_>) -> (Fixture, HoleRecipe) {
    let mut part = fixture();
    part.add_box();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let mut all = vec![("placement", selected([&top]))];
    all.extend_from_slice(given);
    part.panel(Kind::Hole, &all);
    let PartFeatureDefinition::Hole(hole) = part.last() else {
        panic!("{:?}: expected a hole", part.last());
    };
    let recipe = hole.recipe();
    (part, recipe)
}

fn assert_shown(given: Given<'_>, shown: &[&str], hidden: &[&str]) {
    let values = values(given);
    for (fields, expected) in [(shown, true), (hidden, false)] {
        for field in fields {
            assert_eq!(is_shown(field, &values), expected, "{field} for {values:?}");
        }
    }
}

#[test]
fn the_type_of_the_hole_selects_the_fields_of_its_size() {
    let threads = ["thread_type", "full_depth", "thread_direction"];
    assert_shown(&[], &["diameter"], &["fastener", "fit", "thread"]);
    assert_shown(&[], &["placement", "extend_start"], &threads);
    let clearance = [("hole_type", chosen("Clearance"))];
    assert_shown(&clearance, &["fastener", "fit"], &["diameter", "thread"]);
    let tapped = [("hole_type", chosen("Tapped"))];
    assert_shown(&tapped, &threads, &["diameter", "fastener"]);
    assert_shown(&tapped, &["thread"], &["thread_unified", "thread_pipe"]);
    let unified = [
        ("hole_type", chosen("Tapped")),
        ("thread_type", chosen("ANSI Unified Screw Threads")),
    ];
    assert_shown(&unified, &["thread_unified"], &["thread", "thread_pipe"]);
    let taper = [("hole_type", chosen("Taper Tapped"))];
    assert_shown(&taper, &["thread_pipe"], &["thread", "thread_type"]);
}

#[test]
fn the_end_and_the_seat_select_their_fields() {
    let sizes = ["seat_diameter", "seat_depth", "seat_angle"];
    assert_shown(&[], &["seat", "termination"], &sizes);
    assert_shown(&[], &[], &["depth", "drill_point", "termination_surface"]);
    let sink = [("seat", chosen("Countersink"))];
    assert_shown(&sink, &["seat_diameter", "seat_angle"], &["seat_depth"]);
    let step = [("seat", chosen("Spotface"))];
    assert_shown(&step, &["seat_diameter", "seat_depth"], &["seat_angle"]);
    let mut blind = vec![("termination", chosen("Distance"))];
    assert_shown(&blind, &["depth", "drill_point"], &["tip_angle"]);
    blind.push(("drill_point", chosen("Angle")));
    assert_shown(&blind, &["tip_angle"], &["termination_surface"]);
    let surface = [("termination", chosen("To Surface"))];
    assert_shown(&surface, &["termination_surface"], &["depth"]);
}

/// The reason why the panel refuses one of these fields.
fn refused(given: Given<'_>) -> Option<String> {
    let (values, part) = (values(given), fixture());
    let sheet = part.doc.parameters();
    let fields = ["seat", "seat_diameter", "termination_surface"];
    let mut reasons = fields.iter().filter_map(|it| refusal(it, &values, sheet));
    reasons.next()
}

#[test]
fn a_seat_must_be_wider_than_the_bore() {
    let seat = |bore: &str, seat: &str| {
        refused(&[
            ("diameter", typed(bore)),
            ("seat", chosen("Counterbore")),
            ("seat_diameter", typed(seat)),
        ])
    };
    let reason = seat("4 mm", "4 mm").expect("a reason");
    assert!(
        reason.contains("more than the hole diameter 4 mm"),
        "{reason}"
    );
    assert!(seat("4 mm", "3").is_some());
    assert_eq!(seat("4 mm", "6 mm"), None);
    let loose = [
        ("hole_type", chosen("Clearance")),
        ("fastener", chosen("M10")),
        ("fit", chosen("Loose")),
        ("seat", chosen("Countersink")),
        ("seat_diameter", typed("12 mm")),
    ];
    assert!(refused(&loose).is_some());
}

#[test]
fn a_taper_pipe_thread_has_no_seat_and_a_surface_must_have_a_reference() {
    let mut taper = vec![
        ("hole_type", chosen("Taper Tapped")),
        ("seat", chosen("Countersink")),
        ("seat_diameter", typed("9 mm")),
    ];
    let reason = refused(&taper).expect("a reason");
    assert!(reason.contains("expected None"), "{reason}");
    taper[1].1 = chosen("None");
    assert_eq!(refused(&taper), None);
    let mut end = vec![("termination", chosen("To Surface"))];
    assert!(refused(&end).is_some());
    end.push(("termination_surface", selected(["origin/plane/xy"])));
    assert_eq!(refused(&end), None);
}

#[test]
fn the_panel_shows_the_diameter_of_a_fastener_and_of_a_tap() {
    let note = |given: Given<'_>| bore_note(&values(given), fixture().doc.parameters());
    assert_eq!(note(&[]), None);
    let clearance = [
        ("hole_type", chosen("Clearance")),
        ("fastener", chosen("#4")),
        ("fit", chosen("Loose")),
    ];
    // 0.144 in, the drill number 27.
    let text = "Hole Diameter 3.658 mm".to_owned();
    assert_eq!(note(&clearance), Some(("fit", text)));
    let tapped = [("hole_type", chosen("Tapped"))];
    let text = "Hole Diameter 5 mm".to_owned();
    assert_eq!(note(&tapped), Some(("thread", text)));
}

/// The panel shows these values again, and it can make the same hole from them.
fn assert_kept(given: Given<'_>) -> HoleRecipe {
    let (mut part, recipe) = hole(given);
    let id = part.doc.features().features().last().unwrap().id();
    let (slice, shown) = shown_values(&part.doc, id).unwrap();
    for (field, value) in given {
        assert_eq!(shown.get(*field), Some(value), "{field}");
    }
    let complete = slice.require_complete(&part.doc, &mut part.eval, id, &shown);
    assert_eq!(complete, Ok(()));
    recipe
}

#[test]
fn an_inch_fastener_stays_in_the_panel() {
    let recipe = assert_kept(&[
        ("hole_type", chosen("Clearance")),
        ("fastener", chosen("#4")),
        ("fit", chosen("Loose")),
    ]);
    let fastener = recipe.options.fastener.unwrap();
    assert_eq!(fastener.standard, "ASME B18.2.8");
}

#[test]
fn the_depth_and_the_direction_of_a_thread_stay_in_the_panel() {
    for (profile, list, name) in [
        ("ISO Metric profile", "thread", "M4x0.7"),
        ("ANSI Unified Screw Threads", "thread_unified", "#6-32 UNC"),
    ] {
        let recipe = assert_kept(&[
            ("hole_type", chosen("Tapped")),
            ("thread_type", chosen(profile)),
            (list, chosen(name)),
            ("full_depth", PanelValue::Toggle(true)),
            ("thread_direction", chosen("Left Hand")),
        ]);
        let thread = recipe.options.thread.unwrap();
        assert_eq!(thread.profile, profile);
        assert!(thread.full_depth && thread.left_hand);
    }
    let pipe = [
        ("hole_type", chosen("Taper Tapped")),
        ("thread_pipe", chosen("1/16-27 NPT")),
        ("full_depth", PanelValue::Toggle(false)),
    ];
    assert!(!assert_kept(&pipe).options.thread.unwrap().full_depth);
}

#[test]
fn the_seat_and_extend_start_stay_in_the_panel() {
    let recipe = assert_kept(&[
        ("diameter", typed("3 mm")),
        ("seat", chosen("Spotface")),
        ("seat_diameter", typed("6 mm")),
        ("extend_start", PanelValue::Toggle(true)),
    ]);
    assert!(recipe.options.extend_start);
}
