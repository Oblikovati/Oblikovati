// SPDX-License-Identifier: GPL-2.0-only
//! Styled sketch text, and text that is linked to a parameter (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// An open sketch, and the parameter `width` = 25 mm.
fn bench() -> SketchBench {
    let mut bench = SketchBench::open();
    let width = json!({"name": "width", "expression": "25 mm"});
    bench.ok(METHOD_PARAMETERS_ADD, width);
    bench
}

fn add_text(bench: &mut SketchBench, mut fields: Value) -> Result<u64, String> {
    fields["sketchIndex"] = json!(bench.sketch);
    fields["anchor"] = json!([0, 0]);
    fields["height"] = json!("5 mm");
    let added = bench.call(METHOD_SKETCH_ADD_TEXT, fields)?;
    Ok(added["entityId"].as_u64().expect("text"))
}

fn linked_width(bench: &mut SketchBench) -> u64 {
    let field = json!({"at": 4, "kind": "modelParameter", "parameter": "width", "precision": 1});
    let text = json!({"text": "W = \u{fffc}", "linkedFields": [field]});
    add_text(bench, text).expect("linked text")
}

fn style(bench: &mut SketchBench, text: u64) -> Value {
    let request = json!({"sketchIndex": bench.sketch, "entityId": text});
    bench.ok(METHOD_SKETCH_GET_TEXT, request)["style"].clone()
}

fn edit(bench: &mut SketchBench, text: u64, mut change: Value) -> Value {
    change["sketchIndex"] = json!(bench.sketch);
    change["entityId"] = json!(text);
    bench.ok(METHOD_SKETCH_EDIT_TEXT, change)["style"].clone()
}

/// The first text as the viewport shows it.
fn shown(bench: &SketchBench) -> String {
    let document = bench.workspace.document(bench.document).expect("document");
    let part = document.as_part().expect("part").document();
    let sketch = &part.sketches().sketches()[0];
    let resolved = (sketch.geometry()).text_display_geometry(part.parameters(), "P");
    assert!(resolved.1.is_empty(), "{:?}", resolved.1);
    resolved.0.texts()[0].style.content.clone()
}

#[test]
fn a_linked_text_follows_the_value_and_the_name_of_its_parameter() {
    let mut bench = bench();
    let text = linked_width(&mut bench);
    assert_eq!(shown(&bench), "W = 25.0");
    let change = json!({"name": "width", "expression": "40 mm"});
    bench.ok(METHOD_PARAMETERS_SET, change);
    let rename = json!({"name": "width", "newName": "span"});
    bench.ok(METHOD_PARAMETERS_RENAME, rename);
    assert_eq!(shown(&bench), "W = 40.0");
    let field = style(&mut bench, text)["linkedFields"][0].clone();
    assert_eq!(field["parameter"], "span", "{field}");
}

#[test]
fn a_link_to_an_unknown_parameter_is_refused_by_name() {
    let mut bench = bench();
    let field = json!({"at": 0, "kind": "modelParameter", "parameter": "depth"});
    let text = json!({"text": "\u{fffc}", "linkedFields": [field]});
    let cause = add_text(&mut bench, text).expect_err("no such parameter");
    assert!(cause.contains("\"depth\""), "{cause}");
}

#[test]
fn an_edit_changes_the_styles_of_the_characters() {
    let mut bench = bench();
    let text = json!({"text": "Hole", "justify": "center"});
    let text = add_text(&mut bench, text).expect("text");
    assert_eq!(style(&mut bench, text)["hAlign"], "center");
    let bold = json!([{"start": 0, "end": 2, "bold": true}]);
    let change = json!({"formattingRuns": bold, "lineSpacing": {"mode": "double"}});
    let styled = edit(&mut bench, text, change);
    assert_eq!(styled["formattingRuns"], bold);
    assert_eq!(styled["lineSpacing"]["mode"], "double");
    let higher = edit(&mut bench, text, json!({"height": "8 mm"}));
    assert_eq!(higher["formattingRuns"], bold, "a format edit keeps them");
    let plain = edit(&mut bench, text, json!({"text": "Shaft"}));
    assert_eq!(plain["formattingRuns"], Value::Null, "new text is plain");
    assert_eq!(plain["lineSpacing"]["mode"], "double");
}

#[test]
fn an_edit_of_the_height_keeps_the_link() {
    let mut bench = bench();
    let text = linked_width(&mut bench);
    edit(&mut bench, text, json!({"height": "8 mm"}));
    assert_eq!(shown(&bench), "W = 25.0");
}

#[test]
fn the_text_tool_links_a_name_in_angle_brackets_and_styles_the_text() {
    let mut bench = bench();
    bench.type_line("TEXT");
    for (field, value) in [("text", "<width> <x> wide"), ("text_style", "Bold")] {
        let value = PanelValue::Text(value.into());
        let edited = bench.workspace.edit_active_tool_field(field, value);
        assert_eq!(edited.error, "", "{field}");
    }
    bench.type_line("0,0");
    bench.type_line("");
    assert_eq!(shown(&bench), "25.000 <x> wide");
    let id = bench.of_kind("text")[0]["id"].as_u64().expect("text");
    let runs = style(&mut bench, id)["formattingRuns"].clone();
    assert_eq!(runs, json!([{"start": 0, "end": 10, "bold": true}]));
}

#[test]
fn the_text_tool_styles_the_characters_between_two_marks() {
    let mut bench = bench();
    bench.type_line("TEXT");
    let typed = PanelValue::Text("M<b>8<i>x</i></b> <width>".into());
    let edited = bench.workspace.edit_active_tool_field("text", typed);
    assert_eq!(edited.error, "");
    bench.type_line("0,0");
    bench.type_line("");
    assert_eq!(shown(&bench), "M8x 25.000");
    let id = bench.of_kind("text")[0]["id"].as_u64().expect("text");
    let runs = style(&mut bench, id)["formattingRuns"].clone();
    let expected = json!([
        {"start": 1, "end": 2, "bold": true},
        {"start": 2, "end": 3, "bold": true, "italic": true}
    ]);
    assert_eq!(runs, expected);
}
