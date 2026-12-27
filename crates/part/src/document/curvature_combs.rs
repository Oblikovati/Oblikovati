// SPDX-License-Identifier: GPL-2.0-only
//! The curvature combs on the curves of the sketches (#4424).
use super::PartDocument;
use oblikovati_command_core::CurvatureCombLook;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::SketchEntityId;
use std::collections::BTreeSet;

impl PartDocument {
    /// The curves that show a curvature comb.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.curvature_combs().is_empty());
    /// ```
    pub fn curvature_combs(&self) -> &BTreeSet<SketchEntityId> {
        &self.extras.curvature_combs
    }

    /// Show the combs of `curves`, or hide them when all of them show now. The result is true when
    /// the combs show. A comb is a view, so the document does not become dirty.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::SketchEntityId;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.toggle_curvature_combs(&[SketchEntityId(7)]).is_err());
    /// ```
    pub fn toggle_curvature_combs(
        &mut self,
        curves: &[SketchEntityId],
    ) -> Result<bool, DomainError> {
        self.require_comb_eligible(curves)?;
        let combs = &mut self.extras.curvature_combs;
        let show = !curves.iter().all(|id| combs.contains(id));
        if show {
            combs.extend(curves.iter().copied());
        } else {
            for id in curves {
                combs.remove(id);
            }
        }
        self.bump_generation_derived();
        Ok(show)
    }

    fn require_comb_eligible(&self, curves: &[SketchEntityId]) -> Result<(), DomainError> {
        if let Some(flat) = curves.iter().find(|id| !self.can_show_comb(**id)) {
            return Err(DomainError::Validation {
                subject: format!("curvature comb on sketch entity {}", flat.0),
                expected: "a circle, an arc, an ellipse, or a spline of a 2D sketch".into(),
            });
        }
        Ok(())
    }

    /// Hide all combs.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// doc.clear_curvature_combs();
    /// ```
    pub fn clear_curvature_combs(&mut self) {
        self.extras.curvature_combs.clear();
        self.bump_generation_derived();
    }

    /// The density and the height of all combs.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.curvature_comb_look(), Default::default());
    /// ```
    pub fn curvature_comb_look(&self) -> CurvatureCombLook {
        self.extras.curvature_comb_look
    }

    /// Draw all combs with this density and height. A comb is a view, so the document does not
    /// become dirty.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CurvatureCombLook;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let dense = CurvatureCombLook { density: 90, height: 10 };
    /// doc.set_curvature_comb_look(dense);
    /// assert_eq!(doc.curvature_comb_look(), dense);
    /// ```
    pub fn set_curvature_comb_look(&mut self, look: CurvatureCombLook) {
        self.extras.curvature_comb_look = look;
        self.bump_generation_derived();
    }

    fn can_show_comb(&self, id: SketchEntityId) -> bool {
        let mut sketches = self.sketches().sketches().iter();
        sketches.any(|sketch| sketch.geometry().has_curvature(id))
    }
}
