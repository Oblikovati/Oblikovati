// SPDX-License-Identifier: GPL-2.0-only
//! Commit of the panel of a 3D dimension. The sketch decides what the dimension measures (#4453).

use super::{
    DesktopRuntime,
    sketch3d_panels_commit::{commit_text, encode_wire_cmd},
    sketch3d_panels_helpers::{Sketch3DPicks, picked_entity_ids},
};
use oblikovati_api::wire::{AddSketch3DDimensionArgs, METHOD_SKETCH3_D_ADD_DIMENSION};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

fn add_dimension(
    sketch_index: i64,
    request: AddSketch3DDimensionArgs,
) -> Result<Vec<(String, Vec<u8>)>, WorkspaceError> {
    let request = AddSketch3DDimensionArgs {
        sketch_index,
        ..request
    };
    let command = encode_wire_cmd(METHOD_SKETCH3_D_ADD_DIMENSION, &request);
    Ok(vec![command.map_err(WorkspaceError::Invalid)?])
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_spatial_dimension(
        &mut self,
        panel: &PropertyPanelSpec,
        picks: &Sketch3DPicks<'_>,
    ) -> Result<String, String> {
        let kind = Sketch3DPanelKind::Dimension;
        let entities = picked_entity_ids(picks.for_selector("entities"), kind.title(), 1)?;
        let request = self.spatial_dimension_request(panel, entities)?;
        let label = format!("Commit {}", kind.title());
        let build = |sketch| add_dimension(sketch, request);
        let replies = self.workspace.commit_sketch3d_batch(&label, false, build);
        let replies = replies.map_err(|cause| cause.to_string())?;
        Ok(commit_text(kind, &replies))
    }

    fn spatial_dimension_request(
        &self,
        panel: &PropertyPanelSpec,
        entities: Vec<u64>,
    ) -> Result<AddSketch3DDimensionArgs, String> {
        let document = self.workspace.active_document();
        let part = document.and_then(|document| document.as_part());
        let part = part.ok_or("General Dimension: expected an active part document")?;
        let sketches = part.document().sketches();
        Ok(sketches.spatial_dimension_request(panel, entities))
    }
}
