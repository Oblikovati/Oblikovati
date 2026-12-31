// SPDX-License-Identifier: GPL-2.0-only
//! Dynamic coordinate/length inputs, Arc mode prompts, and spatial toggle state for
//! declarative 3D Sketch tool panels (#4431).

use crate::runtime::{
    DesktopRuntime, assembly_panels_helpers::spec_text, sketch3d_panels_helpers::Sketch3DPicks,
    sketch3d_picks::face_curve::LastPress,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{Sketch3DPanelKind, Sketch3DTriadDrag, Sketch3DViewportAction};
use oblikovati_workspace::DocumentFiles;

#[path = "sketch3d_mirror.rs"]
mod mirror;
#[path = "sketch3d_transform.rs"]
pub(in crate::runtime) mod transform;

const VEC3_NORM_TOL: f64 = 1e-12;

/// The choices of the user for the 3D sketch tools. Each window has its own.
pub(in crate::runtime) struct SpatialToolState {
    snap_object: bool,
    infer_constraints: bool,
    arc_center_mode: bool,
    /// The open Include Geometry command has made a curve already.
    pub(in crate::runtime) includes_by_click: bool,
    /// The point that the Point tool made last, for the cue after the tool ends.
    last_point_vertex: Option<u64>,
    pub(in crate::runtime) face_curve_press: LastPress,
    /// The points in the picture of the open Curve on Face, in centimeters.
    pub(in crate::runtime) face_curve_fits: Vec<[f64; 3]>,
    /// The helix in the picture of the open Helical Curve.
    pub(in crate::runtime) helix_request: Option<oblikovati_api::wire::AddSketch3DEntityArgs>,
    transform: transform::SpatialTransformTool,
}

impl Default for SpatialToolState {
    fn default() -> Self {
        Self {
            snap_object: true,
            infer_constraints: true,
            arc_center_mode: false,
            includes_by_click: false,
            last_point_vertex: None,
            face_curve_press: LastPress::default(),
            face_curve_fits: Vec::new(),
            helix_request: None,
            transform: Default::default(),
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn spatial_snap_object(&self) -> bool {
        self.frame.spatial_tools.snap_object
    }

    pub(in crate::runtime) fn spatial_infer_constraints(&self) -> bool {
        self.frame.spatial_tools.infer_constraints
    }

    pub(in crate::runtime) fn spatial_arc_center_mode(&self) -> bool {
        self.frame.spatial_tools.arc_center_mode
    }

    pub(in crate::runtime) fn set_spatial_arc_center_mode(&mut self, center: bool) {
        self.frame.spatial_tools.arc_center_mode = center;
    }

    pub(in crate::runtime) fn set_last_point_vertex_id(&mut self, id: u64) {
        self.frame.spatial_tools.last_point_vertex = (id != 0).then_some(id);
    }

    pub(in crate::runtime) fn take_last_point_vertex_id(&mut self) -> Option<u64> {
        self.frame.spatial_tools.last_point_vertex.take()
    }

    pub(in crate::runtime) fn toggle_spatial_snap_object(&mut self) {
        let next = !self.spatial_snap_object();
        self.frame.spatial_tools.snap_object = next;
        self.status_message = if next {
            "Snap Object enabled".into()
        } else {
            "Snap Object disabled".into()
        };
    }

    pub(in crate::runtime) fn toggle_spatial_infer_constraints(&mut self) {
        let next = !self.spatial_infer_constraints();
        self.frame.spatial_tools.infer_constraints = next;
        self.status_message = if next {
            "Infer Constraints enabled".into()
        } else {
            "Infer Constraints disabled".into()
        };
    }

    pub(in crate::runtime) fn maybe_attach_line_dynamic_fields(
        &mut self,
        kind: Sketch3DPanelKind,
        n: usize,
    ) {
        if n < 1 || !self.spatial_dynamic_dimension() {
            return;
        }
        let panel = self.shell.property_panel_mut();
        let Some(mut spec) = panel.active_spec().cloned() else {
            return;
        };
        if attach_kind_dynamic_fields(kind, &mut spec) {
            panel.update_spec(spec);
        }
        if kind == Sketch3DPanelKind::Line {
            panel.focus_field("length");
        }
    }

    pub(in crate::runtime) fn maybe_focus_point_dynamic_x(&mut self, kind: Sketch3DPanelKind) {
        if kind == Sketch3DPanelKind::Point && self.spatial_dynamic_dimension() {
            self.shell.property_panel_mut().focus_field("x");
        }
    }

    pub(in crate::runtime) fn maybe_lock_dynamic_field(
        &mut self,
        kind: Sketch3DPanelKind,
        field_id: &str,
        text: &str,
    ) {
        let is_dyn = matches!(
            (kind, field_id),
            (Sketch3DPanelKind::Point, "x" | "y" | "z") | (Sketch3DPanelKind::Line, "length")
        );
        if !is_dyn || !text.ends_with(" mm") {
            return;
        }
        let panel = self.shell.property_panel_mut();
        if let Some(mut spec) = panel.active_spec().cloned() {
            spec.locked_fields.insert(field_id.to_owned());
            panel.update_spec(spec);
        }
    }

    pub(in crate::runtime) fn reset_dynamic_fields(&mut self, kind: Sketch3DPanelKind) {
        let fields: &[&str] = match kind {
            Sketch3DPanelKind::Point => &["x", "y", "z"],
            Sketch3DPanelKind::Line => &["length", "angle"],
            _ => return,
        };
        let panel = self.shell.property_panel_mut();
        if let Some(mut spec) = panel.active_spec().cloned() {
            clear_spec_text_fields(&mut spec, fields);
            panel.update_spec(spec);
        }
        if kind == Sketch3DPanelKind::Point {
            self.maybe_focus_point_dynamic_x(kind);
        }
    }

    pub(in crate::runtime) fn has_typed_dynamic_sketch3d_input(&self) -> bool {
        let Some(kind) = self.sketch3d_panels.active_panel() else {
            return false;
        };
        let by_selector = self.sketch3d_panels.all_selector_picks();
        let bundled = Sketch3DPicks::new(by_selector);
        self.has_spatial_transform_value() || self.is_typed_dynamic_commit(kind, &bundled)
    }

    pub(in crate::runtime) fn is_typed_dynamic_commit(
        &self,
        kind: Sketch3DPanelKind,
        picks: &Sketch3DPicks<'_>,
    ) -> bool {
        let Some(spec) = self.shell.property_panel().active_spec() else {
            return false;
        };
        let has_val = |id: &str| !spec_text(spec, id).trim().is_empty();
        match kind {
            Sketch3DPanelKind::Point => {
                picks.for_selector("points").is_empty()
                    && (has_val("x") || has_val("y") || has_val("z"))
            }
            Sketch3DPanelKind::Line => picks.for_selector("points").len() == 1 && has_val("length"),
            _ => false,
        }
    }

    pub(in crate::runtime) fn arc_status_after_pick(&self, n: usize) -> &'static str {
        if self.spatial_arc_center_mode() {
            match n {
                0 => "Select center",
                1 => "Select start point",
                _ => "Select end point",
            }
        } else {
            match n {
                0 => "Select start of arc",
                1 => "Select end of arc",
                _ => "Select point on arc",
            }
        }
    }

    pub(in crate::runtime) fn handle_arc_mode_button(&mut self, field_id: &str) -> bool {
        let (center, prompt) = match field_id {
            "arcThreePoint" => (false, "Select start of arc"),
            "arcCenterPoint" => (true, "Select center"),
            _ => return false,
        };
        self.set_spatial_arc_center_mode(center);
        self.status_message = prompt.into();
        self.workspace.set_status_text(&self.status_message);
        true
    }

    pub(in crate::runtime) fn after_sketch3d_pick(
        &mut self,
        action: &Sketch3DViewportAction,
        target: Option<&str>,
        entity: &str,
    ) {
        if let Sketch3DViewportAction::Pick {
            kind, pick_count, ..
        } = action
        {
            self.note_point_or_line_vertex_pick(*kind, entity);
            self.sync_sketch3d_pick_panel(*kind, target, *pick_count);
            self.maybe_note_panel_face_pick(*kind, target, entity);
        }
    }

    pub(in crate::runtime) fn current_sketch3d_triad_delta(&self) -> [f64; 3] {
        self.sketch3d_panels
            .triad_drag()
            .map_or([0.0; 3], Sketch3DTriadDrag::delta)
    }

    pub(in crate::runtime) fn note_point_or_line_vertex_pick(
        &mut self,
        kind: Sketch3DPanelKind,
        entity: &str,
    ) {
        if matches!(kind, Sketch3DPanelKind::Point | Sketch3DPanelKind::Line)
            && let Some(id) = entity.strip_prefix("point:").and_then(|s| s.parse().ok())
        {
            self.set_last_point_vertex_id(id);
        }
    }

    pub(in crate::runtime) fn finish_cancel_pick_cue(
        &mut self,
        active: Option<Sketch3DPanelKind>,
        had_geom: bool,
    ) {
        self.shell.forget_origin_row();
        let include_had_pick = active == Some(Sketch3DPanelKind::IncludeGeometry) && had_geom;
        let was_point_or_line = matches!(
            active,
            Some(Sketch3DPanelKind::Point | Sketch3DPanelKind::Line)
        );
        if include_had_pick && let Some(id) = self.last_included_curve_id() {
            self.note_included_curve_cue(id);
            self.status_message = "Ready".into();
        } else if was_point_or_line && let Some(id) = self.take_last_point_vertex_id() {
            self.note_point_vertex_cue(id);
            self.status_message = "Ready".into();
        }
    }
    pub(in crate::runtime) fn continue_after_repl_pick_commit(
        &mut self,
        kind: Sketch3DPanelKind,
        entity: &str,
        point: [f64; 3],
    ) {
        if kind == Sketch3DPanelKind::Line {
            let _ = self.handle_sketch3d_viewport_pick(entity, point);
        } else if kind == Sketch3DPanelKind::Point {
            self.maybe_focus_point_dynamic_x(kind);
        } else if kind == Sketch3DPanelKind::Arc {
            self.note_panel_point_pick(Sketch3DPanelKind::Arc);
            self.status_message = self.arc_status_after_pick(0).into();
            self.workspace.set_status_text(&self.status_message);
        }
    }
}

pub(in crate::runtime) fn is_continuous_sketch3d_tool(kind: Sketch3DPanelKind) -> bool {
    matches!(
        kind,
        Sketch3DPanelKind::Point | Sketch3DPanelKind::Line | Sketch3DPanelKind::Arc
    )
}

pub(in crate::runtime) fn attach_arc_mode_buttons(spec: &mut PropertyPanelSpec) {
    let Some(section) = spec.sections.first_mut() else {
        return;
    };
    for (id, label) in [
        ("arcThreePoint", "Arc Three Point"),
        ("arcCenterPoint", "Arc Center Point"),
    ] {
        section.controls.push(PanelControlSpec::Button {
            id: id.into(),
            label: label.into(),
            enabled: true,
        });
    }
}

pub(in crate::runtime) fn attach_point_dynamic_fields(spec: &mut PropertyPanelSpec) {
    let Some(section) = spec.sections.first_mut() else {
        return;
    };
    for (id, label) in [("x", "X"), ("y", "Y"), ("z", "Z")] {
        section.controls.push(PanelControlSpec::TextInput {
            id: id.into(),
            label: label.into(),
            value: String::new(),
            required: false,
        });
        spec.live_values.insert(id.into(), "0.000 mm".into());
    }
}

fn clear_spec_text_fields(spec: &mut PropertyPanelSpec, fields: &[&str]) {
    for &id in fields {
        spec.locked_fields.remove(id);
        for ctrl in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
            if let PanelControlSpec::TextInput { id: cid, value, .. } = ctrl
                && cid == id
            {
                value.clear();
            }
        }
    }
}

fn attach_line_dynamic_fields(spec: &mut PropertyPanelSpec) -> bool {
    attach_pair_dynamic_fields(
        spec,
        ("length", "Length", "0.000 mm"),
        ("angle", "Angle", "0.0 deg"),
    )
}

fn attach_arc_dynamic_fields(spec: &mut PropertyPanelSpec) -> bool {
    attach_pair_dynamic_fields(
        spec,
        ("dynamicDimension", "Dynamic Dimension", "0.000 mm"),
        ("angle", "Angle", "0.0 deg"),
    )
}

fn attach_kind_dynamic_fields(kind: Sketch3DPanelKind, spec: &mut PropertyPanelSpec) -> bool {
    match kind {
        Sketch3DPanelKind::Line => attach_line_dynamic_fields(spec),
        Sketch3DPanelKind::Arc => attach_arc_dynamic_fields(spec),
        _ => false,
    }
}

fn attach_pair_dynamic_fields(
    spec: &mut PropertyPanelSpec,
    first: (&str, &str, &str),
    second: (&str, &str, &str),
) -> bool {
    let Some(section) = spec.sections.first_mut() else {
        return false;
    };
    if section.controls.iter().any(|c| c.id() == first.0) {
        return false;
    }
    for (id, label, live) in [first, second] {
        section.controls.push(text_input_control(id, label));
        spec.live_values.insert(id.into(), live.into());
    }
    true
}

fn text_input_control(id: &str, label: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: String::new(),
        required: false,
    }
}

