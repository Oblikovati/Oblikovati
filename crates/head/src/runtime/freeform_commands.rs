// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Freeform environment mode, display toggles, and command panels (#4432).

mod flatten;
mod thicken;

use super::{DesktopRuntime, freeform_specs, shell_actions::body_visibility::VISIBLE};
use oblikovati_api::wire::{
    CreaseFreeformEdgesArgs, FreeformConvertToNurbsArgs, FreeformGetCageArgs,
    FreeformGetCageResult, METHOD_FREEFORM_CONVERT_TO_NURBS, METHOD_FREEFORM_CREASE_EDGES,
    METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_SET_LEVEL, SetFreeformLevelArgs,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity, Vec3};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_freeform_command(&mut self, command_id: &str) -> bool {
        if self.try_freeform_mode_command(command_id) {
            return true;
        }
        let Some(spec) = freeform_specs::freeform_panel_spec(command_id) else {
            return false;
        };
        self.frame.in_freeform = true;
        self.dismiss_all_domain_panels(true);
        self.status_message = freeform_specs::initial_status_for(command_id, &spec.title);
        self.shell.open_property_panel(spec);
        self.consume_pending_freeform_refs();
        true
    }

    fn try_freeform_mode_command(&mut self, command_id: &str) -> bool {
        match command_id {
            "Freeform.Finish" => self.finish_freeform_mode(),
            "Freeform.ToggleSmooth" => {
                self.frame.freeform_display.smooth = !self.frame.freeform_display.smooth;
            }
            "Freeform.ToggleTranslucent" => {
                self.frame.freeform_display.translucent = !self.frame.freeform_display.translucent;
            }
            "Freeform.SelectThrough" => {
                self.frame.freeform_display.select_through =
                    !self.frame.freeform_display.select_through;
            }
            _ => return false,
        }
        true
    }

    fn finish_freeform_mode(&mut self) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.in_freeform = false;
        self.frame.pending_freeform_refs.clear();
        self.status_message = "Finished Freeform".into();
    }

    pub(super) fn is_head_owned_contextual_panel(&self) -> bool {
        self.workspace.repl().active_tool().is_none()
            && self.shell.property_panel().active_spec().is_some_and(|s| {
                s.command_id.starts_with("Freeform.")
                    || s.command_id.starts_with("Analysis.")
                    || s.command_id == VISIBLE
            })
            || self.mirror_panel_is_open()
            || self.object_look_panel_is_open()
    }

    pub(super) fn commit_head_owned_contextual_panel(&mut self, keep_open: bool) -> bool {
        if !self.is_head_owned_contextual_panel() {
            return false;
        }
        if self.commit_visible_panel(keep_open).is_some()
            || self.commit_mirror_panel(keep_open)
            || self.commit_object_look_panel(keep_open)
            || self.commit_analysis_panel(keep_open)
        {
            return true;
        }
        self.commit_freeform_panel(keep_open)
    }

    fn commit_freeform_panel(&mut self, keep_open: bool) -> bool {
        let Some(spec) = self.shell.property_panel().active_spec().cloned() else {
            return false;
        };
        if !spec.command_id.starts_with("Freeform.") {
            return false;
        }
        let outcome = self.dispatch_freeform_commit(&spec);
        self.finish_freeform_commit(&spec, outcome, keep_open);
        true
    }

    fn dispatch_freeform_commit(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        match spec.command_id.as_str() {
            "Freeform.Subdivide" => self.commit_freeform_subdivide(),
            "Freeform.Crease" => self.commit_freeform_crease(1.0),
            "Freeform.Uncrease" => self.commit_freeform_crease(0.0),
            "Freeform.ConvertToNurbs" => self.commit_freeform_convert_to_nurbs(),
            "Freeform.AddDistance" => self.commit_freeform_add_distance(),
            "Freeform.Flatten" => self.commit_freeform_flatten(spec),
            "Freeform.Thicken" => self.commit_freeform_thicken(spec),
            "Freeform.MatchEdge" => self.commit_freeform_match_edge(),
            other => Err(format!(
                "{other} is not yet implemented for direct panel commit"
            )),
        }
    }

    fn finish_freeform_commit(
        &mut self,
        spec: &PropertyPanelSpec,
        outcome: Result<String, String>,
        keep_open: bool,
    ) {
        match outcome {
            Ok(msg) => {
                self.status_message = msg;
                if !keep_open && spec.command_id != "Freeform.AddDistance" {
                    self.shell.close_property_panel();
                    self.frame.pending_freeform_refs.clear();
                }
            }
            Err(reason) => self.report_freeform_refusal(&spec.command_id, reason),
        }
    }

    fn report_freeform_refusal(&mut self, command_id: &str, reason: String) {
        let diag = Diagnostic::new(Severity::Error, command_id, &reason);
        self.shell.property_panel_mut().push_diagnostic(diag);
        self.status_message = reason;
    }

    fn commit_freeform_subdivide(&mut self) -> Result<String, String> {
        let id = self.resolve_freeform_feature_id()?;
        let cage = self.query_freeform_cage(id)?;
        let next_level = (cage.level + 1).min(6);
        let args = SetFreeformLevelArgs {
            id,
            level: next_level,
        };
        self.call_freeform_wire(METHOD_FREEFORM_SET_LEVEL, &args)?;
        Ok(format!(
            "Subdivided freeform feature {id} to level {next_level}"
        ))
    }

    fn commit_freeform_crease(&mut self, sharpness: f64) -> Result<String, String> {
        let id = self.resolve_freeform_feature_id()?;
        let cage = self.query_freeform_cage(id)?;
        let edges = selected_cage_edges(&self.frame.pending_freeform_refs, &cage)?;
        let args = CreaseFreeformEdgesArgs {
            id,
            edges: Some(edges),
            sharpness,
        };
        self.call_freeform_wire(METHOD_FREEFORM_CREASE_EDGES, &args)?;
        let verb = if sharpness > 0.0 {
            "Creased"
        } else {
            "Uncreased"
        };
        Ok(format!("{verb} edges on freeform feature {id}"))
    }

    fn commit_freeform_convert_to_nurbs(&mut self) -> Result<String, String> {
        let id = self.resolve_freeform_feature_id()?;
        let args = FreeformConvertToNurbsArgs {
            id,
            name: String::new(),
            replace: false,
        };
        self.call_freeform_wire(METHOD_FREEFORM_CONVERT_TO_NURBS, &args)?;
        Ok(format!("Converted freeform feature {id} to NURBS"))
    }

    fn commit_freeform_add_distance(&mut self) -> Result<String, String> {
        let dist_mm = self.measure_freeform_distance_mm()?;
        let mut spec = self
            .shell
            .property_panel()
            .active_spec()
            .cloned()
            .ok_or_else(|| "Add Distance: no active panel".to_owned())?;
        reset_add_distance_panel(&mut spec, dist_mm);
        self.shell.update_property_panel(spec);
        self.shell
            .property_panel_mut()
            .set_active_selector(Some("entity".into()));
        self.frame.pending_freeform_refs.clear();
        Ok(format!("Distance annotation added ({dist_mm:.3} mm)"))
    }

    fn commit_freeform_match_edge(&mut self) -> Result<String, String> {
        let ff_ref = find_prefixed_ref(&self.frame.pending_freeform_refs, "freeform/")
            .ok_or_else(|| "Freeform.MatchEdge: select a freeform edge".to_owned())?;
        let target_ref = find_non_freeform_ref(&self.frame.pending_freeform_refs)
            .ok_or_else(|| "Freeform.MatchEdge: select a target edge".to_owned())?;
        let id = parse_freeform_ref_id(&ff_ref)
            .ok_or_else(|| format!("Freeform.MatchEdge: invalid freeform ref {ff_ref:?}"))?;
        let cage = self.query_freeform_cage(id)?;
        let _ = resolve_cage_edge(&ff_ref, &cage)?;
        Err(format!(
            "Freeform.MatchEdge between {ff_ref} and {target_ref}: edge matching solver is not yet implemented"
        ))
    }

    fn measure_freeform_distance_mm(&mut self) -> Result<f64, String> {
        let refs = self.frame.pending_freeform_refs.clone();
        let plane_ref = refs
            .iter()
            .find(|r| is_plane_ref(r))
            .cloned()
            .ok_or_else(|| "Freeform.AddDistance: select a reference plane".to_owned())?;
        let entity_ref = refs
            .iter()
            .find(|r| !is_plane_ref(r))
            .cloned()
            .ok_or_else(|| "Freeform.AddDistance: select a geometry entity".to_owned())?;
        let point_cm = self.resolve_ref_point_cm(&entity_ref)?;
        let (origin_cm, normal) = self.resolve_plane_cm(&plane_ref)?;
        let dot = (point_cm[0] - origin_cm[0]) * normal[0]
            + (point_cm[1] - origin_cm[1]) * normal[1]
            + (point_cm[2] - origin_cm[2]) * normal[2];
        Ok(dot.abs() * 10.0)
    }

    fn resolve_plane_cm(&mut self, item: &str) -> Result<([f64; 3], [f64; 3]), String> {
        let [origin, x_axis, y_axis] = self.workspace.item_axes(item).map_err(|e| {
            format!("Freeform.AddDistance: unsupported plane reference {item:?}: {e}")
        })?;
        let normal = normalize_vec3(Vec3::cross(x_axis, y_axis)).ok_or_else(|| {
            format!("Freeform.AddDistance: degenerate normal for plane reference {item:?}")
        })?;
        Ok((origin, normal))
    }

    fn resolve_ref_point_cm(&mut self, item: &str) -> Result<[f64; 3], String> {
        if let Some(id) = parse_freeform_ref_id(item) {
            let cage = self.query_freeform_cage(id)?;
            return resolve_cage_point_cm(item, &cage);
        }
        self.resolve_evaluated_point_cm(item).ok_or_else(|| {
            format!("Freeform.AddDistance: cannot resolve evaluated geometry point for {item:?}")
        })
    }

    fn resolve_evaluated_point_cm(&mut self, item: &str) -> Option<[f64; 3]> {
        if item == "origin/point/center" {
            return Some([0.0; 3]);
        }
        if let Ok([origin, _, _]) = self.workspace.item_axes(item) {
            return Some(origin);
        }
        let datums = self.workspace.shown_datums().ok()?;
        let (_, pts) = datums
            .into_iter()
            .find(|(reference, _)| reference == item)?;
        datum_points_centroid(&pts)
    }

    /// The features with a control cage that the freeform tools can change.
    pub(super) fn freeform_feature_ids(&self) -> Vec<u64> {
        let part = self.workspace.active_document().and_then(|d| d.as_part());
        let features = part.map(|part| part.document().features().features());
        let shown = features.into_iter().flatten().filter(|f| !f.suppressed());
        let cages = shown.filter(|f| f.definition().kind().starts_with("freeform"));
        cages.map(|f| f.id().0).collect()
    }

    pub(super) fn resolve_freeform_feature_id(&self) -> Result<u64, String> {
        for item in &self.frame.pending_freeform_refs {
            if let Some(id) = parse_freeform_ref_id(item) {
                return Ok(id);
            }
        }
        let part = self
            .workspace
            .active_document()
            .and_then(|d| d.as_part())
            .ok_or_else(|| "Freeform command requires an open Part document".to_owned())?;
        part.document()
            .features()
            .features()
            .iter()
            .rev()
            .find(|f| f.definition().kind().starts_with("freeform"))
            .map(|f| f.id().0)
            .ok_or_else(|| "No Freeform feature found in active part".to_owned())
    }

    pub(super) fn query_freeform_cage(&mut self, id: u64) -> Result<FreeformGetCageResult, String> {
        let reply =
            self.call_freeform_wire(METHOD_FREEFORM_GET_CAGE, &FreeformGetCageArgs { id })?;
        serde_json::from_slice(&reply).map_err(|e| format!("{METHOD_FREEFORM_GET_CAGE} reply: {e}"))
    }

    fn call_freeform_wire(
        &mut self,
        method: &str,
        args: &impl serde::Serialize,
    ) -> Result<Vec<u8>, String> {
        let payload = serde_json::to_vec(args).map_err(|e| e.to_string())?;
        let mut no_cap = || Err(format!("{method}: no viewport capture"));
        let reply = self
            .dispatch_wire(method, &payload, &mut no_cap)
            .map_err(|e| e.0)?;
        let _ = self.sync_display_from_workspace();
        Ok(reply)
    }
}

