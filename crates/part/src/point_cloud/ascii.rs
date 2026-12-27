// SPDX-License-Identifier: GPL-2.0-only
//! Read the text formats `.xyz`, `.pts`, `.asc`, and `.txt`: one point on each line.

use super::samples::{CM_PER_MILLIMETER, Sample, Samples};

/// A line that is not a point (a comment, or the point count of a `.pts` file) is not used.
pub(super) fn read(bytes: &[u8]) -> Result<Samples, String> {
    let mut samples = Samples::in_unit(CM_PER_MILLIMETER);
    let text = String::from_utf8_lossy(bytes);
    let lines = text.lines().map(str::trim);
    let lines = lines.filter(|line| !line.starts_with('#') && !line.starts_with("//"));
    for sample in lines.filter_map(sample_on) {
        samples.push(sample)?;
    }
    Ok(samples)
}

/// 4 columns add an intensity, 6 add a color, and 7 add both. The meaning of other columns is
/// not defined, thus they are not used.
fn sample_on(line: &str) -> Option<Sample> {
    let fields = line.split(|c: char| c.is_whitespace() || c == ',' || c == ';');
    let fields: Vec<&str> = fields.filter(|field| !field.is_empty()).collect();
    let [x, y, z, rest @ ..] = fields.as_slice() else {
        return None;
    };
    let (intensity, color) = match rest {
        [i] => (Some(*i), None),
        [r, g, b] => (None, Some([*r, *g, *b])),
        [i, r, g, b] => (Some(*i), Some([*r, *g, *b])),
        _ => (None, None),
    };
    Some(Sample {
        at: numbers([x, y, z])?,
        color: color
            .and_then(numbers)
            .map(|rgb| rgb.map(|v| v.round() as u8)),
        intensity: intensity.and_then(|field| field.parse().ok()),
    })
}

fn numbers(fields: [&str; 3]) -> Option<[f64; 3]> {
    let [x, y, z] = fields.map(|field| field.parse::<f64>().ok());
    Some([x?, y?, z?])
}
