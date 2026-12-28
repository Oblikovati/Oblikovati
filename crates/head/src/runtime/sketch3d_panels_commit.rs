// SPDX-License-Identifier: GPL-2.0-only
//! Wire-backed atomic commit execution for all 17 declarative [`Sketch3DPanelKind`] panels on
//! [`DesktopRuntime`] (#4303).

use super::{
    DesktopRuntime,
    assembly_panels_helpers::{spec_choice, spec_qty_expr, spec_toggle},
    sketch3d_panels_helpers::{
        Sketch3DPicks, basic_entity_payload, build_bend_entity_args, build_equation_entity_args,
        build_helix_entity_args, build_surface_curve_requests, is_non_point_entity_ref,
        picked_entity_ids,
    },
};
use oblikovati_api::{
    types::{DIM3_D_LINE_LENGTH, DIM3_D_TWO_LINE_ANGLE},
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DDimensionArgs, AddSketch3DEntityArgs,
        IncludeSketch3DArgs, METHOD_SKETCH3_D_ADD_CONSTRAINT, METHOD_SKETCH3_D_ADD_DIMENSION,
        METHOD_SKETCH3_D_ADD_ENTITY, METHOD_SKETCH3_D_ADD_SURFACE_CURVE, METHOD_SKETCH3_D_INCLUDE,
        METHOD_SKETCH3_D_TRANSFORM, Transform3DArgs,
    },
};
use oblikovati_command_core::{
    PanelControlSpec, PanelValue, PropertyPanelSpec, SelectorKind, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::{DocumentFiles, WorkspaceError};
use serde::Serialize;

type WireBatch = Vec<(String, Vec<u8>)>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_sketch3d_panel_via_wire(
        &mut self,
        kind: Sketch3DPanelKind,
        picks: &Sketch3DPicks<'_>,
        triad_delta: [f64; 3],
    ) -> Result<String, String> {
        self.ensure_part_for_sketch3d(kind)?;
        let spec = self.active_sketch3d_spec_or_default(kind);
        let label = format!("Commit {}", kind.title());
        let replies = self
            .workspace
            .commit_sketch3d_batch(&label, needs_host_context_for(kind), |sid| {
                build_sketch3d_panel_commands((sid, kind), &spec, picks, triad_delta)
                    .map_err(WorkspaceError::Invalid)
            })
            .map_err(|e| e.to_string())?;
        Ok(commit_text(kind, &replies))
    }

    fn ensure_part_for_sketch3d(&self, kind: Sketch3DPanelKind) -> Result<(), String> {
        let is_part = self
            .workspace
            .active_document()
            .is_some_and(|d| d.kind() == DocumentKind::Part);
        is_part.then_some(()).ok_or_else(|| {
            format!(
                "{}: a 3D sketch needs a part, but the active document is not a part",
                kind.title()
            )
        })
    }

    fn active_sketch3d_spec_or_default(&self, kind: Sketch3DPanelKind) -> PropertyPanelSpec {
        self.shell
            .property_panel()
            .active_spec()
            .cloned()
            .unwrap_or_else(|| kind.panel_spec(ToolLaunchMode::Create))
    }
}

/// A reply is not healthy when the command did not find one of its references.
fn commit_text(kind: Sketch3DPanelKind, replies: &[Vec<u8>]) -> String {
    let is_lost = |reply: &&Vec<u8>| {
        let reply: serde_json::Value = serde_json::from_slice(reply).unwrap_or_default();
        reply["healthy"] == false
    };
    match replies.iter().filter(is_lost).count() {
        0 => format!("Committed {}", kind.title()),
        lost => format!("{}: {lost} commands lost a reference", kind.title()),
    }
}

fn needs_host_context_for(kind: Sketch3DPanelKind) -> bool {
    matches!(
        kind,
        Sketch3DPanelKind::IntersectionCurve
            | Sketch3DPanelKind::ProjectToSurface
            | Sketch3DPanelKind::CurveOnFace
            | Sketch3DPanelKind::SilhouetteCurve
            | Sketch3DPanelKind::IncludeGeometry
            | Sketch3DPanelKind::SmoothG2
    )
}

