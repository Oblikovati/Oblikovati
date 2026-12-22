// SPDX-License-Identifier: GPL-2.0-only
//! Workspace commit execution for all 31 declarative [`SketchPanelKind`] panels using live
//! [`PropertyPanelSpec`] control values, locked HUD fields, and viewport picks (#4306).

use super::{
    DesktopRuntime, sketch_panel_commit_adv as adv, sketch_panel_commit_ops as ops,
    sketch_panel_commit_primitives as primitives,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};
use oblikovati_gui::{SketchHudField, SketchPanelKind};
use oblikovati_workspace::{DocumentFiles, WorkspaceHost};

pub(super) struct PanelReader<'a> {
    spec: Option<&'a PropertyPanelSpec>,
    hud: &'a [SketchHudField],
    units: UnitsOfMeasure,
}

impl<'a> PanelReader<'a> {
    pub(super) fn new(
        spec: Option<&'a PropertyPanelSpec>,
        hud: &'a [SketchHudField],
        units: UnitsOfMeasure,
    ) -> Self {
        Self { spec, hud, units }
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

    pub(super) fn cm_val(&self, id: &str, fallback_cm: f64) -> Result<f64, String> {
        parse_cm(&self.str_val(id, ""), &self.units, fallback_cm)
    }

    pub(super) fn preferred_length(&self, cm: f64) -> f64 {
        self.units
            .to_preferred(Quantity::new(cm, Dimension::Length))
    }

    pub(super) fn preferred_length_val(&self, id: &str, fallback_cm: f64) -> Result<f64, String> {
        Ok(self.preferred_length(self.cm_val(id, fallback_cm)?))
    }

    pub(super) fn pick_preferred(
        &self,
        picks: &[[f64; 2]],
        idx: usize,
        fallback_preferred: [f64; 2],
    ) -> [f64; 2] {
        picks
            .get(idx)
            .map(|p| [self.preferred_length(p[0]), self.preferred_length(p[1])])
            .unwrap_or(fallback_preferred)
    }

    pub(super) fn rad_val(&self, id: &str, fallback_rad: f64) -> Result<f64, String> {
        parse_rad(&self.str_val(id, ""), &self.units, fallback_rad)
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
    let reader = PanelReader::new(spec.as_ref(), &hud, active_document_units(rt));
    if let Some(done) = try_commit_glyph_panel(rt, kind, &reader) {
        return Ok(done);
    }
    let Some(sk) = rt.active_sketch_index() else {
        return Ok(false);
    };
    dispatch_kind_commit(rt, kind, sk, picks, &reader)?;
    Ok(true)
}

fn active_document_units<F: DocumentFiles>(rt: &DesktopRuntime<F>) -> UnitsOfMeasure {
    rt.workspace
        .active_document()
        .and_then(|doc| doc.parameters())
        .map(|params| params.units().clone())
        .unwrap_or_default()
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
    if primitives::try_commit_primitive(rt, kind, sk, picks, r)?
        || ops::try_commit_modify(rt, kind, sk, picks, r)?
    {
        return Ok(());
    }
    adv::commit_advanced(rt, kind, sk, picks, r)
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
    let probe = rt.begin_constraint_wire_probe(method, &bytes);
    let host = WorkspaceHost::new(&mut rt.workspace, &mut rt.guids, &rt.version);
    let res = host.call(method, &bytes).map_err(|e| e.0);
    match &res {
        Ok(_) => rt.finish_constraint_wire_probe(probe),
        Err(err) if probe.is_some() => rt.maybe_open_constraint_dialog_for_error(err),
        Err(_) => {}
    }
    res
}

/// Panel length field in cm; bare numbers use `units`' preferred length unit (mm by default).
pub(super) fn parse_cm(raw: &str, units: &UnitsOfMeasure, fallback_cm: f64) -> Result<f64, String> {
    units
        .parse_working_or(raw, Dimension::Length, fallback_cm)
        .map_err(|err| err.to_string())
}

/// Panel angle field in radians; bare numbers use `units`' preferred angle unit (deg by default).
pub(super) fn parse_rad(
    raw: &str,
    units: &UnitsOfMeasure,
    fallback_rad: f64,
) -> Result<f64, String> {
    units
        .parse_working_or(raw, Dimension::Angle, fallback_rad)
        .map_err(|err| err.to_string())
}
