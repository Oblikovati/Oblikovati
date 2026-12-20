// SPDX-License-Identifier: GPL-2.0-only
//! Pure wire-payload builders for [`super::sketch3d_panels_commit`] (#4303).

use super::assembly_panels_helpers::{
    spec_choice, spec_qty_expr, spec_scalar_cm, spec_scalar_raw, spec_text, spec_toggle,
};
use oblikovati_api::{
    types::{
        SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_BEND, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE,
        SKETCH3_D_ENTITY_EQUATION_CURVE, SKETCH3_D_ENTITY_HELICAL, SKETCH3_D_ENTITY_LINE,
        SKETCH3_D_ENTITY_POINT, SKETCH3_D_ENTITY_SPLINE,
    },
    wire::{AddSketch3DEntityArgs, AddSketch3DSurfaceCurveArgs},
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{Sketch3DPanelKind, Sketch3DTriadAxis};
use oblikovati_viewport::ViewportModifiers;
use std::collections::BTreeMap;

pub(super) struct Sketch3DPicks<'a> {
    pub(super) all: &'a [([f64; 3], String)],
    pub(super) by_selector: &'a BTreeMap<String, Vec<([f64; 3], String)>>,
}

impl<'a> Sketch3DPicks<'a> {
    pub(super) fn new(
        all: &'a [([f64; 3], String)],
        by_selector: &'a BTreeMap<String, Vec<([f64; 3], String)>>,
    ) -> Self {
        Self { all, by_selector }
    }

