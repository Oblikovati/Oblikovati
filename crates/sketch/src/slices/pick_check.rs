// SPDX-License-Identifier: GPL-2.0-only
//! What the host asks a drawing tool about the position of the pointer (#4430).

use super::{
    SketchToolSlice,
    click_preview::recipe_after,
    tool_recipe::SketchToolRecipe,
    tool_steps::{check_pick, shown_sizes},
};
use crate::sketch::Sketch2D;
use oblikovati_command_core::{PanelValue, SketchPickCheck, ToolPick};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

impl SketchToolSlice {
    /// Look at a pick before the tool takes it. A pick that gives a size of zero stops the step,
    /// and the picks that the tool has stay.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{PanelValue, SketchPickCheck, ToolPick};
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let values = [("points".to_owned(), PanelValue::Selection(vec!["1 cm,1 cm".into()]))].into();
    /// let rectangle = SketchToolSlice::new(SketchToolKind::Rectangle);
    /// let same_place = ToolPick::Point2D([1.0, 1.0]);
    /// let check = rectangle.check_pick(&values, &same_place, &Sketch2D::default(), &sheet);
    /// assert_eq!(check, SketchPickCheck::Refused { field: None, reason: None });
    /// ```
    pub fn check_pick(
        &self,
        values: &BTreeMap<String, PanelValue>,
        pick: &ToolPick,
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> SketchPickCheck {
        let before = SketchToolRecipe::from_values(self.kind(), values);
        let after = recipe_after(self.kind(), values, pick);
        check_pick(&before, &after, sketch, parameters)
    }

    /// The sizes that a click at `pick` gives, as text for the fields with these identities.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{PanelValue, ToolPick};
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let values = [("points".to_owned(), PanelValue::Selection(vec!["0,0".into()]))].into();
    /// let circle = SketchToolSlice::new(SketchToolKind::Circle);
    /// let sizes = circle.sizes_at(&values, &ToolPick::Point2D([0.5, 0.0]), &Sketch2D::default(), &sheet);
    /// assert_eq!(sizes.unwrap(), [("primary", "5.000 mm".to_owned())]);
    /// ```
    pub fn sizes_at(
        &self,
        values: &BTreeMap<String, PanelValue>,
        pick: &ToolPick,
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> Result<Vec<(&'static str, String)>, DomainError> {
        let after = recipe_after(self.kind(), values, pick);
        shown_sizes(&after, sketch, parameters)
    }
}
