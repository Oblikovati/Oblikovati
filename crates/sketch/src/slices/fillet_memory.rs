// SPDX-License-Identifier: GPL-2.0-only
//! What the fillet tool keeps between two corners of one sketch: the last radius, and the arc that
//! the next corners become equal to. The session of the document owns it, because the number of an
//! arc has a meaning only in its own sketch.

use super::{SketchToolKind, SketchToolSlice, SketchWireSession, tool_recipe::SketchToolRecipe};
use crate::{
    sketch::{Sketch2D, SketchEntityId},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// The first arc of a group of equal fillets, and its radius in centimeters.
pub(crate) type FilletAnchor = (SketchEntityId, f64);

#[derive(Clone, Debug, Default)]
pub(crate) struct FilletMemory {
    radius: String,
    anchor: Option<FilletAnchor>,
}

/// The arc that a new fillet becomes equal to: the anchor, while it is in the sketch and has the
/// same radius.
pub(super) fn equal_fillet(
    anchor: Option<FilletAnchor>,
    sketch: &Sketch2D,
    (arc, radius): FilletAnchor,
) -> Option<SketchEntityId> {
    let (first, first_radius) = anchor?;
    let is_same = (first_radius - radius).abs() <= GEOMETRIC_COINCIDENCE_TOL;
    (first != arc && is_same && sketch.arc(first).is_ok()).then_some(first)
}

impl SketchWireSession {
    /// Keep the fillet `arc` with its radius in centimeters for the next corner of `sketch`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchWireSession};
    /// let mut session = SketchWireSession::default();
    /// session.note_fillet(1, &Sketch2D::default(), (SketchEntityId(7), 0.3));
    /// assert_eq!(session.fillet_radius(1), Some("3.000 mm"));
    /// assert_eq!(session.fillet_radius(2), None);
    /// ```
    pub fn note_fillet(&mut self, sketch: u64, geometry: &Sketch2D, made: (SketchEntityId, f64)) {
        let memory = self.fillets.entry(sketch).or_default();
        memory.radius = format!("{:.3} mm", made.1 * 10.0);
        if equal_fillet(memory.anchor, geometry, made).is_none() {
            memory.anchor = Some(made);
        }
    }

    /// The radius of the last fillet in `sketch`.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_sketch::SketchWireSession::default().fillet_radius(1), None);
    /// ```
    pub fn fillet_radius(&self, sketch: u64) -> Option<&str> {
        self.fillets
            .get(&sketch)
            .map(|memory| memory.radius.as_str())
    }

    /// The tool closed: the next fillet starts a new group of equal arcs, but the radius stays.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchWireSession};
    /// let mut session = SketchWireSession::default();
    /// session.note_fillet(1, &Sketch2D::default(), (SketchEntityId(7), 0.3));
    /// session.end_fillet_group();
    /// assert_eq!(session.fillet_radius(1), Some("3.000 mm"));
    /// ```
    pub fn end_fillet_group(&mut self) {
        for memory in self.fillets.values_mut() {
            memory.anchor = None;
        }
    }

    pub(super) fn fillet_anchor(&self, sketch: u64) -> Option<FilletAnchor> {
        self.fillets.get(&sketch)?.anchor
    }
}

impl SketchToolSlice {
    /// The radius in centimeters that the fillet tool has; `None` for each other tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let line = SketchToolSlice::new(SketchToolKind::Line);
    /// assert_eq!(line.fillet_radius(&Default::default(), &sheet), None);
    /// ```
    pub fn fillet_radius(
        &self,
        values: &BTreeMap<String, PanelValue>,
        parameters: &ParameterSheet,
    ) -> Option<f64> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let is_fillet = self.kind() == SketchToolKind::Fillet;
        is_fillet.then(|| recipe.value("primary", parameters).ok())?
    }
}
