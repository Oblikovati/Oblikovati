// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn shown(field: &SketchTextField) -> String {
    match field.parameter.as_str() {
        "" => "Part.opd".into(),
        _ => "10.00".into(),
    }
}

fn run(text: &str) -> GuiTextRun {
    GuiTextRun {
        text: text.into(),
        ..Default::default()
    }
}

/// A bold blue fraction after a letter, then a live value on a new line.
fn mixed() -> TextContent {
    let source = parameter_source("d0", 2);
    let runs = vec![
        run("\u{2300}"),
        GuiTextRun {
            bold: true,
            stacked: true,
            color: Some([0, 128, 255]),
            width_percent: Some(50.0),
            ..run("1/2")
        },
        run("\n"),
        GuiTextRun {
            field: Some(GuiTextField { source, nth: 7 }),
            ..run("10.00")
        },
    ];
    TextContent {
        runs,
        ..Default::default()
    }
}

fn stored(content: &TextContent) -> SketchTextStyle {
    let letters = content.letters();
    SketchTextStyle {
        content: letters.text,
        family: content.font.clone(),
        height: content.size_cm,
        h_align: content.horizontal.clone(),
        v_align: content.vertical.clone(),
        formatting_runs: Some(letters.runs),
        stacked_fractions: Some(letters.fractions),
        linked_fields: Some(letters.fields),
        ..Default::default()
    }
}

#[test]
fn the_positions_count_a_live_value_as_one_letter() {
    let letters = mixed().letters();
    assert_eq!(letters.text, "\u{2300}1/2\n\u{fffc}");
    let [look] = letters.runs.as_slice() else {
        panic!("expected one run, got {:?}", letters.runs);
    };
    assert_eq!((look.start, look.end, look.bold), (1, 4, true));
    let [fraction] = letters.fractions.as_slice() else {
        panic!("expected one fraction, got {:?}", letters.fractions);
    };
    assert_eq!((fraction.start, fraction.end), (1, 4));
    let [field] = letters.fields.as_slice() else {
        panic!("expected one field, got {:?}", letters.fields);
    };
    assert_eq!((field.at, field.parameter.as_str()), (5, "d0"));
    assert_eq!(digits_of(field), 2);
}

#[test]
fn a_stored_text_comes_back_with_its_format() {
    let content = mixed();
    let read = TextContent::read(&stored(&content), shown);
    assert_ne!(
        read, content,
        "the window has different numbers for the values"
    );
    assert!(read.is_same_as(&content), "{read:?}");
    let other = TextContent {
        size_cm: 0.61,
        ..content.clone()
    };
    assert!(!other.is_same_as(&content));
}

#[test]
fn a_fraction_with_two_looks_is_one_fraction() {
    let mut content = mixed();
    let bold = GuiTextRun {
        text: "1/".into(),
        ..content.runs[1].clone()
    };
    let thin = GuiTextRun {
        text: "2".into(),
        bold: false,
        ..bold.clone()
    };
    content.runs.splice(1..2, [bold, thin]);
    assert_eq!(content.letters().fractions.len(), 1);
}

#[test]
fn a_style_without_names_has_the_defaults_and_the_file_name_is_a_live_value() {
    let style = SketchTextStyle {
        content: "\u{fffc}".into(),
        height: 0.5,
        linked_fields: Some(vec![SketchTextField {
            kind: SKETCH_TEXT_FIELD_FILE_NAME,
            ..Default::default()
        }]),
        ..Default::default()
    };
    let read = TextContent::read(&style, shown);
    assert_eq!(
        (read.font.as_str(), &read.vertical),
        ("Tahoma", &TEXT_ALIGN_BASELINE)
    );
    assert_eq!(read.runs[0].text, "Part.opd");
    assert_eq!(read.letters().fields[0].kind, SKETCH_TEXT_FIELD_FILE_NAME);
}

#[test]
fn only_space_is_not_a_text() {
    let blank = TextContent {
        runs: vec![run(" \n")],
        ..Default::default()
    };
    assert!(blank.is_blank() && !mixed().is_blank());
}