pub(in crate::runtime) fn circle_radius_if_needed(
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
) -> Result<String, String> {
    if kind == Sketch3DPanelKind::Circle {
        crate::runtime::sketch3d_panels_helpers::circle_radius_expr(spec)
    } else {
        Ok(String::new())
    }
}

pub(in crate::runtime) fn typed_dynamic_points(
    kind: Sketch3DPanelKind,
    spec: &PropertyPanelSpec,
    pts: &[([f64; 3], String)],
) -> Result<Option<Vec<[f64; 3]>>, String> {
    if kind == Sketch3DPanelKind::Point && pts.is_empty() {
        return typed_point_coords(spec);
    }
    if kind == Sketch3DPanelKind::Line && pts.len() == 1 {
        return typed_line_segment(spec, pts[0].0);
    }
    Ok(None)
}

fn typed_point_coords(spec: &PropertyPanelSpec) -> Result<Option<Vec<[f64; 3]>>, String> {
    let raw = [
        spec_text(spec, "x"),
        spec_text(spec, "y"),
        spec_text(spec, "z"),
    ];
    if raw.iter().all(|s| s.trim().is_empty()) {
        return Ok(None);
    }
    Ok(Some(vec![[
        parse_mm_to_cm(&raw[0], 0.0)?,
        parse_mm_to_cm(&raw[1], 0.0)?,
        parse_mm_to_cm(&raw[2], 0.0)?,
    ]]))
}

