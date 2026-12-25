// SPDX-License-Identifier: GPL-2.0-only
//! A note stays between the sides of its box (#4434).

use super::*;

fn run(text: &str, bold: bool) -> Run {
    Run {
        text: text.into(),
        bold,
        ..Default::default()
    }
}

/// Ten letters of a height of 5 mm need 30 mm.
fn wrapped(line: Vec<Run>) -> Vec<String> {
    let lines = wrap(vec![line], 30.0, 5.0);
    let texts = lines.iter();
    let text_of = |line: &Vec<Run>| line.iter().map(|run| run.text.as_str()).collect();
    texts.map(text_of).collect()
}

#[test]
fn a_line_breaks_at_a_word_that_does_not_fit() {
    let lines = wrapped(vec![run("Hull inspection note", false)]);
    assert_eq!(lines, ["Hull", "inspection", "note"]);
    assert_eq!(wrapped(vec![run("Hull note", false)]), ["Hull note"]);
    assert_eq!(wrapped(Vec::new()), [""], "an empty line stays");
}

#[test]
fn a_word_with_two_styles_stays_in_one_line() {
    let line = vec![run("Hull no", false), run("tes 12", true)];
    let lines = wrap(vec![line], 30.0, 5.0);
    assert_eq!(lines[0][0].text, "Hull no");
    assert_eq!((lines[0][1].text.as_str(), lines[0][1].bold), ("tes", true));
    assert_eq!(lines[1][0].text, "12");
}
