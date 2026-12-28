// SPDX-License-Identifier: GPL-2.0-only
//! Pure wire-payload builders for [`super::sketch3d_panels_commit`] (#4303).

use super::assembly_panels_helpers::{
    spec_choice, spec_qty_expr, spec_scalar_cm, spec_text, spec_toggle,
};
use oblikovati_api::{
    types::{
        SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_BEND, SKETCH3_D_ENTITY_CIRCLE,
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, SKETCH3_D_ENTITY_EQUATION_CURVE,
        SKETCH3_D_ENTITY_HELICAL, SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT,
        SKETCH3_D_ENTITY_SPLINE,
    },
    wire::{AddSketch3DEntityArgs, AddSketch3DSurfaceCurveArgs},
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::Sketch3DPanelKind;
use std::collections::BTreeMap;

// tol:numerical — minimum Euclidean norm for non-degenerate 3D direction vectors.
const VEC3_NORM_TOL: f64 = 1e-12;

pub(super) struct Sketch3DPicks<'a> {
    pub(super) by_selector: &'a BTreeMap<String, Vec<([f64; 3], String)>>,
}

impl<'a> Sketch3DPicks<'a> {
    pub(super) fn new(by_selector: &'a BTreeMap<String, Vec<([f64; 3], String)>>) -> Self {
        Self { by_selector }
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
) -> Result<(&'static str, Vec<[f64; 3]>, String), String> {
    let pts = picks.for_selector("points");
    if let Some(typed) = super::sketch3d_panels::dynamic::typed_dynamic_points(kind, spec, pts)? {
        return Ok((basic_entity_wire_kind(kind), typed, String::new()));
    }
    ensure_min_points(kind, pts.len(), required_points(kind, delta))?;
    let radius = super::sketch3d_panels::dynamic::circle_radius_if_needed(kind, spec)?;
    let raw = adjust_basic_entity_points(kind, pts.iter().map(|(at, _)| *at).collect(), delta);
    let out = super::sketch3d_line_helpers::validate_basic_entity_points(kind, raw)?;
    Ok((basic_entity_wire_kind(kind), out, radius))
}

fn ensure_min_points(kind: Sketch3DPanelKind, got: usize, needed: usize) -> Result<(), String> {
    if got < needed {
        let title = kind.title();
        return Err(format!("{title}: got {got} points (expected >= {needed})"));
    }
    Ok(())
}

fn adjust_basic_entity_points(
    kind: Sketch3DPanelKind,
    mut pts: Vec<[f64; 3]>,
    delta: [f64; 3],
) -> Vec<[f64; 3]> {
    use Sketch3DPanelKind as K;
    match kind {
        K::Point | K::Circle => return vec![add3(pts[0], delta)],
        K::Line if pts.len() == 1 => pts.push(add3(pts[0], delta)),
        K::Line => pts.truncate(2),
        K::Arc => pts.truncate(3),
        _ => {}
    }
    pts
}

fn basic_entity_wire_kind(kind: Sketch3DPanelKind) -> &'static str {
    match kind {
        Sketch3DPanelKind::Point => SKETCH3_D_ENTITY_POINT.0.as_ref(),
        Sketch3DPanelKind::Line => SKETCH3_D_ENTITY_LINE.0.as_ref(),
        Sketch3DPanelKind::Arc => SKETCH3_D_ENTITY_ARC.0.as_ref(),
        Sketch3DPanelKind::Circle => SKETCH3_D_ENTITY_CIRCLE.0.as_ref(),
        Sketch3DPanelKind::ControlPointSpline => SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
        _ => SKETCH3_D_ENTITY_SPLINE.0.as_ref(),
    }
}

pub(super) fn circle_radius_expr(spec: &PropertyPanelSpec) -> Result<String, String> {
    let r = spec_scalar_cm(spec, "radius")?;
    if !r.is_finite() || r <= VEC3_NORM_TOL {
        return Err(format!(
            "3D Sketch Circle radius: invalid value {r} cm (expected finite > 0)"
        ));
    }
    Ok(spec_qty_expr(spec, "radius", "10 mm"))
}

