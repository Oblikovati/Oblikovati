// SPDX-License-Identifier: GPL-2.0-only
//! `sketch.getCustomLineType` and `sketch.setCustomLineType`: line types from `.lin` files.

use super::{SketchWireContext, decode_args, encode_reply, get_sketch, resolve_sketch_id};
use crate::document_sketch::{PlacedSketch, SketchCustomLineType};
use oblikovati_api::{Error, wire::*};

/// The line types that need no file, with lengths of dashes, gaps, and dots.
const STANDARD: &[(&str, &[f64])] = &[
    ("CONTINUOUS", &[1.0]),
    ("CENTER", &[1.25, -0.25, 0.25, -0.25]),
    ("DASHED", &[0.5, -0.25]),
    ("HIDDEN", &[0.25, -0.125]),
    ("PHANTOM", &[1.25, -0.25, 0.25, -0.25, 0.25, -0.25]),
    ("DOT", &[0.0, -0.25]),
    ("DASHDOT", &[0.5, -0.25, 0.0, -0.25]),
];

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_GET_CUSTOM_LINE_TYPE => get(ctx, request),
        METHOD_SKETCH_SET_CUSTOM_LINE_TYPE => set(ctx, request),
        _ => return None,
    })
}

fn get(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_GET_CUSTOM_LINE_TYPE, request)?;
    encode_reply(&loaded(get_sketch(ctx.sketches, args.sketch_index)?))
}

fn loaded(sketch: &PlacedSketch) -> SketchCustomLineTypeResult {
    let line_type = sketch.drafting().custom_line_type.clone();
    line_type.map_or_else(SketchCustomLineTypeResult::default, |found| {
        SketchCustomLineTypeResult {
            loaded: true,
            line_type_name: found.name,
            full_file_name: found.file,
            pattern: Some(found.pattern),
        }
    })
}

fn set(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchCustomLineTypeArgs =
        decode_args(METHOD_SKETCH_SET_CUSTOM_LINE_TYPE, request)?;
    let sketch = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let name = args.line_type_name.trim();
    ensure_replaceable(ctx, args.sketch_index, name, args.replace_existing)?;
    let line_type = SketchCustomLineType {
        name: name.to_owned(),
        pattern: pattern_of(args.full_file_name.trim(), name)?,
        file: args.full_file_name,
    };
    ctx.sketches
        .set_custom_line_type(sketch, line_type)
        .map_err(|cause| Error(cause.to_string()))?;
    encode_reply(&loaded(get_sketch(ctx.sketches, args.sketch_index)?))
}

fn ensure_replaceable(
    ctx: &SketchWireContext<'_>,
    sketch_index: i64,
    name: &str,
    replace_existing: bool,
) -> Result<(), Error> {
    let sketch = get_sketch(ctx.sketches, sketch_index)?;
    let is_known = sketch
        .drafting()
        .line_types()
        .any(|known| known.name == name);
    if is_known && !replace_existing {
        return Err(Error(format!(
            "lineTypeName {name:?} is loaded already: expected another name, or replaceExisting true"
        )));
    }
    Ok(())
}

fn pattern_of(file: &str, name: &str) -> Result<Vec<f64>, Error> {
    if name.is_empty() {
        return Err(Error(format!(
            "lineTypeName {name:?}: expected non-empty linetype name"
        )));
    }
    if file.is_empty() {
        return standard_pattern(name);
    }
    let content = std::fs::read_to_string(file).map_err(|cause| {
        Error(format!(
            "fullFileName {file:?}: expected a .lin file: {cause}"
        ))
    })?;
    pattern_in(&content, name)?.ok_or_else(|| {
        Error(format!(
            "lineTypeName {name:?}: expected a definition in {file:?}"
        ))
    })
}

fn standard_pattern(name: &str) -> Result<Vec<f64>, Error> {
    let mut known = STANDARD.iter();
    let found = known.find(|(standard, _)| standard.eq_ignore_ascii_case(name));
    found.map(|(_, pattern)| pattern.to_vec()).ok_or_else(|| {
        let names: Vec<_> = STANDARD.iter().map(|(standard, _)| *standard).collect();
        Error(format!(
            "lineTypeName {name:?} without a file: expected one of {}",
            names.join(", ")
        ))
    })
}

/// The pattern below the header line `*NAME,description`.
fn pattern_in(content: &str, name: &str) -> Result<Option<Vec<f64>>, Error> {
    let mut lines = content.lines().map(str::trim);
    if !lines.any(|line| is_linetype_header(line, name)) {
        return Ok(None);
    }
    let pattern = lines
        .find(|line| !line.is_empty() && !line.starts_with(";;"))
        .unwrap_or_default();
    let lengths = pattern
        .strip_prefix("A,")
        .or_else(|| pattern.strip_prefix("a,"))
        .ok_or_else(|| not_a_pattern(name, pattern))?;
    lengths
        .split(',')
        .map(|length| length.trim().parse::<f64>())
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
        .map_err(|_| not_a_pattern(name, pattern))
}

fn is_linetype_header(line: &str, name: &str) -> bool {
    header_of(line).is_some_and(|(found, _)| found.eq_ignore_ascii_case(name))
}

/// The name and the description of a header line `*NAME,description`.
fn header_of(line: &str) -> Option<(&str, &str)> {
    let header = line.trim().strip_prefix('*')?;
    let (name, description) = header.split_once(',').unwrap_or((header, ""));
    Some((name.trim(), description.trim()))
}

/// The name and the description of each definition, in the sequence of the file.
pub(super) fn headers(content: &str) -> Vec<(String, String)> {
    let found = content.lines().filter_map(header_of);
    let named = found.filter(|(name, _)| !name.is_empty());
    named
        .map(|(name, text)| (name.to_owned(), text.to_owned()))
        .collect()
}

fn not_a_pattern(name: &str, line: &str) -> Error {
    Error(format!(
        "line type {name:?}, pattern {line:?}: expected \"A,\" and lengths, such as A,.5,-.25"
    ))
}
