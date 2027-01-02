// SPDX-License-Identifier: GPL-2.0-only
//! The sentences of the features, and the claims that they make.

use super::claims::{Claim, Display, Dock, read};

fn claims(text: &str) -> Vec<Claim> {
    read(text).unwrap_or_else(|cause| panic!("{cause}"))
}

#[test]
fn a_mark_and_a_panel_are_two_claims_about_one_name() {
    let wanted = [
        Claim::Checked("Modify", false),
        Claim::Panel("Modify", false),
        Claim::Area(None, false),
    ];
    let text = "Modify is unchecked and its main panel and additional commands are hidden";
    assert_eq!(claims(text), wanted);
}

#[test]
fn the_list_and_its_marks_are_separate_claims() {
    assert_eq!(
        claims("the panel list shows Modify checked and Parameters unchecked"),
        [
            Claim::List(true),
            Claim::Checked("Modify", true),
            Claim::Checked("Parameters", false)
        ]
    );
}

#[test]
fn a_panel_stands_between_two_others_on_a_ribbon_that_floats() {
    assert_eq!(
        claims("the Modify group appears between Create and Explore in the floating ribbon"),
        [
            Claim::Panel("Modify", true),
            Claim::Between("Create", "Modify", "Explore"),
            Claim::Dock(Dock::Floating)
        ]
    );
}

#[test]
fn a_word_after_without_is_not_there() {
    assert_eq!(
        claims("the Sketch ribbon is visible without the Pattern panel"),
        [Claim::Tab("Sketch", true), Claim::Panel("Pattern", false)]
    );
}

#[test]
fn a_minimized_ribbon_is_a_claim_about_its_form() {
    let text = "the menus close and the ribbon remains minimized to tabs";
    let wanted = [
        Claim::List(false),
        Claim::Menu(false),
        Claim::Display(Display::Tabs),
    ];
    assert_eq!(claims(text), wanted);
}

/// A check that does not know a word must not pass without it.
#[test]
fn a_sentence_with_an_unknown_word_has_no_claims() {
    let refused = read("the Modify panel is visible and glows");
    assert!(refused.is_err_and(|cause| cause.contains("glows")));
}

/// A step without claims fails in a live run only; this test shows it before.
#[test]
fn each_bound_sentence_has_claims() {
    let sources = [
        include_str!("display_given.rs"),
        include_str!("display_then.rs"),
        include_str!("expansion_given.rs"),
        include_str!("expansion_then.rs"),
        include_str!("visibility_given.rs"),
        include_str!("visibility_then.rs"),
    ];
    let lines = sources.iter().flat_map(|it| it.lines());
    let bound = lines.filter_map(|it| it.split_once("(\"")?.1.strip_suffix("\")]"));
    let refused: Vec<_> = bound.filter_map(|it| read(it).err()).collect();
    assert!(refused.is_empty(), "sentences without claims: {refused:#?}");
}

/// "unpinned" was a word without a meaning, and "expanded" did not tell about the commands below.
#[test]
fn an_expanded_panel_has_its_additional_commands_without_the_pin() {
    let sentences = [
        "the 3D Model Modify panel is expanded and unpinned",
        "the unpinned Modify additional command area is open",
    ];
    for text in sentences {
        let claims = read(text).unwrap();
        assert!(
            claims.contains(&Claim::Area(Some("Modify"), true)),
            "{text}: {claims:?}"
        );
        assert!(claims.contains(&Claim::Pinned(false)), "{text}: {claims:?}");
    }
}

#[test]
fn both_areas_are_open_when_the_sentence_names_two_panels() {
    let text = "both the Modify and Simplification additional command areas are visible";
    let areas = ["Modify", "Simplification"].map(|name| Claim::Area(Some(name), true));
    assert_eq!(read(text).unwrap(), areas);
}
