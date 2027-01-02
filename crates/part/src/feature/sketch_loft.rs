// SPDX-License-Identifier: GPL-2.0-only
//! The ordered authored circle sections of an independent Loft solid.
use super::{FeatureReadFootprint, FeatureReadKey, work_geometry::WorkGeometryEvaluation};
#[path = "sketch_loft_sections.rs"]
mod sections;
#[path = "sketch_loft_spatial.rs"]
mod spatial;
#[path = "sketch_loft_loop.rs"]
mod spatial_loop;
use crate::{document_sketch::DocumentSketchId, history::DocumentSnapshot, sketch::SketchEntityId};
pub(crate) use sections::ResolvedLoft;
pub use sections::{
    LoftProfileSource, ResolvedLoftProfile, ResolvedLoftRail, ResolvedProfileLoft,
    SketchLoftProfile, SketchLoftSections,
};
pub(crate) use spatial_loop::loop_boundary;

/// An exact authored circle in its source sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchLoftSection {
    pub sketch: DocumentSketchId,
    pub circle: SketchEntityId,
}

/// One authored straight curve through the Loft section centers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchLoftCenterLine {
    pub sketch: DocumentSketchId,
    pub line: SketchEntityId,
}

/// One authored guide rail curve in a separate sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchLoftRail {
    pub sketch: DocumentSketchId,
    pub curve: SketchEntityId,
}

/// A closed solid or a shell lofted through the current section boundaries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SketchLoftOutput {
    #[default]
    Solid,
    Surface,
}

impl SketchLoftOutput {
    fn is_solid(&self) -> bool {
        *self == Self::Solid
    }
}

/// The first section's takeoff tangent and dimensionless influence on a Loft surface.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoftTakeoffCondition {
    pub angle_degrees: f64,
    pub weight: f64,
}

impl LoftTakeoffCondition {
    /// Validate a weighted tangent.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::sketch_loft::LoftTakeoffCondition;
    /// let cond = LoftTakeoffCondition::new(90.0, 1.0).unwrap();
    /// assert_eq!(cond.angle_degrees, 90.0);
    /// ```
    pub fn new(angle_degrees: f64, weight: f64) -> Result<Self, String> {
        if !angle_degrees.is_finite()
            || !(0. ..=180.).contains(&angle_degrees)
            || !weight.is_finite()
            || weight <= 0.
        {
            return Err(format!(
                "Loft takeoff ({angle_degrees}, {weight}): expected 0 to 180 degrees and a finite positive weight"
            ));
        }
        Ok(Self {
            angle_degrees,
            weight,
        })
    }
}

/// An intermediate section's normalized position and area multiplier.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchLoftPlacedSection {
    pub position: f64,
    pub area_scale: f64,
}

impl SketchLoftPlacedSection {
    /// Validate one intermediate section.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::sketch_loft::SketchLoftPlacedSection;
    /// let sec = SketchLoftPlacedSection::new(0.5, 1.0).unwrap();
    /// assert_eq!(sec.position, 0.5);
    /// ```
    pub fn new(position: f64, area_scale: f64) -> Result<Self, String> {
        if !position.is_finite()
            || position <= 0.
            || position >= 1.
            || !area_scale.is_finite()
            || area_scale <= 0.
        {
            return Err(format!(
                "placed Loft section ({position}, {area_scale}): expected a position strictly between 0 and 1 and a finite positive area multiplier"
            ));
        }
        Ok(Self {
            position,
            area_scale,
        })
    }
}

/// The fitted circle of an intermediate section in Part coordinates.
pub struct LoftPlacedCircle {
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub x_direction: [f64; 3],
    pub radius: f64,
}

/// Persisted section identities in the order in which the loft passes through them.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchLoftRecipe {
    pub sections: SketchLoftSections,
    #[serde(default, skip_serializing_if = "SketchLoftOutput::is_solid")]
    pub output: SketchLoftOutput,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_line: Option<SketchLoftCenterLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placed: Option<SketchLoftPlacedSection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takeoff: Option<LoftTakeoffCondition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rails: Vec<SketchLoftRail>,
    /// The loft goes from the last section back to the first one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub closed: bool,
}

/// A Loft whose sources are structurally valid and can be resolved for the current Part.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchLoftDefinition(SketchLoftRecipe);

/// A solved section in database coordinates with its source identity.
pub struct ResolvedLoftCircle {
    pub source: SketchLoftSection,
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub x_direction: [f64; 3],
    pub radius: f64,
}

/// Linear path geometry in the current Part coordinates.
pub struct ResolvedLoftCenterLine {
    pub source: SketchLoftCenterLine,
    pub endpoints: [[f64; 3]; 2],
}

/// Current resolved source geometry and the authored result kind.
pub struct ResolvedSketchLoft {
    pub sections: [ResolvedLoftCircle; 2],
    pub output: SketchLoftOutput,
    pub center_line: Option<ResolvedLoftCenterLine>,
    pub placed: Option<SketchLoftPlacedSection>,
    pub takeoff: Option<LoftTakeoffCondition>,
    pub closed: bool,
}

