// SPDX-License-Identifier: GPL-2.0-only
//! Transient, generation-checked identification of a canvas selection (#4042).
use super::*;
use crate::{DesktopCommandNotice, HeadSketchEdit, HeadWindow};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
};

#[derive(PartialEq)]
pub(super) struct SketchPickCue {
    source: CueSource,
    edit: HeadSketchEdit,
    generation: u64,
    target: SketchPickTarget,
    cue: oblikovati_gui::GuiSketchPickCue,
}

#[derive(Clone, Copy, PartialEq)]
enum CueSource {
    Selection,
    Hover,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn update_sketch_pick_cue(
        &mut self,
        event: ViewportEvent,
        changed: bool,
        window: &dyn crate::HeadWindow,
    ) -> bool {
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.refresh_ready_hover(position, window)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                modifiers,
            }) if changed => self.cue_after_click(position, modifiers, window),
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                pressed: true,
                ..
            })
            | ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            }) => self.cycle_dismiss_candidate_cue(),
            ViewportEvent::Input(ViewportInput::Button { pressed: true, .. })
            | ViewportEvent::Input(ViewportInput::Wheel { .. })
            | ViewportEvent::Resized(_)
            | ViewportEvent::Focus(false)
            | ViewportEvent::Mapped(false) => self.sketch_pick_cue.take().is_some(),
            _ => false,
        }
    }
    fn cue_after_click(
        &mut self,
        pixel: [i32; 2],
        modifiers: oblikovati_viewport::ViewportModifiers,
        window: &dyn crate::HeadWindow,
    ) -> bool {
        self.sketch_pick_cue = None;
        if modifiers.shift || modifiers.control || modifiers.alt || modifiers.super_key {
            return false;
        }
        self.record_single_pick_cue(pixel, window);
        true
    }
    pub(super) fn refresh_ready_hover(&mut self, pixel: [i32; 2], window: &dyn HeadWindow) -> bool {
        if self.sketch_pick_cue.as_ref().is_some_and(|existing| {
            existing.source == CueSource::Selection && existing.cue.pixel == pixel
        }) {
            return false;
        }
        let (next, failed) = match self.make_hover_cue(pixel, window) {
            Ok(next) => (next, false),
            Err(cause) => {
                self.command_notice = Some(DesktopCommandNotice::HoverFailed { cause });
                (None, true)
            }
        };
        let changed = self.sketch_pick_cue != next || failed;
        self.sketch_pick_cue = next;
        changed
    }
    fn make_hover_cue(
        &self,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<SketchPickCue>, String> {
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(None);
        };
        if window.navigation_active() {
            return Ok(None);
        }
        let Some(hit) = self.resolve_sketch_hit(
            edit,
            pixel,
            window,
            super::sketch_picking::SketchPickFilter::Any,
        )?
        else {
            return Ok(None);
        };
        self.cue_for_hover(edit, pixel, hit).map(Some)
    }
    fn cue_for_hover(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        hit: oblikovati_martensite::planar_curve::sketch::SketchEntityPickWitness,
    ) -> Result<SketchPickCue, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?;
        let sketch = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?;
        make_checked_cue(
            edit,
            session.generation(),
            sketch,
            SketchPickTarget::Entity(hit.entity),
            pixel,
            hit.position,
            CueSource::Hover,
        )
    }
    pub(super) fn ready_hover_feedback(
        &self,
    ) -> Option<oblikovati_viewport::ViewportSketchFeedback> {
        if let Some(context) = self.sketch_memory.context.as_ref()
            && let Some(glyph) = context.glyph
            && let Some(mark) = self
                .sketch_constraint_marks()
                .into_iter()
                .find(|mark| mark.sketch == context.sketch && mark.constraint == glyph)
            && !mark.related.is_empty()
        {
            return Some(oblikovati_viewport::ViewportSketchFeedback::Entities(
                oblikovati_viewport::ViewportSketchHover {
                    sketch: context.sketch,
                    entities: mark.related,
                },
            ));
        }
        if let Some(cue) = self.sketch_pick_cue.as_ref()
            && cue.source == CueSource::Hover
            && self.gui_sketch_pick_cue().is_some()
            && let SketchPickTarget::Entity(entity) = cue.target
        {
            return Some(oblikovati_viewport::ViewportSketchFeedback::Entities(
                oblikovati_viewport::ViewportSketchHover {
                    sketch: cue.edit.sketch,
                    entities: vec![entity],
                },
            ));
        }
        let edit = self.active_sketch_edit()?;
        let session = self.files.workspace().session(edit.document).ok()?;
        let picks = session.selected_sketch_picks(edit.sketch);
        let [pick] = picks.as_slice() else {
            return None;
        };
        let SketchPickTarget::GeometricConstraint(constraint) = pick.target() else {
            return None;
        };
        let sketch = session.snapshot().sketches.get(edit.sketch).ok()?;
        let mark = super::owner_precise_input::relation_marks(sketch.geometry())
            .into_iter()
            .find(|mark| mark.id == constraint)?;
        (!mark.related.is_empty()).then_some(oblikovati_viewport::ViewportSketchFeedback::Entities(
            oblikovati_viewport::ViewportSketchHover {
                sketch: edit.sketch,
                entities: mark.related,
            },
        ))
    }
    fn record_single_pick_cue(&mut self, pixel: [i32; 2], window: &dyn crate::HeadWindow) {
        if !matches!(
            self.command_notice,
            Some(DesktopCommandNotice::SelectionChanged { count: 1 })
        ) {
            return;
        }
        match self.make_sketch_pick_cue(pixel, window) {
            Ok(cue) => self.sketch_pick_cue = cue,
            Err(cause) => {
                self.command_notice = Some(DesktopCommandNotice::SelectionCueFailed { cause })
            }
        }
    }
    fn make_sketch_pick_cue(
        &self,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<Option<SketchPickCue>, String> {
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(None);
        };
        let Some(position) = window.sketch_point(pixel, edit.plane)? else {
            return Ok(None);
        };
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?;
        let picks = session.selected_sketch_picks(edit.sketch);
        let [pick] = picks.as_slice() else {
            return Ok(None);
        };
        let sketch = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?;
        let mut cue = make_checked_cue(
            edit,
            session.generation(),
            sketch,
            pick.target(),
            pixel,
            position,
            CueSource::Selection,
        )?;
        if cue.cue.candidates.is_empty()
            && matches!(pick.target(), SketchPickTarget::Entity(id) if sketch.geometry().point(id).is_err())
            && let Ok(curves) = super::sketch_picking::curve_context_candidates(
                sketch.geometry(),
                edit.plane,
                pixel,
                window,
            )
            && curves.len() >= 2
        {
            cue.cue.candidates = curves
                .into_iter()
                .map(|(hit, _)| oblikovati_gui::GuiPickCueCandidate {
                    label: "Curve".to_owned(),
                    entity: Some(hit.entity),
                    handle: None,
                })
                .collect();
        }
        Ok(Some(cue))
    }
    pub(super) fn record_spline_dismiss_candidate_cue(
        &mut self,
        context: &crate::owner::owner_precise_input::sketch_context::SketchContextTarget,
    ) {
        let (Some(curve_id), Some(edit)) = (context.curve, self.active_sketch_edit()) else {
            return;
        };
        if (edit.document, edit.sketch) != (context.document, context.sketch) {
            return;
        }
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return;
        };
        let Ok(sketch) = session.snapshot().sketches.get(edit.sketch) else {
            return;
        };
        let has_dim = !context.dimension_candidates.is_empty()
            || sketch.geometry().dimensional_constraints().next().is_some();
        if sketch.geometry().spline(curve_id).is_err() || !has_dim {
            return;
        }
        let dim_label = format!("Dimension ({})", sketch.name());
        self.sketch_pick_cue = Some(SketchPickCue {
            source: CueSource::Hover,
            edit,
            generation: session.generation(),
            target: SketchPickTarget::Entity(curve_id),
            cue: oblikovati_gui::GuiSketchPickCue {
                pixel: context.pixel,
                text: "Spline".to_owned(),
                plane: edit.plane,
                position: [0.0, 0.0],
                candidates: vec![
                    oblikovati_gui::GuiPickCueCandidate {
                        label: "Spline".to_owned(),
                        entity: Some(curve_id),
                        handle: None,
                    },
                    oblikovati_gui::GuiPickCueCandidate {
                        label: dim_label,
                        entity: None,
                        handle: None,
                    },
                ],
            },
        });
    }

    fn cycle_dismiss_candidate_cue(&mut self) -> bool {
        let Some(cue) = self.sketch_pick_cue.as_mut() else {
            return false;
        };
        let cands = &cue.cue.candidates;
        let Some(idx) = (cands.len() >= 2)
            .then(|| cands.iter().position(|c| c.label == cue.cue.text))
            .flatten()
        else {
            return false;
        };
        cue.cue.text = cands[(idx + 1) % cands.len()].label.clone();
        true
    }

    pub(super) fn record_dimension_pick_cue(
        &mut self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        position: [f64; 2],
        label: &str,
    ) {
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return;
        };
        let Ok(sketch) = session.snapshot().sketches.get(edit.sketch) else {
            return;
        };
        self.sketch_pick_cue = Some(SketchPickCue {
            source: CueSource::Hover,
            edit,
            generation: session.generation(),
            target: SketchPickTarget::Entity(oblikovati_model::sketch::SketchEntityId(0)),
            cue: oblikovati_gui::GuiSketchPickCue {
                pixel,
                text: format!("{label} ({})", sketch.name()),
                plane: edit.plane,
                position,
                candidates: Vec::new(),
            },
        });
    }
    pub(super) fn gui_sketch_pick_cue(&self) -> Option<oblikovati_gui::GuiSketchPickCue> {
        let cue = self.sketch_pick_cue.as_ref()?;
        let allowed_tool = match &self.sketch_tool {
            None => true,
            Some(crate::sketch_tool::SketchToolState::Dimension(tool)) => tool.placed.is_none(),
            _ => false,
        };
        if !allowed_tool || self.active_sketch_edit() != Some(cue.edit) {
            return None;
        }
        let session = self.files.workspace().session(cue.edit.document).ok()?;
        if session.generation() != cue.generation {
            return None;
        }
        if cue.source == CueSource::Selection {
            let picks = session.selected_sketch_picks(cue.edit.sketch);
            if picks.len() != 1 || picks[0].target() != cue.target {
                return None;
            }
        }
        Some(cue.cue.clone())
    }
}

