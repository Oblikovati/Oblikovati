// SPDX-License-Identifier: GPL-2.0-only
//! The bounded regions of a sketch of [`PartDocument`].

use super::{PartDocument, validation_err};
use crate::kernel::SketchRegionProperties;
use oblikovati_api::wire::{ProfileInfo, RegionPropertiesResult};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;

impl PartDocument {
    /// Discover all bounded planar regions in `sketch_id` using real ADR-0041 Martensite extraction.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{PartDocument, PrismResolutionPolicy};
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn profiles(doc: &PartDocument, sketch_id: DocumentSketchId, policy: PrismResolutionPolicy) {
    ///     let _regions = doc.discover_sketch_profiles(sketch_id, policy);
    /// }
    /// ```
    pub fn discover_sketch_profiles(
        &self,
        sketch_id: DocumentSketchId,
        policy: crate::kernel::PrismResolutionPolicy,
    ) -> Result<Vec<crate::kernel::SketchRegionBoundary>, DomainError> {
        let snapshot = self.solved_sketch_snapshot()?;
        crate::kernel::certified_sketch_regions_with_policy(&snapshot, sketch_id, policy)
            .map_err(|e| validation_err("discover_sketch_profiles", e))
    }

    /// List the closed profiles of a sketch, in the order of [`Self::discover_sketch_profiles`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn areas(doc: &PartDocument, sketch: DocumentSketchId) -> Vec<f64> {
    ///     let profiles = doc.sketch_profiles(sketch).unwrap_or_default();
    ///     profiles.iter().map(|profile| profile.area).collect()
    /// }
    /// ```
    pub fn sketch_profiles(
        &self,
        sketch: DocumentSketchId,
    ) -> Result<Vec<ProfileInfo>, DomainError> {
        let regions = self.measured_regions(sketch)?;
        let profiles = regions.iter().enumerate();
        let profiles = profiles.map(|(index, region)| ProfileInfo {
            index: index as i64,
            area: region.area,
            closed: true,
            holes: region.holes as i64,
        });
        Ok(profiles.collect())
    }

    /// Measure one closed profile of a sketch. The index is that of [`Self::sketch_profiles`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn perimeter(doc: &PartDocument, sketch: DocumentSketchId) -> Option<f64> {
    ///     let measured = doc.sketch_region_properties(sketch, 0, "high");
    ///     measured.ok().map(|region| region.perimeter)
    /// }
    /// ```
    pub fn sketch_region_properties(
        &self,
        sketch: DocumentSketchId,
        profile: i64,
        accuracy: &str,
    ) -> Result<RegionPropertiesResult, DomainError> {
        let regions = self.measured_regions(sketch)?;
        let index = usize::try_from(profile).ok();
        let region = index.and_then(|index| regions.get(index)).ok_or_else(|| {
            let expected = format!("an index in 0..{} closed profiles", regions.len());
            validation_err("profileIndex", format!("{profile} is not {expected}"))
        })?;
        Ok(region_reply(region, non_empty_accuracy(accuracy)))
    }

    fn measured_regions(
        &self,
        sketch: DocumentSketchId,
    ) -> Result<Vec<SketchRegionProperties>, DomainError> {
        let snapshot = self.solved_sketch_snapshot()?;
        let policy = crate::eval::default_part_policy();
        crate::kernel::certified_sketch_region_properties(&snapshot, sketch, policy)
            .map_err(|cause| validation_err("sketch profiles", cause))
    }

    fn solved_sketch_snapshot(&self) -> Result<crate::history::DocumentSnapshot, DomainError> {
        let mut snapshot = self.to_eval_snapshot();
        let datums = snapshot
            .effective_work_geometry()
            .evaluate_work_geometry(&snapshot.parameters)
            .map_err(|e| validation_err("evaluate datums", e))?
            .with_sketch_frames(&snapshot.sketch_frames);
        let outcome = snapshot.solve_pending_document_sketches_with_datums(
            crate::eval_source::SketchSolveLimits::default(),
            || false,
            &datums,
        );
        snapshot.sketches = outcome.candidate;
        Ok(snapshot)
    }
}

fn non_empty_accuracy(raw: &str) -> String {
    if raw.trim().is_empty() {
        "medium".into()
    } else {
        raw.to_owned()
    }
}

fn region_reply(r: &SketchRegionProperties, accuracy: String) -> RegionPropertiesResult {
    let [ixx, iyy, ixy] = r.inertia;
    let avg = 0.5 * (ixx + iyy);
    let diff = 0.5 * (ixx - iyy);
    let rad = diff.hypot(ixy);
    let angle = 0.5 * (-2.0 * ixy).atan2(ixx - iyy);
    let (c, s) = (angle.cos(), angle.sin());
    RegionPropertiesResult {
        area: r.area,
        perimeter: r.perimeter,
        centroid: Some(r.centroid.to_vec()),
        moments_of_inertia: Some(vec![ixx, iyy, ixy]),
        principal_moments: Some(vec![avg + rad, (avg - rad).max(0.0)]),
        rotation_angle: angle,
        principal_axes: Some(vec![Some(vec![c, s]), Some(vec![-s, c])]),
        accuracy,
    }
}
