// SPDX-License-Identifier: GPL-2.0-only
//! What the fillet tool keeps between two corners of one sketch: the last radius, and the arc that
//! the next corners become equal to. The session of the document owns it, because the number of an
//! arc has a meaning only in its own sketch.

use super::{
    SketchToolKind, SketchToolSlice, SketchWireSession, tool_recipe::SketchToolRecipe,
    transform_stage::is_on,
};
use crate::{
    sketch::{Sketch2D, SketchEntityId},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// The switch with the equal sign. While it is on, each new fillet has its own radius (#4430).
pub(super) const OWN_RADIUS: &str = "equal";

/// The first arc of a group of equal fillets, and its radius in centimeters.
pub(crate) type FilletAnchor = (SketchEntityId, f64);

#[derive(Clone, Debug, Default)]
pub(crate) struct FilletMemory {
    radius: String,
    anchor: Option<FilletAnchor>,
    own_radius: bool,
}

pub(super) fn has_own_radius(recipe: &SketchToolRecipe) -> bool {
    recipe.kind == SketchToolKind::Fillet && is_on(recipe, OWN_RADIUS)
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

fn shown_radius(centimeters: f64) -> String {
    format!("{:.3} mm", centimeters * 10.0)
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
        memory.radius = shown_radius(made.1);
        memory.own_radius = false;
        if equal_fillet(memory.anchor, geometry, made).is_none() {
            memory.anchor = Some(made);
        }
    }

    /// Keep the radius in centimeters of a fillet that is not equal to the other ones. The next
    /// fillets of `sketch` are independent also, until the user changes that.
    ///
    /// # Example
    /// ```
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// session.note_independent_fillet(1, 0.05);
    /// assert_eq!(session.fillet_radius(1), Some("0.500 mm"));
    /// assert!(session.fillets_are_independent(1));
    /// ```
    pub fn note_independent_fillet(&mut self, sketch: u64, radius: f64) {
        let memory = FilletMemory {
            radius: shown_radius(radius),
            anchor: None,
            own_radius: true,
        };
        self.fillets.insert(sketch, memory);
    }

    /// The last fillet in `sketch` was not equal to the other ones.
    ///
    /// # Example
    /// ```
    /// assert!(!oblikovati_sketch::SketchWireSession::default().fillets_are_independent(1));
    /// ```
    pub fn fillets_are_independent(&self, sketch: u64) -> bool {
        self.fillets
            .get(&sketch)
            .is_some_and(|memory| memory.own_radius)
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
    /// True when the values of the fillet tool ask for a radius that no other fillet follows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let tool = SketchToolSlice::new(SketchToolKind::Fillet);
    /// assert!(!tool.makes_independent_fillet(&Default::default()));
    /// ```
    pub fn makes_independent_fillet(&self, values: &BTreeMap<String, PanelValue>) -> bool {
        has_own_radius(&SketchToolRecipe::from_values(self.kind(), values))
    }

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
