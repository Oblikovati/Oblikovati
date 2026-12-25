// SPDX-License-Identifier: GPL-2.0-only
//! How far a component can go before the contact solver stops it (#4391).

use super::{
    AssemblyCommandSlice, AssemblySources,
    wire::{dispatch_wire, encode_json, wire_err},
};
use crate::{
    document::AssemblyDocument,
    positioning::{contact_step, contact_stops},
};
use oblikovati_api::{
    types::Matrix,
    wire::{METHOD_ASSEMBLY_TRANSFORM, TransformOccurrenceArgs},
};
use oblikovati_foundation::DomainError;

/// A way with more steps than this is a jump of the pointer over the full view. Its steps become
/// longer, because the view must follow the pointer.
const MOST_STEPS: f64 = 64.0;
/// Each halving puts the component two times nearer to the contact.
const HALVINGS: u32 = 7;

impl AssemblyCommandSlice {
    /// The placement of `component` on the straight way to `to` where a contact set stops it, or
    /// `to` when nothing stops it. The relationships move the other components with it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, AssemblySources};
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let to = oblikovati_api::types::Matrix::default();
    /// let found = AssemblyCommandSlice::reach_before_contact(&doc, &AssemblySources::default(), 7, &to);
    /// assert!(found.is_err(), "the assembly does not have component 7");
    /// ```
    pub fn reach_before_contact(
        doc: &AssemblyDocument,
        sources: &AssemblySources,
        component: u64,
        to: &Matrix,
    ) -> Result<Matrix, DomainError> {
        let from = doc.find_occurrence(component)?.placement();
        let from = from.map_err(|cause| wire_err("placement", cause))?;
        let Some(step) = contact_step(doc, &sources.components)? else {
            return Ok(to.clone());
        };
        let way = Way {
            doc,
            sources,
            component,
            from,
            to,
        };
        way.reach(step)
    }
}

/// A straight way of one component.
struct Way<'a> {
    doc: &'a AssemblyDocument,
    sources: &'a AssemblySources,
    component: u64,
    from: Matrix,
    to: &'a Matrix,
}

impl Way<'_> {
    fn reach(&self, step: f64) -> Result<Matrix, DomainError> {
        let count = (self.length() / step).ceil().clamp(1.0, MOST_STEPS);
        let mut free = 0.0;
        for index in 1..=count as u32 {
            let next = f64::from(index) / count;
            if self.is_stopped(next)? {
                return self.nearest([free, next]);
            }
            free = next;
        }
        Ok(self.to.clone())
    }

    fn length(&self) -> f64 {
        let square = |cell: usize| (self.to.cells[cell] - self.from.cells[cell]).powi(2);
        [3, 7, 11].map(square).iter().sum::<f64>().sqrt()
    }

    fn nearest(&self, [mut free, mut stopped]: [f64; 2]) -> Result<Matrix, DomainError> {
        for _ in 0..HALVINGS {
            let middle = 0.5 * (free + stopped);
            match self.is_stopped(middle)? {
                true => stopped = middle,
                false => free = middle,
            }
        }
        Ok(self.at(free))
    }

    /// The turn of the end, at a part of the way.
    fn at(&self, part: f64) -> Matrix {
        let mut placed = self.to.clone();
        for cell in [3, 7, 11] {
            let start = self.from.cells[cell];
            placed.cells[cell] = start + (self.to.cells[cell] - start) * part;
        }
        placed
    }

    fn is_stopped(&self, part: f64) -> Result<bool, DomainError> {
        let args = TransformOccurrenceArgs {
            id: self.component,
            transform: self.at(part),
        };
        let mut after = self.doc.clone();
        let json = encode_json(&args)?;
        let sources = Some(self.sources);
        let _ = dispatch_wire(&mut after, sources, METHOD_ASSEMBLY_TRANSFORM, &json)?;
        contact_stops(self.doc, &after, &self.sources.components)
    }
}