fn make_checked_cue(
    edit: HeadSketchEdit,
    generation: u64,
    sketch: &oblikovati_model::document_sketch::PlacedSketch,
    target: SketchPickTarget,
    pixel: [i32; 2],
    position: [f64; 2],
    source: CueSource,
) -> Result<SketchPickCue, String> {
    let label = pick_kind(sketch.geometry(), target)?;
    let candidates = pick_candidates(sketch.geometry(), target);
    Ok(SketchPickCue {
        source,
        edit,
        generation,
        target,
        cue: oblikovati_gui::GuiSketchPickCue {
            pixel,
            text: format!("1. {label} ({})", sketch.name()),
            plane: edit.plane,
            position,
            candidates,
        },
    })
}

fn pick_candidates(
    geometry: &oblikovati_model::sketch::Sketch2D,
    target: SketchPickTarget,
) -> Vec<oblikovati_gui::GuiPickCueCandidate> {
    let SketchPickTarget::Entity(point_id) = target else {
        return Vec::new();
    };
    if let Some(eq_curve) = geometry
        .equation_curves()
        .iter()
        .find(|c| c.endpoints.is_some_and(|e| e.contains(&point_id)))
    {
        return vec![
            oblikovati_gui::GuiPickCueCandidate {
                label: "Point".to_owned(),
                entity: Some(point_id),
                handle: None,
            },
            oblikovati_gui::GuiPickCueCandidate {
                label: "Curve".to_owned(),
                entity: Some(eq_curve.id),
                handle: None,
            },
        ];
    }
    let Some((parent, fit_index)) =
        super::sketch_tools_gui::sketch_spline::fit_point_owner(geometry, point_id)
    else {
        return Vec::new();
    };
    let Ok(spline) = geometry.spline(parent) else {
        return Vec::new();
    };
    let mut list = vec![
        oblikovati_gui::GuiPickCueCandidate {
            label: "Point".to_owned(),
            entity: Some(point_id),
            handle: None,
        },
        oblikovati_gui::GuiPickCueCandidate {
            label: "Curve".to_owned(),
            entity: Some(parent),
            handle: None,
        },
    ];
    let is_endpoint =
        !spline.closed() && (fit_index == 0 || fit_index + 1 == spline.points().len());
    if is_endpoint {
        list.push(oblikovati_gui::GuiPickCueCandidate {
            label: "Spline".to_owned(),
            entity: None,
            handle: Some((parent, fit_index)),
        });
    }
    list
}

fn pick_kind(
    sketch: &oblikovati_model::sketch::Sketch2D,
    target: SketchPickTarget,
) -> Result<String, String> {
    match target {
        SketchPickTarget::Entity(id) => {
            let kind = sketch.entity_kind(id).map_err(|e| e.to_string())?;
            Ok(kind_label(kind.0.as_ref()).to_owned())
        }
        SketchPickTarget::BlockInstance(_) => Ok("Block".into()),
        SketchPickTarget::Dimension(_) => Ok("Dimension".into()),
        SketchPickTarget::GeometricConstraint(_) => Ok("Constraint".into()),
        SketchPickTarget::SplineHandle { .. } | SketchPickTarget::SplineControlPolygon { .. } => {
            Ok("Spline".into())
        }
    }
}
fn kind_label(kind: &str) -> &str {
    match kind {
        "point" => "Point",
        "line" => "Line",
        "circle" => "Circle",
        "arc" => "Arc",
        "ellipse" => "Ellipse",
        "spline" | "fixedSpline" | "controlPointSpline" | "offsetSpline" => "Spline",
        "equationCurve" => "Curve",
        _ => kind,
    }
}

#[cfg(test)]
#[path = "../tests/owner/pick_cue/kind.rs"]
mod tests;
