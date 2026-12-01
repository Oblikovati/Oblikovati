// SPDX-License-Identifier: GPL-2.0-only
//! Viewport input, dimension-reference insertion, commit, and preview for 2D Equation Curve.
use super::SketchEquationCurveState;
use crate::owner::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::GuiEquationCurveField;
use oblikovati_model::sketch::{
    Sketch2D, SketchEntityId, SketchEquationCurve2D, evaluate_sketch_equation_curve,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportSketchPreview,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Process viewport input while the 2D Equation Curve panel is open.
    pub(in crate::owner) fn process_sketch_equation_curve(
        &mut self,
        mut tool: Box<SketchEquationCurveState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        match event {
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            }) => {
                self.clear_geometric_picks(tool.edit).ok();
                self.command_notice = Some(DesktopCommandNotice::Ready);
                return true;
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                ..
            }) => {
                if let Some((dim_id, param_name)) =
                    self.hit_dimension_parameter_name(tool.edit, position, window)
                {
                    match tool.active_field {
                        GuiEquationCurveField::ExprB => tool.expr_b = param_name,
                        _ => tool.expr_a = param_name,
                    }
                    let _ = self.store_sketch_target(
                        tool.edit,
                        Some(oblikovati_session::selection::SketchPickTarget::Dimension(
                            dim_id,
                        )),
                        oblikovati_session::selection::SelectionClickMode::Replace,
                    );
                    self.sketch_tool = Some(SketchToolState::EquationCurve(tool));
                    self.refresh_sketch_equation_curve_preview();
                    return true;
                }
            }
            _ => {}
        }
        self.sketch_tool = Some(SketchToolState::EquationCurve(tool));
        false
    }

    fn hit_dimension_parameter_name(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Option<(oblikovati_model::sketch::SketchConstraintId, String)> {
        let session = self.files.workspace().session(edit.document).ok()?;
        let snapshot = session.snapshot();
        let geom = snapshot.sketches.get(edit.sketch).ok()?.geometry();
        let hits = crate::owner::owner_precise_input::sketch_context::dimension_hits(
            geom, edit.plane, pixel, window,
        )
        .ok()?;
        let (_, dim_id) = hits.into_iter().next()?;
        let (_, param_id) = geom
            .dimensional_constraints()
            .into_iter()
            .find(|(c, _)| c.id == dim_id)?;
        let param = snapshot.parameters.get(param_id)?;
        Some((dim_id, param.name.clone()))
    }

    pub(super) fn commit_sketch_equation_curve(
        &mut self,
        close_after: bool,
    ) -> Result<bool, String> {
        let Some(SketchToolState::EquationCurve(tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        let input = tool.to_input();
        let edit = tool.edit;
        let editing = tool.editing_entity;
        let outcome = {
            let mut cmds = self
                .files
                .commands(edit.document)
                .map_err(|e| e.to_string())?;
            match editing {
                Some(entity) => cmds
                    .edit_sketch_equation_curve(edit.sketch, entity, input)
                    .map_err(|e| e.to_string()),
                None => cmds
                    .create_sketch_equation_curve(edit.sketch, input)
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
            }
        };
        if let Err(err) = outcome {
            self.sketch_tool = Some(SketchToolState::EquationCurve(tool));
            return Err(err);
        }
        self.sketch_memory.equation.representation = tool.representation;
        self.sketch_memory.equation.coordinate_system = tool.coordinate_system;
        if close_after {
            self.clear_geometric_picks(edit).ok();
            self.command_notice = Some(DesktopCommandNotice::Ready);
        } else {
            let generation = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|e| e.to_string())?
                .generation();
            let mut next = SketchEquationCurveState::new_creation(
                edit,
                generation,
                &self.sketch_memory.equation,
            );
            next.representation = tool.representation;
            next.coordinate_system = tool.coordinate_system;
            next.min_expr = tool.min_expr;
            next.max_expr = tool.max_expr;
            self.sketch_tool = Some(SketchToolState::EquationCurve(Box::new(next)));
        }
        Ok(true)
    }

    pub(super) fn refresh_sketch_equation_curve_preview(&mut self) {
        let next = match self.sketch_tool.as_ref() {
            Some(SketchToolState::EquationCurve(tool)) => self.build_equation_curve_preview(tool),
            _ => return,
        };
        if let Some(SketchToolState::EquationCurve(tool)) = self.sketch_tool.as_mut() {
            tool.preview = next;
        }
    }

    fn build_equation_curve_preview(
        &self,
        tool: &SketchEquationCurveState,
    ) -> Option<ViewportSketchPreview> {
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        let input = tool.to_input();
        let eval = evaluate_sketch_equation_curve(&input, &session.snapshot().parameters);
        if !eval.can_accept || eval.samples.len() < 2 {
            return None;
        }
        let mut geom = Sketch2D::default();
        let id = SketchEntityId(1);
        geom.add_equation_curve(SketchEquationCurve2D {
            id,
            ordinal: 1,
            representation: input.representation,
            coordinate_system: input.coordinate_system,
            expr_a: input.expr_a,
            expr_b: input.expr_b,
            min_expr: input.min_expr,
            max_expr: input.max_expr,
            offset: input.offset,
            rotation_deg: input.rotation_deg,
            endpoints: None,
            samples: eval.samples,
        })
        .ok()?;
        Some(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(geom),
            members: vec![id],
        })
    }
}

pub(in crate::owner) fn browser_equation_curves(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
) -> Vec<oblikovati_gui::GuiBrowserEquationCurve> {
    snapshot
        .sketches
        .sketches()
        .iter()
        .flat_map(|placed| {
            let sketch_id = placed.id();
            placed.geometry().equation_curves().iter().map(move |c| {
                oblikovati_gui::GuiBrowserEquationCurve {
                    sketch: sketch_id,
                    id: c.id,
                    ordinal: c.ordinal,
                }
            })
        })
        .collect()
}
