// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing Properties session operations: Model Browser `Edit Feature`, parametric expressions,
//! `+ Apply and create new`, interactive `Edit CVs` (`CvSculpt`), and browser layer toggles
//! (#4248, #4249, #4251, #4253, #4260, #4261).

use super::curve_cv_edit::{
    build_edited_curve_definition, find_curve3d_edit_target, resolve_picked_curve3d_target,
};
use super::cv_triad::{CURVE_ENDPOINT_SNAP_TOL_CM, snap_point_to_existing_endpoint};
use super::tools::{SurfacingToolSession, next_surfacing_feature_name};
use oblikovati_model::feature::FeatureId;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{
    CvSculptOffset, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
    SurfacingMeshKind, SurfacingOperation, resolve_surface_ref,
};
use oblikovati_model::surfacing::studio::LayerPickState;

impl_desktop_owner! {
    /// Open Model Browser `Edit Feature` for an existing `Surfacing` feature in Properties panel.
    pub(super) fn open_edit_surfacing_feature(
        &mut self,
        feature_id: FeatureId,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "edit surfacing feature: no active document".to_string())?;
        let session = {
            let doc_session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let feature = doc_session
                .snapshot()
                .work_geometry
                .features()
                .iter()
                .find(|f| f.id() == feature_id)
                .ok_or_else(|| format!("edit surfacing feature {feature_id:?}: feature not found"))?;
            let PartFeatureDefinition::Surfacing(def) = feature.definition() else {
                return Err(format!(
                    "edit surfacing feature {feature_id:?}: feature '{}' is not a Surfacing feature",
                    feature.name()
                ));
            };
            SurfacingToolSession::from_existing_feature(feature_id, def)?
        };
        if session.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs {
            self.surfacing_studio.studio_shell.show_cvs = true;
            self.surfacing_studio.studio_shell.show_hulls = true;
        }
        self.surfacing_studio.active_session = Some(session);
        self.command_notice = Some(crate::DesktopCommandNotice::Ready);
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    /// Set or clear a parametric expression on the active surfacing Properties session.
    pub(super) fn set_surfacing_param_expression(
        &mut self,
        key: &str,
        expression: String,
    ) -> Result<bool, String> {
        let evaluated = self
            .files
            .workspace()
            .active_document()
            .and_then(|doc| self.files.workspace().session(doc).ok())
            .and_then(|s| {
                let trimmed = expression.trim();
                if trimmed.is_empty() {
                    return None;
                }
                let params = &s.snapshot().parameters;
                let qty = params.evaluate_expression(trimmed).ok()?;
                let scale = params.units().working_scale();
                let val = match qty.dimension {
                    oblikovati_model::quantity::Dimension::Length => qty.value * scale,
                    oblikovati_model::quantity::Dimension::Angle => qty.value.to_degrees(),
                    _ => qty.value,
                };
                val.is_finite().then_some(val)
            });
        let session = self
            .surfacing_studio
            .active_session
            .as_mut()
            .ok_or_else(|| {
                "set surfacing param expression: no active surfacing tool session".to_string()
            })?;
        session.set_param_expression(key, expression)?;
        if let Some(val) = evaluated
            && session.params.contains_key(key)
        {
            let _ = session.set_param(key, val);
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    /// Append a typed `X, Y, Z` (`ABS`/`REL`) point to an active curve tool, snapping to nearby
    /// existing curve/sketch endpoints for `CvCurve`/`EditPointCurve`, and refresh live preview.
    pub(super) fn add_curve_point_coordinate(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        relative: bool,
    ) -> Result<bool, String> {
        let (tool, base_pt) = {
            let session = self
                .surfacing_studio
                .active_session
                .as_ref()
                .ok_or_else(|| {
                    "add curve point coordinate: no active surfacing tool session".to_string()
                })?;
            (
                session.tool,
                session.placed_points.last().copied().unwrap_or([0.0; 3]),
            )
        };
        let candidate = if relative {
            [base_pt[0] + x, base_pt[1] + y, base_pt[2] + z]
        } else {
            [x, y, z]
        };
        let snapped = if matches!(
            tool,
            oblikovati_gui::GuiSurfacingToolKind::CvCurve
                | oblikovati_gui::GuiSurfacingToolKind::EditPointCurve
        ) {
            self.files
                .workspace()
                .active_document()
                .and_then(|doc| self.files.workspace().session(doc).ok())
                .and_then(|s| {
                    snap_point_to_existing_endpoint(
                        s.snapshot(),
                        candidate,
                        CURVE_ENDPOINT_SNAP_TOL_CM,
                    )
                })
        } else {
            None
        };
        let (final_pt, snap_label) = match snapped {
            Some((pt, label)) => (pt, Some(label)),
            None => (candidate, None),
        };
        let session = self
            .surfacing_studio
            .active_session
            .as_mut()
            .ok_or_else(|| {
                "add curve point coordinate: no active surfacing tool session".to_string()
            })?;
        session.add_curve_point_coordinate(final_pt[0], final_pt[1], final_pt[2], false)?;
        session.last_snap_label = snap_label;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    /// Undo the last placed point on an active curve tool and refresh live preview.
    pub(super) fn undo_last_curve_point(&mut self) -> Result<bool, String> {
        let session = self
            .surfacing_studio
            .active_session
            .as_mut()
            .ok_or_else(|| "undo last curve point: no active surfacing tool session".to_string())?;
        let changed = session.undo_last_curve_point()?;
        if changed {
            self.part_scenes.invalidate_presentation();
        }
        Ok(changed)
    }

    /// Commit the active surfacing tool session (`OK` when `keep_open == false`,
    /// `+ Apply and create new` when `keep_open == true`).
    pub(super) fn commit_active_surfacing_tool(&mut self, keep_open: bool) -> Result<bool, String> {
        let session = self
            .surfacing_studio
            .active_session
            .as_ref()
            .ok_or_else(|| "accept surfacing tool: no active surfacing tool session".to_string())?;
        if !session.can_accept() {
            let (required, label) = session.required_picks();
            return Err(format!(
                "surfacing tool {:?}: requires at least {required} picked {label} before OK",
                session.tool
            ));
        }
        let editing_feature = session.editing_feature;
        let origin = self.surfacing_studio.pivot.origin;
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "accept surfacing tool: no active document".to_string())?;
        let (definition, name, label, in_place_edit_id) = {
            let snapshot = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?
                .snapshot();
            // Direct single-CV move for authored Curve3D features via Edit CVs (UI-COMPARE §2).
            if editing_feature.is_none()
                && session.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs
                && let Some(curve_target) =
                    resolve_picked_curve3d_target(snapshot, &session.picked_inputs)
            {
                let offset = session.edit_cvs_offset()?;
                let definition = build_edited_curve_definition(
                    &curve_target,
                    offset.u_index,
                    offset.delta_uvn,
                )?;
                (
                    definition,
                    String::new(),
                    "Edit Curve CV".to_string(),
                    Some(curve_target.feature_id),
                )
            } else {
                let definition = session.build_definition_from_snapshot(snapshot, origin)?;
                let kind_name = definition.operation().browser_kind_name();
                if editing_feature.is_some() {
                    (
                        definition,
                        String::new(),
                        format!("Edit {kind_name}"),
                        editing_feature,
                    )
                } else {
                    let prefix = definition.operation().default_feature_prefix();
                    let name = next_surfacing_feature_name(snapshot, prefix);
                    (definition, name, format!("Create {kind_name}"), None)
                }
            }
        };
        if let Some(edit_id) = in_place_edit_id {
            self.files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run(&label, |snapshot, _| {
                    snapshot
                        .edit_surfacing_feature(edit_id, definition)
                        .map_err(|cause| oblikovati_api::Error(cause.to_string()))
                })
                .map_err(|cause| cause.to_string())?;
        } else {
            self.files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run(&label, |snapshot, ids| {
                    snapshot
                        .create_surfacing_feature(&name, definition, ids)
                        .map_err(|cause| oblikovati_api::Error(cause.to_string()))
                })
                .map_err(|cause| cause.to_string())?;
        }
        if keep_open {
            if let Some(active) = self.surfacing_studio.active_session.as_mut() {
                active.reset_for_apply_and_new();
            }
        } else {
            self.surfacing_studio.active_session = None;
        }
        self.part_scenes.invalidate_presentation();
        self.command_notice = Some(crate::DesktopCommandNotice::Ready);
        Ok(true)
    }

    /// Record a non-destructive `SurfacingOperation::CvSculpt` history feature on the active or
    /// picked target surface while preserving upstream sketch associativity (#4249, #4253).
    pub(super) fn commit_cv_sculpt(
        &mut self,
        u_index: usize,
        v_index: usize,
        delta_uvn: [f64; 3],
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "commit cv sculpt: no active document".to_string())?;
        let picked_inputs = self
            .surfacing_studio
            .active_session
            .as_ref()
            .map(|s| s.picked_inputs.clone())
            .unwrap_or_default();
        let picked_surface = picked_inputs
            .iter()
            .find(|p| matches!(p, SurfacingGeometryRef::SurfaceBody { .. }))
            .cloned();
        let curve_edit = if picked_surface.is_none() {
            let doc_session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let snapshot = doc_session.snapshot();
            let has_surface =
                find_cv_sculpt_target_ref(snapshot, doc_session.selected_browser_feature())
                    .is_some();
            if let Some(target) = find_curve3d_edit_target(
                snapshot,
                &picked_inputs,
                doc_session.selected_browser_feature(),
                !has_surface,
            ) {
                let def = build_edited_curve_definition(&target, u_index, delta_uvn)?;
                Some((target.feature_id, target.feature_name, def))
            } else {
                None
            }
        } else {
            None
        };
        if let Some((target_id, feat_name, definition)) = curve_edit {
            self.files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Edit Curve CV", |snapshot, _| {
                    snapshot
                        .edit_surfacing_feature(target_id, definition)
                        .map_err(|cause| oblikovati_api::Error(cause.to_string()))
                })
                .map_err(|cause| cause.to_string())?;
            if self
                .surfacing_studio
                .active_session
                .as_ref()
                .is_some_and(|s| s.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs)
            {
                self.surfacing_studio.active_session = None;
            }
            self.part_scenes.invalidate_presentation();
            self.set_studio_status(format!("Moved CV {u_index} on curve '{feat_name}'."));
            return Ok(true);
        }
        let (definition, feat_name) = {
            let doc_session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let snapshot = doc_session.snapshot();
            let target_ref = match picked_surface {
                Some(r) => r,
                None => find_cv_sculpt_target_ref(snapshot, doc_session.selected_browser_feature())
                    .ok_or_else(|| {
                        "commit cv sculpt: expected a picked or existing surface or curve feature"
                            .to_string()
                    })?,
            };
            let base_surface = resolve_surface_ref(snapshot, &target_ref)?;
            let mut refs = SurfacingInputRefs {
                body_refs: vec![target_ref],
                ..Default::default()
            };
            refs.bind_ids(snapshot);
            let op = SurfacingOperation::CvSculpt {
                base_surface,
                offsets: vec![CvSculptOffset {
                    u_index,
                    v_index,
                    delta_uvn,
                }],
            };
            let def = SurfacingFeatureDefinition::new_with_refs(op, refs)?;
            let name = next_surfacing_feature_name(snapshot, "CvSculpt");
            (def, name)
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Edit CVs", |snapshot, ids| {
                snapshot
                    .create_surfacing_feature(&feat_name, definition, ids)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))
            })
            .map_err(|cause| cause.to_string())?;
        if self
            .surfacing_studio
            .active_session
            .as_ref()
            .is_some_and(|s| s.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs)
        {
            self.surfacing_studio.active_session = None;
        }
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(format!("Committed non-destructive CV sculpt '{feat_name}'."));
        Ok(true)
    }

    pub(super) fn toggle_browser_layer_visibility(&mut self, layer_id: u32) -> Result<bool, String> {
        let current = self
            .surfacing_studio
            .studio_shell
            .layers
            .layer(layer_id)
            .ok_or_else(|| format!("toggle layer visibility: layer {layer_id} not found"))?
            .visible;
        self.surfacing_studio
            .studio_shell
            .layers
            .set_visibility(layer_id, !current)
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn cycle_browser_layer_lock(&mut self, layer_id: u32) -> Result<bool, String> {
        let current = self
            .surfacing_studio
            .studio_shell
            .layers
            .layer(layer_id)
            .ok_or_else(|| format!("cycle layer lock: layer {layer_id} not found"))?
            .pick_state;
        let next = match current {
            LayerPickState::Pickable => LayerPickState::Reference,
            LayerPickState::Reference => LayerPickState::Inactive,
            LayerPickState::Inactive => LayerPickState::Pickable,
        };
        self.surfacing_studio
            .studio_shell
            .layers
            .set_pick_state(layer_id, next)
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}

pub(super) fn find_cv_sculpt_target_ref(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    selected: Option<FeatureId>,
) -> Option<SurfacingGeometryRef> {
    let is_surface = |f: &oblikovati_model::feature::AuthoredFeature<PartFeatureDefinition>| {
        if f.suppressed() {
            return false;
        }
        match f.definition() {
            PartFeatureDefinition::Surfacing(def) => !matches!(
                def.operation(),
                SurfacingOperation::Curve3D { .. }
                    | SurfacingOperation::MeshSurface {
                        kind: SurfacingMeshKind::NurbsToMesh
                            | SurfacingMeshKind::MeshSmooth
                            | SurfacingMeshKind::MeshReduce
                            | SurfacingMeshKind::MeshHoleFill
                            | SurfacingMeshKind::MeshOffset,
                        ..
                    }
            ),
            PartFeatureDefinition::SketchPrism(_)
            | PartFeatureDefinition::SketchRevolve(_)
            | PartFeatureDefinition::SketchLoft(_)
            | PartFeatureDefinition::SketchSweep(_)
            | PartFeatureDefinition::Freeform(_)
            | PartFeatureDefinition::Stitch(_)
            | PartFeatureDefinition::BoundaryPatch(_)
            | PartFeatureDefinition::RuledSurface(_)
            | PartFeatureDefinition::NonParametricBase(_) => true,
            _ => false,
        }
    };
    let chosen = selected
        .and_then(|id| {
            snapshot
                .work_geometry
                .features()
                .iter()
                .find(|f| f.id() == id && is_surface(f))
        })
        .or_else(|| {
            snapshot
                .work_geometry
                .features()
                .iter()
                .rev()
                .find(|f| is_surface(f))
        })?;
    Some(SurfacingGeometryRef::SurfaceBody {
        feature: chosen.name().to_string(),
        feature_id: Some(chosen.id()),
        face_index: 0,
        reference_key: None,
    })
}
