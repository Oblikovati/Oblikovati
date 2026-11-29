// SPDX-License-Identifier: GPL-2.0-only
//! Drawing view break geometry: clipping, shortening, and rectangular/structural break boundaries.
use crate::ShadedDrawingTriangle;
use oblikovati_model::drawing::{
    DrawingBreakOrientation, DrawingBreakSpec, DrawingBreakStyle, drawing_view_bounds,
};
use oblikovati_persistence::package::SavedDrawingLine;

const BOUNDARY_OVERSHOOT_MM: f64 = 2.0;

/// Generated break boundary polylines for one break on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct BreakBoundaryLines {
    pub break_name: String,
    pub style: DrawingBreakStyle,
    pub orientation: DrawingBreakOrientation,
    pub polylines: Vec<Vec<[f64; 2]>>,
}

/// Apply all breaks on a drawing view to its projected lines and shaded triangles.
/// Returns the generated break boundary descriptors (which are also appended to `lines`).
pub fn apply_view_breaks(
    center_mm: [f64; 2],
    breaks: &[DrawingBreakSpec],
    lines: &mut Vec<SavedDrawingLine>,
    shaded: &mut Vec<ShadedDrawingTriangle>,
) -> Vec<BreakBoundaryLines> {
    let mut boundaries = Vec::new();
    for spec in breaks {
        let Some(boundary) = apply_single_break(center_mm, spec, lines, shaded) else {
            continue;
        };
        for poly in &boundary.polylines {
            lines.push(SavedDrawingLine {
                points: poly.clone(),
                hidden: false,
            });
        }
        boundaries.push(boundary);
    }
    boundaries
}

fn apply_single_break(
    center_mm: [f64; 2],
    spec: &DrawingBreakSpec,
    lines: &mut Vec<SavedDrawingLine>,
    shaded: &mut Vec<ShadedDrawingTriangle>,
) -> Option<BreakBoundaryLines> {
    let (axis, trans) = match spec.orientation {
        DrawingBreakOrientation::Horizontal => (0usize, 1usize),
        DrawingBreakOrientation::Vertical => (1usize, 0usize),
    };
    let bounds = drawing_view_bounds(
        lines
            .iter()
            .flat_map(|line| line.points.iter().copied()),
    )?;
    let start = center_mm[axis] + spec.start_offset_mm;
    let end = center_mm[axis] + spec.end_offset_mm;
    if end <= start {
        return None;
    }
    let removed = spec.removed_span_mm();
    let half_shift = removed * 0.5;
    let mid = 0.5 * (start + end);
    let b0 = mid - spec.gap_mm * 0.5;
    let b1 = mid + spec.gap_mm * 0.5;

    let mut next_lines = Vec::with_capacity(lines.len() * 2);
    for line in lines.iter() {
        clip_polyline_into(line, axis, start, end, half_shift, &mut next_lines);
    }
    *lines = next_lines;

    if !shaded.is_empty() {
        let mut next_shaded = Vec::with_capacity(shaded.len() * 2);
        for tri in shaded.iter() {
            clip_triangle_into(tri, axis, start, end, half_shift, &mut next_shaded);
        }
        *shaded = next_shaded;
    }

    let t_min = bounds[0][trans] - BOUNDARY_OVERSHOOT_MM;
    let t_max = bounds[1][trans] + BOUNDARY_OVERSHOOT_MM;
    let polylines = vec![
        build_break_boundary_polyline(spec, axis, trans, b0, t_min, t_max),
        build_break_boundary_polyline(spec, axis, trans, b1, t_min, t_max),
    ];
    Some(BreakBoundaryLines {
        break_name: spec.name.clone(),
        style: spec.style,
        orientation: spec.orientation,
        polylines,
    })
}

fn clip_polyline_into(
    line: &SavedDrawingLine,
    axis: usize,
    start: f64,
    end: f64,
    half_shift: f64,
    out: &mut Vec<SavedDrawingLine>,
) {
    let mut lower_run: Vec<[f64; 2]> = Vec::new();
    let mut upper_run: Vec<[f64; 2]> = Vec::new();
    for seg in line.points.windows(2) {
        let (a, b) = (seg[0], seg[1]);
        if let Some([p0, p1]) = clip_segment_less_equal(a, b, axis, start) {
            append_shifted_segment(&mut lower_run, p0, p1, axis, half_shift, line.hidden, out);
        } else {
            flush_run(&mut lower_run, line.hidden, out);
        }
        if let Some([p0, p1]) = clip_segment_greater_equal(a, b, axis, end) {
            append_shifted_segment(&mut upper_run, p0, p1, axis, -half_shift, line.hidden, out);
        } else {
            flush_run(&mut upper_run, line.hidden, out);
        }
    }
    flush_run(&mut lower_run, line.hidden, out);
    flush_run(&mut upper_run, line.hidden, out);
}

