// SPDX-License-Identifier: GPL-2.0-only
//! What the active sketch tool needs from the user now (#4430).

use crate::{
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, tool_of},
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{Sketch2D, SketchToolSlice};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The places of the picks of the active sketch tool, in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_tool_places().is_empty());
    /// ```
    pub fn sketch_tool_places(&self) -> Vec<[f64; 2]> {
        let places = self.with_active_tool(|tool, values, (sketch, parameters)| {
            tool.picked_places(values, sketch, parameters)
        });
        places.unwrap_or_default()
    }

    /// The field of the active sketch tool with a value that the tool cannot use.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.refused_sketch_tool_field(), None);
    /// ```
    pub fn refused_sketch_tool_field(&self) -> Option<&'static str> {
        self.with_active_tool(|tool, values, (_, parameters)| {
            tool.refused_field(values, parameters)
        })?
    }

    /// The reason why the active sketch tool cannot use the units of its value.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_tool_units_conflict(), None);
    /// ```
    pub fn sketch_tool_units_conflict(&self) -> Option<String> {
        self.with_active_tool(|tool, values, (_, parameters)| {
            tool.units_conflict(values, parameters)
        })?
    }

    /// The value field of the active sketch tool, and the result of its expression.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_tool_value_text(), None);
    /// ```
    pub fn sketch_tool_value_text(&self) -> Option<(&'static str, String)> {
        self.with_active_tool(|tool, values, (_, parameters)| tool.value_text(values, parameters))?
    }

    /// The values with which Equation Curve edits the curve `id` of the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.equation_curve_values(4).is_none());
    /// ```
    pub fn equation_curve_values(&self, id: u64) -> Option<Vec<(String, PanelValue)>> {
        SketchToolSlice::equation_curve_values(self.edited_geometry()?, id)
    }

    /// The texts that the panel of Equation Curve shows in place of the values of its fields; see
    /// [`SketchToolSlice::equation_panel_texts`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.equation_panel_texts().is_empty());
    /// ```
    pub fn equation_panel_texts(&self) -> Vec<(&'static str, String)> {
        let texts = self.with_active_tool(|tool, values, (sketch, parameters)| {
            tool.equation_panel_texts(values, sketch, parameters)
        });
        texts.unwrap_or_default()
    }

    /// `Less` when Polygon has too few sides and `Greater` when it has too many; `None` for a good
    /// number and for the other tools.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.polygon_refusal().is_none());
    /// ```
    pub fn polygon_refusal(&self) -> Option<std::cmp::Ordering> {
        self.with_active_tool(|tool, values, _| tool.polygon_refusal(values))?
    }

    /// What the active sketch tool asks before it can change its geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_tool_question().is_none());
    /// ```
    pub fn sketch_tool_question(&self) -> Option<[&'static str; 2]> {
        self.with_active_tool(|tool, values, (sketch, _)| tool.transform_question(values, sketch))?
    }

    /// The curves of the open sketch that the preview of the active tool stands for.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.replaced_tool_sources().is_empty());
    /// ```
    pub fn replaced_tool_sources(&self) -> Vec<u64> {
        let sources =
            self.with_active_tool(|tool, values, (_, sheet)| tool.replaced_sources(values, sheet));
        sources.unwrap_or_default()
    }

    pub(crate) fn with_active_tool<R>(
        &self,
        read: impl FnOnce(&SketchToolSlice, &PanelValues, (&Sketch2D, &ParameterSheet)) -> R,
    ) -> Option<R> {
        let active = self.state.repl.active_tool()?;
        let tool = tool_of(active.command_id())?;
        let part = self.state.require_part(self.state.active_document_id()?);
        let parameters = part.ok()?.document().parameters();
        let geometry = (self.edited_geometry()?, parameters);
        Some(read(&tool, &active.commit_values(), geometry))
    }

    /// True when `refusal` tells that a relation or a dimension stopped a rotation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::<MemoryDocumentFiles>::is_held_rotation("no open sketch"));
    /// ```
    pub fn is_held_rotation(refusal: &str) -> bool {
        SketchToolSlice::is_held_rotation(refusal)
    }

    /// True when `refusal` tells that a relation or a dimension stopped a stretch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::<MemoryDocumentFiles>::is_held_stretch("no open sketch"));
    /// ```
    pub fn is_held_stretch(refusal: &str) -> bool {
        SketchToolSlice::is_held_stretch(refusal)
    }
}