fn is_plane_ref(item: &str) -> bool {
    item.starts_with("origin/plane/") || item.starts_with("plane/")
}

fn find_prefixed_ref(refs: &[String], prefix: &str) -> Option<String> {
    refs.iter().find(|r| r.starts_with(prefix)).cloned()
}

fn find_non_freeform_ref(refs: &[String]) -> Option<String> {
    refs.iter().find(|r| !r.starts_with("freeform/")).cloned()
}

fn parse_freeform_ref_id(item: &str) -> Option<u64> {
    let rest = item.strip_prefix("freeform/")?;
    rest.split('/').next()?.parse::<u64>().ok()
}

fn parse_ref_tail_index(item: &str, marker: &str) -> Option<usize> {
    item.split(marker).nth(1)?.parse::<usize>().ok()
}

pub(super) fn cage_edges_list(cage: &FreeformGetCageResult) -> Vec<[i64; 2]> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for face in cage.faces.as_deref().unwrap_or_default() {
        let verts = face.vertices.as_deref().unwrap_or_default();
        for i in 0..verts.len() {
            let (a, b) = (verts[i], verts[(i + 1) % verts.len()]);
            let key = [a.min(b), a.max(b)];
            if seen.insert(key) {
                out.push(key);
            }
        }
    }
    out
}

