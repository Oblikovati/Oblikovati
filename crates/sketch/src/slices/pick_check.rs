// SPDX-License-Identifier: GPL-2.0-only
//! What the host asks a drawing tool about the position of the pointer (#4430).

use super::{
    SketchToolKind, SketchToolSlice,
    click_preview::{picked_entity, recipe_after},
    equation_shape::equation_check,
    pattern_stage::is_pattern,
    status_sizes::{STATUS_SIZES, status_sizes},
    tool_fields::fields_for,
    tool_panel::blends_corner,
    tool_recipe::SketchToolRecipe,
    tool_steps::{check_pick, shown_sizes},
    transform_stage::selection_ended,
};
use crate::sketch::Sketch2D;
use oblikovati_command_core::{PanelValue, SketchPickCheck, ToolPick};
use oblikovati_foundation::{Dimension, DomainError};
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
        if self.kind() == SketchToolKind::SplineInsertPoint && !picks_spline(pick, sketch) {
            return SketchPickCheck::DrawsNothing;
        }
        // The pattern decides from the place of the click: the copies of an edited pattern are
        // still in the sketch, but they are no picks.
        if is_pattern(self.kind()) {
            return SketchPickCheck::Fits;
        }
        let before = SketchToolRecipe::from_values(self.kind(), values);
        let after = || recipe_after(self.kind(), values, pick);
        equation_check(&before, parameters)
            .unwrap_or_else(|| check_pick(&before, &after(), sketch, parameters))
    }

    /// True when the next click is a position, thus a sketch point is better than a curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let takes = |kind| SketchToolSlice::new(kind).takes_positions(&Default::default());
    /// assert!(takes(SketchToolKind::Line) && !takes(SketchToolKind::Rotate));
    /// ```
    pub fn takes_positions(&self, values: &BTreeMap<String, PanelValue>) -> bool {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        // A corner point gives Fillet and Chamfer both of its curves, and Stretch can move only the
        // end of a line (stretch-09).
        self.draws_geometry()
            || selection_ended(&recipe)
            || blends_corner(self.kind())
            || self.kind() == SketchToolKind::Stretch
    }

    /// The places of the picks of the tool, in centimeters. A refused pick gives no places.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let values = [("points".to_owned(), PanelValue::Selection(vec!["1 cm,2 cm".into()]))].into();
    /// let copy = SketchToolSlice::new(SketchToolKind::Copy);
    /// assert_eq!(copy.picked_places(&values, &Sketch2D::default(), &sheet), [[1.0, 2.0]]);
    /// ```
    pub fn picked_places(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> Vec<[f64; 2]> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let points = recipe.resolve_points(sketch, parameters);
        let points = points.unwrap_or_default().into_iter();
        points.map(|point| point.at).collect()
    }

    /// The unit that a number without a unit has in the length or angle `field`; `None` for a
    /// count, a text, or an unknown field.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let circle = SketchToolSlice::new(SketchToolKind::Circle);
    /// assert_eq!(circle.unit_of_field("primary", &sheet), Some("mm"));
    /// ```
    pub fn unit_of_field(&self, field: &str, parameters: &ParameterSheet) -> Option<&'static str> {
        let field = fields_for(self.kind()).iter().find(|it| it.id == field)?;
        let has_unit = matches!(field.dimension, Dimension::Length | Dimension::Angle);
        has_unit.then(|| parameters.units().preferred_name(field.dimension))
    }

    /// The sizes that a click at `pick` gives, as text for the fields with these identities, and
    /// the text for the status line under the name `status`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{PanelValue, ToolPick};
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let values = [("points".to_owned(), PanelValue::Selection(vec!["0,0".into()]))].into();
    /// let circle = SketchToolSlice::new(SketchToolKind::Circle);
    /// let sizes = circle.sizes_at(&values, &ToolPick::Point2D([0.5, 0.0]), &Sketch2D::default(), &sheet);
    /// assert_eq!(sizes.unwrap()[0], ("primary", "10.000 mm".to_owned()));
    /// ```
    pub fn sizes_at(
        &self,
        values: &BTreeMap<String, PanelValue>,
        pick: &ToolPick,
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> Result<Vec<(&'static str, String)>, DomainError> {
        let after = recipe_after(self.kind(), values, pick);
        let mut sizes = shown_sizes(&after, sketch, parameters)?;
        let status = status_sizes(&after, sketch, parameters)?;
        sizes.extend(status.map(|text| (STATUS_SIZES, text)));
        Ok(sizes)
    }
}

fn picks_spline(pick: &ToolPick, sketch: &Sketch2D) -> bool {
    let ToolPick::Entity { id, .. } = pick else {
        return false;
    };
    picked_entity(id).is_some_and(|entity| sketch.spline(entity).is_ok())
}
