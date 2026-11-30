// SPDX-License-Identifier: GPL-2.0-only
//! Interactive two-curve 2D Sketch Bridge Curve tool.
use super::super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchBridgeCurveEnd, bridge_curve_endpoints, pick_bridge_curve_end},
};
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

/// Active 2D Sketch Bridge Curve selection state.
pub(crate) struct SketchBridgeCurveState {
    pub(crate) edit: HeadSketchEdit,
    pub(crate) generation: u64,
    pub(crate) first: Option<SketchBridgeCurveEnd>,
}

impl SketchBridgeCurveState {
    pub(in crate::owner) fn accepts_candidate(
        &self,
        entity: oblikovati_model::sketch::SketchEntityId,
    ) -> bool {
        self.first.map(|end| end.curve) != Some(entity)
    }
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
    /// Enter the selected sketch and wait for the first open source curve.
    pub(in crate::owner) fn start_sketch_bridge_curve(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::BridgeCurve(Box::new(
            SketchBridgeCurveState {
                edit,
                generation,
                first: None,
            },
        )));
        self.placement_notice("Select first curve".into());
        Ok(())
    }

    pub(in crate::owner) fn process_sketch_bridge_curve(
        &mut self,
        mut tool: Box<SketchBridgeCurveState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true
            })
        ) {
            return self.cancel_sketch_bridge_curve(tool.edit);
        }
        match self.pick_bridge_curve(&mut tool, event, window) {
            Ok(BridgePickOutcome::Ignored) => {
                self.sketch_tool = Some(SketchToolState::BridgeCurve(tool));
                false
            }
            Ok(BridgePickOutcome::AcceptedFirst) => {
                self.sketch_tool = Some(SketchToolState::BridgeCurve(tool));
                true
            }
            Ok(BridgePickOutcome::Committed) => true,
            Err(cause) => {
                self.sketch_tool = Some(SketchToolState::BridgeCurve(tool));
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                true
            }
        }
    }

    fn cancel_sketch_bridge_curve(&mut self, edit: HeadSketchEdit) -> bool {
        self.command_notice = Some(match self.clear_geometric_picks(edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }

    fn pick_bridge_curve(
        &mut self,
        tool: &mut SketchBridgeCurveState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<BridgePickOutcome, String> {
        let Some((pixel, _)) = ordinary_click(event).filter(|_| !window.navigation_active()) else {
            return Ok(BridgePickOutcome::Ignored);
        };
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(BridgePickOutcome::Ignored);
        };
        let picked = self.resolve_bridge_end(tool.edit, hit.entity, hit.position)?;
        let Some(picked) = picked else {
            return Ok(BridgePickOutcome::Ignored);
        };
        let Some(first) = tool.first else {
            self.store_sketch_click(tool.edit, Some(picked.curve), SelectionClickMode::Replace)?;
            self.store_sketch_click(tool.edit, Some(picked.endpoint), SelectionClickMode::Toggle)?;
            tool.first = Some(picked);
            self.placement_notice("Select second curve".into());
            return Ok(BridgePickOutcome::AcceptedFirst);
        };
        if first.curve == picked.curve {
            return Ok(BridgePickOutcome::Ignored);
        }
        self.clear_geometric_picks(tool.edit)?;
        self.commit_sketch_bridge_curve(tool.edit, first, picked)?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(BridgePickOutcome::Committed)
    }

    fn resolve_bridge_end(
        &self,
        edit: HeadSketchEdit,
        curve: oblikovati_model::sketch::SketchEntityId,
        position: [f64; 2],
    ) -> Result<Option<SketchBridgeCurveEnd>, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        if bridge_curve_endpoints(geometry, curve).is_none() {
            return Ok(None);
        }
        pick_bridge_curve_end(geometry, curve, position)
            .map(Some)
            .map_err(|cause| cause.to_string())
    }

    fn commit_sketch_bridge_curve(
        &mut self,
        edit: HeadSketchEdit,
        first: SketchBridgeCurveEnd,
        second: SketchBridgeCurveEnd,
    ) -> Result<(), String> {
        let construction = self.sketch_formats.construction;
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Bridge Curve", |snapshot, ids| {
                snapshot.create_sketch_bridge_curve(
                    edit.sketch,
                    first,
                    second,
                    construction,
                    ids,
                )?;
                Ok::<(), String>(())
            })
            .map(|_| ())
            .map_err(|cause| cause.to_string())
    }
}

enum BridgePickOutcome {
    Ignored,
    AcceptedFirst,
    Committed,
}
