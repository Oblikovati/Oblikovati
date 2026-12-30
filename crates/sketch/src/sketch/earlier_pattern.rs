// SPDX-License-Identifier: GPL-2.0-only
//! The rectangular pattern of the recipe versions 16 to 26 (#4430). The nightly builds of December
//! 2026 saved it. Its distances are parameters, and its boundary is a list of sketch curves.

use super::{
    PatternDefinition, Sketch2D, SketchEntityId, SketchPattern, SketchPatternBoundary,
    SketchPatternBoundaryMode, SketchPatternBoundaryRegion, SketchPatternDirection,
    SketchPatternMember, SketchRectangularPattern, SketchRectangularPatternDefinition,
};
use std::collections::BTreeSet;

/// The recipe versions with this record.
pub(crate) const EARLIER_PATTERN_VERSIONS: std::ops::Range<u32> = 16..27;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EarlierRectangularPattern {
    pub id: SketchEntityId,
    definition: EarlierDefinition,
    members: Vec<SketchPatternMember<[u32; 2]>>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EarlierDefinition {
    seed: Vec<SketchEntityId>,
    counts: [u32; 2],
    /// Unit vectors that contain the sign.
    directions: [[f64; 2]; 2],
    /// The parameters of the distances.
    spacing: [u64; 2],
    fitted: bool,
    suppressed: BTreeSet<[u32; 2]>,
    #[serde(default)]
    options: EarlierOptions,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EarlierOptions {
    #[serde(default)]
    symmetric: [bool; 2],
    #[serde(default)]
    direction2_enabled: bool,
    /// The counts of the user when one of them had a fraction.
    #[serde(default)]
    count_values: Option<[f64; 2]>,
    #[serde(default)]
    boundary: Option<EarlierBoundary>,
    /// The copies that the boundary left out. The new record calculates them.
    #[serde(default)]
    boundary_excluded: BTreeSet<[u32; 2]>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EarlierBoundary {
    /// Each region is a circle or a closed loop of lines.
    #[serde(default)]
    regions: Vec<Vec<SketchEntityId>>,
    #[serde(default)]
    inclusion: EarlierInclusion,
    #[serde(default)]
    base_point: Option<[f64; 2]>,
    /// The point that gave `base_point`. The old rule did not use it.
    #[serde(default, rename = "base_point_entity")]
    _base_point_entity: Option<SketchEntityId>,
}

#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
enum EarlierInclusion {
    #[default]
    Geometry,
    Centroids,
    OccurrenceBasePoints,
}

impl From<EarlierInclusion> for SketchPatternBoundaryMode {
    fn from(rule: EarlierInclusion) -> Self {
        match rule {
            EarlierInclusion::Geometry => Self::Geometry,
            EarlierInclusion::Centroids => Self::Centroids,
            EarlierInclusion::OccurrenceBasePoints => Self::BasePoint,
        }
    }
}

impl EarlierRectangularPattern {
    /// The same pattern as a record of the present version, with the same copies. `length_of` gives
    /// the value of a parameter in centimeters.
    ///
    /// # Errors
    /// Tells the value that the present record cannot have.
    ///
    /// Example: `earlier.upgraded(&sketch, |id| lengths.get(&id).copied())?`.
    pub(crate) fn upgraded(
        self,
        sketch: &Sketch2D,
        length_of: impl Fn(u64) -> Option<f64>,
    ) -> Result<SketchRectangularPattern, String> {
        let definition = self.definition.upgraded(sketch, length_of)?;
        definition.validate().map_err(|cause| cause.to_string())?;
        self.require_same_copies(&definition, sketch)?;
        Ok(SketchPattern {
            id: self.id,
            definition,
            members: self.members,
        })
    }

    /// Dimensions and constraints refer to the copies, thus the new settings must make exactly
    /// the copies that are in the file.
    fn require_same_copies(
        &self,
        definition: &SketchRectangularPatternDefinition,
        sketch: &Sketch2D,
    ) -> Result<(), String> {
        let made = definition.occurrences(sketch, false).into_iter();
        let made: Vec<_> = made.map(|(index, _)| index).collect();
        let saved: Vec<_> = self.members.iter().map(|member| member.index).collect();
        if made != saved {
            let left_out = &self.definition.options.boundary_excluded;
            return Err(format!(
                "copies {saved:?} without {left_out:?}: expected {made:?} from its settings"
            ));
        }
        self.require_entities(sketch)
    }

    /// Each copy has one entity of the sketch for each seed, and no entity is there two times.
    fn require_entities(&self, sketch: &Sketch2D) -> Result<(), String> {
        let seeds = self.definition.seed.len();
        let is_complete = |member: &SketchPatternMember<[u32; 2]>| member.entities.len() == seeds;
        if !self.members.iter().all(is_complete) {
            return Err(format!("copies: expected {seeds} entities in each one"));
        }
        let copies = self.members.iter().flat_map(|member| &member.entities);
        let mut all = self.definition.seed.iter().chain(copies);
        let mut known = BTreeSet::new();
        let wrong = all.find(|id| sketch.entity_kind(**id).is_err() || !known.insert(**id));
        wrong.map_or(Ok(()), |id| {
            Err(format!(
                "entity {id:?}: expected one entity of the sketch for each copy"
            ))
        })
    }
}

impl EarlierDefinition {
    fn upgraded(
        &self,
        sketch: &Sketch2D,
        length_of: impl Fn(u64) -> Option<f64>,
    ) -> Result<SketchRectangularPatternDefinition, String> {
        // Files from before the switch for the second direction have only its count.
        let has_second = self.options.direction2_enabled || self.counts[1] > 1;
        let axes = 0..=usize::from(has_second);
        let directions: Result<_, String> = axes.map(|it| self.direction(it, &length_of)).collect();
        let boundary = self.options.boundary.as_ref();
        Ok(SketchRectangularPatternDefinition {
            seed: self.seed.clone(),
            directions: directions?,
            fitted: self.fitted,
            suppressed: self.suppressed.clone(),
            boundary: boundary.map_or(Ok(None), |it| it.upgraded(sketch))?,
        })
    }

    fn direction(
        &self,
        axis: usize,
        length_of: impl Fn(u64) -> Option<f64>,
    ) -> Result<SketchPatternDirection, String> {
        let parameter = self.spacing[axis];
        let spacing = length_of(parameter).filter(|length| *length > 0.0);
        let spacing = spacing.ok_or_else(|| {
            format!("distance of parameter {parameter}: expected a length of more than 0")
        })?;
        let (vector, reverse) = forward(self.directions[axis]);
        Ok(SketchPatternDirection {
            vector,
            count: self.count(axis)?,
            spacing,
            reverse,
            symmetric: self.options.symmetric[axis],
            parameter: Some(parameter),
        })
    }

    /// The old pattern rounded a count with a fraction to the nearest number, and the new one goes
    /// up. 2.5 is three copies in the two records, but 2.3 was two copies.
    fn count(&self, axis: usize) -> Result<f64, String> {
        let whole = f64::from(self.counts[axis]);
        let typed = self.options.count_values.map_or(whole, |it| it[axis]);
        if typed.ceil() == whole {
            return Ok(typed);
        }
        Err(format!(
            "count {typed} with {whole} copies: expected {} copies",
            typed.ceil()
        ))
    }
}

/// The direction as a new pick gives it, to the right or up, and true when the copies go back.
fn forward([x, y]: [f64; 2]) -> ([f64; 2], bool) {
    let is_vertical = x.abs() <= crate::tolerances::PARAMETRIC_TOL;
    let is_back = if is_vertical { y < 0.0 } else { x < 0.0 };
    let side = if is_back { -1.0 } else { 1.0 };
    // An exact axis has no sign on its zero.
    ([x * side + 0.0, y * side + 0.0], is_back)
}

impl EarlierBoundary {
    fn upgraded(&self, sketch: &Sketch2D) -> Result<Option<SketchPatternBoundary>, String> {
        let regions = self.regions.iter().map(|curves| region_of(sketch, curves));
        let regions: Vec<_> = regions.collect::<Result<_, _>>()?;
        let mut regions = regions.into_iter();
        // A boundary without a region left out no copy.
        let first = regions.next();
        Ok(first.map(|region| SketchPatternBoundary {
            region,
            more_regions: regions.collect(),
            mode: self.inclusion.into(),
            base_point: self.base_point,
        }))
    }
}

fn region_of(
    sketch: &Sketch2D,
    curves: &[SketchEntityId],
) -> Result<SketchPatternBoundaryRegion, String> {
    let expected = || format!("boundary {curves:?}: expected a circle or a closed loop of lines");
    if let [circle] = curves {
        let circle = sketch.circle(*circle).map_err(|_| expected())?;
        let center = sketch.point(circle.center).map_err(|_| expected())?;
        return Ok(SketchPatternBoundaryRegion::Circle {
            center: center.position,
            radius: circle.radius,
        });
    }
    let corners = loop_corners(sketch, curves).ok_or_else(expected)?;
    Ok(SketchPatternBoundaryRegion::Polygon(corners))
}

/// The corners of a closed loop of lines. The file has the lines in the order of the loop.
fn loop_corners(sketch: &Sketch2D, lines: &[SketchEntityId]) -> Option<Vec<[f64; 2]>> {
    let [start, mut end] = sketch.line(*lines.first()?).ok()?.endpoints;
    let mut corners = vec![start];
    for line in &lines[1..] {
        corners.push(end);
        let [from, to] = sketch.line(*line).ok()?.endpoints;
        end = match end {
            it if it == from => to,
            it if it == to => from,
            _ => return None,
        };
    }
    let is_closed = end == start && corners.len() >= 3;
    let mut places = corners
        .into_iter()
        .map(|id| Some(sketch.point(id).ok()?.position));
    is_closed.then(|| places.by_ref().collect())?
}

#[cfg(test)]
#[path = "earlier_pattern_tests.rs"]
mod tests;
