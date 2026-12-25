// SPDX-License-Identifier: GPL-2.0-only
use super::{
    FeatureId, move_body::ResolvedBodyMotion, rectangular_pattern::PatternBoundaryInclusion,
};
use std::collections::BTreeSet;

/// Model-space placement addressed by signed offsets from the authored seed cell.
#[derive(Clone, Copy, Debug)]
pub struct ExtrusionPatternOccurrence {
    pub offset: [i64; 2],
    pub motion: ResolvedBodyMotion,
}

/// A resolved extrusion tool and its operation, borrowed from the authored source feature.
pub struct PatternPrismSource<'a> {
    pub source: FeatureId,
    pub prism: super::sketch_prism::ResolvedSketchPrism<'a>,
    pub operation: super::sketch_prism::PrismBoolean,
}

/// Resolved tool geometry kind for generalized feature pattern and mirror replay (#4367).
pub enum PatternToolKind<'a> {
    Prism(Box<super::sketch_prism::ResolvedSketchPrism<'a>>),
    Revolve(Box<super::sketch_revolve::ResolvedSketchRevolve<'a>>),
    Sweep(Box<super::sketch_sweep::ResolvedSketchSweep<'a>>),
}

/// A resolved boolean tool feature with optional upstream mirror reflections (#4367).
pub struct PatternToolSource<'a> {
    pub source: FeatureId,
    pub kind: PatternToolKind<'a>,
    pub operation: super::sketch_prism::PrismBoolean,
    pub pre_motions: Vec<ResolvedBodyMotion>,
}

/// A resolved feature or solid tool input for generalized pattern evaluation (#3918).
pub enum PatternFeatureSource<'a> {
    Prism(Box<PatternPrismSource<'a>>),
    Tool(Box<PatternToolSource<'a>>),
    Chamfer { source: FeatureId, distance: f64 },
    SolidBody { source: FeatureId },
}

/// Resolved boundary extent constraints evaluated against a named planar face (#3918).
#[derive(Clone, Debug)]
pub struct ResolvedPatternBoundary {
    pub face: Vec<u8>,
    pub offset_cm: f64,
    pub inclusion: PatternBoundaryInclusion,
    pub occurrence_base: Option<[f64; 3]>,
    /// The point must also be on the plane of the face; a turned occurrence only goes over it.
    pub needs_contact: bool,
    /// The kind of pattern, for the message of a failure.
    pub pattern: &'static str,
}

impl ResolvedPatternBoundary {
    pub(crate) fn failure(&self, cause: &str) -> String {
        format!("Edit {} pattern failed: {cause}", self.pattern)
    }
}

pub(super) fn validate_sources(sources: &[FeatureId]) -> Result<(), String> {
    let unique: BTreeSet<_> = sources.iter().copied().collect();
    if unique.is_empty() || unique.len() != sources.len() || unique.contains(&FeatureId(0)) {
        return Err(format!(
            "pattern sources {:?}: expected distinct feature identities",
            sources
        ));
    }
    Ok(())
}
