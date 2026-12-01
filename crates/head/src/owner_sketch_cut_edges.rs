// SPDX-License-Identifier: GPL-2.0-only
//! Immediate 2D Sketch Project Cut Edges, no-output diagnostic, and associative sync.
use super::super::super::*;
use oblikovati_gui::GuiCutEdgesDiagnostic;
use oblikovati_martensite::{CertifiedNamedSolidEvaluator, PrismResolutionPolicy};
use oblikovati_model::{
    document_sketch::CutEdgeCurve2D,
    feature::FeatureId,
    history::{DocumentSnapshot, SnapshotReplay},
    identity::DocumentGuid,
    sketch::SketchPlane,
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
    pub(in crate::owner) fn invoke_project_cut_edges(&mut self) -> Result<bool, String> {
        let (edit, _) = self.capture_sketch_tool_context()?;
        self.require_project_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.projection_flyout_open = false;
        self.sketch_memory.cut_edges_diagnostic = None;

        let (sketch_name, curves) =
            self.collect_visible_cut_edges(edit.document, edit.sketch, edit.plane)?;
        if curves.is_empty() {
            self.sketch_memory.cut_edges_diagnostic = Some(GuiCutEdgesDiagnostic {
                title: "Failed to project cut edges".into(),
                summary: format!("Problems while building {sketch_name}"),
                detail: "Project Cut Edges did not produce any output geometry.".into(),
                expanded: false,
            });
            return Ok(true);
        }
        let created = self
            .files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Project Cut Edges", |snapshot, ids| {
                snapshot.project_cut_edges_into_sketch(edit.sketch, &curves, ids)
            })
            .map_err(|cause| cause.to_string())?;
        if created.is_empty() {
            self.sketch_memory.cut_edges_diagnostic = Some(GuiCutEdgesDiagnostic {
                title: "Failed to project cut edges".into(),
                summary: format!("Problems while building {sketch_name}"),
                detail: "Project Cut Edges did not produce any output geometry.".into(),
                expanded: false,
            });
            return Ok(true);
        }
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    pub(in crate::owner) fn open_projection_flyout(&mut self) -> Result<bool, String> {
        let (edit, _) = self.capture_sketch_tool_context()?;
        self.require_project_transaction_clear(edit.document)?;
        self.sketch_memory.projection_flyout_open = true;
        Ok(true)
    }

    pub(in crate::owner) fn close_projection_flyout(&mut self) -> Result<bool, String> {
        if !self.sketch_memory.projection_flyout_open {
            return Ok(false);
        }
        self.sketch_memory.projection_flyout_open = false;
        Ok(true)
    }

    pub(in crate::owner) fn toggle_cut_edges_diagnostic_details(&mut self) -> Result<bool, String> {
        let Some(diag) = self.sketch_memory.cut_edges_diagnostic.as_mut() else {
            return Ok(false);
        };
        diag.expanded = !diag.expanded;
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_constraints_shown(&self, document: u64) -> bool {
        let Some(edit) = self.active_sketch_edit() else {
            return false;
        };
        self.files
            .workspace()
            .session(document)
            .ok()
            .and_then(|s| {
                s.snapshot()
                    .sketches
                    .get(edit.sketch)
                    .ok()
                    .map(|sk| sk.constraints_shown())
            })
            .unwrap_or(false)
    }

    pub(in crate::owner) fn dismiss_cut_edges_diagnostic(&mut self) -> Result<bool, String> {
        if self.sketch_memory.cut_edges_diagnostic.take().is_none() {
            return Ok(false);
        }
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    pub(in crate::owner) fn sketch_cut_edges_ready_key(
        &mut self,
        event: oblikovati_viewport::ViewportEvent,
    ) -> Result<bool, String> {
        use oblikovati_viewport::{
            ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers, ViewportPhysicalKey,
        };
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            })
        ) && self.sketch_memory.projection_flyout_open
        {
            self.sketch_memory.projection_flyout_open = false;
            return Ok(true);
        }
        if let ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::F7,
            pressed: true,
            modifiers,
            ..
        }) = event
            && modifiers == ViewportModifiers::default()
            && self.active_sketch_edit().is_some()
        {
            return self.view_visibility_command(
                oblikovati_gui::GuiViewVisibilityAction::ToggleSliceGraphics,
            );
        }
        Ok(false)
    }

    fn collect_visible_cut_edges(
        &self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        plane: SketchPlane,
    ) -> Result<(String, Vec<(FeatureId, CutEdgeCurve2D)>), String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let sketch_name = session
            .snapshot()
            .sketches
            .get(sketch)
            .map(|sk| sk.name().to_string())
            .unwrap_or_else(|_| "Sketch".into());
        let Ok(current) = self.part_scenes.current(session) else {
            return Ok((sketch_name, Vec::new()));
        };
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let mut curves = Vec::new();
        for (feature, body) in current.ordered_body_outputs() {
            if body.is_surface() {
                continue;
            }
            let raw_key = body.body_reference_key(session.history(), guid)?;
            let body_key = body_reference_hex(raw_key);
            if !session.body_visible(&body_key) {
                continue;
            }
            for curve in body.section_curves_on_plane(session.history(), guid, plane)? {
                curves.push((feature, curve));
            }
        }
        Ok((sketch_name, curves))
    }

    pub(in crate::owner) fn commit_extrusion_edit_with_cut_edges(
        &mut self,
        document: u64,
        feature: FeatureId,
        edit: &oblikovati_api::wire::EditFeatureArgs,
        taper: Option<&str>,
    ) -> Result<(), String> {
        let has_cut_edges = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .has_cut_edge_projections();
        if taper.is_none() && !has_cut_edges {
            oblikovati_api::client::Client::new(self.document_host())
                .features()
                .edit(edit)
                .map_err(|cause| cause.to_string())?;
            return Ok(());
        }
        let guid = self
            .files
            .workspace()
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let policy = crate::part_scene::resolution_policy::desktop_policy();
        oblikovati_automation::edit_part_with_checkpoints(
            &mut self.files,
            &mut self.part_scenes,
            document,
            "Edit Extrusion",
            |snapshot, _| {
                oblikovati_automation::apply_feature_extrusion_edit(snapshot, edit, taper)?;
                sync_cut_edge_projections_in_snapshot(snapshot, guid, policy)
                    .map_err(oblikovati_api::Error)?;
                Ok(feature)
            },
        )
        .map_err(|cause| cause.to_string())?;
        Ok(())
    }
}

