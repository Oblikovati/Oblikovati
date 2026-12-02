// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for 2D sketch owner modules.
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, owner::sketch_picking::SketchPickFilter};
use oblikovati_api::wire::TransformSketchArgs;
use oblikovati_martensite::planar_curve::sketch::SketchEntityPickWitness;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    quantity::Dimension,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchLineEnd, SketchPlane,
    },
};
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportPhysicalKey};
use std::collections::BTreeSet;

pub(in crate::owner) fn is_cancel_key(event: ViewportEvent) -> bool {
    crate::owner::owner_shared::is_cancel_key(event)
}

pub(in crate::owner) fn is_cancel_or_escape(event: ViewportEvent) -> bool {
    is_cancel_key(event)
        || matches!(
            event,
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                pressed: true,
                ..
            })
        )
}

pub(in crate::owner) fn evaluate_length_positive(
    snapshot: &DocumentSnapshot,
    expr: &str,
) -> Option<f64> {
    let q = snapshot
        .parameters
        .evaluate_scalar_expression(expr.trim(), Dimension::Length)
        .ok()?;
    (q.value.is_finite() && q.value > 0.0).then_some(q.value)
}

pub(in crate::owner) fn sketch_left_click_point(
    event: ViewportEvent,
    plane: SketchPlane,
    window: &dyn HeadWindow,
) -> Option<([i32; 2], [f64; 2])> {
    if let ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position,
        modifiers,
    }) = event
        && !modifiers.alt
        && !modifiers.super_key
        && let Ok(Some(pt)) = window.sketch_point(position, plane)
    {
        Some((position, pt))
    } else {
        None
    }
}

pub(in crate::owner) fn normalize_length_expr(snapshot: &DocumentSnapshot, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.parse::<f64>().is_ok() {
        let unit = snapshot
            .parameters
            .units()
            .preferred_name(Dimension::Length);
        format!("{trimmed} {unit}")
    } else {
        trimmed.to_string()
    }
}

pub(in crate::owner) fn matching_sketch_line_ends(
    geometry: &Sketch2D,
    lines: [SketchEntityId; 2],
) -> Result<Option<[SketchLineEnd; 2]>, String> {
    if lines[0] == lines[1] {
        return Err("Select two distinct lines".into());
    }
    let a = geometry
        .line(lines[0])
        .map_err(|e| e.to_string())?
        .endpoints;
    let b = geometry
        .line(lines[1])
        .map_err(|e| e.to_string())?
        .endpoints;
    let end = |idx| {
        if idx == 0 {
            SketchLineEnd::First
        } else {
            SketchLineEnd::Last
        }
    };
    for (i, pa) in a.into_iter().enumerate() {
        for (j, pb) in b.into_iter().enumerate() {
            if geometry
                .points_coincident(pa, pb)
                .map_err(|e| e.to_string())?
            {
                return Ok(Some([end(i), end(j)]));
            }
        }
    }
    Ok(None)
}

pub(in crate::owner) fn constraint_affected_by_translation(
    relation: &PlanarConstraint,
    geometry: &Sketch2D,
    points: &BTreeSet<SketchEntityId>,
) -> bool {
    match relation {
        PlanarConstraint::Distance { points: [a, b], .. } => {
            points.contains(a) ^ points.contains(b)
        }
        PlanarConstraint::Offset { point, line, .. } => {
            let Ok(seg) = geometry.line(*line) else {
                return false;
            };
            let line_moving =
                points.contains(&seg.endpoints[0]) && points.contains(&seg.endpoints[1]);
            points.contains(point) ^ line_moving
        }
        _ => false,
    }
}

pub(in crate::owner) fn inspect_sketch_transform_constraints<F>(
    geometry: &Sketch2D,
    entities: &[SketchEntityId],
    is_driving: F,
) -> (bool, Vec<SketchConstraintId>, bool)
where
    F: Fn(&PlanarConstraint, &BTreeSet<SketchEntityId>, &BTreeSet<SketchEntityId>) -> bool,
{
    let (entity_set, points) =
        crate::owner::owner_shared::collect_selected_sketch_points(geometry, entities);
    let has_driving_dims = geometry.constraints().iter().any(|c| {
        !geometry.dimension_is_reference(c.id).unwrap_or(false)
            && is_driving(&c.relation, &entity_set, &points)
    });
    let blocking = geometry
        .constraints()
        .iter()
        .filter(|c| {
            crate::owner::owner_shared::constraint_blocks_sketch_transform(
                &c.relation,
                geometry,
                &entity_set,
                &points,
                false,
            )
        })
        .map(|c| c.id)
        .collect();
    let has_shared = geometry.has_shared_points_with_unselected(entities);
    (has_driving_dims, blocking, has_shared)
}

