// SPDX-License-Identifier: GPL-2.0-only
//! The pivots of the bodies of the active Part (#4405).
use crate::{DocumentFiles, Workspace, WorkspaceError};

/// The places in cm of the rotate pivot, of the scale pivot and of the handle of a body.
type Places = [[f64; 3]; 3];

impl<F: DocumentFiles> Workspace<F> {
    /// The places in cm of the rotate pivot, the scale pivot and the handle of a body of the active
    /// Part. The number of the body is that of the list of bodies.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.object_pivots(0).is_err(), "no part is open");
    /// ```
    pub fn object_pivots(&mut self, body: usize) -> Result<Places, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.object_pivots(part, body)?)
    }

    /// The methods of `object_center`. The first one is the usual one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::<MemoryDocumentFiles>::OBJECT_CENTERS[0], "CV Centroid");
    /// ```
    pub const OBJECT_CENTERS: [&str; 3] = oblikovati_part::EvaluatedPart::CENTERS;

    /// The center in cm of a body of the active Part, by one of `OBJECT_CENTERS`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.object_center(0, "CV Centroid").is_err(), "no part is open");
    /// ```
    pub fn object_center(&mut self, body: usize, method: &str) -> Result<[f64; 3], WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.object_center(part, body, method)?)
    }

    /// Move the pivots of bodies of the active Part as one undo step with the name `label`. The
    /// geometry of the bodies stays.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.place_object_pivots("Set Pivot", &[(0, [[0.0; 3]; 3])]).is_err());
    /// ```
    pub fn place_object_pivots(
        &mut self,
        label: &str,
        bodies: &[(usize, Places)],
    ) -> Result<(), WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, _) = self.part_with_result(id)?;
        let place = |part: &mut oblikovati_part::PartDocument| {
            let mut bodies = bodies.iter();
            bodies
                .try_for_each(|(body, places)| part.place_object_pivots(&evaluated, *body, *places))
        };
        self.edit_part(id, label, place).map(drop)
    }
}
