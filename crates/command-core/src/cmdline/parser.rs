// SPDX-License-Identifier: GPL-2.0-only
//! Command-line token and coordinate parser (ADR-0037).
//!
//! Mirrors AutoCAD's command-line grammar:
//! - absolute cartesian: `10,5` or 3D `10,5,2`
//! - relative cartesian: `@10,0` or `@10,0,2`
//! - absolute polar: `10<45` (distance `<` angle in degrees, CCW from +X)
//! - relative polar: `@10<45`
//! - bare numeric value: `25` or `-12.5`
//! - keyword option: `Close` / `C` matched against a prompt's bracketed options

/// A point parsed from command-line input. Polar inputs resolve to cartesian offsets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CommandCoord {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub relative: bool,
    pub has_z: bool,
}

/// One parsed argument token delivered to an active command-driven tool.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandToken {
    Coord(CommandCoord),
    Value(f64),
    Keyword(String),
}

/// Split a command line into whitespace-separated tokens; example: `tokenize_line("LINE 0,0 10,0")`.
pub fn tokenize_line(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

/// Parse a cartesian or polar coordinate token; example: `parse_coord("@10<45")`.
pub fn parse_coord(token: &str) -> Option<CommandCoord> {
    let trimmed = token.trim();
    let (body, relative) = match trimmed.strip_prefix('@') {
        Some(rest) => (rest, true),
        None => (trimmed, false),
    };
    if body.is_empty() {
        return None;
    }
    if let Some((dist_str, ang_str)) = body.split_once('<') {
        return parse_polar(dist_str, ang_str, relative);
    }
    parse_cartesian(body, relative)
}

fn parse_cartesian(body: &str, relative: bool) -> Option<CommandCoord> {
    let mut parts = body.split(',');
    let x = parse_finite(parts.next()?)?;
    let y = parse_finite(parts.next()?)?;
    let z_part = parts.next();
    if parts.next().is_some() {
        return None;
    }
    let (z, has_z) = match z_part {
        Some(raw) => (parse_finite(raw)?, true),
        None => (0.0, false),
    };
    Some(CommandCoord {
        x,
        y,
        z,
        relative,
        has_z,
    })
}

fn parse_polar(dist_str: &str, ang_str: &str, relative: bool) -> Option<CommandCoord> {
    let dist = parse_finite(dist_str)?;
    let angle_deg = parse_finite(ang_str)?;
    let rad = angle_deg.to_radians();
    Some(CommandCoord {
        x: dist * rad.cos(),
        y: dist * rad.sin(),
        z: 0.0,
        relative,
        has_z: false,
    })
}

/// Parse a finite numeric value (distance, radius, angle); example: `parse_distance("25.5")`.
pub fn parse_distance(token: &str) -> Option<f64> {
    parse_finite(token)
}

fn parse_finite(raw: &str) -> Option<f64> {
    let value: f64 = raw.trim().parse().ok()?;
    value.is_finite().then_some(value)
}

/// Resolve a typed token against prompt keyword options; example: `match_keyword("c", &["Close", "Undo"])`.
pub fn match_keyword<'a>(token: &str, options: &'a [&str]) -> Option<&'a str> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(&exact) = options.iter().find(|o| o.eq_ignore_ascii_case(trimmed)) {
        return Some(exact);
    }
    unique_prefix_match(&trimmed.to_ascii_lowercase(), options)
}

fn unique_prefix_match<'a>(needle: &str, options: &'a [&str]) -> Option<&'a str> {
    let mut matched = None;
    for &option in options {
        if option.to_ascii_lowercase().starts_with(needle) {
            if matched.is_some() {
                return None;
            }
            matched = Some(option);
        }
    }
    matched
}