fn append_shifted_segment(
    run: &mut Vec<[f64; 2]>,
    mut p0: [f64; 2],
    mut p1: [f64; 2],
    axis: usize,
    shift: f64,
    hidden: bool,
    out: &mut Vec<SavedDrawingLine>,
) {
    p0[axis] += shift;
    p1[axis] += shift;
    if let Some(&last) = run.last() {
        if (last[0] - p0[0]).hypot(last[1] - p0[1]) > 1e-4 {
            flush_run(run, hidden, out);
            run.push(p0);
        }
    } else {
        run.push(p0);
    }
    run.push(p1);
}

fn flush_run(run: &mut Vec<[f64; 2]>, hidden: bool, out: &mut Vec<SavedDrawingLine>) {
    if run.len() >= 2 {
        out.push(SavedDrawingLine {
            points: std::mem::take(run),
            hidden,
        });
    } else {
        run.clear();
    }
}

fn clip_segment_less_equal(
    a: [f64; 2],
    b: [f64; 2],
    axis: usize,
    limit: f64,
) -> Option<[[f64; 2]; 2]> {
    let da = a[axis] - limit;
    let db = b[axis] - limit;
    if da <= 0.0 && db <= 0.0 {
        return Some([a, b]);
    }
    if da > 0.0 && db > 0.0 {
        return None;
    }
    let t = da / (da - db);
    let mid = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
    if da <= 0.0 {
        Some([a, mid])
    } else {
        Some([mid, b])
    }
}

fn clip_segment_greater_equal(
    a: [f64; 2],
    b: [f64; 2],
    axis: usize,
    limit: f64,
) -> Option<[[f64; 2]; 2]> {
    let da = limit - a[axis];
    let db = limit - b[axis];
    if da <= 0.0 && db <= 0.0 {
        return Some([a, b]);
    }
    if da > 0.0 && db > 0.0 {
        return None;
    }
    let t = da / (da - db);
    let mid = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
    if da <= 0.0 {
        Some([a, mid])
    } else {
        Some([mid, b])
    }
}

fn clip_triangle_into(
    tri: &ShadedDrawingTriangle,
    axis: usize,
    start: f64,
    end: f64,
    half_shift: f64,
    out: &mut Vec<ShadedDrawingTriangle>,
) {
    let lower = clip_polygon_halfspace(&tri.points, |p| start - p[axis]);
    emit_shifted_fan(&lower, axis, half_shift, tri.shade, out);
    let upper = clip_polygon_halfspace(&tri.points, |p| p[axis] - end);
    emit_shifted_fan(&upper, axis, -half_shift, tri.shade, out);
}

fn clip_polygon_halfspace(
    poly: &[[f64; 2]],
    signed_inside: impl Fn([f64; 2]) -> f64,
) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(4);
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let da = signed_inside(a);
        let db = signed_inside(b);
        if da >= 0.0 {
            out.push(a);
            if db < 0.0 {
                let t = da / (da - db);
                out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
            }
        } else if db >= 0.0 {
            let t = da / (da - db);
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    out
}

fn emit_shifted_fan(
    poly: &[[f64; 2]],
    axis: usize,
    shift: f64,
    shade: f32,
    out: &mut Vec<ShadedDrawingTriangle>,
) {
    if poly.len() < 3 {
        return;
    }
    let shift_pt = |mut p: [f64; 2]| {
        p[axis] += shift;
        p
    };
    let p0 = shift_pt(poly[0]);
    for i in 1..poly.len() - 1 {
        out.push(ShadedDrawingTriangle {
            points: [p0, shift_pt(poly[i]), shift_pt(poly[i + 1])],
            shade,
        });
    }
}

