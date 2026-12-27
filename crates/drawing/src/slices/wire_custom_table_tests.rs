// SPDX-License-Identifier: GPL-2.0-only
//! A custom table can have a title, or the rows of a file (#4399).

use super::*;
use serde_json::{Value, json};

fn request(extra: Value) -> String {
    let mut request = json!({"name": "Cuts", "xmm": 20., "ymm": 200., "headers": null});
    let fields = request.as_object_mut().unwrap();
    fields.extend(extra.as_object().unwrap().clone());
    request.to_string()
}

fn table(doc: &DrawingDocument) -> &DrawingGeneralTableDefinition {
    doc.general_tables_on_sheet(0)[0]
}

#[test]
fn a_title_is_above_the_headers_of_the_request() {
    let mut doc = DrawingDocument::new();
    let titled =
        json!({"title": "CUTS", "headers": ["Item", "Length"], "rows": [["Rail", "40"], ["Post"]]});
    let reply = handle_add_custom_table(&mut doc, &request(titled)).unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(reply["annotation"]["kind"], "customTable");
    assert_eq!(reply["annotation"]["name"], "Cuts");
    assert_eq!(reply["annotation"]["rowCount"], 2);
    let table = table(&doc);
    assert_eq!((table.title.as_str(), table.show_title), ("CUTS", true));
    assert_eq!(table.columns[1].heading, "Length");
    assert_eq!(table.rows[1].cells, ["Post", ""]);
}

#[test]
fn cells_that_do_not_fit_the_headers_are_refused() {
    let mut doc = DrawingDocument::new();
    let wide = json!({"title": "CUTS", "headers": ["Item"], "rows": [["Rail", "40"]]});
    let refused = handle_add_custom_table(&mut doc, &request(wide)).unwrap_err();
    assert!(refused.to_string().contains("at most 1 cells"), "{refused}");
    let empty = json!({"title": "CUTS", "headers": []});
    let refused = handle_add_custom_table(&mut doc, &request(empty)).unwrap_err();
    assert!(
        refused.to_string().contains("at least one column"),
        "{refused}"
    );
    assert!(doc.sheets()[0].annotations.is_empty());
}

#[test]
fn a_source_does_not_go_together_with_cells() {
    let source = json!({"path": "cuts.csv"});
    for (field, cells) in [("headers", json!(["Item"])), ("rows", json!([["Rail"]]))] {
        let both = json!({"source": source, field: cells});
        let refused = DrawingCommandSlice::custom_table_file(&request(both)).unwrap_err();
        assert!(
            refused.to_string().contains("without headers and rows"),
            "{refused}"
        );
    }
    let own = request(json!({"headers": ["Item"]}));
    assert_eq!(DrawingCommandSlice::custom_table_file(&own).unwrap(), None);
}

#[test]
fn the_first_row_of_a_file_is_the_headings_or_a_row_of_the_table() {
    let content = "Item,Length\nRail,40\n";
    for (is_heading, heading, rows) in [(true, "Item", 1), (false, "", 2)] {
        let mut doc = DrawingDocument::new();
        let source = json!({"path": "cuts.csv", "firstRowHeaders": is_heading});
        let linked = request(json!({"source": source, "title": "CUTS"}));
        DrawingCommandSlice::add_linked_table(&mut doc, &linked, content).unwrap();
        let table = table(&doc);
        assert_eq!(table.columns[0].heading, heading);
        assert_eq!(table.rows.len(), rows);
        assert_eq!(table.csv_path(), Some("cuts.csv"));
        assert!(!table.differs_from_csv(content), "the file did not change");
    }
}

#[test]
fn a_table_without_a_title_has_no_title_row() {
    let mut doc = DrawingDocument::new();
    let linked = request(json!({"source": {"path": "cuts.csv"}}));
    DrawingCommandSlice::add_linked_table(&mut doc, &linked, "Rail,40").unwrap();
    assert!(!table(&doc).show_title);
    let refused = DrawingCommandSlice::add_linked_table(&mut doc, &request(json!({})), "Rail,40");
    assert!(refused.is_err(), "the request has no source");
}