/// A line can get its end from a drag of the triad instead of a second point.
fn required_points(kind: Sketch3DPanelKind, delta: [f64; 3]) -> usize {
    use Sketch3DPanelKind as K;
    match kind {
        K::Line if delta == [0.0; 3] => 2,
        K::Point | K::Circle | K::Line => 1,
        _ => 3,
    }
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
) -> Result<AddSketch3DEntityArgs, String> {
    let center = helix_center_point(picks)?;
    let diameter = positive_value("diameter", spec_scalar_cm(spec, "diameter")?)?;
    Ok(AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: SKETCH3_D_ENTITY_HELICAL.0.as_ref().into(),
        points: Some(vec![Some(center.to_vec())]),
        axis: Some(vec![0.0, 0.0, 1.0]),
        radius: format!("{} cm", diameter * 0.5),
        pitch: spec_qty_expr(spec, "pitch", "10 mm"),
        revolutions: parse_helix_revolutions(spec)?,
        clockwise: spec_toggle(spec, "clockwise", false),
        ..Default::default()
    })
}

fn helix_center_point(picks: &Sketch3DPicks<'_>) -> Result<[f64; 3], String> {
    picks
        .for_selector("points")
        .last()
        .map(|(center, _)| *center)
        .ok_or_else(|| "Helical Curve: got 0 points (expected a center point)".into())
}

fn parse_helix_revolutions(spec: &PropertyPanelSpec) -> Result<f64, String> {
    let typed = spec_text(spec, "revolutions");
    let turns = typed.trim().parse::<f64>().map_err(|_| {
        format!("Helical Curve revolutions: invalid value {typed:?} (expected a number > 0)")
    })?;
    positive_value("revolutions", turns)
}

fn positive_value(field: &str, value: f64) -> Result<f64, String> {
    (value.is_finite() && value > 0.0)
        .then_some(value)
        .ok_or_else(|| {
            format!("Helical Curve {field}: invalid value {value} (expected finite > 0)")
        })
}

fn parse_equation_param(spec: &PropertyPanelSpec, field: &str) -> Result<f64, String> {
    let raw = spec_text(spec, field);
    raw.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| {
            format!("Equation Curve {field}: invalid value {raw:?} (expected a finite number)")
        })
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
        Sketch3DPanelKind::SilhouetteCurve => Ok(vec![build_silhouette_args(sid, spec, picks)?]),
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
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<AddSketch3DSurfaceCurveArgs, String> {
    if spec_toggle(spec, "excludeStraightFaces", false) {
        return Err("excluding straight faces leaves no silhouette geometry".into());
    }
    let faces = required_selector_refs(picks, "faces", "Silhouette Curve")?;
    let (view_dir, work_refs) = direction_from_picks(picks, "Silhouette Curve")?;
    Ok(AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "silhouette".into(),
        face_refs: Some(faces),
        work_refs,
        view_dir,
        ..Default::default()
    })
}

type DirectionArgs = (Option<Vec<f64>>, Option<Vec<String>>);

fn direction_from_picks(picks: &Sketch3DPicks<'_>, ctx: &str) -> Result<DirectionArgs, String> {
    let Some((_, raw)) = picks.for_selector("direction").last() else {
        return Err(format!(
            "{ctx}: selector \"direction\" is empty (expected >= 1 direction pick)"
        ));
    };
    let trimmed = raw.trim();
    if let Some(dir) = named_direction_vec(trimmed).or_else(|| parse_vec3_csv(trimmed)) {
        return Ok((Some(dir.to_vec()), None));
    }
    if trimmed.is_empty() || is_point_only_ref(trimmed) {
        return Err(format!(
            "{ctx} direction: invalid pick {raw:?} (expected axis, plane, planar face, edge, line ref, or x,y,z)"
        ));
    }
    Ok((None, Some(vec![trimmed.to_owned()])))
}

