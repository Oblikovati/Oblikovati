// SPDX-License-Identifier: GPL-2.0-only
//! The points that the user types on the command line for a selector of a part tool (#4405).

use super::PartInteractiveTool;
use crate::{
    features::panel_input::{point_of_text, point_text},
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3::dist,
};
use oblikovati_command_core::{CommandCoord, PanelValue, ToolStepOutcome};
use oblikovati_foundation::Dimension;

const EDIT_POINT_CURVE: &str = "Surface.EditPointCurve";

/// The selectors that take a place without an entity: (command, field). Each other selector for
/// vertices makes a link to an entity, or changes the entity, thus it needs one.
const FREE_POINTS: &[(&str, &str)] = &[
    ("Surface.CvCurve", "points"),
    (EDIT_POINT_CURVE, "points"),
    ("Surface.KeypointCurve", "points"),
    // The pointer gives it when the user types the radius of an arc.
    ("Surface.KeypointCurve", "side"),
    ("Surface.Primitive", "position"),
    ("Surface.Deform", "axisOrigin"),
    ("Freeform.Face", "corners"),
    ("Work.UCS", "origin"),
    ("Work.UCS", "x_point"),
    ("Work.UCS", "y_point"),
];

impl PartInteractiveTool {
    /// Take typed coordinates, which are in the length unit of the document.
    pub(super) fn type_point(&mut self, typed: &CommandCoord) -> ToolStepOutcome {
        let units = self.parameters.units();
        let numbers = [typed.x, typed.y, typed.z];
        let step = numbers.map(|it| units.from_preferred(it, Dimension::Length).value);
        let Some(field) = self.free_point_field() else {
            return self.refuse_point(&numbers);
        };
        if !typed.relative {
            return self.record_point(field, step);
        }
        let Some(start) = self.last_point(field) else {
            let command = self.spec.meta.command_id;
            let reason = format!("{command} {field} @{numbers:?}: expected coordinates before it");
            return ToolStepOutcome::Rejected { reason };
        };
        self.record_point(field, std::array::from_fn(|axis| start[axis] + step[axis]))
    }

    /// Take a place of the view, in centimeters.
    pub(super) fn pick_point(&mut self, at: [f64; 3]) -> ToolStepOutcome {
        match self.free_point_field() {
            Some(field) => self.record_point(field, at),
            None => self.refuse_point(&at),
        }
    }

    /// The selector with the focus, or else the next one that has room.
    fn free_point_field(&self) -> Option<&'static str> {
        let command = self.spec.meta.command_id;
        let own = FREE_POINTS.iter().filter(|(owner, _)| *owner == command);
        let free = own.map(|(_, field)| *field).filter(|id| self.has_room(id));
        let free: Vec<_> = free.collect();
        let focus = free.iter().find(|id| self.focus.as_deref() == Some(**id));
        focus.or(free.first()).copied()
    }

    fn has_room(&self, id: &str) -> bool {
        let field = self.find_field(id).filter(|_| self.shows(id));
        let bounds = field.and_then(|field| field.selector_bounds());
        bounds.is_some_and(|(_, _, most)| most.is_none_or(|most| self.selection_len(id) < most))
    }

    /// The start of a relative point: the last coordinates, or the origin before the first point.
    fn last_point(&self, field: &str) -> Option<[f64; 3]> {
        match self.values.get(field) {
            Some(PanelValue::Selection(items)) => match items.last() {
                Some(last) => point_of_text(last),
                None => Some([0.0; 3]),
            },
            _ => Some([0.0; 3]),
        }
    }

    fn record_point(&mut self, field: &'static str, at: [f64; 3]) -> ToolStepOutcome {
        let mut items = match self.values.get(field) {
            Some(PanelValue::Selection(items)) => items.clone(),
            _ => Vec::new(),
        };
        if self.repeats_edit_point(&items, at) {
            return self.ignore_duplicate(field);
        }
        items.push(point_text(at));
        self.values
            .insert(field.into(), PanelValue::Selection(items));
        let done = self.after_edit(field, Ok(()));
        let count = self.selection_len(field);
        self.step_prompt = format!("{} (selected: {count})", self.spec.meta.prompt);
        match done {
            ToolStepOutcome::Continue { .. } => self.continue_with("Recorded a point"),
            refused => refused,
        }
    }

    /// A curve cannot go through the same place two times in sequence. It can come back later.
    fn repeats_edit_point(&self, items: &[String], at: [f64; 3]) -> bool {
        let last = items.last().and_then(|last| point_of_text(last));
        self.spec.meta.command_id == EDIT_POINT_CURVE
            && last.is_some_and(|last| dist(last, at) <= SPATIAL_CLOSURE_TOL_CM)
    }

    fn ignore_duplicate(&mut self, field: &str) -> ToolStepOutcome {
        let (prompt, count) = (self.spec.meta.prompt, self.selection_len(field));
        self.step_prompt = format!("{prompt} (duplicate point ignored, selected: {count})");
        self.continue_with("Ignored a duplicate point")
    }

    /// A point does not tell which entity the user wants.
    pub(super) fn refuse_point(&self, point: &[f64]) -> ToolStepOutcome {
        let command = self.spec.meta.command_id;
        ToolStepOutcome::Rejected {
            reason: format!(
                "{command} selection {point:?}: expected an entity; click it, or type its \
                 reference, for example sketch:1/profile/0, body/0/face/2, or origin/axis/z"
            ),
        }
    }
}

#[cfg(test)]
#[path = "typed_point_tests.rs"]
mod tests;
