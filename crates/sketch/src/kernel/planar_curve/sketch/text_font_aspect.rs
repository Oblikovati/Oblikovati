// SPDX-License-Identifier: GPL-2.0-only
//! Select the native font face for a text object with uniform font styling.
use martensite_tkservice::font::FontFontAspect;
use oblikovati_api::types::{SketchTextRun, SketchTextStyle};

/// Resolve the font aspect, for example `font_aspect(&style)` returns Bold for a fully bold label.
pub(super) fn font_aspect(style: &SketchTextStyle) -> Result<FontFontAspect, String> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    SketchTextRun::validate(Some(&style.content), runs).map_err(|cause| cause.to_string())?;
    if runs.iter().all(|run| !run.bold && !run.italic) {
        return Ok(FontFontAspect::Regular);
    }
    let first = &runs[0];
    if uniform_face(runs, style.content.chars().count()) {
        return Ok(native_face(first.bold, first.italic));
    }
    Err("sketch text font runs: expected one font face until mixed-font layout is available (Martensite #576)".into())
}

fn uniform_face(runs: &[SketchTextRun], length: usize) -> bool {
    let Some(first) = runs.first() else {
        return length == 0;
    };
    let mut next_start = 0;
    for run in runs {
        if run.start != next_start || (run.bold, run.italic) != (first.bold, first.italic) {
            return false;
        }
        next_start = run.end;
    }
    usize::try_from(next_start) == Ok(length)
}

fn native_face(bold: bool, italic: bool) -> FontFontAspect {
    match (bold, italic) {
        (false, false) => FontFontAspect::Regular,
        (true, false) => FontFontAspect::Bold,
        (false, true) => FontFontAspect::Italic,
        (true, true) => FontFontAspect::BoldItalic,
    }
}

#[cfg(test)]
#[path = "text_font_aspect_tests.rs"]
mod tests;
