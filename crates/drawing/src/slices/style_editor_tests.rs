// SPDX-License-Identifier: GPL-2.0-only
//! A change of a style shows in its dimensions, and a copy is independent (#4434).

use super::*;
use crate::model::{DrawingDimensionDefinition, DrawingDimensionKind};

const ISO: &str = "Default (ISO)";
const COPY: &str = "Copy of Default (ISO)";

fn drawing() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    let ends = [[0.0; 2], [12.7, 0.0], [5.0, 5.0]];
    let kind = DrawingDimensionKind::LinearHorizontal;
    let own = DrawingDimensionDefinition::new("D1", "V1", kind, ends[0], ends[1], ends[2], 12.7);
    doc.add_drawing_dimension(0, own).unwrap();
    doc
}

fn shown(doc: &DrawingDocument) -> String {
    let own = doc.dimensions_on_sheet(0)[0];
    let style = doc.resolve_dimension_style(own.style_name.as_deref());
    own.format_wire_text("horizontal", &style)
}

fn edits<const N: usize>(values: [(&str, PanelValue); N]) -> Edits {
    values.map(|(id, value)| (id.to_owned(), value)).into()
}

#[test]
fn a_copy_changes_only_the_dimension_that_has_it() {
    let mut doc = drawing();
    DrawingCommandSlice::copy_dimension_style(&mut doc, ISO, COPY, true).unwrap();
    let inches = edits([
        ("unit", PanelValue::Choice("Inches".into())),
        ("unit_string", PanelValue::Toggle(true)),
    ]);
    DrawingCommandSlice::save_dimension_style(&mut doc, COPY, &inches).unwrap();
    assert_eq!(
        shown(&doc),
        "12.70",
        "the style of the standard is the same"
    );
    DrawingCommandSlice::assign_dimension_style(&mut doc, "D1", Some(COPY)).unwrap();
    assert_eq!(shown(&doc), "0.50 in");
    let style = DrawingCommandSlice::style_of_dimension(&doc, "D1");
    assert_eq!(style.as_deref(), Some(COPY));
    assert_eq!(
        DrawingCommandSlice::dimension_style_names(&doc),
        [ISO, COPY]
    );
    DrawingCommandSlice::assign_dimension_style(&mut doc, "D1", None).unwrap();
    assert_eq!(shown(&doc), "12.70");
}

#[test]
fn the_zeros_and_the_marker_of_a_style_show_in_the_value() {
    let mut doc = drawing();
    let values = edits([
        ("unit", PanelValue::Choice("Inches".into())),
        ("leading", PanelValue::Toggle(false)),
        ("trailing", PanelValue::Toggle(false)),
        ("marker", PanelValue::Choice(", Comma".into())),
    ]);
    DrawingCommandSlice::save_dimension_style(&mut doc, ISO, &values).unwrap();
    assert_eq!(shown(&doc), ",5");
    let values = edits([
        ("unit", PanelValue::Choice("Millimeters".into())),
        ("method", PanelValue::Choice("Reference".into())),
        ("alternate", PanelValue::Toggle(true)),
    ]);
    DrawingCommandSlice::save_dimension_style(&mut doc, ISO, &values).unwrap();
    // The marker and the zeros of the style are for both units.
    assert_eq!(shown(&doc), "(12,7) [,5 in]");
}

#[test]
fn edits_show_in_the_pages_before_they_are_saved() {
    let doc = drawing();
    let changed = edits([("unit_string", PanelValue::Toggle(true))]);
    let pages = DrawingCommandSlice::dimension_style_pages(&doc, ISO, &changed).unwrap();
    let titles: Vec<_> = pages.iter().map(|page| page.title.as_str()).collect();
    let expected = [
        "Units",
        "Alternate Units",
        "Display",
        "Text",
        "Tolerance",
        "Options",
        "Notes and Leaders",
    ];
    assert_eq!(titles, expected);
    let is_on = |it: &Control| matches!(it, Control::Toggle { id, checked: true, .. } if id == "unit_string");
    assert!(pages[0].controls.iter().any(is_on));
    assert_eq!(shown(&doc), "12.70");
}

#[test]
fn a_wrong_value_and_a_wrong_name_are_refused() {
    let mut doc = drawing();
    let wrong = edits([("text_height", PanelValue::Text("-2".into()))]);
    let refusal = DrawingCommandSlice::save_dimension_style(&mut doc, ISO, &wrong);
    assert!(refusal.unwrap_err().to_string().contains("got \"-2\""));
    assert!(DrawingCommandSlice::assign_dimension_style(&mut doc, "D1", Some("Old")).is_err());
    assert!(DrawingCommandSlice::assign_dimension_style(&mut doc, "D9", None).is_err());
}

#[test]
fn a_copy_outside_the_standard_is_not_offered() {
    let mut doc = drawing();
    DrawingCommandSlice::copy_dimension_style(&mut doc, ISO, COPY, false).unwrap();
    assert_eq!(DrawingCommandSlice::dimension_style_names(&doc), [ISO]);
    assert!(DrawingCommandSlice::dimension_style_pages(&doc, COPY, &Edits::new()).is_ok());
}
