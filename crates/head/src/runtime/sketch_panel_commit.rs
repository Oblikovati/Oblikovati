// SPDX-License-Identifier: GPL-2.0-only
//! Workspace commit execution for all 31 declarative [`SketchPanelKind`] panels using live
//! [`PropertyPanelSpec`] control values, locked HUD fields, and viewport picks (#4306).

use super::{DesktopRuntime, sketch_panel_commit_adv as adv, sketch_panel_commit_ops as ops};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{SketchHudField, SketchPanelKind};
use oblikovati_workspace::{DocumentFiles, WorkspaceHost};

pub(super) struct PanelReader<'a> {
    spec: Option<&'a PropertyPanelSpec>,
    hud: &'a [SketchHudField],
}

impl<'a> PanelReader<'a> {
    pub(super) fn new(spec: Option<&'a PropertyPanelSpec>, hud: &'a [SketchHudField]) -> Self {
        Self { spec, hud }
    }

    pub(super) fn str_val(&self, id: &str, fallback: &str) -> String {
        if let Some(h) = self
            .hud
            .iter()
            .find(|f| f.id == id && f.locked && !f.value.is_empty())
        {
            return h.value.clone();
        }
        self.spec_control_str(id)
            .unwrap_or_else(|| fallback.to_owned())
    }

    fn spec_control_str(&self, id: &str) -> Option<String> {
        self.spec?
            .sections
            .iter()
            .flat_map(|s| &s.controls)
            .find_map(|ctrl| match_control_str(ctrl, id))
    }

    pub(super) fn bool_val(&self, id: &str, fallback: bool) -> bool {
        if let Some(h) = self.hud.iter().find(|f| f.id == id && f.locked) {
            return matches!(h.value.trim(), "true" | "1");
        }
        self.spec_toggle(id).unwrap_or(fallback)
    }

    fn spec_toggle(&self, id: &str) -> Option<bool> {
        self.spec?
            .sections
            .iter()
            .flat_map(|s| &s.controls)
            .find_map(|ctrl| match_toggle(ctrl, id))
    }

    pub(super) fn i64_val(&self, id: &str, fallback: i64) -> i64 {
        self.str_val(id, "")
            .trim()
            .parse::<i64>()
            .unwrap_or(fallback)
    }

    pub(super) fn f64_val(&self, id: &str, fallback: f64) -> f64 {
        self.str_val(id, "")
            .trim()
            .parse::<f64>()
            .unwrap_or(fallback)
    }

    pub(super) fn cm_val(&self, id: &str, fallback_cm: f64) -> f64 {
        parse_cm(&self.str_val(id, ""), fallback_cm)
    }

    pub(super) fn rad_val(&self, id: &str, fallback_rad: f64) -> f64 {
        parse_rad(&self.str_val(id, ""), fallback_rad)
    }
}

fn match_control_str(ctrl: &PanelControlSpec, target_id: &str) -> Option<String> {
    match ctrl {
        PanelControlSpec::QuantityInput { id, expression, .. } if id == target_id => {
            Some(expression.clone())
        }
        PanelControlSpec::TextInput { id, value, .. } if id == target_id => Some(value.clone()),
        PanelControlSpec::EnumChoice { id, selected, .. } if id == target_id => {
            Some(selected.clone())
        }
        _ => None,
    }
}

fn match_toggle(ctrl: &PanelControlSpec, target_id: &str) -> Option<bool> {
    match ctrl {
        PanelControlSpec::Toggle { id, checked, .. } if id == target_id => Some(*checked),
        _ => None,
    }
}

pub(super) fn execute_sketch_panel_commit<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    kind: SketchPanelKind,
    picks: &[[f64; 2]],
) -> Result<bool, String> {
    let spec = rt.shell.property_panel().active_spec().cloned();
    let hud = rt.sketch_panels.hud_fields().to_vec();
    let reader = PanelReader::new(spec.as_ref(), &hud);
    if let Some(done) = try_commit_glyph_panel(rt, kind, &reader) {
        return Ok(done);
    }
    let Some(sk) = rt.active_sketch_index() else {
        return Ok(false);
    };
    dispatch_kind_commit(rt, kind, sk, picks, &reader)?;
    Ok(true)
}

fn try_commit_glyph_panel<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    kind: SketchPanelKind,
    r: &PanelReader<'_>,
) -> Option<bool> {
    match kind {
        SketchPanelKind::ConstraintGlyphs => {
            let def = rt.sketch_panels.constraint_glyphs_visible();
            let _ = rt.set_sketch_constraint_glyphs_visible(r.bool_val("show_constraints", def));
            Some(true)
        }
        SketchPanelKind::DofGlyphs => {
            let def = rt.sketch_panels.dof_glyphs_visible();
            let _ = rt.set_sketch_dof_glyphs_visible(r.bool_val("show_dof", def));
            Some(true)
        }
        _ => None,
    }
}

fn dispatch_kind_commit<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    kind: SketchPanelKind,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    if try_commit_primitive(rt, kind, sk, picks, r)?
        || ops::try_commit_modify(rt, kind, sk, picks, r)?
    {
        return Ok(());
    }
    adv::commit_advanced(rt, kind, sk, picks, r)
}

