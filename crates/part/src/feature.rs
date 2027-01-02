// SPDX-License-Identifier: GPL-2.0-only
//! Ordered authored feature state, separate from kernel execution and caches.
//! Go provenance: `model/feature/{engine,reorder,engine_graph}.go`, aa8297d1.

mod edits;
mod scalar_ownership;
mod scalar_parameters;
pub use scalar_ownership::{FeatureScalarBinding, FeatureScalarOwnershipError};
pub mod bend_part;
pub(crate) mod body_placement;
pub mod boundary_patch;
pub mod chamfer;
pub mod chamfer_options;
pub mod circular_pattern;
pub mod combine;
pub mod copy_object;
pub mod delete_face;
pub mod derived_part;
pub mod direct_edit;
pub mod draft;
mod error;
mod evaluation;
pub mod extend_surface;
pub mod extrusion_pattern;
pub mod fillet;
pub mod fillet_options;
pub mod finish;
pub mod fit_mesh_face;
mod footprint;
pub mod freeform;
pub mod hole;
pub mod imate;
pub mod imported_model;
pub mod mark;
pub mod mirror;
pub mod move_body;
pub mod non_parametric_base;
pub mod part;
pub mod rectangular_pattern;
pub mod repair_bodies;
pub mod replace_face;
mod replay;
pub(crate) mod rigid_point;
pub mod ruled_surface;
pub mod sculpt;
pub mod shell;
pub mod simplify;
pub mod sketch_coil;
pub mod sketch_decal;
pub mod sketch_driven_pattern;
pub mod sketch_emboss;
pub mod sketch_loft;
pub mod sketch_prism;
pub mod sketch_revolve;
pub mod sketch_rib;
pub mod sketch_sweep;
pub mod slot;
pub mod split;
pub mod stitch;
mod suppression;
pub mod surface_trim;
pub mod surfacing_feature;
pub mod thicken_offset;
pub mod thin_feature;
pub mod thread;
pub mod ucs;
pub mod ucs_member;
pub mod unwrap;
mod validation;
pub mod work_axis;
pub mod work_geometry;
pub mod work_plane;
pub mod work_point;
pub mod zero_transforms;

use crate::dependency::DependencyGraph;
pub use error::FeatureSequenceError;
#[cfg(test)]
pub use evaluation::FeatureReplayMismatch;
pub use evaluation::{
    FeatureEvaluationStatus, FeatureHealthRecord, FeatureReplayController, FeatureReplayError,
    FeatureReplayStep,
};
pub use footprint::{FeatureReadFootprint, FeatureReadKey};
pub use replay::FeatureReplayRange;
#[cfg(test)]
pub use suppression::FeatureSuppressionComparison;
pub use suppression::{
    FeatureSuppressionCondition, FeatureSuppressionError, FeatureSuppressionRecipe,
};

/// Permanent document-local identity; reservation belongs outside undo snapshots.
pub use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Owned definition and its authored edit boundaries, without geometry caches.
#[derive(Clone, Debug, PartialEq)]
pub struct AuthoredFeature<Definition> {
    id: FeatureId,
    name: String,
    definition: Definition,
    suppressed: bool,
    construction_datum: bool,
    datum_visible: bool,
    shows_name: bool,
    plane_normal_flipped: bool,
    plane_display: work_geometry::WorkPlaneDisplaySettings,
    reads: FeatureReadFootprint,
    definition_reads: FeatureReadFootprint,
    owned_scalars: Vec<FeatureScalarBinding>,
    condition: Option<FeatureSuppressionCondition>,
}

/// Recipe order shared by future concrete feature definitions and the evaluator.
#[derive(Clone, Debug)]
pub struct FeatureSequence<Definition> {
    features: std::sync::Arc<Vec<AuthoredFeature<Definition>>>,
    dependencies: std::sync::Arc<DependencyGraph<FeatureId>>,
    end_of_part: Option<usize>,
}

impl<Definition> Default for FeatureSequence<Definition> {
    fn default() -> Self {
        Self {
            features: std::sync::Arc::new(Vec::new()),
            dependencies: std::sync::Arc::new(DependencyGraph::default()),
            end_of_part: None,
        }
    }
}

impl<Definition> AuthoredFeature<Definition> {
    /// Construct an owned authored entry; example: `AuthoredFeature::new(FeatureId(1), "Plane", plane, reads)`.
    pub fn new(id: FeatureId, name: &str, def: Definition, reads: FeatureReadFootprint) -> Self {
        Self {
            id,
            name: name.into(),
            definition: def,
            suppressed: false,
            construction_datum: false,
            datum_visible: true,
            shows_name: false,
            plane_normal_flipped: false,
            plane_display: Default::default(),
            definition_reads: reads.clone(),
            owned_scalars: Vec::new(),
            reads,
            condition: None,
        }
    }

    /// Inspect stable identity; example: `feature.id()` survives reorder.
    pub fn id(&self) -> FeatureId {
        self.id
    }

    /// Inspect the editable label; example: `feature.name()` for the browser.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Read the owned typed recipe; example: `feature.definition()` during replay.
    pub fn definition(&self) -> &Definition {
        &self.definition
    }

    /// Inspect explicit suppression; example: `feature.suppressed()` selects pass-through.
    pub fn suppressed(&self) -> bool {
        self.suppressed
    }

    /// Inspect attributed reads; example: `feature.reads().keys()` for dependency queries.
    pub fn reads(&self) -> &FeatureReadFootprint {
        &self.reads
    }

    /// Inspect an authored parameter condition; example: `feature.suppression_condition()`.
    pub fn suppression_condition(&self) -> Option<FeatureSuppressionCondition> {
        self.condition
    }
}

impl<Definition> FeatureSequence<Definition> {
    /// Read program order without permitting edits outside validation; example: `sequence.features()[0].id()`.
    pub fn features(&self) -> &[AuthoredFeature<Definition>] {
        &self.features
    }

    /// Resolve exactly one stable identity; example: `sequence.get(FeatureId(1))?`.
    pub fn get(&self, id: FeatureId) -> Result<&AuthoredFeature<Definition>, FeatureSequenceError> {
        Ok(&self.features[self.position(id)?])
    }

    /// Read the exclusive cutoff, or None for all features; example: `sequence.end_of_part()`.
    pub fn end_of_part(&self) -> Option<usize> {
        self.end_of_part
    }

    /// Read the evaluated prefix length; example: `&sequence.features()[..sequence.effective_end()]`.
    pub fn effective_end(&self) -> usize {
        self.end_of_part
            .unwrap_or(self.features.len())
            .min(self.features.len())
    }
}

impl<Definition: Clone> FeatureSequence<Definition> {
    /// Return a copy of the sequence with each feature's suppression resolved by `resolve`.
    pub fn with_effective_suppression(&self, resolve: impl Fn(FeatureId, bool) -> bool) -> Self {
        if self
            .features
            .iter()
            .all(|feature| resolve(feature.id, feature.suppressed) == feature.suppressed)
        {
            return self.clone();
        }
        let mut sequence = self.clone();
        for feature in std::sync::Arc::make_mut(&mut sequence.features) {
            feature.suppressed = resolve(feature.id, feature.suppressed);
        }
        sequence
    }
}