fn parse_vec3_csv(raw: &str) -> Option<[f64; 3]> {
    let parts: Vec<f64> = raw
        .split(',')
        .map(|s| s.trim().parse::<f64>().ok())
        .collect::<Option<Vec<_>>>()?;
    let [x, y, z] = parts.as_slice() else {
        return None;
    };
    let len = (x * x + y * y + z * z).sqrt();
    (x.is_finite() && y.is_finite() && z.is_finite() && len > VEC3_NORM_TOL).then_some([*x, *y, *z])
}

fn is_point_only_ref(raw: &str) -> bool {
    let s = raw.trim().to_ascii_lowercase();
    let is_pt = s
        .split_once([':', '/'])
        .is_some_and(|(p, _)| matches!(p, "vertex" | "pt" | "point"));
    is_pt || s == "center point" || s.starts_with("origin/point/")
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
    let curves = picked_entity_ids(picks.for_selector("curves"), "Project to Surface curves", 1)?;
    let mode = projection_mode_str(spec);
    let dir = match mode {
        "alongVector" => direction_from_picks(picks, "Project to Surface")?,
        _ => (None, None),
    };
    let mut out = Vec::with_capacity(curves.len() * faces.len());
    for id in curves {
        for f in &faces {
            out.push(project_surface_request((sid, id), f, mode, &dir));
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
    (sid, source_entity_id): (i64, u64),
    face: &str,
    mode: &str,
    direction: &DirectionArgs,
) -> AddSketch3DSurfaceCurveArgs {
    let wrap = if mode == "wrap" { face } else { "" };
    AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "projectToSurface".into(),
        face_refs: Some(vec![face.to_owned()]),
        work_refs: direction.1.clone(),
        source_entity_id,
        projection_type: mode.into(),
        project_direction: direction.0.clone(),
        wrap_plane_ref: wrap.into(),
        ..Default::default()
    }
}

fn build_on_face_args(
    sid: i64,
    picks: &Sketch3DPicks<'_>,
) -> Result<AddSketch3DSurfaceCurveArgs, String> {
    let faces = required_selector_refs(picks, "face", "Curve on Face")?;
    let uv = parse_on_face_uv(picks.for_selector("points"))?;
    Ok(AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "onFace".into(),
        face_refs: Some(faces),
        uv: Some(uv),
        ..Default::default()
    })
}

fn parse_on_face_uv(pt_picks: &[([f64; 3], String)]) -> Result<Vec<f64>, String> {
    if pt_picks.len() < 2 {
        return Err(format!(
            "Curve on Face: expected >= 2 fit-point picks, got {}",
            pt_picks.len()
        ));
    }
    let uv: Result<Vec<[f64; 2]>, String> = pt_picks
        .iter()
        .map(|(_, item)| face_parameters(item))
        .collect();
    Ok(uv?.concat())
}

/// Read the `uv:<u>,<v>` of a click on the target face.
fn face_parameters(item: &str) -> Result<[f64; 2], String> {
    let text = item
        .strip_prefix("uv:")
        .and_then(|pair| pair.split_once(','));
    let numbers = text.and_then(|(u, v)| Some([u.parse().ok()?, v.parse().ok()?]));
    numbers.ok_or_else(|| {
        format!("Curve on Face: invalid fit point {item:?} (expected \"uv:<u>,<v>\")")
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

pub(super) fn is_non_point_entity_ref(entity: &str) -> bool {
    const SHAPES: [&str; 8] = [
        "face:", "edge:", "axis:", "plane:", "spline:", "curve:", "line:", "work ",
    ];
    let lower = entity.trim().to_ascii_lowercase();
    let is_origin_line = lower.starts_with("origin/") && !lower.starts_with("origin/point/");
    is_origin_line || SHAPES.iter().any(|shape| lower.starts_with(shape))
}
