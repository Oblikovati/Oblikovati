// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::BASE_VIEW_FRONT;

fn drawing_with_a_view() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let view = DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 0.5, [100.0, 100.0]);
    doc.add_view_definition(0, view.unwrap()).unwrap();
    doc
}

#[test]
fn a_caption_shows_the_values_of_its_view_in_the_text_of_the_user() {
    let mut doc = drawing_with_a_view();
    let view = &doc.sheets()[0].views[0];
    assert_eq!(view.label_template(), "<View Identifier>  SCALE <Scale>");
    assert_eq!(view.label(), "VIEW1  SCALE 1:2");
    let bold = DrawingTextStyleRun {
        bold: true,
        ..DrawingTextStyleRun::plain("Front ")
    };
    let runs = vec![bold, DrawingTextStyleRun::plain("(<Scale>)")];
    doc.format_view_label(0, "VIEW1", ("Front (<Scale>)", runs))
        .unwrap();
    let view = &doc.sheets()[0].views[0];
    assert_eq!(view.label(), "Front (1:2)");
    let shown: Vec<_> = view.styled_label();
    assert_eq!((shown[0].text.as_str(), shown[0].bold), ("Front ", true));
    assert_eq!((shown[1].text.as_str(), shown[1].bold), ("(1:2)", false));
}

#[test]
fn the_standard_text_is_not_kept_as_a_text_of_the_user() {
    let mut doc = drawing_with_a_view();
    let standard = doc.sheets()[0].views[0].label_template();
    let runs = vec![DrawingTextStyleRun::plain(standard.as_str())];
    doc.format_view_label(0, "VIEW1", (&standard, runs))
        .unwrap();
    assert_eq!(doc.sheets()[0].views[0].label_text, "");
    let refusal = doc.format_view_label(0, "VIEW9", ("A", Vec::new()));
    assert!(refusal.unwrap_err().to_string().contains("VIEW9"));
}