/// Build one break boundary polyline along `trans` at coordinate `boundary_pos` on `axis`.
pub fn build_break_boundary_polyline(
    spec: &DrawingBreakSpec,
    axis: usize,
    trans: usize,
    boundary_pos: f64,
    t_min: f64,
    t_max: f64,
) -> Vec<[f64; 2]> {
    let make_pt = |a_val: f64, t_val: f64| {
        let mut pt = [0.0; 2];
        pt[axis] = a_val;
        pt[trans] = t_val;
        pt
    };
    let span = (t_max - t_min).max(1.0);
    let amp = (1.6 * spec.display_amplitude).clamp(0.4, 4.5);
    match spec.style {
        DrawingBreakStyle::Rectangular => {
            let teeth = ((span / 3.8).round() as usize).clamp(4, 24);
            let mut pts = Vec::with_capacity(teeth * 2 + 2);
            pts.push(make_pt(boundary_pos, t_min));
            let step = span / (teeth * 2) as f64;
            for i in 1..teeth * 2 {
                let sign = if i % 2 == 1 { 1.0 } else { -1.0 };
                pts.push(make_pt(boundary_pos + sign * amp, t_min + i as f64 * step));
            }
            pts.push(make_pt(boundary_pos, t_max));
            pts
        }
        DrawingBreakStyle::Structural => {
            let count = usize::from(spec.symbols.clamp(1, 3));
            let kink_half = (span / (count as f64 * 4.5)).clamp(0.6, 2.2);
            let mut pts = Vec::with_capacity(count * 4 + 2);
            pts.push(make_pt(boundary_pos, t_min));
            for i in 0..count {
                let center_t = t_min + span * (i as f64 + 0.5) / count as f64;
                pts.push(make_pt(boundary_pos, center_t - kink_half));
                pts.push(make_pt(boundary_pos + amp, center_t - kink_half * 0.35));
                pts.push(make_pt(boundary_pos - amp, center_t + kink_half * 0.35));
                pts.push(make_pt(boundary_pos, center_t + kink_half));
            }
            pts.push(make_pt(boundary_pos, t_max));
            pts
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_lines(cx: f64, cy: f64, w: f64, h: f64) -> Vec<SavedDrawingLine> {
        let (x0, x1) = (cx - w * 0.5, cx + w * 0.5);
        let (y0, y1) = (cy - h * 0.5, cy + h * 0.5);
        vec![SavedDrawingLine {
            points: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]],
            hidden: false,
        }]
    }

    #[test]
    fn horizontal_break_shortens_width_and_adds_jagged_or_structural_boundaries() {
        let mut lines = box_lines(200.0, 150.0, 120.0, 20.0);
        let mut shaded = Vec::new();
        let spec = DrawingBreakSpec {
            name: "Break1".into(),
            style: DrawingBreakStyle::Rectangular,
            orientation: DrawingBreakOrientation::Horizontal,
            start_offset_mm: -20.0,
            end_offset_mm: 20.0,
            gap_mm: 5.0,
            display_amplitude: 1.0,
            symbols: 1,
            propagate_to_parent: false,
        };
        let boundaries = apply_view_breaks([200.0, 150.0], &[spec], &mut lines, &mut shaded);
        assert_eq!(boundaries.len(), 1);
        assert_eq!(boundaries[0].polylines.len(), 2);
        // Rectangular style produces repeated jagged vertices (> 8 points per boundary).
        assert!(boundaries[0].polylines[0].len() >= 10);
        let bounds =
            drawing_view_bounds(lines.iter().flat_map(|l| l.points.iter().copied())).unwrap();
        let width = bounds[1][0] - bounds[0][0];
        // Original width 120mm minus (40 - 5) = 85mm.
        assert!((width - 85.0).abs() < 1e-3, "expected ~85mm width, got {width}");
    }

    #[test]
    fn vertical_break_shortens_height_between_horizontal_boundaries() {
        let mut lines = box_lines(200.0, 150.0, 20.0, 120.0);
        let mut shaded = Vec::new();
        let spec = DrawingBreakSpec {
            name: "Break1".into(),
            style: DrawingBreakStyle::Structural,
            orientation: DrawingBreakOrientation::Vertical,
            start_offset_mm: -20.0,
            end_offset_mm: 20.0,
            gap_mm: 5.0,
            display_amplitude: 1.0,
            symbols: 1,
            propagate_to_parent: false,
        };
        let boundaries = apply_view_breaks([200.0, 150.0], &[spec], &mut lines, &mut shaded);
        assert_eq!(boundaries.len(), 1);
        assert_eq!(boundaries[0].polylines[0].len(), 6);
        let bounds =
            drawing_view_bounds(lines.iter().flat_map(|l| l.points.iter().copied())).unwrap();
        let height = bounds[1][1] - bounds[0][1];
        assert!(
            (height - 85.0).abs() < 1e-3,
            "expected ~85mm height, got {height}"
        );
    }
}