impl_desktop_owner! {
    pub(in crate::owner) fn sketch_geometry_at(
        &self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<&Sketch2D, String> {
        Ok(self
            .workspace_session(document)?
            .snapshot()
            .sketches
            .get(sketch)
            .map_err(|e| e.to_string())?
            .geometry())
    }

    pub(in crate::owner) fn sketch_geometry(
        &self,
        edit: HeadSketchEdit,
    ) -> Result<&Sketch2D, String> {
        self.sketch_geometry_at(edit.document, edit.sketch)
    }

    pub(in crate::owner) fn sketch_geometry_ok(&self, edit: HeadSketchEdit) -> Option<&Sketch2D> {
        self.files
            .workspace()
            .session(edit.document)
            .ok()?
            .snapshot()
            .sketches
            .get(edit.sketch)
            .ok()
            .map(|placed| placed.geometry())
    }

    pub(in crate::owner) fn handle_cancel_ready(&mut self, event: ViewportEvent) -> bool {
        if is_cancel_key(event) {
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        false
    }

    pub(in crate::owner) fn active_sketch_precise_target(
        &self,
        edit: HeadSketchEdit,
        generation: u64,
        pointer: Option<[f64; 2]>,
        active: bool,
    ) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        if !active || !self.sketch_context_valid(edit.document, edit.sketch, generation) {
            return None;
        }
        Some((edit, pointer))
    }

    pub(in crate::owner) fn sketch_working_scale(&self, document: u64) -> Result<f64, String> {
        Ok(self
            .workspace_session(document)?
            .snapshot()
            .parameters
            .units()
            .working_scale())
    }

    pub(in crate::owner) fn pick_sketch_entity_or_image(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<SketchEntityId>, String> {
        if let Some(hit) = self.resolve_sketch_hit(
            edit,
            pixel,
            window,
            crate::owner::sketch_picking::SketchPickFilter::Any,
        )? {
            return Ok(Some(hit.entity));
        }
        let session = self.workspace_session(edit.document)?;
        Ok(
            crate::owner::sketch_tools_gui::sketch_image::props::image_boundary_pick(
                session.snapshot(),
                edit,
                pixel,
                window,
            )
            .map(|(id, _, _)| id),
        )
    }

    pub(in crate::owner) fn apply_transform_entity_selection(
        &mut self,
        edit: HeadSketchEdit,
        entities: &mut Vec<SketchEntityId>,
        entity: SketchEntityId,
        single: bool,
    ) -> Result<bool, String> {
        let mode = if single {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(edit, Some(entity), mode)?;
        if single {
            entities.clear();
            entities.push(entity);
            Ok(true)
        } else {
            if let Some(index) = entities.iter().position(|id| *id == entity) {
                entities.remove(index);
            } else {
                entities.push(entity);
            }
            Ok(false)
        }
    }

    pub(in crate::owner) fn snap_sketch_point_px(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
        snap_px_sq: i64,
        exclude: Option<[f64; 2]>,
    ) -> Result<Option<[f64; 2]>, String> {
        let geometry = self.sketch_geometry(edit)?;
        let mut best: Option<(i64, [f64; 2])> = None;
        for position in geometry
            .points()
            .iter()
            .map(|p| p.position)
            .chain(std::iter::once([0.0, 0.0]))
        {
            if exclude.is_some_and(|ex| (position[0] - ex[0]).hypot(position[1] - ex[1]) < 1e-6) {
                continue;
            }
            if let Ok(projected) = window.sketch_pixel(edit.plane, position) {
                let dx = i64::from(projected[0]) - i64::from(pixel[0]);
                let dy = i64::from(projected[1]) - i64::from(pixel[1]);
                let dist_sq = dx * dx + dy * dy;
                if dist_sq <= snap_px_sq && best.is_none_or(|(d, _)| dist_sq < d) {
                    best = Some((dist_sq, position));
                }
            }
        }
        if let Some((_, snapped)) = best {
            return Ok(Some(snapped));
        }
        window.sketch_point(pixel, edit.plane)
    }

    pub(in crate::owner) fn sketch_vector_transform_request(
        &self,
        edit: HeadSketchEdit,
        op: &str,
        entities: &[SketchEntityId],
        vector: [f64; 2],
    ) -> Result<TransformSketchArgs, String> {
        let snapshot = self.workspace_snapshot(edit.document)?;
        let sketch_index =
            crate::sketch_geometric::wire_sketch_index(&snapshot.sketches, edit.sketch)?;
        let scale = snapshot.parameters.units().working_scale();
        Ok(TransformSketchArgs {
            sketch_index,
            op: op.into(),
            entities: Some(entities.iter().map(|id| id.0).collect()),
            vector: Some(vector.map(|v| v * scale).to_vec()),
            ..Default::default()
        })
    }

    pub(in crate::owner) fn cancel_sketch_tool_clearing_picks(
        &mut self,
        edit: HeadSketchEdit,
        clear_alias: bool,
    ) {
        if clear_alias {
            self.sketch_alias.clear();
        }
        self.command_notice = Some(match self.clear_geometric_picks(edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
    }

    pub(in crate::owner) fn require_sketch_transaction_clear(
        &self,
        document: u64,
        tool_label: &str,
    ) -> Result<(), String> {
        let session = self.workspace_session(document)?;
        if !session.in_transaction() {
            return Ok(());
        }
        Err(format!(
            "{tool_label} in document {document}: expected no open transaction"
        ))
    }

    pub(in crate::owner) fn finish_sketch_tool_outcome(
        &mut self,
        outcome: Result<bool, String>,
    ) -> bool {
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    pub(in crate::owner) fn pick_clicked_sketch_curve(
        &self,
        edit: HeadSketchEdit,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<Option<([i32; 2], SketchEntityPickWitness)>, String> {
        let Some((pixel, _)) = crate::owner::sketch_picking::ordinary_click(event)
            .filter(|_| !window.navigation_active())
        else {
            return Ok(None);
        };
        let Some(hit) = self.resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(None);
        };
        Ok(Some((pixel, hit)))
    }

    pub(in crate::owner) fn toggle_sketch_curve_or_any_entity(
        &mut self,
        edit: HeadSketchEdit,
        entities: &mut Vec<SketchEntityId>,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let hit = if let Some(hit) =
            self.resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Curves)?
        {
            hit
        } else if let Some(hit) =
            self.resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Any)?
        {
            hit
        } else {
            return Ok(false);
        };
        self.apply_transform_entity_selection(edit, entities, hit.entity, false)?;
        Ok(true)
    }

    pub(in crate::owner) fn prepare_sketch_tool_with_scale(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(HeadSketchEdit, u64, f64), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        let working_scale = self.sketch_working_scale(document)?;
        Ok((edit, generation, working_scale))
    }

    pub(in crate::owner) fn prepare_sketch_tool_clearing_picks(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(HeadSketchEdit, u64), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.clear_geometric_picks(edit)?;
        Ok((edit, generation))
    }

    pub(in crate::owner) fn pick_sketch_entity_any(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<SketchEntityId>, String> {
        Ok(self
            .resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Any)?
            .map(|hit| hit.entity))
    }

    pub(in crate::owner) fn advance_sketch_triad_event(
        &mut self,
        edit: HeadSketchEdit,
        event: ViewportEvent,
        window: &dyn HeadWindow,
        fallback_prompt: &str,
    ) -> Result<(), String> {
        use crate::owner::owner_precise_input::TriadPick;
        if crate::owner::owner_shared::is_cancel_key(event) {
            self.sketch_memory.triad_pick = None;
        } else if let Some((pixel, true)) = crate::owner::owner_shared::sketch_pointer_event(event)
        {
            self.sketch_memory.triad_pick = match self.sketch_memory.triad_pick {
                Some(TriadPick::Source) => Some(TriadPick::Target),
                Some(TriadPick::Target) => {
                    self.sketch_memory.triad = window.sketch_point(pixel, edit.plane)?;
                    None
                }
                None => None,
            };
        }
        let prompt = match self.sketch_memory.triad_pick {
            Some(TriadPick::Source) => "Select the triad's origin",
            Some(TriadPick::Target) => "Select the triad's new position",
            None => fallback_prompt,
        };
        self.placement_notice(prompt.into());
        Ok(())
    }
}
