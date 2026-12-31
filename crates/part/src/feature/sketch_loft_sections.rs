// SPDX-License-Identifier: GPL-2.0-only
//! The sections of a Loft: two circles, or closed profiles of any curves (#4425).
use super::{
    ResolvedSketchLoft, SketchLoftDefinition, SketchLoftOutput, SketchLoftRail, SketchLoftSection,
    spatial_loop::{SpatialLoftLoop, resolve_loop},
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{sketch_prism::SketchDirectedCurve, work_geometry::WorkGeometryEvaluation},
    history::{DocumentSnapshot, ResolvedDocumentSketch},
    sketch::{SketchEntityId, SketchPlane},
};

/// One closed profile of a sketch, as its curves in the order of the boundary.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchLoftProfile {
    pub sketch: DocumentSketchId,
    pub boundary: Vec<SketchDirectedCurve>,
}

/// Two circles keep their analytic wall and can follow a center line. All other sections are
/// profiles. The file keeps the form of the circles that older files have.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SketchLoftSections {
    Circles([SketchLoftSection; 2]),
    Profiles(Vec<SketchLoftProfile>),
}

impl From<[SketchLoftSection; 2]> for SketchLoftSections {
    fn from(circles: [SketchLoftSection; 2]) -> Self {
        Self::Circles(circles)
    }
}

impl super::SketchLoftRecipe {
    /// Older programs cannot hold profiles or guide rails.
    pub(crate) fn has_profiles(&self) -> bool {
        matches!(self.sections, SketchLoftSections::Profiles(_)) || !self.rails.is_empty()
    }
}

impl SketchLoftSections {
    /// The sketch of each section, in the order of the loft.
    ///
    /// # Example
    /// ```ignore
    /// let first = recipe.sections.sketches()[0];
    /// ```
    pub fn sketches(&self) -> Vec<DocumentSketchId> {
        match self {
            Self::Circles(circles) => circles.iter().map(|section| section.sketch).collect(),
            Self::Profiles(profiles) => profiles.iter().map(|section| section.sketch).collect(),
        }
    }

    /// Go through the sections from the last to the first.
    ///
    /// # Example
    /// ```ignore
    /// recipe.sections.reverse();
    /// ```
    pub fn reverse(&mut self) {
        match self {
            Self::Circles(circles) => circles.reverse(),
            Self::Profiles(profiles) => profiles.reverse(),
        }
    }

    pub(super) fn circles(&self) -> Result<[SketchLoftSection; 2], String> {
        match self {
            Self::Circles(circles) => Ok(*circles),
            Self::Profiles(profiles) => Err(format!(
                "Loft through {} profiles: expected two circles for this option",
                profiles.len()
            )),
        }
    }
}

/// Where the curves of one section are.
pub enum LoftProfileSource<'a> {
    Planar(ResolvedDocumentSketch<'a>),
    Spatial(SpatialLoftLoop<'a>),
}

/// One profile with its current sketch.
pub struct ResolvedLoftProfile<'a> {
    pub source: LoftProfileSource<'a>,
    pub boundary: Vec<SketchDirectedCurve>,
}

impl ResolvedLoftProfile<'_> {
    pub(crate) fn sketch(&self) -> DocumentSketchId {
        match &self.source {
            LoftProfileSource::Planar(source) => source.sketch.id(),
            LoftProfileSource::Spatial(source) => source.sketch.id(),
        }
    }

    pub(crate) fn plane(&self) -> SketchPlane {
        match &self.source {
            LoftProfileSource::Planar(source) => source.plane,
            LoftProfileSource::Spatial(source) => source.plane,
        }
    }
}

/// One guide rail curve with its current sketch.
pub struct ResolvedLoftRail<'a> {
    pub sketch: ResolvedDocumentSketch<'a>,
    pub curve: SketchEntityId,
}

/// The current profiles of a Loft, optional guide rails, and the authored result kind.
pub struct ResolvedProfileLoft<'a> {
    pub sections: Vec<ResolvedLoftProfile<'a>>,
    pub rails: Vec<ResolvedLoftRail<'a>>,
    pub output: SketchLoftOutput,
    pub closed: bool,
}

