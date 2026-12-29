// SPDX-License-Identifier: GPL-2.0-only
use crate::{codec::PartCodec, document::PartDocument};
use oblikovati_foundation::DocumentId;

fn part() -> PartDocument {
    PartDocument::new(DocumentId::new(1).expect("id"), "Visibility")
}

fn saved(doc: &PartDocument) -> String {
    let encoded = PartCodec::save_opd(doc).expect("save_opd");
    String::from_utf8(encoded).expect("a text package")
}

fn reopened(doc: &PartDocument) -> PartDocument {
    PartCodec::load_opd(saved(doc).as_bytes()).expect("load_opd")
}

#[test]
fn a_hidden_body_stays_hidden_after_save_and_open() {
    let mut doc = part();
    doc.set_body_visible("aa", false);
    doc.set_work_surface_visible("bb", false);
    let opened = reopened(&doc);
    assert!(!opened.body_visible("aa"));
    assert!(!opened.body_visible("bb"));
    assert!(!opened.work_surface_visible("bb"));
    assert!(opened.body_visible("cc"));
}

#[test]
fn a_body_that_is_shown_over_a_hidden_surface_keeps_both_values() {
    let mut doc = part();
    doc.set_body_visible("aa", true);
    doc.set_work_surface_visible("aa", false);
    let opened = reopened(&doc);
    assert!(opened.body_visible("aa"));
    assert!(!opened.work_surface_visible("aa"));
}

#[test]
fn a_file_without_the_section_shows_each_body() {
    let text = saved(&part());
    assert!(!text.contains("bodyVisibility"), "{text}");
    let opened = PartCodec::load_opd(text.as_bytes()).expect("load_opd");
    assert!(opened.body_visible("aa"));
}

#[test]
fn the_section_goes_away_when_the_body_is_shown_again() {
    let mut doc = part();
    doc.set_body_visible("aa", false);
    assert!(saved(&doc).contains("bodyVisibility"));
    let mut opened = reopened(&doc);
    opened.set_body_visible("aa", true);
    assert!(!saved(&opened).contains("bodyVisibility"));
}

#[test]
fn a_wrong_section_is_an_error_with_its_value() {
    let mut doc = part();
    doc.set_body_visible("aa", false);
    let wrong = saved(&doc).replace("aa: false", "aa: maybe");
    let cause = PartCodec::load_opd(wrong.as_bytes()).expect_err("a wrong value");
    let text = cause.to_string();
    assert!(
        text.contains("bodyVisibility") && text.contains("maybe"),
        "{text}"
    );
}