fn try_commit_primitive<F: DocumentFiles>(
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
    let len = r.cm_val("length", 2.0).max(0.01);
    let ang = r.rad_val("angle", 0.0);
    let p1 = picks
        .get(1)
        .copied()
        .unwrap_or([p0[0] + len * ang.cos(), p0[1] + len * ang.sin()]);
    call_assoc_entity(
        rt,
        AddSketchEntityArgs {
            sketch_index: sk,
            kind: "line".into(),
            points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
            construction: r.bool_val("construction", false),
            ..Default::default()
        },
    )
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
    call_host_json(
        rt,
        METHOD_SKETCH_RECTANGLE,
        &SketchRectangleArgs {
            sketch_index: sk,
            width: r.str_val("width", "20 mm"),
            height: r.str_val("height", "10 mm"),
        },
    )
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
    let radius_cm = (0.5 * r.cm_val("diameter", 2.0)).max(0.01);
    call_assoc_entity(
        rt,
        AddSketchEntityArgs {
            sketch_index: sk,
            kind: "circle".into(),
            points: Some(vec![Some(center.to_vec())]),
            radius: format!("{radius_cm} cm"),
            construction: r.bool_val("construction", false),
            ..Default::default()
        },
    )
}

fn commit_arc<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let sweep = r.rad_val("sweep", std::f64::consts::FRAC_PI_2);
    let pts = arc_points_from_picks(picks, r, sweep);
    call_assoc_entity(
        rt,
        AddSketchEntityArgs {
            sketch_index: sk,
            kind: "arc".into(),
            points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
            ccw: sweep >= 0.0,
            ..Default::default()
        },
    )
}

fn arc_points_from_picks(picks: &[[f64; 2]], r: &PanelReader<'_>, sweep: f64) -> Vec<[f64; 2]> {
    if picks.len() >= 3 {
        return vec![picks[0], picks[1], picks[2]];
    }
    let c = picks.first().copied().unwrap_or([0.0, 0.0]);
    let rad = r.cm_val("radius", 1.0).max(0.01);
    vec![
        c,
        [c[0] + rad, c[1]],
        [c[0] + rad * sweep.cos(), c[1] + rad * sweep.sin()],
    ]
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
    let mode = r.str_val("mode", "Inscribed");
    let variant = if mode.eq_ignore_ascii_case("circumscribed") {
        "circumscribed"
    } else {
        "inscribed"
    };
    let c = pick_mm(picks, 0, [0.0, 0.0]);
    let v = pick_mm(picks, 1, [c[0] + 10.0, c[1]]);
    call_host_json(
        rt,
        METHOD_SKETCH_ADD_ENTITY,
        &polygon_args(sk, variant, r.i64_val("sides", 6).max(3), c, v),
    )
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
    let len_mm = r.cm_val("length", 3.0).max(0.1) * 10.0;
    let p0 = pick_mm(picks, 0, [0.0, 0.0]);
    let p1 = pick_mm(picks, 1, [p0[0] + len_mm, p0[1]]);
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
    call_assoc_entity(
        rt,
        AddSketchEntityArgs {
            sketch_index: sk,
            kind: kind.into(),
            closed: r.bool_val("closed", false),
            points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
            ..Default::default()
        },
    )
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
    let pos = picks
        .first()
        .copied()
        .unwrap_or([r.cm_val("x", 0.0), r.cm_val("y", 0.0)]);
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "point".into(),
        points: Some(vec![Some(pos.to_vec())]),
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}

pub(super) fn call_assoc_entity<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    args: AddSketchEntityArgs,
) -> Result<(), String> {
    call_host_json(rt, METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY, &args)
}

pub(super) fn call_host_json<F: DocumentFiles, Req: serde::Serialize>(
    rt: &mut DesktopRuntime<F>,
    method: &str,
    req: &Req,
) -> Result<(), String> {
    let _ = call_host_raw(rt, method, req)?;
    Ok(())
}

pub(super) fn call_host_raw<F: DocumentFiles, Req: serde::Serialize>(
    rt: &mut DesktopRuntime<F>,
    method: &str,
    req: &Req,
) -> Result<Vec<u8>, String> {
    let bytes = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    let host = WorkspaceHost::new(&mut rt.workspace, &mut rt.guids, &rt.version);
    host.call(method, &bytes).map_err(|e| e.0)
}

pub(super) fn pick_mm(picks: &[[f64; 2]], idx: usize, fallback_mm: [f64; 2]) -> [f64; 2] {
    picks
        .get(idx)
        .map(|p| [p[0] * 10.0, p[1] * 10.0])
        .unwrap_or(fallback_mm)
}

fn parse_cm(raw: &str, fallback_cm: f64) -> f64 {
    let t = raw.trim();
    if t.is_empty() {
        return fallback_cm;
    }
    let (num, scale) = parse_length_unit_scale(t);
    num.trim().parse::<f64>().map_or(fallback_cm, |v| v * scale)
}

fn parse_length_unit_scale(t: &str) -> (&str, f64) {
    if let Some(v) = t.strip_suffix("mm") {
        (v, 0.1)
    } else if let Some(v) = t.strip_suffix("cm") {
        (v, 1.0)
    } else if let Some(v) = t.strip_suffix("in") {
        (v, 2.54)
    } else if let Some(v) = t.strip_suffix('m') {
        (v, 100.0)
    } else {
        (t, 0.1)
    }
}

fn parse_rad(raw: &str, fallback_rad: f64) -> f64 {
    let t = raw.trim();
    if t.is_empty() {
        return fallback_rad;
    }
    if let Some(deg) = t.strip_suffix("deg") {
        return deg
            .trim()
            .parse::<f64>()
            .map_or(fallback_rad, f64::to_radians);
    }
    t.strip_suffix("rad")
        .unwrap_or(t)
        .trim()
        .parse::<f64>()
        .unwrap_or(fallback_rad)
}