/// The one builder that a Loft definition selects.
pub(crate) enum ResolvedLoft<'a> {
    Circles(Box<ResolvedSketchLoft>),
    Profiles(ResolvedProfileLoft<'a>),
}

impl SketchLoftDefinition {
    /// Validate a loft through two or more closed profiles.
    ///
    /// # Example
    /// ```ignore
    /// let loft = SketchLoftDefinition::from_profiles(vec![base, middle, tip])?;
    /// ```
    pub fn from_profiles(profiles: Vec<SketchLoftProfile>) -> Result<Self, String> {
        // A 3D sketch can have all sections of a loft, but no section comes two times.
        let repeated = |index: usize| profiles[..index].contains(&profiles[index]);
        let repeated = (0..profiles.len()).any(repeated);
        let unnamed = |section: &SketchLoftProfile| {
            section.sketch.0 == 0
                || section.boundary.is_empty()
                || section.boundary.iter().any(|member| member.curve.0 == 0)
        };
        if profiles.len() < 2 || repeated || profiles.iter().any(unnamed) {
            return Err(format!(
                "Loft profiles {profiles:?}: expected two or more different closed profiles"
            ));
        }
        Ok(Self::with_sections(SketchLoftSections::Profiles(profiles)))
    }

    /// Resolve the sections for the builder that they select.
    pub(crate) fn resolve_for_builder<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedLoft<'a>, String> {
        let SketchLoftSections::Profiles(profiles) = &self.recipe().sections else {
            return self
                .resolve(snapshot, datums)
                .map(|circles| ResolvedLoft::Circles(Box::new(circles)));
        };
        let sections = resolve_profiles(profiles, snapshot, datums)?;
        let rails = resolve_rails(&self.recipe().rails, snapshot, datums)?;
        Ok(ResolvedLoft::Profiles(ResolvedProfileLoft {
            sections,
            rails,
            output: self.recipe().output,
            closed: self.recipe().closed,
        }))
    }

    /// Go from the last section back to the first one. Two circles keep the option, because
    /// their builder tells what their center line needs.
    ///
    /// # Example
    /// ```ignore
    /// let ring = SketchLoftDefinition::from_profiles(profiles)?.with_closed_loop(true)?;
    /// ```
    pub fn with_closed_loop(mut self, closed: bool) -> Result<Self, String> {
        let recipe = &mut self.0;
        if let SketchLoftSections::Profiles(profiles) = &recipe.sections
            && closed
            && (profiles.len() < 3 || !recipe.rails.is_empty())
        {
            return Err(format!(
                "Closed Loop with {} sections and {} rails: expected three sections or more, and no rails",
                profiles.len(),
                recipe.rails.len()
            ));
        }
        recipe.closed = closed;
        Ok(self)
    }
}

fn resolve_profiles<'a>(
    profiles: &[SketchLoftProfile],
    snapshot: &'a DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
) -> Result<Vec<ResolvedLoftProfile<'a>>, String> {
    profiles
        .iter()
        .map(|profile| {
            Ok(ResolvedLoftProfile {
                source: profile_source(profile, snapshot, datums)?,
                boundary: profile.boundary.clone(),
            })
        })
        .collect()
}

fn profile_source<'a>(
    profile: &SketchLoftProfile,
    snapshot: &'a DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
) -> Result<LoftProfileSource<'a>, String> {
    if let Some(sketch) = snapshot.sketches.spatial(profile.sketch) {
        let found = resolve_loop(sketch, &profile.boundary)?;
        return Ok(LoftProfileSource::Spatial(found));
    }
    let sketch = snapshot.require_converged_sketch_with_datums(profile.sketch, datums);
    let sketch = sketch.map_err(|cause| cause.to_string())?;
    Ok(LoftProfileSource::Planar(sketch))
}

fn resolve_rails<'a>(
    rails: &[SketchLoftRail],
    snapshot: &'a DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
) -> Result<Vec<ResolvedLoftRail<'a>>, String> {
    rails
        .iter()
        .map(|rail| {
            let sketch = snapshot
                .require_converged_sketch_with_datums(rail.sketch, datums)
                .map_err(|cause| cause.to_string())?;
            Ok(ResolvedLoftRail {
                sketch,
                curve: rail.curve,
            })
        })
        .collect()
}