fn selected_cage_edges(
    refs: &[String],
    cage: &FreeformGetCageResult,
) -> Result<Vec<[i64; 2]>, String> {
    let all = cage_edges_list(cage);
    let mut picked = Vec::new();
    for item in refs {
        if let Some(idx) = parse_ref_tail_index(item, "/edge/") {
            let pair = all
                .get(idx)
                .copied()
                .ok_or_else(|| format!("Freeform edge index {idx} out of range"))?;
            picked.push(pair);
        }
    }
    if picked.is_empty() {
        return Err("Select at least one freeform cage edge".into());
    }
    Ok(picked)
}

fn resolve_cage_edge(item: &str, cage: &FreeformGetCageResult) -> Result<[i64; 2], String> {
    let idx = parse_ref_tail_index(item, "/edge/")
        .ok_or_else(|| format!("Freeform.MatchEdge: expected edge ref, got {item:?}"))?;
    cage_edges_list(cage)
        .get(idx)
        .copied()
        .ok_or_else(|| format!("Freeform.MatchEdge: edge index {idx} out of range"))
}

fn resolve_cage_point_cm(item: &str, cage: &FreeformGetCageResult) -> Result<[f64; 3], String> {
    let verts = cage.vertices.as_deref().unwrap_or_default();
    if let Some(idx) = parse_ref_tail_index(item, "/vertex/") {
        return verts
            .get(idx)
            .copied()
            .ok_or_else(|| format!("Freeform vertex {idx} out of range"));
    }
    if let Some(idx) = parse_ref_tail_index(item, "/edge/") {
        return edge_midpoint_cm(cage, verts, idx);
    }
    if let Some(idx) = parse_ref_tail_index(item, "/face/") {
        return face_centroid_cm(cage, verts, idx);
    }
    Err(format!(
        "Freeform.AddDistance: unsupported freeform reference {item:?}"
    ))
}

