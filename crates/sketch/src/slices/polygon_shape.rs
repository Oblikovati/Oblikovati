// SPDX-License-Identifier: GPL-2.0-only
//! What the panel of Polygon shows, and the numbers of sides that a polygon can have (#4430).

use super::{SketchToolKind, SketchToolSlice, tool_recipe::SketchToolRecipe};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use std::{cmp::Ordering, collections::BTreeMap, ops::RangeInclusive};

/// The sides of a polygon.
pub(super) const SIDE_RANGE: RangeInclusive<i64> = 3..=120;
pub(super) const SIDES: &str = "sides";
pub(super) const CIRCUMSCRIBED: &str = "circumscribed";
/// The size point is a corner, or it is the middle of a side.
const MODES: [&str; 2] = ["Inscribed", "Circumscribed"];

impl SketchToolSlice {
    /// `Less` when a polygon needs more sides than `values` has, and `Greater` when it needs fewer;
    /// `None` for a good number and for the other tools. A text that is no whole number has too few
    /// sides.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let polygon = SketchToolSlice::new(SketchToolKind::Polygon);
    /// let values = [("sides".to_owned(), PanelValue::Text("121".into()))];
    /// let refusal = polygon.polygon_refusal(&values.into());
    /// assert_eq!(refusal, Some(std::cmp::Ordering::Greater));
    /// ```
    pub fn polygon_refusal(&self, values: &BTreeMap<String, PanelValue>) -> Option<Ordering> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        if self.kind() != SketchToolKind::Polygon || recipe.count(SIDES, SIDE_RANGE).is_ok() {
            return None;
        }
        let sides = recipe.text(SIDES).parse::<f64>();
        Some(match sides {
            Ok(sides) if sides > *SIDE_RANGE.end() as f64 => Ordering::Greater,
            _ => Ordering::Less,
        })
    }
}

/// The refusal of a number of sides from the command line, which has no red text for it.
pub(super) fn wrong_sides(recipe: &SketchToolRecipe, id: &str, value: f64) -> Option<String> {
    let is_sides = recipe.kind == SketchToolKind::Polygon && id == SIDES;
    let is_good = SIDE_RANGE
        .map(|sides| sides as f64)
        .any(|sides| sides == value);
    (is_sides && !is_good)
        .then(|| format!("expected polygon sides as a whole number in {SIDE_RANGE:?}, got {value}"))
}

/// The two modes as a row of icons.
pub(super) fn mode_choice(recipe: &SketchToolRecipe) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: CIRCUMSCRIBED.into(),
        label: "Mode".into(),
        options: MODES.map(str::to_owned).into(),
        selected: MODES[usize::from(recipe.circumscribed)].into(),
        radio: true,
    }
}

/// The state of the switch for the mode `name`.
pub(super) fn is_circumscribed(name: &str) -> bool {
    name == MODES[1]
}

/// The pointer gives the size of a polygon. The panel shows a size only after the user typed it.
pub(super) fn hides_field(recipe: &SketchToolRecipe, id: &str) -> bool {
    recipe.kind == SketchToolKind::Polygon && id == "primary" && recipe.text(id).is_empty()
}

#[cfg(test)]
#[path = "polygon_shape_tests.rs"]
mod tests;
