// SPDX-License-Identifier: GPL-2.0-only
use super::super::tests::{parameter_row, parameter_view};
use super::*;

fn search(text: &str, class: usize) -> RowSearch {
    RowSearch {
        text: text.into(),
        class,
    }
}

#[test]
fn search_matches_name_equation_and_comment_without_changing_section_identity() {
    let view = parameter_view();
    for text in ["width", "4 cm", "SEARCHABLE"] {
        assert!(search(text, 0).admits(&view.rows[0], "user"), "{text}");
    }
    assert!(!search("", 0).admits(&view.rows[0], "model"));
    assert!(search("reference", 0).admits(&view.rows[3], "reference"));
    assert!(!search("missing", 0).admits(&view.rows[0], "user"));
}

#[test]
fn each_class_shows_only_its_rows() {
    let mut row = parameter_row(1, "width", "user", "4 cm", "mm");
    let shown = |row: &GuiParameterRow| {
        let classes = (0..CLASSES.len()).filter(|class| search("", *class).admits(row, "user"));
        classes.map(|class| CLASSES[class]).collect::<Vec<_>>()
    };
    assert_eq!(shown(&row), ["All", "Non-Key", "Unused"]);
    row.detail.is_key = true;
    row.detail.renamed = true;
    row.detail.exposed_as_property = true;
    row.detail.dependents = Some(vec!["depth".into()]);
    assert_eq!(shown(&row), ["All", "Key", "Renamed", "Exported"]);
}

#[test]
fn a_model_parameter_is_never_unused() {
    let row = parameter_row(1, "d0", "model", "4 cm", "mm");
    assert!(!is_unused(&row));
}
