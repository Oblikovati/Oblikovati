// SPDX-License-Identifier: GPL-2.0-only
//! Commit of the panel of a 3D dimension. The sketch decides what the dimension measures (#4453).

use super::{
    DesktopRuntime,
    sketch3d_panels_commit::{commit_text, encode_wire_cmd},
    sketch3d_panels_helpers::{Sketch3DPicks, picked_entity_ids},
};
use oblikovati_api::wire::METHOD_SKETCH3_D_ADD_DIMENSION;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_spatial_dimension(
        &mut self,
        panel: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
    ) -> Result<String, String> {
        let kind = Sketch3DPanelKind::Dimension;
        let entities = picked_entity_ids(picks.for_selector("entities"), kind.title(), 1)?;
        let document = self.workspace.active_document();
        let part = document.and_then(|document| document.as_part());
        let part = part.ok_or("General Dimension: expected an active part document")?;
        let sketches = part.document().sketches();
        let mut request = sketches.spatial_dimension_request(panel, entities);
        let label = format!("Commit {}", kind.title());
        let replies = self
            .workspace
            .commit_sketch3d_batch(&label, false, |sketch| {
                request.sketch_index = sketch;
                let command = encode_wire_cmd(METHOD_SKETCH3_D_ADD_DIMENSION, &request);
                command
                    .map(|command| vec![command])
                    .map_err(WorkspaceError::Invalid)
            });
        let replies = replies.map_err(|cause| cause.to_string())?;
        Ok(commit_text(kind, &replies))
    }
}
