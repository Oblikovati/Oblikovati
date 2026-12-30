// SPDX-License-Identifier: GPL-2.0-only
//! The editor of an equation curve that is in the sketch, and what its panel can show in addition:
//! the units of the equations, and the place of the curve (#4430).

use super::{FIRST, FORM, FORMS, MAXIMUM, MINIMUM, SECOND, SYSTEM, SYSTEMS, input, is_equation};
use crate::{
    sketch::{
        Sketch2D, SketchEntityId, SketchEquationCoordinateSystem, SketchEquationCurve2D,
        SketchEquationRepresentation, equation_texts,
    },
    slices::{SketchToolKind, SketchToolSlice, tool_recipe::SketchToolRecipe, transform_stage},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// The identity of the curve that the user edits; empty for a new curve.
const EDITED: &str = "curve";
const UNITS: &str = "units";
const PLACE: &str = "transform";
/// The place of the curve in the panel. The user only sees it.
const PLACE_TEXTS: [(&str, &str); 3] =
    [("place_x", "X"), ("place_y", "Y"), ("rotation", "Rotation")];

/// True for a value that the panel does not show as a field.
pub(in crate::slices) fn has_state(kind: SketchToolKind, id: &str) -> bool {
    kind == SketchToolKind::EquationCurve && id == EDITED
}

/// True for a switch of the panel of Equation Curve.
pub(in crate::slices) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    kind == SketchToolKind::EquationCurve && matches!(id, UNITS | PLACE)
}

/// The panel shows the text of the user again when the user changes an equation.
pub(super) fn hide_units(recipe: &mut SketchToolRecipe, id: &str) {
    if is_equation(recipe) && id != EDITED {
        transform_stage::switch(recipe, UNITS, false);
    }
}

fn is_on(recipe: &SketchToolRecipe, id: &str) -> bool {
    transform_stage::is_on(recipe, id)
}

pub(super) fn view_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let switch = |id: &str, label: &str| PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked: is_on(recipe, id),
    };
    let place = PLACE_TEXTS.map(|(id, label)| PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: String::new(),
        required: false,
    });
    let place = place.into_iter().filter(|_| is_on(recipe, PLACE));
    let switches = [switch(UNITS, "Show units"), switch(PLACE, "Show transform")];
    switches.into_iter().chain(place).collect()
}

pub(super) fn edited_curve(
    recipe: &SketchToolRecipe,
) -> Result<Option<SketchEntityId>, DomainError> {
    let raw = recipe.text(EDITED);
    (!raw.is_empty()).then(|| recipe.entity_id(raw)).transpose()
}

impl SketchToolSlice {
    /// The values with which Equation Curve edits the curve `id`; `None` for other geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolSlice};
    /// assert!(SketchToolSlice::equation_curve_values(&Sketch2D::default(), 4).is_none());
    /// ```
    pub fn equation_curve_values(sketch: &Sketch2D, id: u64) -> Option<Vec<(String, PanelValue)>> {
        let curve = sketch.equation_curve(SketchEntityId(id)).ok()?;
        let id = id.to_string();
        let second = curve.expr_b.as_deref().unwrap_or("0");
        let texts = [
            (FIRST, curve.expr_a.as_str()),
            (SECOND, second),
            (MINIMUM, &curve.min_expr),
            (MAXIMUM, &curve.max_expr),
            (EDITED, &id),
        ];
        // The form comes first, because a new form starts with new equations.
        let choices = form_of(curve).map(|(id, name)| (id.into(), PanelValue::Choice(name.into())));
        let texts = texts.map(|(id, text)| (id.into(), PanelValue::Text(text.into())));
        Some(choices.into_iter().chain(texts).collect())
    }

    /// True when `values` are of an equation curve that is in the sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchToolSlice;
    /// assert!(!SketchToolSlice::edits_equation_curve(&Default::default()));
    /// ```
    pub fn edits_equation_curve(values: &BTreeMap<String, PanelValue>) -> bool {
        matches!(values.get(EDITED), Some(PanelValue::Text(id)) if !id.is_empty())
    }

    /// The texts that the panel of Equation Curve shows for its fields in place of their values:
    /// the equations with their units, and the place of the curve in `sketch`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let tool = SketchToolSlice::new(SketchToolKind::EquationCurve);
    /// let texts = tool.equation_panel_texts(&Default::default(), &Sketch2D::default(), &sheet);
    /// assert!(texts.is_empty());
    /// ```
    pub fn equation_panel_texts(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> Vec<(&'static str, String)> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let mut texts = Vec::new();
        if is_equation(&recipe) && is_on(&recipe, UNITS) {
            let found = equation_texts(&input(&recipe), parameters).into_iter();
            let fields = [FIRST, SECOND, MINIMUM, MAXIMUM].into_iter().zip(found);
            texts.extend(fields.filter_map(|(id, text)| Some((id, text?))));
        }
        if is_equation(&recipe) && is_on(&recipe, PLACE) {
            texts.extend(place_texts(&recipe, sketch, parameters));
        }
        texts
    }
}

/// The choices of the panel for the form of `curve`.
fn form_of(curve: &SketchEquationCurve2D) -> [(&'static str, &'static str); 2] {
    let explicit = curve.representation == SketchEquationRepresentation::Explicit;
    let polar = curve.coordinate_system == SketchEquationCoordinateSystem::Polar;
    [
        (FORM, FORMS[usize::from(explicit)]),
        (SYSTEM, SYSTEMS[usize::from(polar)]),
    ]
}

/// The place of the edited curve. A new curve is at the origin.
fn place_texts(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    parameters: &ParameterSheet,
) -> [(&'static str, String); 3] {
    let edited = edited_curve(recipe).ok().flatten();
    let curve = edited.and_then(|id| sketch.equation_curve(id).ok());
    let (offset, turn) = curve.map_or(([0.0; 2], 0.0), |it| (it.offset, it.rotation_deg));
    let units = parameters.units();
    let length = |size: f64| {
        let shown = units.to_preferred(Quantity::new(size, Dimension::Length));
        format!("{shown:.3} {}", units.preferred_name(Dimension::Length))
    };
    let [x, y, rotation] = PLACE_TEXTS.map(|(id, _)| id);
    [
        (x, length(offset[0])),
        (y, length(offset[1])),
        (rotation, format!("{turn:.2} deg")),
    ]
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
