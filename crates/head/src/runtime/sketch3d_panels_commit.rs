// SPDX-License-Identifier: GPL-2.0-only
//! Wire-backed commit execution for all 17 declarative [`Sketch3DPanelKind`] panels on
//! [`DesktopRuntime`] (#4303).

use super::{
    DesktopRuntime,
    assembly_panels_helpers::{spec_choice, spec_qty_expr, spec_toggle},
    sketch3d_panels_helpers::{
        Sketch3DPicks, basic_entity_payload, build_bend_entity_args, build_equation_entity_args,
        build_helix_entity_args, build_surface_curve_requests, picked_entity_ids,
    },
};
use oblikovati_api::{
    types::{DIM3_D_LINE_LENGTH, DIM3_D_TWO_LINE_ANGLE},
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DDimensionArgs, AddSketch3DEntityArgs,
        CreateSketch3DArgs, CreateSketch3DResult, IncludeSketch3DArgs, ListSketches3DResult,
        METHOD_SKETCH3_D_ADD_CONSTRAINT, METHOD_SKETCH3_D_ADD_DIMENSION,
        METHOD_SKETCH3_D_ADD_ENTITY, METHOD_SKETCH3_D_ADD_SURFACE_CURVE, METHOD_SKETCH3_D_CREATE,
        METHOD_SKETCH3_D_EDIT, METHOD_SKETCH3_D_INCLUDE, METHOD_SKETCH3_D_LIST,
        METHOD_SKETCH3_D_TRANSFORM, Sketch3DArgs, Transform3DArgs,
    },
};
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::DocumentFiles;
use serde::Serialize;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_sketch3d_panel_via_wire(
        &mut self,
        kind: Sketch3DPanelKind,
        picks: &Sketch3DPicks<'_>,
        triad_delta: [f64; 3],
    ) -> Result<String, String> {
        let is_part = self
            .workspace
            .active_document()
            .is_some_and(|d| d.kind() == DocumentKind::Part);
        if !is_part {
            return Ok(format!("Committed {}", kind.title()));
        }
        let spec = self
            .shell
            .property_panel()
            .active_spec()
            .cloned()
            .unwrap_or_else(|| kind.panel_spec(ToolLaunchMode::Create));
        let sid = self.ensure_active_spatial_sketch_wire()?;
        self.dispatch_sketch3d_panel_kind(sid, kind, &spec, picks, triad_delta)
    }

    fn ensure_active_spatial_sketch_wire(&mut self) -> Result<i64, String> {
        let raw = self.sketch3d_wire_raw(METHOD_SKETCH3_D_LIST, b"{}")?;
        let listed: ListSketches3DResult =
            serde_json::from_slice(&raw).map_err(|e| format!("decode sketch3d.list: {e}"))?;
        let items = listed.sketches.unwrap_or_default();
        if let Some(editing) = items.iter().find(|s| s.editing) {
            return Ok(editing.index);
        }
        if let Some(last) = items.last() {
            let _ = self.sketch3d_wire(
                METHOD_SKETCH3_D_EDIT,
                &Sketch3DArgs {
                    sketch_index: last.index,
                },
            )?;
            return Ok(last.index);
        }
        self.create_and_edit_spatial_sketch_wire()
    }

    fn create_and_edit_spatial_sketch_wire(&mut self) -> Result<i64, String> {
        let raw = self.sketch3d_wire(
            METHOD_SKETCH3_D_CREATE,
            &CreateSketch3DArgs {
                name: String::new(),
            },
        )?;
        let created: CreateSketch3DResult =
            serde_json::from_slice(&raw).map_err(|e| format!("decode sketch3d.create: {e}"))?;
        let _ = self.sketch3d_wire(
            METHOD_SKETCH3_D_EDIT,
            &Sketch3DArgs {
                sketch_index: created.sketch_index,
            },
        )?;
        Ok(created.sketch_index)
    }

    fn dispatch_sketch3d_panel_kind(
        &mut self,
        sid: i64,
        kind: Sketch3DPanelKind,
        spec: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
        triad_delta: [f64; 3],
    ) -> Result<String, String> {
        use Sketch3DPanelKind as K;
        match kind {
            K::Point | K::Line | K::Arc | K::Circle | K::Spline | K::ControlPointSpline => {
                self.commit_s3d_basic_entity(sid, kind, spec, picks, triad_delta)
            }
            K::Bend | K::HelicalCurve | K::EquationCurve => {
                self.commit_s3d_parametric_entity(sid, kind, spec, picks)
            }
            K::IntersectionCurve | K::ProjectToSurface | K::CurveOnFace | K::SilhouetteCurve => {
                self.commit_s3d_surface_curve(sid, kind, spec, picks)
            }
            _ => self.commit_s3d_relation_or_transform(sid, kind, spec, picks, triad_delta),
        }
    }

    fn commit_s3d_basic_entity(
        &mut self,
        sid: i64,
        kind: Sketch3DPanelKind,
        spec: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
        triad_delta: [f64; 3],
    ) -> Result<String, String> {
        let construction = spec_toggle(spec, "construction", false);
        let (wire_kind, points) = basic_entity_payload(kind, spec, picks, triad_delta)?;
        self.sketch3d_wire(
            METHOD_SKETCH3_D_ADD_ENTITY,
            &AddSketch3DEntityArgs {
                sketch_index: sid,
                kind: wire_kind.into(),
                points: Some(points.into_iter().map(|p| Some(p.to_vec())).collect()),
                construction,
                ..Default::default()
            },
        )?;
        Ok(format!("Committed {}", kind.title()))
    }

    fn commit_s3d_parametric_entity(
        &mut self,
        sid: i64,
        kind: Sketch3DPanelKind,
        spec: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
    ) -> Result<String, String> {
        let args = match kind {
            Sketch3DPanelKind::Bend => build_bend_entity_args(sid, spec, picks)?,
            Sketch3DPanelKind::HelicalCurve => build_helix_entity_args(sid, spec, picks),
            _ => build_equation_entity_args(sid, spec)?,
        };
        self.sketch3d_wire(METHOD_SKETCH3_D_ADD_ENTITY, &args)?;
        Ok(format!("Committed {}", kind.title()))
    }

    fn commit_s3d_surface_curve(
        &mut self,
        sid: i64,
        kind: Sketch3DPanelKind,
        spec: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
    ) -> Result<String, String> {
        let requests = build_surface_curve_requests(sid, kind, spec, picks)?;
        for (committed, args) in requests.iter().enumerate() {
            if let Err(err) = self.sketch3d_wire(METHOD_SKETCH3_D_ADD_SURFACE_CURVE, args) {
                self.rollback_s3d_surface_commits(committed);
                return Err(err);
            }
        }
        Ok(format!("Committed {}", kind.title()))
    }

    fn rollback_s3d_surface_commits(&mut self, committed: usize) {
        let Some(doc_id) = self.workspace.active_document().map(|d| d.id()) else {
            return;
        };
        for _ in 0..committed {
            if self.workspace.undo(doc_id).is_err() {
                break;
            }
        }
    }

    fn commit_s3d_relation_or_transform(
        &mut self,
        sid: i64,
        kind: Sketch3DPanelKind,
        spec: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
        triad_delta: [f64; 3],
    ) -> Result<String, String> {
        match kind {
            Sketch3DPanelKind::SmoothG2 => self.commit_s3d_smooth(sid, picks)?,
            Sketch3DPanelKind::IncludeGeometry => self.commit_s3d_include(sid, picks)?,
            Sketch3DPanelKind::Dimension => self.commit_s3d_dimension(sid, spec, picks)?,
            _ => self.commit_s3d_transform(sid, spec, picks, triad_delta)?,
        }
        Ok(format!("Committed {}", kind.title()))
    }

    fn commit_s3d_smooth(&mut self, sid: i64, picks: &Sketch3DPicks<'_>) -> Result<(), String> {
        let mut ids = picked_entity_ids(picks.for_selector("spline"), "Smooth (G2) spline", 1)?;
        ids.extend(picked_entity_ids(
            picks.for_selector("curve"),
            "Smooth (G2) curve",
            1,
        )?);
        self.sketch3d_wire(
            METHOD_SKETCH3_D_ADD_CONSTRAINT,
            &AddSketch3DConstraintArgs {
                sketch_index: sid,
                kind: "smooth".into(),
                entities: Some(ids),
                ..Default::default()
            },
        )?;
        Ok(())
    }

    fn commit_s3d_include(&mut self, sid: i64, picks: &Sketch3DPicks<'_>) -> Result<(), String> {
        let geom = picks.for_selector("geometry");
        let refs: Vec<String> = if geom.is_empty() {
            vec!["origin/point/center".into()]
        } else {
            geom.iter().map(|(_, r)| r.clone()).collect()
        };
        self.sketch3d_wire(
            METHOD_SKETCH3_D_INCLUDE,
            &IncludeSketch3DArgs {
                sketch_index: sid,
                refs: Some(refs),
            },
        )?;
        Ok(())
    }

    fn commit_s3d_dimension(
        &mut self,
        sid: i64,
        spec: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
    ) -> Result<(), String> {
        let ids = picked_entity_ids(picks.for_selector("entities"), "General Dimension", 1)?;
        let kind = if ids.len() >= 2 {
            DIM3_D_TWO_LINE_ANGLE.0.as_ref()
        } else {
            DIM3_D_LINE_LENGTH.0.as_ref()
        };
        self.sketch3d_wire(
            METHOD_SKETCH3_D_ADD_DIMENSION,
            &AddSketch3DDimensionArgs {
                sketch_index: sid,
                kind: kind.into(),
                entities: Some(ids),
                expression: spec_qty_expr(spec, "expression", "25 mm"),
                ..Default::default()
            },
        )?;
        Ok(())
    }

    fn commit_s3d_transform(
        &mut self,
        sid: i64,
        spec: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
        triad_delta: [f64; 3],
    ) -> Result<(), String> {
        let ids = picked_entity_ids(picks.for_selector("entities"), "3D Transform", 1)?;
        let op = spec_choice(spec, "op", "Move").to_ascii_lowercase();
        let angle = spec_qty_expr(spec, "angle", "0 deg");
        self.sketch3d_wire(
            METHOD_SKETCH3_D_TRANSFORM,
            &Transform3DArgs {
                sketch_index: sid,
                op,
                entities: Some(ids),
                vector: Some(triad_delta.to_vec()),
                center: Some(vec![0.0, 0.0, 0.0]),
                axis: Some(vec![0.0, 0.0, 1.0]),
                angle,
            },
        )?;
        Ok(())
    }

    fn sketch3d_wire<T: Serialize>(&mut self, method: &str, args: &T) -> Result<Vec<u8>, String> {
        let json = serde_json::to_vec(args).map_err(|e| format!("encode {method}: {e}"))?;
        self.sketch3d_wire_raw(method, &json)
    }

    fn sketch3d_wire_raw(&mut self, method: &str, json: &[u8]) -> Result<Vec<u8>, String> {
        let mut no_capture = || Err("capture unavailable during 3D sketch panel commit".into());
        self.call_display_host(method, json, &mut no_capture)
            .map_err(|e| e.0)
    }
}