fn cage_vertex_cm(verts: &[[f64; 3]], vi: i64, ctx: &str) -> Result<[f64; 3], String> {
    usize::try_from(vi)
        .ok()
        .and_then(|i| verts.get(i))
        .copied()
        .ok_or_else(|| format!("{ctx} references out-of-range vertex {vi}"))
}

fn edge_midpoint_cm(
    cage: &FreeformGetCageResult,
    verts: &[[f64; 3]],
    idx: usize,
) -> Result<[f64; 3], String> {
    let [a, b] = *cage_edges_list(cage)
        .get(idx)
        .ok_or_else(|| format!("Freeform edge {idx} out of range"))?;
    let ctx = format!("Freeform edge {idx}");
    let (pa, pb) = (
        cage_vertex_cm(verts, a, &ctx)?,
        cage_vertex_cm(verts, b, &ctx)?,
    );
    Ok([
        (pa[0] + pb[0]) * 0.5,
        (pa[1] + pb[1]) * 0.5,
        (pa[2] + pb[2]) * 0.5,
    ])
}

fn face_centroid_cm(
    cage: &FreeformGetCageResult,
    verts: &[[f64; 3]],
    idx: usize,
) -> Result<[f64; 3], String> {
    let face = cage
        .faces
        .as_deref()
        .unwrap_or_default()
        .get(idx)
        .ok_or_else(|| format!("Freeform face {idx} out of range"))?;
    let face_verts = face.vertices.as_deref().unwrap_or_default();
    let ctx = format!("Freeform face {idx}");
    let pts: Vec<[f64; 3]> = face_verts
        .iter()
        .map(|&vi| cage_vertex_cm(verts, vi, &ctx))
        .collect::<Result<_, _>>()?;
    datum_points_centroid(&pts).ok_or_else(|| format!("{ctx} has no vertices"))
}

fn normalize_vec3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len > 1e-12 && len.is_finite()).then(|| v.map(|c| c / len))
}

fn datum_points_centroid(pts: &[[f64; 3]]) -> Option<[f64; 3]> {
    if pts.is_empty() {
        return None;
    }
    let mut sum = [0.0; 3];
    for pt in pts {
        sum[0] += pt[0];
        sum[1] += pt[1];
        sum[2] += pt[2];
    }
    let n = pts.len() as f64;
    Some([sum[0] / n, sum[1] / n, sum[2] / n])
}

fn reset_add_distance_panel(spec: &mut PropertyPanelSpec, dist_mm: f64) {
    for ctrl in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        if let PanelControlSpec::Selector { selected_count, .. } = ctrl {
            *selected_count = 0;
        }
    }
    let readout = format!("Distance: {dist_mm:.3} mm");
    if let Some(sec) = spec.sections.first_mut() {
        if let Some(PanelControlSpec::Note { text, .. }) = sec
            .controls
            .iter_mut()
            .find(|c| c.id() == "distance_readout")
        {
            *text = readout;
        } else {
            sec.controls
                .push(freeform_specs::note("distance_readout", &readout));
        }
    }
}

#[cfg(test)]
#[path = "freeform_commands_tests.rs"]
mod tests;