fn build_sketch3d_panel_commands(
    (sid, kind): (i64, Sketch3DPanelKind),
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
    triad_delta: [f64; 3],
) -> Result<WireBatch, String> {
    use Sketch3DPanelKind as K;
    match kind {
        K::Point | K::Line | K::Arc | K::Circle | K::Spline | K::ControlPointSpline => {
            build_basic_entity_batch((sid, kind), spec, picks, triad_delta)
        }
        K::Bend | K::HelicalCurve | K::EquationCurve => {
            build_parametric_entity_batch(sid, kind, spec, picks)
        }
        K::IntersectionCurve | K::ProjectToSurface | K::CurveOnFace | K::SilhouetteCurve => {
            build_surface_curve_batch(sid, kind, spec, picks)
        }
        _ => build_relation_or_transform_batch(sid, kind, spec, picks, triad_delta),
    }
}

fn build_basic_entity_batch(
    (sketch_index, kind): (i64, Sketch3DPanelKind),
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
    triad_delta: [f64; 3],
) -> Result<WireBatch, String> {
    let (wire_kind, points, radius) = basic_entity_payload(kind, spec, picks, triad_delta)?;
    let args = AddSketch3DEntityArgs {
        sketch_index,
        kind: wire_kind.into(),
        points: Some(points.into_iter().map(|p| Some(p.to_vec())).collect()),
        radius,
        axis: circle_axis_arg(kind, spec, picks),
        construction: spec_toggle(spec, "construction", false),
        closed: spec_toggle(spec, "closed", false),
        ..Default::default()
    };
    Ok(vec![encode_wire_cmd(METHOD_SKETCH3_D_ADD_ENTITY, &args)?])
}