impl ResolvedSketchLoft {
    /// Compute the interpolated intermediate circular section sent to the Loft builder.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::ResolvedSketchLoft;
    /// # fn inspect(input: &ResolvedSketchLoft) {
    /// let _mid = input.placed_circle();
    /// # }
    /// ```
    pub fn placed_circle(&self) -> Option<LoftPlacedCircle> {
        let dimensions = self.placed?;
        let [first, last] = &self.sections;
        let normal = std::array::from_fn(|axis| last.center[axis] - first.center[axis]);
        let center =
            std::array::from_fn(|axis| first.center[axis] + dimensions.position * normal[axis]);
        let radius = (first.radius + dimensions.position * (last.radius - first.radius))
            * dimensions.area_scale.sqrt();
        Some(LoftPlacedCircle {
            center,
            normal,
            x_direction: first.x_direction,
            radius,
        })
    }
}

impl SketchLoftDefinition {
    /// Validate the authored section pair.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::{SketchLoftDefinition, SketchLoftSection};
    /// # fn build(base: SketchLoftSection, tip: SketchLoftSection) {
    /// let _loft = SketchLoftDefinition::new([base, tip]);
    /// # }
    /// ```
    pub fn new(sections: [SketchLoftSection; 2]) -> Result<Self, String> {
        if sections[0].sketch == sections[1].sketch
            || sections
                .iter()
                .any(|section| section.sketch.0 == 0 || section.circle.0 == 0)
        {
            return Err(format!(
                "Loft sections {sections:?}: expected two distinct, named sketch circles"
            ));
        }
        Ok(Self::with_sections(sections.into()))
    }

    fn with_sections(sections: SketchLoftSections) -> Self {
        Self(SketchLoftRecipe {
            sections,
            output: SketchLoftOutput::Solid,
            center_line: None,
            placed: None,
            takeoff: None,
            rails: Vec::new(),
            closed: false,
        })
    }

    /// Restore ordered section IDs from a persisted recipe.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::{SketchLoftDefinition, SketchLoftRecipe};
    /// # fn restore(recipe: SketchLoftRecipe) {
    /// let _loft = SketchLoftDefinition::from_recipe(recipe);
    /// # }
    /// ```
    pub fn from_recipe(recipe: SketchLoftRecipe) -> Result<Self, String> {
        let loft = match recipe.sections {
            SketchLoftSections::Circles(circles) => Self::new(circles)?,
            SketchLoftSections::Profiles(profiles) => Self::from_profiles(profiles)?,
        };
        let mut loft = loft.with_output(recipe.output);
        if let Some(path) = recipe.center_line {
            loft = loft.with_center_line(path)?;
        }
        loft.with_placed_section(recipe.placed)?
            .with_takeoff(recipe.takeoff)?
            .with_rails(recipe.rails)?
            .with_closed_loop(recipe.closed)
    }

    /// Choose the result kind (solid or open surface) over the same sections.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::{SketchLoftDefinition, SketchLoftOutput};
    /// # fn as_surface(loft: SketchLoftDefinition) -> SketchLoftDefinition {
    /// loft.with_output(SketchLoftOutput::Surface)
    /// # }
    /// ```
    pub fn with_output(mut self, output: SketchLoftOutput) -> Self {
        self.0.output = output;
        self
    }

    /// Bind a center-line guide curve by authored sketch and entity identity.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::{SketchLoftCenterLine, SketchLoftDefinition};
    /// # fn guide(loft: SketchLoftDefinition, path: SketchLoftCenterLine) {
    /// let _guided = loft.with_center_line(path);
    /// # }
    /// ```
    pub fn with_center_line(mut self, path: SketchLoftCenterLine) -> Result<Self, String> {
        self.0.sections.circles()?;
        if path.sketch.0 == 0
            || path.line.0 == 0
            || self.0.sections.sketches().contains(&path.sketch)
        {
            return Err(format!(
                "Loft center line {path:?}: expected a named line in a separate sketch"
            ));
        }
        self.0.center_line = Some(path);
        Ok(self)
    }

    /// Set the optional intermediate placed section along the center line.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::{SketchLoftDefinition, SketchLoftPlacedSection};
    /// # fn place(loft: SketchLoftDefinition, sec: SketchLoftPlacedSection) {
    /// let _updated = loft.with_placed_section(Some(sec));
    /// # }
    /// ```
    pub fn with_placed_section(
        mut self,
        placed: Option<SketchLoftPlacedSection>,
    ) -> Result<Self, String> {
        if let Some(section) = placed {
            if self.0.center_line.is_none() {
                return Err("A placed Loft section requires a Center Line.".into());
            }
            SketchLoftPlacedSection::new(section.position, section.area_scale)?;
        }
        self.0.placed = placed;
        Ok(self)
    }

