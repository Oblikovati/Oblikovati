// SPDX-License-Identifier: GPL-2.0-only
//! Chamfers with linked sizes (#4430). The second equal distance of a corner follows the first
//! one. With the switch Equal, the sizes of each new corner follow those of the first corner.

use super::{
    SketchToolKind, SketchToolSlice, SketchWireSession,
    chamfer_shape::{ChamferMethod, LINKED_CORNERS, method_of},
    tool_recipe::SketchToolRecipe,
    transform_stage::is_on,
};
use oblikovati_command_core::PanelValue;
use std::collections::BTreeMap;

/// The dimensions of the first corner: the text of each size, and the name of its parameter.
pub(super) type ChamferSizes = Vec<(String, String)>;

impl SketchWireSession {
    /// The tool closed, thus the next chamfer is the first corner of a new group.
    ///
    /// # Example
    /// ```
    /// oblikovati_sketch::SketchWireSession::default().end_chamfer_group();
    /// ```
    pub fn end_chamfer_group(&mut self) {
        self.chamfers.clear();
    }

    /// Keep the sizes of a new chamfer in `sketch` when no first corner has the same sizes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice, SketchWireSession};
    /// let mut session = SketchWireSession::default();
    /// let tool = SketchToolSlice::new(SketchToolKind::Chamfer);
    /// session.note_chamfer(1, (&tool, &Default::default()), vec![("1 mm".into(), "d1".into())]);
    /// ```
    pub fn note_chamfer(
        &mut self,
        sketch: u64,
        (tool, values): (&SketchToolSlice, &BTreeMap<String, PanelValue>),
        made: Vec<(String, String)>,
    ) {
        if tool.kind() != SketchToolKind::Chamfer {
            return;
        }
        let texts = |sizes: &ChamferSizes| -> Vec<String> {
            sizes.iter().map(|(text, _)| text.clone()).collect()
        };
        let recipe = SketchToolRecipe::from_values(tool.kind(), values);
        let first = self.chamfers.get(&sketch);
        let is_next = is_on(&recipe, LINKED_CORNERS)
            && first.is_some_and(|first| texts(first) == texts(&made));
        if !is_next {
            self.chamfers.insert(sketch, made);
        }
    }
}

impl SketchToolSlice {
    /// The parameter that the next dimension of a new chamfer follows, or `None` when it has its
    /// own size `text`. `made` has the parameters of the dimensions that the corner has already.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice, SketchWireSession};
    /// let session = SketchWireSession::default();
    /// let chamfer = SketchToolSlice::new(SketchToolKind::Chamfer);
    /// let made = ["d53".to_owned()];
    /// let source = chamfer.linked_size(&Default::default(), (&session, 1), &made, "1 mm");
    /// assert_eq!(source.as_deref(), Some("d53"));
    /// ```
    pub fn linked_size(
        &self,
        values: &BTreeMap<String, PanelValue>,
        (session, sketch): (&SketchWireSession, u64),
        made: &[String],
        text: &str,
    ) -> Option<String> {
        if self.kind() != SketchToolKind::Chamfer {
            return None;
        }
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        if let (ChamferMethod::SingleDistance, [first]) = (method_of(&recipe), made) {
            return Some(first.clone());
        }
        let first = session.chamfers.get(&sketch)?.get(made.len());
        let (_, parameter) = first.filter(|(typed, _)| typed == text)?;
        is_on(&recipe, LINKED_CORNERS).then(|| parameter.clone())
    }
}

#[cfg(test)]
#[path = "chamfer_links_tests.rs"]
mod tests;