    pub(super) fn for_selector(&self, id: &str) -> &'a [([f64; 3], String)] {
        self.by_selector.get(id).map_or(&[], Vec::as_slice)
    }

    pub(super) fn non_empty_refs(&self, id: &str) -> Vec<String> {
        self.for_selector(id)
            .iter()
            .map(|(_, r)| r.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

pub(super) fn basic_entity_payload(
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
    delta: [f64; 3],
) -> Result<(&'static str, Vec<[f64; 3]>), String> {
    let pts = picks.for_selector("points");
    let p0 = pts.first().map_or([0.0; 3], |(p, _)| *p);
    match kind {
        Sketch3DPanelKind::Point => Ok((SKETCH3_D_ENTITY_POINT.0.as_ref(), vec![add3(p0, delta)])),
        Sketch3DPanelKind::Line => Ok((SKETCH3_D_ENTITY_LINE.0.as_ref(), line_pts(pts, p0, delta))),
        Sketch3DPanelKind::Arc => Ok((SKETCH3_D_ENTITY_ARC.0.as_ref(), arc_pts(spec, pts, p0)?)),
        Sketch3DPanelKind::Circle => Err(no_full_circle_entity(kind)),
        Sketch3DPanelKind::ControlPointSpline => Ok((
            SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
            spline_pts(pts, p0, delta),
        )),
        _ => Ok((
            SKETCH3_D_ENTITY_SPLINE.0.as_ref(),
            spline_pts(pts, p0, delta),
        )),
    }
}

/// A 3D sketch arc sweeps strictly less than a full turn, so there is no full-circle entity to
/// commit; the Circle panel declines instead of committing a quarter arc in its place.
fn no_full_circle_entity(kind: Sketch3DPanelKind) -> String {
    format!(
        "3D Sketch Circle commit: kind {kind:?} has no full-circle 3D sketch entity \
         (expected Arc, whose sweep is below 2*pi)"
    )
}

fn line_pts(picks: &[([f64; 3], String)], p0: [f64; 3], delta: [f64; 3]) -> Vec<[f64; 3]> {
    let p1 = picks
        .get(1)
        .map_or_else(|| default_second_pt(p0, delta), |(p, _)| *p);
    vec![p0, p1]
}

/// Arc centre, start, and end; an unpicked start/end sits a radius away along +X/+Y.
/// A malformed radius expression is an error, not a silent default.
fn arc_pts(
    spec: &PropertyPanelSpec,
    picks: &[([f64; 3], String)],
    p0: [f64; 3],
) -> Result<Vec<[f64; 3]>, String> {
    let r = spec_scalar_cm(spec, "radius")?.max(0.1);
    let s = picks.get(1).map_or([p0[0] + r, p0[1], p0[2]], |(p, _)| *p);
    let e = picks.get(2).map_or([p0[0], p0[1] + r, p0[2]], |(p, _)| *p);
    Ok(vec![p0, s, e])
}

fn default_second_pt(p0: [f64; 3], delta: [f64; 3]) -> [f64; 3] {
    if delta == [0.0; 3] {
        [p0[0] + 1.0, p0[1], p0[2]]
    } else {
        add3(p0, delta)
    }
}

fn spline_pts(picks: &[([f64; 3], String)], p0: [f64; 3], delta: [f64; 3]) -> Vec<[f64; 3]> {
    if picks.len() >= 3 {
        return picks.iter().map(|(p, _)| *p).collect();
    }
    vec![
        p0,
        [p0[0] + 1.0, p0[1] + 0.5, p0[2]],
        default_second_pt([p0[0] + 2.0, p0[1], p0[2]], delta),
    ]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn build_bend_entity_args(
    sid: i64,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<AddSketch3DEntityArgs, String> {
    let ids = picked_entity_ids(picks.for_selector("lines"), "Bend", 2)?;
    Ok(AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: SKETCH3_D_ENTITY_BEND.0.as_ref().into(),
        lines: Some(ids),
        radius: spec_qty_expr(spec, "radius", "5 mm"),
        ..Default::default()
    })
}

pub(super) fn build_helix_entity_args(
    sid: i64,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> AddSketch3DEntityArgs {
    let origin = picks.all.first().map_or([0.0; 3], |(p, _)| *p);
    let d_mm = spec_scalar_raw(spec, "diameter").unwrap_or(20.0).max(1.0);
    let revs = spec_text(spec, "revolutions")
        .trim()
        .parse::<f64>()
        .unwrap_or(3.0)
        .max(0.25);
    AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: SKETCH3_D_ENTITY_HELICAL.0.as_ref().into(),
        points: Some(vec![Some(origin.to_vec())]),
        axis: Some(vec![0.0, 0.0, 1.0]),
        radius: format!("{} mm", d_mm * 0.5),
        pitch: spec_qty_expr(spec, "pitch", "10 mm"),
        revolutions: revs,
        clockwise: spec_toggle(spec, "clockwise", false),
        ..Default::default()
    }
}

fn parse_equation_param(spec: &PropertyPanelSpec, field: &str) -> Result<f64, String> {
    let raw = spec_text(spec, field);
    let value = raw.trim().parse::<f64>().map_err(|_| {
        format!("Equation Curve {field}: invalid value {raw:?} (expected a finite number)")
    })?;
    if !value.is_finite() {
        return Err(format!(
            "Equation Curve {field}: invalid value {raw:?} (expected a finite number)"
        ));
    }
    Ok(value)
}

fn parse_equation_bounds(spec: &PropertyPanelSpec) -> Result<(f64, f64), String> {
    let t0 = parse_equation_param(spec, "t0")?;
    let t1 = parse_equation_param(spec, "t1")?;
    if t1 <= t0 {
        return Err(format!(
            "Equation Curve parameter range: t1 ({t1}) must be greater than t0 ({t0})"
        ));
    }
    Ok((t0, t1))
}

pub(super) fn build_equation_entity_args(
    sid: i64,
    spec: &PropertyPanelSpec,
) -> Result<AddSketch3DEntityArgs, String> {
    let (t0, t1) = parse_equation_bounds(spec)?;
    Ok(AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref().into(),
        coordinate_system: parse_coord_system(spec).into(),
        x_expr: required_equation_expr(spec, "xExpr")?,
        y_expr: required_equation_expr(spec, "yExpr")?,
        z_expr: required_equation_expr(spec, "zExpr")?,
        t0,
        t1,
        ..Default::default()
    })
}

fn parse_coord_system(spec: &PropertyPanelSpec) -> &'static str {
    match spec_choice(spec, "coordinateSystem", "Cartesian").as_str() {
        "Cylindrical" => "cylindrical",
        "Spherical" => "spherical",
        _ => "cartesian",
    }
}

fn required_equation_expr(spec: &PropertyPanelSpec, field: &str) -> Result<String, String> {
    let raw = spec_text(spec, field);
    if raw.trim().is_empty() {
        return Err(format!(
            "Equation Curve {field}: empty value {raw:?} (expected a non-empty expression)"
        ));
    }
    Ok(raw)
}

fn required_selector_refs(
    picks: &Sketch3DPicks<'_>,
    id: &str,
    ctx: &str,
) -> Result<Vec<String>, String> {
    let refs = picks.non_empty_refs(id);
    if refs.is_empty() {
        return Err(format!(
            "{ctx}: selector {id:?} is empty (expected >= 1 non-empty pick)"
        ));
    }
    Ok(refs)
}

pub(super) fn build_surface_curve_requests(
    sid: i64,
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<Vec<AddSketch3DSurfaceCurveArgs>, String> {
    match kind {
        Sketch3DPanelKind::IntersectionCurve => build_intersection_requests(sid, picks),
        Sketch3DPanelKind::SilhouetteCurve => Ok(vec![build_silhouette_args(sid, picks)?]),
        Sketch3DPanelKind::ProjectToSurface => build_project_surface_requests(sid, spec, picks),
        _ => Ok(vec![build_on_face_args(sid, picks)?]),
    }
}

fn build_intersection_requests(
    sid: i64,
    picks: &Sketch3DPicks<'_>,
) -> Result<Vec<AddSketch3DSurfaceCurveArgs>, String> {
    let first = required_selector_refs(picks, "firstSet", "Intersection Curve")?;
    let second = required_selector_refs(picks, "secondSet", "Intersection Curve")?;
    let mut out = Vec::with_capacity(first.len() * second.len());
    for a in &first {
        for b in &second {
            out.push(intersection_pair_args(sid, a, b));
        }
    }
    Ok(out)
}

fn intersection_pair_args(sid: i64, first: &str, second: &str) -> AddSketch3DSurfaceCurveArgs {
    AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "intersection".into(),
        face_refs: Some(vec![first.to_owned()]),
        work_refs: Some(vec![second.to_owned()]),
        ..Default::default()
    }
}

fn build_silhouette_args(
    sid: i64,
    picks: &Sketch3DPicks<'_>,
) -> Result<AddSketch3DSurfaceCurveArgs, String> {
    let faces = required_selector_refs(picks, "faces", "Silhouette Curve")?;
    let view_dir = silhouette_direction_from_picks(picks)?;
    Ok(AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "silhouette".into(),
        face_refs: Some(faces),
        view_dir: Some(view_dir.to_vec()),
        ..Default::default()
    })
}