    /// Set the weighted tangent takeoff condition on the first section.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::{LoftTakeoffCondition, SketchLoftDefinition};
    /// # fn apply(loft: SketchLoftDefinition, cond: LoftTakeoffCondition) {
    /// let _updated = loft.with_takeoff(Some(cond));
    /// # }
    /// ```
    pub fn with_takeoff(mut self, takeoff: Option<LoftTakeoffCondition>) -> Result<Self, String> {
        if let Some(condition) = takeoff {
            self.0.sections.circles()?;
            if self.0.output != SketchLoftOutput::Surface || self.0.center_line.is_some() {
                return Err(
                    "A weighted takeoff requires a two-section Loft surface without a guide."
                        .into(),
                );
            }
            LoftTakeoffCondition::new(condition.angle_degrees, condition.weight)?;
        }
        self.0.takeoff = takeoff;
        Ok(self)
    }

    /// Bind ordered guide rail curves that the loft surface must follow (#4425).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::{SketchLoftDefinition, SketchLoftRail};
    /// # fn guide(loft: SketchLoftDefinition, rail: SketchLoftRail) {
    /// let _guided = loft.with_rails(vec![rail]);
    /// # }
    /// ```
    pub fn with_rails(mut self, rails: Vec<SketchLoftRail>) -> Result<Self, String> {
        if rails.is_empty() {
            self.0.rails.clear();
            return Ok(self);
        }
        if self.0.center_line.is_some() || self.0.placed.is_some() || self.0.takeoff.is_some() {
            return Err("Loft rails cannot combine with center line, placed, or takeoff.".into());
        }
        let used = self.0.sections.sketches();
        if let Some(bad) = rails
            .iter()
            .find(|r| r.sketch.0 == 0 || r.curve.0 == 0 || used.contains(&r.sketch))
        {
            return Err(format!(
                "Loft guide rail {bad:?}: expected a separate sketch"
            ));
        }
        self.0.rails = rails;
        Ok(self)
    }

    /// Visit the source sketches consumed by this Loft definition.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::SketchLoftDefinition;
    /// # fn count(loft: &SketchLoftDefinition) -> usize {
    /// loft.source_sketches().count()
    /// # }
    /// ```
    pub fn source_sketches(&self) -> impl Iterator<Item = DocumentSketchId> + '_ {
        self.0
            .sections
            .sketches()
            .into_iter()
            .chain(self.0.center_line.map(|path| path.sketch))
            .chain(self.0.rails.iter().map(|rail| rail.sketch))
    }

    /// Borrow the versioned source recipe without resolved geometry.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_loft::SketchLoftDefinition;
    /// # fn inspect(loft: &SketchLoftDefinition) {
    /// let _sections = &loft.recipe().sections;
    /// # }
    /// ```
    pub fn recipe(&self) -> &SketchLoftRecipe {
        &self.0
    }

    pub(crate) fn source_reads(&self) -> FeatureReadFootprint {
        FeatureReadFootprint::new(
            self.source_sketches()
                .map(|sketch| FeatureReadKey::Sketch(sketch.0)),
            false,
        )
    }

    /// Collect source sketches and their transitive datum dependencies.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{eval_source::PartEvalSnapshot, feature::sketch_loft::SketchLoftDefinition};
    /// # fn footprint(loft: &SketchLoftDefinition, snap: &PartEvalSnapshot) {
    /// let _reads = loft.reads(snap);
    /// # }
    /// ```
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, String> {
        let part = snapshot.to_part_eval_snapshot();
        let mut keys = self.source_reads().keys().clone();
        let mut unattributed = false;
        for source in self.source_sketches() {
            spatial::extend_source_sketch_reads(&part, source, &mut keys, &mut unattributed)?;
        }
        Ok(FeatureReadFootprint::new(keys, unattributed))
    }

    /// Resolve current circle sections and optional center-line guide for preview or replay.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{eval_source::PartEvalSnapshot, feature::{sketch_loft::SketchLoftDefinition, work_geometry::WorkGeometryEvaluation}};
    /// # fn resolve(loft: &SketchLoftDefinition, snap: &PartEvalSnapshot, datums: &WorkGeometryEvaluation) {
    /// let _resolved = loft.resolve(snap, datums);
    /// # }
    /// ```
    pub fn resolve(
        &self,
        snapshot: &DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchLoft, String> {
        let [first, last] = self.0.sections.circles()?;
        let sections = [
            spatial::resolve_section(snapshot, datums, first)?,
            spatial::resolve_section(snapshot, datums, last)?,
        ];
        let center_line = self.resolve_center_line(snapshot, datums)?;
        Ok(ResolvedSketchLoft {
            sections,
            output: self.0.output,
            center_line,
            placed: self.0.placed,
            takeoff: self.0.takeoff,
            closed: self.0.closed,
        })
    }

    fn resolve_center_line(
        &self,
        snapshot: &DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<Option<ResolvedLoftCenterLine>, String> {
        self.0
            .center_line
            .map(|path| spatial::resolve_center_line(snapshot, datums, path))
            .transpose()
    }
}