fn circle_axis_arg(
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Option<Vec<f64>> {
    if kind != Sketch3DPanelKind::Circle {
        return None;
    }
    if let Some((normal, _)) = picks.for_selector("points").get(1) {
        return Some(normal.to_vec());
    }
    let plane = spec_choice(spec, "plane", "XY");
    let normal = match plane.trim().to_ascii_uppercase().as_str() {
        "YZ" => [1.0, 0.0, 0.0],
        "XZ" => [0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    };
    Some(normal.to_vec())
}

fn build_parametric_entity_batch(
    sid: i64,
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<WireBatch, String> {
    let args = match kind {
        Sketch3DPanelKind::Bend => build_bend_entity_args(sid, spec, picks)?,
        Sketch3DPanelKind::HelicalCurve => build_helix_entity_args(sid, spec, picks)?,
        _ => build_equation_entity_args(sid, spec)?,
    };
    Ok(vec![encode_wire_cmd(METHOD_SKETCH3_D_ADD_ENTITY, &args)?])
}

fn build_surface_curve_batch(
    sid: i64,
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<WireBatch, String> {
    let requests = build_surface_curve_requests(sid, kind, spec, picks)?;
    requests
        .iter()
        .map(|args| encode_wire_cmd(METHOD_SKETCH3_D_ADD_SURFACE_CURVE, args))
        .collect()
}

fn build_relation_or_transform_batch(
    sid: i64,
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
    triad_delta: [f64; 3],
) -> Result<WireBatch, String> {
    match kind {
        Sketch3DPanelKind::SmoothG2 => build_smooth_batch(sid, picks),
        Sketch3DPanelKind::IncludeGeometry => build_include_batch(sid, picks),
        Sketch3DPanelKind::Dimension => build_dimension_batch(sid, spec, picks),
        _ => build_transform_batch(sid, spec, picks, triad_delta),
    }
}

fn build_smooth_batch(sid: i64, picks: &Sketch3DPicks<'_>) -> Result<WireBatch, String> {
    let mut ids = picked_entity_ids(picks.for_selector("spline"), "Smooth (G2) spline", 1)?;
    ids.extend(picked_entity_ids(
        picks.for_selector("curve"),
        "Smooth (G2) curve",
        1,
    )?);
    let args = AddSketch3DConstraintArgs {
        sketch_index: sid,
        kind: "smooth".into(),
        entities: Some(ids),
        ..Default::default()
    };
    Ok(vec![encode_wire_cmd(
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        &args,
    )?])
}

fn build_include_batch(sid: i64, picks: &Sketch3DPicks<'_>) -> Result<WireBatch, String> {
    let geom = picks.for_selector("geometry");
    if geom.is_empty() {
        return Err(
            "Include Geometry: selected 0 items (expected >= 1 edge, axis, or point)".into(),
        );
    }
    let refs: Vec<String> = geom.iter().map(|(_, item)| item.clone()).collect();
    let args = IncludeSketch3DArgs {
        sketch_index: sid,
        refs: Some(refs),
    };
    Ok(vec![encode_wire_cmd(METHOD_SKETCH3_D_INCLUDE, &args)?])
}

fn build_dimension_batch(
    sid: i64,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<WireBatch, String> {
    let ids = picked_entity_ids(picks.for_selector("entities"), "General Dimension", 1)?;
    let kind = &[DIM3_D_LINE_LENGTH, DIM3_D_TWO_LINE_ANGLE][usize::from(ids.len() >= 2)];
    let args = AddSketch3DDimensionArgs {
        sketch_index: sid,
        kind: kind.0.as_ref().into(),
        entities: Some(ids),
        expression: spec_qty_expr(spec, "expression", "25 mm"),
        ..Default::default()
    };
    Ok(vec![encode_wire_cmd(
        METHOD_SKETCH3_D_ADD_DIMENSION,
        &args,
    )?])
}

fn build_transform_batch(
    sid: i64,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
    triad_delta: [f64; 3],
) -> Result<WireBatch, String> {
    let ids = picked_entity_ids(picks.for_selector("entities"), "3D Transform", 1)?;
    let args = Transform3DArgs {
        sketch_index: sid,
        op: spec_choice(spec, "op", "Move").to_ascii_lowercase(),
        entities: Some(ids),
        vector: Some(triad_delta.to_vec()),
        center: Some(vec![0.0, 0.0, 0.0]),
        axis: Some(vec![0.0, 0.0, 1.0]),
        angle: spec_qty_expr(spec, "angle", "0 deg"),
    };
    Ok(vec![encode_wire_cmd(METHOD_SKETCH3_D_TRANSFORM, &args)?])
}

fn encode_wire_cmd<T: Serialize>(method: &str, args: &T) -> Result<(String, Vec<u8>), String> {
    let json = serde_json::to_vec(args).map_err(|e| {
        format!("encode {method}: {e} (expected valid JSON-serializable wire args)")
    })?;
    Ok((method.to_owned(), json))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn prepare_sketch3d_repl_line(&mut self, line: &str) -> bool {
        let trimmed = line.trim();
        if trimmed.is_empty() && self.should_swallow_empty_repl_enter() {
            if self.has_typed_dynamic_sketch3d_input() {
                drop(self.commit_sketch3d_panel(true));
            }
            return true;
        }
        let first = trimmed.split_whitespace().next().unwrap_or("");
        if self.active_sketch3d_panel().is_some()
            && self.resolve_sketch3d_panel_kind(first).is_some()
        {
            self.escape_active_sketch3d_repl_tool();
        }
        false
    }

    fn should_swallow_empty_repl_enter(&self) -> bool {
        if !self.has_non_repl_declarative_panel() {
            return false;
        }
        let is_multi_point_repl = self.workspace.repl().active_tool().is_some_and(|t| {
            matches!(
                t.command_id(),
                "Sketch3D.Spline" | "Sketch3D.ControlPointSpline" | "Sketch3D.Circle"
            )
        });
        !is_multi_point_repl
    }

    pub(super) fn promote_active_sketch3d_tool(&mut self, err_msg: &str) -> bool {
        let Some((kind, seeded)) = self.active_sketch3d_repl_tool_state() else {
            return false;
        };
        if self.active_sketch3d_panel() != Some(kind) {
            self.open_sketch3d_panel_preserving_repl(kind, ToolLaunchMode::Create);
        }
        self.seed_sketch3d_panel_points(seeded);
        if !err_msg.is_empty() {
            self.status_message = err_msg.to_owned();
        }
        true
    }

    fn seed_sketch3d_panel_points(&mut self, seeded: Vec<[f64; 3]>) {
        let has_points = self
            .shell
            .property_panel()
            .active_spec()
            .is_some_and(|s| selector_slots(s).iter().any(|c| c.id == "points"));
        if !has_points {
            return;
        }
        let existing = self.sketch3d_panels.selector_picks("points").len();
        for (idx, pt) in seeded.into_iter().enumerate().skip(existing) {
            drop(self.record_sketch3d_panel_pick(&format!("point:{}", idx + 1), pt));
        }
    }

    fn active_repl_matches(&self, kind: Sketch3DPanelKind) -> bool {
        self.workspace
            .repl()
            .active_tool()
            .is_some_and(|t| t.command_id() == kind.command_id())
    }

    pub(super) fn forward_sketch3d_field_to_repl(
        &mut self,
        kind: Sketch3DPanelKind,
        field_id: &str,
        value: PanelValue,
    ) {
        if !self.active_repl_matches(kind) {
            return;
        }
        let forwarded = match (field_id, &value) {
            ("points", PanelValue::Selection(_)) => PanelValue::Text(encode_selector_points(
                self.sketch3d_panels.selector_picks("points"),
            )),
            _ => value,
        };
        let _ = self.workspace.edit_active_tool_field(field_id, forwarded);
    }

    pub(super) fn forward_sketch3d_triad_to_repl(
        &mut self,
        kind: Sketch3DPanelKind,
        delta: [f64; 3],
    ) {
        if !self.active_repl_matches(kind) {
            return;
        }
        let raw = format!("{},{},{}", delta[0], delta[1], delta[2]);
        let _ = self
            .workspace
            .edit_active_tool_field("triad_delta", PanelValue::Text(raw));
    }

    pub(super) fn forward_sketch3d_pick_to_repl(
        &mut self,
        kind: Sketch3DPanelKind,
        target_id: Option<&str>,
        entity: &str,
        point: [f64; 3],
    ) {
        let pick = sketch3d_tool_pick(target_id, entity, point);
        let committed = self
            .workspace
            .repl_mut()
            .active_tool_mut()
            .is_some_and(|t| {
                t.command_id() == kind.command_id()
                    && matches!(t.on_viewport_pick(pick), ToolStepOutcome::Committed { .. })
            });
        if committed {
            self.finish_repl_pick_commit(kind, entity, point);
        }
    }

    fn active_sketch3d_repl_tool_state(&self) -> Option<(Sketch3DPanelKind, Vec<[f64; 3]>)> {
        let tool = self.workspace.repl().active_tool()?;
        let kind = Sketch3DPanelKind::from_command_id(tool.command_id())?;
        let raw = match tool.commit_values().get("points") {
            Some(PanelValue::Text(t)) => t.clone(),
            _ => String::new(),
        };
        Some((kind, parse_seeded_points(&raw)))
    }

    pub(super) fn escape_active_sketch3d_repl_tool(&mut self) {
        let is_s3d = self
            .workspace
            .repl()
            .active_tool()
            .is_some_and(|t| Sketch3DPanelKind::from_command_id(t.command_id()).is_some());
        if is_s3d {
            drop(self.workspace.escape_command_line());
        }
    }
}

fn parse_seeded_points(raw: &str) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for entry in raw.split(';').filter(|s| !s.trim().is_empty()) {
        let nums: Vec<f64> = entry
            .split(',')
            .filter_map(|p| p.trim().parse::<f64>().ok())
            .collect();
        if let [x, y, z] = nums.as_slice() {
            out.push([*x, *y, *z]);
        }
    }
    out
}

#[derive(Clone, Debug)]
pub(super) struct SelectorSlot {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) kind: SelectorKind,
    pub(super) min_count: usize,
    pub(super) max_count: Option<usize>,
    pub(super) selected_count: usize,
}

pub(super) fn selector_slots(spec: &PropertyPanelSpec) -> Vec<SelectorSlot> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .filter_map(selector_slot_from_control)
        .collect()
}

fn selector_slot_from_control(control: &PanelControlSpec) -> Option<SelectorSlot> {
    match control {
        PanelControlSpec::Selector {
            id,
            label,
            kind,
            min_count,
            max_count,
            selected_count,
        } => Some(SelectorSlot {
            id: id.clone(),
            label: label.clone(),
            kind: *kind,
            min_count: *min_count,
            max_count: *max_count,
            selected_count: *selected_count,
        }),
        _ => None,
    }
}

fn sketch3d_tool_pick(target_id: Option<&str>, entity: &str, point: [f64; 3]) -> ToolPick {
    if target_id == Some("points") && !is_non_point_entity_ref(entity) {
        ToolPick::Point3D(point)
    } else {
        ToolPick::Entity {
            id: entity.to_owned(),
            role: target_id.unwrap_or("entity").to_owned(),
        }
    }
}

fn encode_selector_points(picks: &[([f64; 3], String)]) -> String {
    picks
        .iter()
        .map(|(p, _)| format!("{},{},{}", p[0], p[1], p[2]))
        .collect::<Vec<_>>()
        .join(";")
}
