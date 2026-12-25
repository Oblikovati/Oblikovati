// SPDX-License-Identifier: GPL-2.0-only
//! Break the lines of a note that has a box at its words (#4434).

use crate::model::DrawingTextStyleRun as Run;

/// The mean width of a letter as a part of its height. Only the window knows the true width.
const LETTER_WIDTH: f64 = 0.6;

/// Break each line that is longer than the box. A word that is too long keeps its own line.
pub(super) fn wrap(lines: Vec<Vec<Run>>, width_mm: f64, height_mm: f64) -> Vec<Vec<Run>> {
    let letters = (width_mm / (LETTER_WIDTH * height_mm)).floor().max(1.0) as usize;
    let lines = lines.into_iter();
    lines.flat_map(|line| wrap_line(&line, letters)).collect()
}

fn wrap_line(line: &[Run], letters: usize) -> Vec<Vec<Run>> {
    let mut lines: Vec<Vec<Run>> = vec![Vec::new()];
    let (mut used, mut can_break) = (0, false);
    for run in line {
        for word in run.text.split_inclusive(' ') {
            let length = word.trim_end().chars().count();
            if can_break && used + length > letters {
                trim_end(lines.last_mut());
                lines.push(Vec::new());
                used = 0;
            }
            used += word.chars().count();
            can_break = word.ends_with(' ');
            if let Some(current) = lines.last_mut() {
                append(current, run, word);
            }
        }
    }
    lines
}

/// The space before a break has no use.
fn trim_end(line: Option<&mut Vec<Run>>) {
    if let Some(last) = line.and_then(|line| line.last_mut()) {
        last.text.truncate(last.text.trim_end().len());
    }
}

/// The words of one piece of the text stay one piece in the line.
fn append(line: &mut Vec<Run>, run: &Run, word: &str) {
    match line.last_mut().filter(|last| last.same_style(run)) {
        Some(last) => last.text.push_str(word),
        None => line.push(Run {
            text: word.to_owned(),
            ..run.clone()
        }),
    }
}

#[cfg(test)]
#[path = "text_wrap_tests.rs"]
mod tests;
