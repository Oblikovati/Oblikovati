// SPDX-License-Identifier: GPL-2.0-only
//! Read and remove relations under the sketch context pointer.
use super::*;
use oblikovati_api::wire::DeleteConstraintArgs;
use oblikovati_session::selection::SelectionClickMode;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn gui_sketch_context(
        &self,
    ) -> Result<Option<oblikovati_gui::GuiSketchContext>, String> {
        let Some(target) = self.sketch_memory.context.as_ref() else {
            return Ok(None);
        };
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(None);
        };
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?;
        if target.document != edit.document
            || target.sketch != edit.sketch
            || target.generation != session.generation()
        {
            return Ok(None);
        }
        let snapshot = session.snapshot();
        let placed = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?;
        let geometry = placed.geometry();
        let projected_entity = target
            .curve
            .or(target.point)
            .and_then(|id| placed.geometry_projection_for(id).map(|proj| proj.entity));
        let point = target.point.filter(|point| geometry.point(*point).is_ok());
        let relations = if let Some(curve) = target.curve {
            let index =
                crate::sketch_geometric::wire_sketch_index(&snapshot.sketches, edit.sketch)?;
            let rows = oblikovati_api::client::Client::new(
                oblikovati_automation::FileQueryHost::new(&self.files),
            )
            .sketch()
            .constraints(&oblikovati_api::wire::SketchArgs {
                sketch_index: index,
            })
            .map_err(|e| e.to_string())?
            .constraints
            .unwrap_or_default();
            super::sketch_relation_context::related_relations(geometry, curve, &rows)?
        } else {
            Vec::new()
        };
        Ok(Some(oblikovati_gui::GuiSketchContext {
            token: target.token,
            curvature: self.curvature_context_shown(edit, geometry, target.curve),
            point: point.map(|point| point.0),
            block: target.block,
            text: target.text,
            glyph: target
                .glyph
                .filter(|id| geometry.has_geometric_relation(*id)),
            glyph_candidates: target.glyph_candidates.clone(),
            center_point: point.is_some_and(|point| geometry.is_center_point(point)),
            construction: target.cv_polygon.is_some()
                || target
                    .curve
                    .is_some_and(|curve| geometry.is_explicit_construction(curve).unwrap_or(false)),
            centerline: target
                .curve
                .is_some_and(|curve| geometry.is_centerline(curve).unwrap_or(false)),
            centerline_applicable: target.cv_polygon.is_some()
                || target
                    .curve
                    .is_some_and(|curve| geometry.line(curve).is_ok()),
            driven_dimension: session
                .selected_sketch_picks(edit.sketch)
                .into_iter()
                .find_map(|pick| match pick.target() {
                    oblikovati_session::selection::SketchPickTarget::Dimension(id) => Some(id),
                    _ => None,
                })
                .or_else(|| target.dimension_candidates.first().copied())
                .is_some_and(|id| geometry.dimension_is_reference(id).unwrap_or(false)),
            dimension_candidates: target.dimension_candidates.clone(),
            candidates: target.candidates.clone(),
            constraint_candidates: {
                let visible: Vec<_> = self
                    .sketch_constraint_marks()
                    .into_iter()
                    .filter(|mark| mark.sketch == edit.sketch)
                    .map(|mark| mark.constraint)
                    .collect();
                target
                    .constraint_candidates
                    .iter()
                    .copied()
                    .filter(|id| {
                        visible.contains(id)
                            || geometry.constraints().iter().any(|c| {
                                c.id == *id
                                    && matches!(
                                        c.relation,
                                        oblikovati_model::sketch::PlanarConstraint::Coincident { .. }
                                            | oblikovati_model::sketch::PlanarConstraint::PointOnLine { .. }
                                            | oblikovati_model::sketch::PlanarConstraint::LineHorizontal { .. }
                                            | oblikovati_model::sketch::PlanarConstraint::LineVertical { .. }
                                            | oblikovati_model::sketch::PlanarConstraint::Lines {
                                                relation: oblikovati_model::sketch::LineRelation::Perpendicular,
                                                ..
                                            }
                                    )
                            })
                    })
                    .collect()
            },
            relations,
            selection_kind: target.selection_kind,
            close_loop: target.close_loop,
            spline: {
                let mut ctx = super::sketch_tools_gui::sketch_spline::spline_context_for(
                    geometry,
                    target.curve,
                    point,
                    target.spline_point,
                    target.spline_handle_selected,
                );
                super::sketch_tools_gui::sketch_spline::cv::populate_cv_context(
                    &mut ctx,
                    edit.sketch,
                    geometry,
                    target.curve,
                    point,
                    target.cv_polygon,
                    &self.sketch_memory.hidden_spline_polygons,
                );
                ctx
            },
            projected_entity,
        }))
    }
    pub(super) fn select_sketch_context_glyph(
        &mut self,
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        let edit = self.require_glyph_context(token, Some(glyph))?;
        self.store_sketch_target(
            edit,
            Some(oblikovati_session::selection::SketchPickTarget::GeometricConstraint(glyph)),
            SelectionClickMode::Replace,
        )?;
        self.publish_selection_count(edit)?;
        self.sketch_memory.context = None;
        Ok(true)
    }
    pub(super) fn hide_sketch_context_glyph(
        &mut self,
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        let edit = self.require_glyph_context(token, Some(glyph))?;
        let index = self.sketch_glyph_wire_index(edit)?;
        oblikovati_api::client::Client::new(self.document_host())
            .constrain()
            .set_glyph_visible(&oblikovati_api::wire::ConstraintGlyphVisibilityArgs {
                sketch_index: index,
                constraint_id: glyph.0,
                visible: false,
            })
            .map_err(|error| error.to_string())?;
        let _ = self.clear_geometric_picks(edit);
        let _ = self.publish_selection_count(edit);
        self.sketch_memory.context = None;
        Ok(true)
    }
    pub(super) fn delete_sketch_context_glyph(
        &mut self,
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        self.require_glyph_context(token, Some(glyph))?;
        let request = self.context_relation_request(glyph.0)?;
        oblikovati_api::client::Client::new(self.document_host())
            .constrain()
            .delete(&request)
            .map_err(|error| error.to_string())?;
        self.sketch_memory.context = None;
        Ok(true)
    }
    pub(super) fn set_sketch_context_glyphs(
        &mut self,
        token: u64,
        shown: bool,
    ) -> Result<bool, String> {
        self.require_glyph_context(token, None)?;
        self.set_constraints_shown(shown)?;
        self.sketch_memory.context = None;
        Ok(true)
    }
    pub(super) fn sketch_glyph_wire_index(
        &self,
        edit: crate::HeadSketchEdit,
    ) -> Result<i64, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|error| error.to_string())?;
        crate::sketch_geometric::wire_sketch_index(&session.snapshot().sketches, edit.sketch)
    }
    fn require_glyph_context(
        &self,
        token: u64,
        glyph: Option<oblikovati_model::sketch::SketchConstraintId>,
    ) -> Result<crate::HeadSketchEdit, String> {
        let target = self
            .sketch_memory
            .context
            .as_ref()
            .ok_or_else(|| format!("glyph context {token}: expected a current context"))?;
        let edit = self
            .active_sketch_edit()
            .ok_or_else(|| format!("glyph context {token}: expected an active sketch"))?;
        let has_glyph = match glyph {
            Some(id) => {
                target.glyph == Some(id)
                    || target.constraint_candidates.contains(&id)
                    || target
                        .glyph_candidates
                        .iter()
                        .any(|candidate| candidate.constraint == id)
            }
            None => {
                target.glyph.is_some()
                    || !target.glyph_candidates.is_empty()
                    || !target.constraint_candidates.is_empty()
            }
        };
        if target.token != token
            || target.document != edit.document
            || target.sketch != edit.sketch
            || self.sketch_tool.is_some()
            || !has_glyph
            || !self.sketch_context_valid(edit.document, edit.sketch, target.generation)
        {
            return Err(format!(
                "glyph context {token}, glyph {glyph:?}: expected the current captured glyph"
            ));
        }
        Ok(edit)
    }
    pub(super) fn delete_context_relation(&mut self, id: u64) -> Result<bool, String> {
        self.require_context_relation(id)?;
        let request = self.context_relation_request(id)?;
        oblikovati_api::client::Client::new(self.document_host())
            .constrain()
            .delete(&request)
            .map_err(|e| e.to_string())?;
        Ok(true)
    }
    pub(super) fn retire_sketch_context(&mut self, token: u64) -> bool {
        if !self
            .sketch_memory
            .context
            .as_ref()
            .is_some_and(|context| context.token == token)
        {
            return false;
        }
        let retired = self.sketch_memory.context.take();
        if let Some(context) = retired {
            self.record_spline_dismiss_candidate_cue(&context);
        }
        if self.sketch_tool.is_none() && self.active_sketch_edit().is_some() {
            self.command_notice = Some(DesktopCommandNotice::Ready);
        }
        true
    }

    pub(super) fn select_context_candidate(
        &mut self,
        token: u64,
        entity: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<bool, String> {
        let edit = self.checked_context_candidate(token, entity)?;
        self.store_sketch_click(edit, Some(entity), SelectionClickMode::Replace)?;
        self.publish_selection_count(edit)?;
        self.sketch_memory.context = None;
        Ok(true)
    }

    pub(super) fn select_context_dimension(
        &mut self,
        token: u64,
        dimension: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        let target = self.sketch_memory.context.as_ref().ok_or_else(|| {
            format!("sketch context {token}, dimension {dimension:?}: expected an open context")
        })?;
        let edit = self.active_sketch_edit().ok_or_else(|| {
            format!("sketch context {token}, dimension {dimension:?}: expected an active sketch")
        })?;
        if target.token != token
            || target.document != edit.document
            || target.sketch != edit.sketch
            || self.sketch_tool.is_some()
            || !target.dimension_candidates.contains(&dimension)
            || !self.sketch_context_valid(edit.document, edit.sketch, target.generation)
        {
            return Err(format!(
                "sketch context {token}, dimension {dimension:?}: expected a current offered dimension"
            ));
        }
        self.store_sketch_target(
            edit,
            Some(oblikovati_session::selection::SketchPickTarget::Dimension(
                dimension,
            )),
            SelectionClickMode::Replace,
        )?;
        self.publish_selection_count(edit)?;
        self.sketch_memory.context = None;
        Ok(true)
    }

    fn checked_context_candidate(
        &self,
        token: u64,
        entity: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<crate::HeadSketchEdit, String> {
        let target = self.sketch_memory.context.as_ref().ok_or_else(|| {
            format!("sketch context {token}, entity {entity:?}: expected an open context")
        })?;
        let edit = self.active_sketch_edit().ok_or_else(|| {
            format!("sketch context {token}, entity {entity:?}: expected an active sketch")
        })?;
        if !self.context_choice_is_current(target, edit, token, entity) {
            return Err(format!(
                "sketch context {token}, entity {entity:?}: expected a current offered candidate"
            ));
        }
        Ok(edit)
    }

    fn context_choice_is_current(
        &self,
        target: &super::owner_precise_input::SketchContextTarget,
        edit: crate::HeadSketchEdit,
        token: u64,
        entity: oblikovati_model::sketch::SketchEntityId,
    ) -> bool {
        target.token == token
            && target.document == edit.document
            && target.sketch == edit.sketch
            && self.sketch_tool.is_none()
            && target.candidates.iter().any(|item| item.entity == entity)
            && self.sketch_context_valid(edit.document, edit.sketch, target.generation)
    }
    fn require_context_relation(&mut self, id: u64) -> Result<(), String> {
        let state = self.gui_command_state()?;
        let action = oblikovati_gui::GuiShellAction::DeleteSketchRelation(id);
        if action.enabled(&state)
            && state
                .sketch_context
                .as_ref()
                .is_some_and(|context| context.relations.iter().any(|relation| relation.id == id))
        {
            return Ok(());
        }
        Err(format!(
            "sketch relation {id}: expected an available relation under the context pointer"
        ))
    }
    fn context_relation_request(&self, id: u64) -> Result<DeleteConstraintArgs, String> {
        let edit = self
            .active_sketch_edit()
            .ok_or_else(|| format!("sketch relation {id}: expected an active sketch"))?;
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?;
        let snapshot = session.snapshot();
        let sketch_index =
            crate::sketch_geometric::wire_sketch_index(&snapshot.sketches, edit.sketch)?;
        let geometry = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry();
        let index = geometry
            .geometric_constraint_index(oblikovati_model::sketch::SketchConstraintId(id))
            .map_err(|e| e.to_string())?;
        let constraint_index = i64::try_from(index)
            .map_err(|_| format!("constraint index {index}: expected an i64"))?;
        Ok(DeleteConstraintArgs {
            sketch_index,
            constraint_index,
        })
    }
}