fn typed_line_segment(
    spec: &PropertyPanelSpec,
    p0: [f64; 3],
) -> Result<Option<Vec<[f64; 3]>>, String> {
    let len_raw = spec_text(spec, "length");
    if len_raw.trim().is_empty() {
        return Ok(None);
    }
    let len_cm = parse_mm_to_cm(&len_raw, 0.0)?;
    if !len_cm.is_finite() || len_cm <= VEC3_NORM_TOL {
        return Err(format!("3D Line length: invalid value {len_raw:?}"));
    }
    let rad = parse_deg(&spec_text(spec, "angle"), 0.0)?.to_radians();
    let p1 = [
        p0[0] + len_cm * rad.cos(),
        p0[1] + len_cm * rad.sin(),
        p0[2],
    ];
    Ok(Some(vec![p0, p1]))
}

fn parse_mm_to_cm(raw: &str, default_mm: f64) -> Result<f64, String> {
    let trimmed = raw.trim().trim_end_matches("mm").trim();
    if trimmed.is_empty() {
        return Ok(default_mm * 0.1);
    }
    trimmed
        .parse::<f64>()
        .map(|mm| mm * 0.1)
        .map_err(|e| format!("invalid coordinate {raw:?}: {e}"))
}

fn parse_deg(raw: &str, default_deg: f64) -> Result<f64, String> {
    let trimmed = raw.trim().trim_end_matches("deg").trim();
    if trimmed.is_empty() {
        return Ok(default_deg);
    }
    trimmed
        .parse::<f64>()
        .map_err(|e| format!("invalid angle {raw:?}: {e}"))
}
