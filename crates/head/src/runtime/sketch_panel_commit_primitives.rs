// SPDX-License-Identifier: GPL-2.0-only
//! Primitive 2D sketch panel commits (line, rectangle, circle, arc, ellipse, polygon, slot,
//! spline, point) (#4306).

use super::{
    DesktopRuntime,
    sketch_panel_commit::{PanelReader, call_assoc_entity, call_host_json},
};
use oblikovati_api::wire::*;
use oblikovati_gui::SketchPanelKind;
use oblikovati_workspace::DocumentFiles;

pub(super) fn try_commit_primitive<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    kind: SketchPanelKind,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<bool, String> {
    match kind {
        SketchPanelKind::Line => commit_line(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Rectangle => commit_rectangle(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Circle => commit_circle(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Arc => commit_arc(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Ellipse => commit_ellipse(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Polygon => commit_polygon(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Slot => commit_slot(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Spline => commit_spline(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Point => commit_point(rt, sk, picks, r).map(|()| true),
        _ => Ok(false),
    }
}

fn commit_line<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let p0 = picks.first().copied().unwrap_or([0.0, 0.0]);
    let len = r.cm_val("length", 2.0)?.max(0.01);
    let ang = r.rad_val("angle", 0.0)?;
    let fallback_p1 = [p0[0] + len * ang.cos(), p0[1] + len * ang.sin()];
    let p1 = picks.get(1).copied().unwrap_or(fallback_p1);
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "line".into(),
        points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
        construction: r.bool_val("construction", false),
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}

fn commit_rectangle<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    if picks.len() >= 2 {
        return call_assoc_entity(rt, rectangle_from_picks_args(sk, picks[0], picks[1]));
    }
    let args = SketchRectangleArgs {
        sketch_index: sk,
        width: r.str_val("width", "20 mm"),
        height: r.str_val("height", "10 mm"),
    };
    call_host_json(rt, METHOD_SKETCH_RECTANGLE, &args)
}

fn rectangle_from_picks_args(
    sk: i64,
    [x0, y0]: [f64; 2],
    [x1, y1]: [f64; 2],
) -> AddSketchEntityArgs {
    let corners = vec![
        Some(vec![x0, y0]),
        Some(vec![x1, y0]),
        Some(vec![x1, y1]),
        Some(vec![x0, y1]),
    ];
    AddSketchEntityArgs {
        sketch_index: sk,
        kind: "rectangle".into(),
        points: Some(corners),
        closed: true,
        ..Default::default()
    }
}

fn commit_circle<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let center = picks.first().copied().unwrap_or([0.0, 0.0]);
    let radius_cm = (0.5 * r.cm_val("diameter", 2.0)?).max(0.01);
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "circle".into(),
        points: Some(vec![Some(center.to_vec())]),
        radius: format!("{radius_cm} cm"),
        construction: r.bool_val("construction", false),
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}

fn commit_arc<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let sweep = r.rad_val("sweep", std::f64::consts::FRAC_PI_2)?;
    let pts = arc_points_from_picks(picks, r, sweep)?;
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "arc".into(),
        points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
        ccw: sweep >= 0.0,
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}

fn arc_points_from_picks(
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
    sweep: f64,
) -> Result<Vec<[f64; 2]>, String> {
    if picks.len() >= 3 {
        return Ok(vec![picks[0], picks[1], picks[2]]);
    }
    let c = picks.first().copied().unwrap_or([0.0, 0.0]);
    let rad = r.cm_val("radius", 1.0)?.max(0.01);
    Ok(vec![
        c,
        [c[0] + rad, c[1]],
        [c[0] + rad * sweep.cos(), c[1] + rad * sweep.sin()],
    ])
}

fn commit_ellipse<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let center = picks.first().copied().unwrap_or([0.0, 0.0]);
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "ellipse".into(),
        points: Some(vec![Some(center.to_vec())]),
        major_radius: r.str_val("major_radius", "20 mm"),
        minor_radius: r.str_val("minor_radius", "10 mm"),
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}

fn commit_polygon<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let variant = if r
        .str_val("mode", "Inscribed")
        .eq_ignore_ascii_case("circumscribed")
    {
        "circumscribed"
    } else {
        "inscribed"
    };
    let c = r.pick_preferred(picks, 0, [0.0, 0.0]);
    let v = r.pick_preferred(picks, 1, [c[0] + r.preferred_length(1.0), c[1]]);
    let args = polygon_args(sk, variant, r.i64_val("sides", 6).max(3), c, v);
    call_host_json(rt, METHOD_SKETCH_ADD_ENTITY, &args)
}

fn polygon_args(
    sk: i64,
    variant: &str,
    sides: i64,
    c: [f64; 2],
    v: [f64; 2],
) -> AddSketchEntityArgs {
    AddSketchEntityArgs {
        sketch_index: sk,
        kind: "polygon".into(),
        variant: variant.into(),
        sides,
        points: Some(vec![Some(c.to_vec()), Some(v.to_vec())]),
        ..Default::default()
    }
}

fn commit_slot<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let len = r.preferred_length(r.cm_val("length", 3.0)?.max(0.1));
    let p0 = r.pick_preferred(picks, 0, [0.0, 0.0]);
    let p1 = r.pick_preferred(picks, 1, [p0[0] + len, p0[1]]);
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "slot".into(),
        variant: "centerToCenter".into(),
        width: r.str_val("width", "10 mm"),
        points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
        ..Default::default()
    };
    call_host_json(rt, METHOD_SKETCH_ADD_ENTITY, &args)
}

fn commit_spline<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let (pts, kind) = spline_points_and_kind(picks, r);
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: kind.into(),
        closed: r.bool_val("closed", false),
        points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}

fn spline_points_and_kind(
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> (Vec<[f64; 2]>, &'static str) {
    let pts = if picks.len() >= 2 {
        picks.to_vec()
    } else {
        vec![[0.0, 0.0], [1.0, 0.5], [2.0, 0.0]]
    };
    let method = r.str_val("fit_method", "Smooth");
    let kind = if method.eq_ignore_ascii_case("control") {
        "controlSpline"
    } else {
        "spline"
    };
    (pts, kind)
}

fn commit_point<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let pos = match picks.first().copied() {
        Some(p) => p,
        None => [r.cm_val("x", 0.0)?, r.cm_val("y", 0.0)?],
    };
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "point".into(),
        points: Some(vec![Some(pos.to_vec())]),
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}
