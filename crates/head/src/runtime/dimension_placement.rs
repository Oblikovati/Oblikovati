// SPDX-License-Identifier: GPL-2.0-only
//! The value editor of a dimension that the user placed with a click (#4430).

use super::DesktopRuntime;
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_gui::GuiDimensionValueRequest;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The newest dimension of the open sketch; its constraint has the highest number.
    pub(super) fn newest_dimension(&self) -> Option<&SketchDimensionLabel> {
        let open = self.active_sketch_index();
        let open = open.and_then(|index| u64::try_from(index).ok())?;
        let labels = self.frame.annotations.iter().filter_map(|row| match row {
            SketchAnnotation::Dimension(label) if label.sketch == open => Some(label.as_ref()),
            _ => None,
        });
        labels.max_by_key(|label| label.constraint)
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
}
