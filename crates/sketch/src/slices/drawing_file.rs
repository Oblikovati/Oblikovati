// SPDX-License-Identifier: GPL-2.0-only
//! Read the curves and the length unit of an AutoCAD drawing in the ASCII DXF form (#4306, #4430).

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum DrawingCurve {
    Line([f64; 2], [f64; 2]),
    Circle([f64; 2], f64),
    Arc {
        center: [f64; 2],
        start: [f64; 2],
        end: [f64; 2],
    },
    Point([f64; 2]),
}

impl DrawingCurve {
    /// The same curve with all its positions and sizes multiplied by `factor`.
    pub(super) fn scaled(self, factor: f64) -> Self {
        let at = |place: [f64; 2]| place.map(|value| value * factor);
        match self {
            Self::Line(from, to) => Self::Line(at(from), at(to)),
            Self::Circle(center, radius) => Self::Circle(at(center), radius * factor),
            Self::Arc { center, start, end } => Self::Arc {
                center: at(center),
                start: at(start),
                end: at(end),
            },
            Self::Point(place) => Self::Point(at(place)),
        }
    }
}

/// The name of the length unit in the header of the drawing, or `None` for a drawing without one.
///
/// # Example
/// `assert_eq!(read_unit(b"9\n$INSUNITS\n70\n4\n"), Some("mm"));`
pub(super) fn read_unit(raw: &[u8]) -> Option<&'static str> {
    let text = String::from_utf8_lossy(raw);
    let mut lines = text.lines().map(str::trim);
    lines.find(|line| *line == "$INSUNITS")?;
    match lines.nth(1)? {
        "1" => Some("in"),
        "2" => Some("ft"),
        "4" => Some("mm"),
        "5" => Some("cm"),
        "6" => Some("m"),
        _ => None,
    }
}

/// The drawing has parametric constraints. The entities that keep them have these names.
pub(super) fn has_constraints(raw: &[u8]) -> bool {
    let mark = b"ACDBASSOC";
    raw.windows(mark.len())
        .any(|part| part.eq_ignore_ascii_case(mark))
}

/// The curves of an ASCII DXF file in the units of the file, and whether one of them leaves the XY
/// plane. Other entities are not read.
///
/// # Example
/// `let (curves, is_3d) = read_curves(&bytes);`
pub(super) fn read_curves(raw: &[u8]) -> (Vec<DrawingCurve>, bool) {
    let text = String::from_utf8_lossy(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = Vec::new();
    let mut is_3d = false;
    let mut idx = 0;
    while idx + 1 < lines.len() {
        idx = step_dxf_cursor(&lines, idx, &mut out, &mut is_3d);
    }
    (out, is_3d)
}

fn step_dxf_cursor(
    lines: &[&str],
    idx: usize,
    out: &mut Vec<DrawingCurve>,
    is_3d: &mut bool,
) -> usize {
    if lines[idx] != "0" {
        return idx + 1;
    }
    match lines[idx + 1] {
        "LWPOLYLINE" => parse_lwpolyline_record(lines, idx + 2, out),
        k @ ("LINE" | "CIRCLE" | "ARC" | "POINT") => {
            let (entity, has_z, next_idx) = parse_dxf_record(lines, idx + 2, k);
            *is_3d |= has_z;
            out.extend(entity);
            next_idx
        }
        _ => idx + 2,
    }
}

#[derive(Default)]
struct DxfScalarFields {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    radius: f64,
    start_deg: f64,
    end_deg: f64,
    has_z: bool,
}

fn parse_dxf_record(
    lines: &[&str],
    mut idx: usize,
    kind: &str,
) -> (Option<DrawingCurve>, bool, usize) {
    let mut f = DxfScalarFields::default();
    while idx + 1 < lines.len() && lines[idx] != "0" {
        apply_dxf_group(&mut f, lines[idx], lines[idx + 1]);
        idx += 2;
    }
    (build_dxf_entity(kind, &f), f.has_z, idx)
}

fn apply_dxf_group(f: &mut DxfScalarFields, code: &str, raw_val: &str) {
    let val = raw_val.parse::<f64>().unwrap_or(0.0);
    match code {
        "10" => f.x0 = val,
        "20" => f.y0 = val,
        "11" => f.x1 = val,
        "21" => f.y1 = val,
        "40" => f.radius = val,
        "50" => f.start_deg = val,
        "51" => f.end_deg = val,
        "30" | "31" if val != 0.0 => f.has_z = true,
        _ => {}
    }
}

fn build_dxf_entity(kind: &str, f: &DxfScalarFields) -> Option<DrawingCurve> {
    match kind {
        "LINE" => Some(DrawingCurve::Line([f.x0, f.y0], [f.x1, f.y1])),
        "CIRCLE" if f.radius > 0.0 => Some(DrawingCurve::Circle([f.x0, f.y0], f.radius)),
        "ARC" if f.radius > 0.0 => Some(build_dxf_arc(
            [f.x0, f.y0],
            f.radius,
            f.start_deg,
            f.end_deg,
        )),
        "POINT" => Some(DrawingCurve::Point([f.x0, f.y0])),
        _ => None,
    }
}

fn build_dxf_arc(center: [f64; 2], r: f64, start_deg: f64, end_deg: f64) -> DrawingCurve {
    let (a0, a1) = (start_deg.to_radians(), end_deg.to_radians());
    DrawingCurve::Arc {
        center,
        start: [center[0] + r * a0.cos(), center[1] + r * a0.sin()],
        end: [center[0] + r * a1.cos(), center[1] + r * a1.sin()],
    }
}

fn parse_lwpolyline_record(lines: &[&str], mut idx: usize, out: &mut Vec<DrawingCurve>) -> usize {
    let (mut verts, mut pending_x, mut closed) = (Vec::new(), None, false);
    while idx + 1 < lines.len() && lines[idx] != "0" {
        let (code, val) = (lines[idx], lines[idx + 1]);
        step_lwpoly_group(code, val, &mut pending_x, &mut verts, &mut closed);
        idx += 2;
    }
    emit_lwpoly_segments(&verts, closed, out);
    idx
}

fn step_lwpoly_group(
    code: &str,
    raw: &str,
    pending_x: &mut Option<f64>,
    verts: &mut Vec<[f64; 2]>,
    closed: &mut bool,
) {
    match code {
        "70" => *closed = (raw.parse::<i64>().unwrap_or(0) & 1) != 0,
        "10" => *pending_x = raw.parse::<f64>().ok(),
        "20" => {
            if let (Some(x), Ok(y)) = (pending_x.take(), raw.parse::<f64>()) {
                verts.push([x, y]);
            }
        }
        _ => {}
    }
}

fn emit_lwpoly_segments(verts: &[[f64; 2]], closed: bool, out: &mut Vec<DrawingCurve>) {
    for pair in verts.windows(2) {
        out.push(DrawingCurve::Line(pair[0], pair[1]));
    }
    if closed && verts.len() >= 3 {
        out.push(DrawingCurve::Line(verts[verts.len() - 1], verts[0]));
    }
}

#[cfg(test)]
#[path = "drawing_file_tests.rs"]
mod tests;
