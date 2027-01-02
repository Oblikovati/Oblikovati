// SPDX-License-Identifier: GPL-2.0-only
//! The value editor of a dimension that the user placed with a click (#4430).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelValue, SketchAnnotation, SketchDimensionLabel};
use oblikovati_gui::GuiDimensionValueRequest;
use oblikovati_viewport::ViewportPlaneFrame;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The newest dimension of the open sketch; its constraint has the highest number.
    pub(super) fn newest_dimension(&self) -> Option<&SketchDimensionLabel> {
        let open = self.active_sketch()?.0;
        let labels = self.frame.annotations.iter().filter_map(|row| match row {
            SketchAnnotation::Dimension(label) if label.sketch == open => Some(label.as_ref()),
            _ => None,
        });
        labels.max_by_key(|label| label.constraint)
    }

    /// The dimension that a click at the cursor would place, while the Dimension tool waits for it.
    pub(super) fn dimension_under_cursor(&self) -> Option<SketchDimensionLabel> {
        let cursor = self.cursor_over_model()?;
        let plane = self.known_sketch_plane()?;
        let place = self.sketch_plane_point(plane, cursor).ok()?;
        let label = self.workspace.dimension_preview(place)?;
        label_in_model(plane, label)
    }

    /// Open the value editor when the click made a driving dimension after `before` and the
    /// settings of the document ask for it.
    pub(super) fn edit_placed_dimension(&mut self, before: Option<u64>) {
        let settings = self.active_sketch_settings();
        if !settings.is_some_and(|settings| settings.edit_dimensions_when_created) {
            return;
        }
        let placed = self.newest_dimension();
        let placed = placed.filter(|label| !label.driven && Some(label.constraint) > before);
        let Some((sketch, constraint)) = placed.map(|label| (label.sketch, label.constraint))
        else {
            return;
        };
        let last = self.frame.dimension_value_request;
        self.frame.dimension_value_request = Some(GuiDimensionValueRequest {
            serial: last.map_or(1, |last| last.serial + 1),
            sketch,
            constraint,
        });
    }

    /// Escape in General Dimension dismisses a post-edit stage or a single-point
    /// selection label before exiting the tool.
    pub(super) fn cancel_dimension_stage(&mut self) -> bool {
        if !self.dimension_tool_is_active() {
            self.frame.dimension_edit_stage = false;
            return false;
        }
        if self.frame.dimension_edit_stage {
            self.frame.dimension_edit_stage = false;
            self.show_sketch_tool_panel();
            return true;
        }
        if self.has_dimension_point_pick_label() {
            self.frame.sketch_pick = None;
            let _ = self
                .workspace
                .edit_active_tool_field("entities", PanelValue::Selection(Vec::new()));
            self.show_sketch_tool_panel();
            return true;
        }
        false
    }

    fn has_dimension_point_pick_label(&self) -> bool {
        if !self.has_shown_sketch_pick() {
            return false;
        }
        let picks = self.sketch_picks("entities");
        let [only] = picks.as_slice() else {
            return false;
        };
        let Some(id) = only
            .split('@')
            .next()
            .and_then(|raw| raw.parse::<u64>().ok())
        else {
            return false;
        };
        self.workspace.sketch_entity_is_point(id)
    }
}

/// A label of a sketch at its place in the model.
pub(super) fn label_in_model(
    plane: ViewportPlaneFrame,
    label: SketchDimensionLabel,
) -> Option<SketchDimensionLabel> {
    let to_model = |[x, y, _]: [f64; 3]| plane.to_model([x, y]).ok();
    let segment = |ends: Option<[[f64; 3]; 2]>| {
        let [from, to] = ends?;
        Some([to_model(from)?, to_model(to)?])
    };
    Some(SketchDimensionLabel {
        at: to_model(label.at)?,
        line: segment(label.line),
        bend: label.bend.iter().filter_map(|at| to_model(*at)).collect(),
        witnesses: segment(label.witnesses),
        ..label
    })
}