fn silhouette_direction_from_picks(picks: &Sketch3DPicks<'_>) -> Result<[f64; 3], String> {
    let Some((pt, raw)) = picks.for_selector("direction").last() else {
        return Err(
            "Silhouette Curve: selector \"direction\" is empty (expected >= 1 direction pick)"
                .into(),
        );
    };
    if let Some(dir) = named_direction_vec(raw) {
        return Ok(dir);
    }
    let len_sq = pt[0] * pt[0] + pt[1] * pt[1] + pt[2] * pt[2];
    if pt.iter().all(|v| v.is_finite()) && len_sq > 1e-12 {
        return Ok(*pt);
    }
    Err(format!(
        "Silhouette Curve direction: unrecognized pick {raw:?} (expected x|y|z, origin/axis/<x|y|z>, xy|xz|yz, or a nonzero vector)"
    ))
}

fn named_direction_vec(raw: &str) -> Option<[f64; 3]> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "x" | "+x" | "x axis" | "origin/axis/x" | "yz" | "yz plane" | "origin/plane/yz" => {
            Some([1.0, 0.0, 0.0])
        }
        "-x" => Some([-1.0, 0.0, 0.0]),
        "y" | "+y" | "y axis" | "origin/axis/y" | "xz" | "xz plane" | "origin/plane/xz" => {
            Some([0.0, 1.0, 0.0])
        }
        "-y" => Some([0.0, -1.0, 0.0]),
        "z" | "+z" | "z axis" | "origin/axis/z" | "xy" | "xy plane" | "origin/plane/xy" => {
            Some([0.0, 0.0, 1.0])
        }
        "-z" => Some([0.0, 0.0, -1.0]),
        _ => None,
    }
}

fn build_project_surface_requests(
    sid: i64,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<Vec<AddSketch3DSurfaceCurveArgs>, String> {
    let faces = required_selector_refs(picks, "faces", "Project to Surface")?;
    let curve_ids =
        picked_entity_ids(picks.for_selector("curves"), "Project to Surface curves", 1)?;
    let mode = projection_mode_str(spec);
    let mut out = Vec::with_capacity(curve_ids.len() * faces.len());
    for source_entity_id in curve_ids {
        for face in &faces {
            out.push(project_surface_request(sid, face, source_entity_id, mode));
        }
    }
    Ok(out)
}

fn projection_mode_str(spec: &PropertyPanelSpec) -> &'static str {
    match spec_choice(spec, "output", "Project Along Vector").as_str() {
        "Project to Closest Point" => "closestPoint",
        "Wrap to Surface" => "wrap",
        _ => "alongVector",
    }
}

