// SPDX-License-Identifier: GPL-2.0-only
//! The marks of the Text tool (#4426).
use super::read_marks;
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterSheet;

/// The text, and for each run its range and its bold, italic, underline, and strike marks.
fn marks(raw: &str, base: &str) -> (String, Vec<(u32, u32, [bool; 4])>) {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet.insert_auto_model(1, "15 mm").unwrap();
    let text = read_marks(raw, base, &sheet);
    let run = |run: &oblikovati_api::types::SketchTextRun| {
        let style = [run.bold, run.italic, run.underline, run.strike_through];
        (run.start, run.end, style)
    };
    (text.content, text.runs.iter().map(run).collect())
}

#[test]
fn marks_inside_marks_add_their_styles() {
    let (text, runs) = marks("a<u>b<s>\u{754c}</s>c</u>d", "Regular");
    assert_eq!(text, "ab\u{754c}cd");
    let line = [false, false, true, false];
    assert_eq!(
        runs,
        [
            (1, 2, line),
            (2, 3, [false, false, true, true]),
            (3, 4, line)
        ]
    );
}

#[test]
fn a_mark_without_its_end_stays_text() {
    assert_eq!(
        marks("1 <b> 2 </i>", "Regular"),
        ("1 <b> 2 </i>".into(), vec![])
    );
}

#[test]
fn the_style_of_the_tool_is_for_all_characters() {
    let (text, runs) = marks("ab<i>c</i>", "Bold");
    assert_eq!(text, "abc");
    assert_eq!(
        runs,
        [
            (0, 2, [true, false, false, false]),
            (2, 3, [true, true, false, false])
        ]
    );
}