/// Re-evaluate current solid bodies in `snapshot` and synchronize any associative `CutEdge` sketches.
pub(in crate::owner) fn sync_cut_edge_projections_in_snapshot(
    snapshot: &mut DocumentSnapshot,
    document: DocumentGuid,
    policy: PrismResolutionPolicy,
) -> Result<bool, String> {
    if !snapshot.has_cut_edge_projections() {
        return Ok(false);
    }
    let replay = SnapshotReplay::new(snapshot).map_err(|cause| cause.to_string())?;
    let mut backend = CertifiedNamedSolidEvaluator::with_policy(replay.history(), document, policy);
    let eval = snapshot
        .evaluate_part_features(&mut backend)
        .map_err(|cause| cause.to_string())?;
    let bodies: Vec<(FeatureId, oblikovati_martensite::NamedSolid)> = eval
        .ordered_body_outputs()
        .filter(|(_, body)| !body.is_surface())
        .map(|(feature, body)| (feature, body.clone()))
        .collect();
    snapshot.sync_cut_edge_projections(|_, _, plane| {
        let mut curves = Vec::new();
        for (feature, body) in &bodies {
            for curve in body.section_curves_on_plane(replay.history(), document, plane)? {
                curves.push((*feature, curve));
            }
        }
        Ok(curves)
    })
}

fn body_reference_hex(key: &[u8]) -> String {
    let mut text = String::with_capacity(key.len() * 2);
    for byte in key {
        use std::fmt::Write as _;
        let _ = write!(&mut text, "{byte:02x}");
    }
    text
}