fn project_surface_request(
    sid: i64,
    face: &str,
    source_entity_id: u64,
    mode: &str,
) -> AddSketch3DSurfaceCurveArgs {
    AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "projectToSurface".into(),
        face_refs: Some(vec![face.to_owned()]),
        source_entity_id,
        projection_type: mode.into(),
        project_direction: (mode == "alongVector").then(|| vec![0.0, 0.0, -1.0]),
        wrap_plane_ref: if mode == "wrap" {
            face.to_owned()
        } else {
            String::new()
        },
        ..Default::default()
    }
}

fn build_on_face_args(
    sid: i64,
    picks: &Sketch3DPicks<'_>,
) -> Result<AddSketch3DSurfaceCurveArgs, String> {
    let faces = required_selector_refs(picks, "face", "Curve on Face")?;
    let pt_picks = picks.for_selector("points");
    if pt_picks.len() < 2 {
        return Err(format!(
            "Curve on Face: expected >= 2 fit-point picks, got {}",
            pt_picks.len()
        ));
    }
    let uv = pt_picks.iter().flat_map(|(p, _)| [p[0], p[1]]).collect();
    Ok(AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "onFace".into(),
        face_refs: Some(faces),
        uv: Some(uv),
        ..Default::default()
    })
}

pub(super) fn picked_entity_ids(
    picks: &[([f64; 3], String)],
    ctx: &str,
    min_count: usize,
) -> Result<Vec<u64>, String> {
    let ids: Vec<u64> = picks
        .iter()
        .map(|(_, r)| parse_entity_id(r))
        .collect::<Result<_, _>>()?;
    if ids.len() < min_count {
        return Err(format!(
            "{ctx}: expected >= {min_count} entity picks, got {}",
            ids.len()
        ));
    }
    Ok(ids)
}

pub(super) fn parse_entity_id(raw: &str) -> Result<u64, String> {
    let trimmed = raw
        .trim()
        .trim_start_matches("entity:")
        .trim_start_matches("line:")
        .trim_start_matches("vertex:")
        .trim_start_matches("spline:");
    trimmed
        .trim_start_matches("doc:")
        .trim_start_matches("occ:")
        .parse::<u64>()
        .map_err(|_| format!("3D sketch entity: expected numeric id, got {trimmed:?}"))
}

pub(super) fn pos_f64<T: Into<f64> + Copy>(p: [T; 2]) -> [f64; 2] {
    [p[0].into(), p[1].into()]
}

pub(super) fn in_central_3d_viewport(pos: [f64; 2]) -> bool {
    (260.0..=980.0).contains(&pos[0]) && (120.0..=740.0).contains(&pos[1])
}

pub(super) fn screen_to_world_3d(pos: [f64; 2]) -> [f64; 3] {
    [(pos[0] - 620.0) * 0.05, (430.0 - pos[1]) * 0.05, 0.0]
}

pub(super) fn triad_axis_for_modifiers(mods: ViewportModifiers) -> Sketch3DTriadAxis {
    match (mods.control, mods.alt) {
        (true, true) => Sketch3DTriadAxis::Xy,
        (true, false) => Sketch3DTriadAxis::Z,
        (false, true) => Sketch3DTriadAxis::Y,
        (false, false) => Sketch3DTriadAxis::X,
    }
}

#[derive(Clone, Debug)]
pub(super) struct SelectorSlot {
    pub(super) id: String,
    pub(super) min_count: usize,
    pub(super) max_count: Option<usize>,
    pub(super) selected_count: usize,
}

impl SelectorSlot {
    pub(super) fn has_room(&self) -> bool {
        self.max_count.is_none_or(|m| self.selected_count < m)
    }

    pub(super) fn is_unsatisfied(&self) -> bool {
        self.selected_count < self.min_count
    }
}

pub(super) fn selector_slots(spec: &PropertyPanelSpec) -> Vec<SelectorSlot> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .filter_map(selector_slot_from_control)
        .collect()
}

fn selector_slot_from_control(control: &PanelControlSpec) -> Option<SelectorSlot> {
    let PanelControlSpec::Selector {
        id,
        min_count,
        max_count,
        selected_count,
        ..
    } = control
    else {
        return None;
    };
    Some(SelectorSlot {
        id: id.clone(),
        min_count: *min_count,
        max_count: *max_count,
        selected_count: *selected_count,
    })
}
