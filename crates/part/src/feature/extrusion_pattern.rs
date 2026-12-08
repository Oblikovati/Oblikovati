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

/// A resolved feature or solid tool input for generalized pattern evaluation (#3918).
pub enum PatternFeatureSource<'a> {
    Prism(Box<PatternPrismSource<'a>>),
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
