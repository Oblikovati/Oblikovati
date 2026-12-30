// SPDX-License-Identifier: GPL-2.0-only
//! The work feature of the open panel in the view, before OK (#4432).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

/// The reference of a work feature, and its corners, its ends, or its position.
type Shape = (String, Vec<[f64; 3]>);

/// All that can change the shapes of the preview.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct DatumPanelKey {
    document: (DocumentId, u64),
    command: String,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
}

/// The last preview. A cross has a constant size on the screen, thus the overlay changes with each
/// zoom step, and the part must not be evaluated again for that.
#[derive(Default)]
pub(super) struct DatumPreviewState {
    made: Option<(DatumPanelKey, Vec<Shape>)>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `None` when no panel of a work feature is open.
    pub(super) fn datum_panel_key(&self) -> Option<DatumPanelKey> {
        if !self.workspace.panel_makes_datum() {
            return None;
        }
        let tool = self.workspace.repl().active_tool()?;
        let document = self.workspace.active_document()?;
        Some(DatumPanelKey {
            document: (document.id(), document.generation()),
            command: tool.command_id().to_owned(),
            mode: tool.launch_mode(),
            values: tool.commit_values(),
        })
    }

    /// The shapes for `key`. Inputs that make no work feature give none, and the status bar tells
    /// the reason.
    pub(super) fn previewed_datums(&mut self, key: &DatumPanelKey) -> Vec<Shape> {
        if let Some((made_for, shapes)) = &self.frame.datum_preview.made
            && made_for == key
        {
            return shapes.clone();
        }
        let shapes = self.workspace.datum_preview().unwrap_or_else(|cause| {
            self.status_message = format!("No preview: {cause}");
            Vec::new()
        });
        self.frame.datum_preview.made = Some((key.clone(), shapes.clone()));
        shapes
    }
}
