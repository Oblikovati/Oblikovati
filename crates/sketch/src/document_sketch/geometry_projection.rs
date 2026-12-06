// SPDX-License-Identifier: GPL-2.0-only
//! Persistent associative 2D sketch geometry projections (sketch recipe version 19).
use super::{DocumentSketchId, DocumentSketches, PlacedSketch, PlacedSketchRecipe};
use crate::{
    feature::{FeatureId, work_axis::WorkAxisReference},
    sketch::{SketchConstraintId, SketchEntityId, SketchError},
};

/// Source identity for one associatively projected 2D sketch entity.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SketchProjectionSource {
    /// Entity projected from another 2D sketch in the same document.
    SketchEntity {
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    },
    /// Origin work axis projected into the sketch plane.
    OriginAxis(WorkAxisReference),
    /// Origin center point projected into the sketch plane.
    OriginCenterPoint,
    /// Named solid edge projected into the sketch plane.
    SolidEdge { feature: FeatureId, key: Vec<u8> },
    /// Named solid vertex projected into the sketch plane.
    SolidVertex { feature: FeatureId, key: Vec<u8> },
    /// Cut-edge curve produced by intersecting a visible solid body with the sketch plane.
    CutEdge { feature: FeatureId, index: u32 },
    /// Unfolded sheet-metal face boundary segment created by Project Flat Pattern.
    FlatPatternFace {
        feature: FeatureId,
        key: Vec<u8>,
        index: u32,
    },
}

/// One 2D curve produced by intersecting a solid body with an active sketch plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CutEdgeCurve2D {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    Circle {
        center: [f64; 2],
        radius: f64,
    },
    Arc {
        center: [f64; 2],
        start: [f64; 2],
        end: [f64; 2],
        counter_clockwise: bool,
    },
}

/// Authored association for one projected 2D sketch entity and its owned points.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchGeometryProjection {
    pub entity: SketchEntityId,
    pub points: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground_constraint: Option<SketchConstraintId>,
    pub source: SketchProjectionSource,
}

impl PlacedSketch {
    /// Inspect projected geometry associations on this sketch in authored order.
    pub fn geometry_projections(&self) -> &[SketchGeometryProjection] {
        &self.geometry_projections
    }

    /// Find the projected geometry record owning a curve or point entity.
    pub fn geometry_projection_for(
        &self,
        entity: SketchEntityId,
    ) -> Option<&SketchGeometryProjection> {
        self.geometry_projections
            .iter()
            .find(|proj| proj.entity == entity || proj.points.contains(&entity))
    }

    /// Return whether a given entity or owned point belongs to a projected reference.
    pub fn is_projected_entity(&self, entity: SketchEntityId) -> bool {
        self.geometry_projection_for(entity).is_some()
    }

    /// Whether this sketch explicitly owns any associative `CutEdge` projections.
    pub fn has_cut_edge_projections(&self) -> bool {
        self.geometry_projections
            .iter()
            .any(|p| matches!(p.source, SketchProjectionSource::CutEdge { .. }))
    }

    /// Count of associative `CutEdge` projection records on this sketch.
    pub fn cut_edge_projection_count(&self) -> usize {
        self.geometry_projections
            .iter()
            .filter(|p| matches!(p.source, SketchProjectionSource::CutEdge { .. }))
            .count()
    }

    /// Next monotonic cut-edge index for appending new `CutEdge` projections.
    pub fn next_cut_edge_index(&self) -> u32 {
        self.geometry_projections
            .iter()
            .filter_map(|p| match p.source {
                SketchProjectionSource::CutEdge { index, .. } => Some(index + 1),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    }

    /// Curve entity IDs owned by associative `CutEdge` projections from `feature`.
    pub fn cut_edge_entities_for_feature(&self, feature: FeatureId) -> Vec<SketchEntityId> {
        self.geometry_projections
            .iter()
            .filter(|p| {
                matches!(
                    p.source,
                    SketchProjectionSource::CutEdge { feature: f, .. } if f == feature
                )
            })
            .map(|p| p.entity)
            .collect()
    }

    /// All curve and point entity IDs owned exclusively by `CutEdge` projections (sorted, deduped).
    pub fn cut_edge_owned_entities(&self) -> Vec<SketchEntityId> {
        let mut ids = Vec::new();
        for proj in &self.geometry_projections {
            if matches!(proj.source, SketchProjectionSource::CutEdge { .. }) {
                ids.push(proj.entity);
                ids.extend_from_slice(&proj.points);
            }
        }
        ids.sort_by_key(|id| id.0);
        ids.dedup();
        ids
    }
}

impl DocumentSketches {
    /// Replace the projected geometry records for one sketch.
    pub fn set_geometry_projections(
        &mut self,
        id: DocumentSketchId,
        projections: Vec<SketchGeometryProjection>,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        if self.sketches[index].geometry_projections == projections {
            return Ok(());
        }
        self.sketches[index].geometry_projections = projections;
        self.sketches[index].evaluation = None;
        Ok(())
    }

    /// Append new associative `CutEdge` projection records while preserving all existing records.
    pub fn append_cut_edge_projections(
        &mut self,
        id: DocumentSketchId,
        added: Vec<(FeatureId, u32, SketchEntityId, Vec<SketchEntityId>)>,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        let mut next = self.sketches[index].geometry_projections.clone();
        for (feature, cut_idx, entity, points) in added {
            next.push(SketchGeometryProjection {
                entity,
                points,
                ground_constraint: None,
                source: SketchProjectionSource::CutEdge {
                    feature,
                    index: cut_idx,
                },
            });
        }
        self.set_geometry_projections(id, next)
    }

    /// Replace only `CutEdge` projection records while preserving all non-`CutEdge` projections.
    pub fn replace_cut_edge_projections(
        &mut self,
        id: DocumentSketchId,
        cut_edges: Vec<(FeatureId, u32, SketchEntityId, Vec<SketchEntityId>)>,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        let mut next: Vec<_> = self.sketches[index]
            .geometry_projections
            .iter()
            .filter(|p| !matches!(p.source, SketchProjectionSource::CutEdge { .. }))
            .cloned()
            .collect();
        for (feature, cut_idx, entity, points) in cut_edges {
            next.push(SketchGeometryProjection {
                entity,
                points,
                ground_constraint: None,
                source: SketchProjectionSource::CutEdge {
                    feature,
                    index: cut_idx,
                },
            });
        }
        self.set_geometry_projections(id, next)
    }

    pub(super) fn restore_geometry_projections(
        &mut self,
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<(), SketchError> {
        if version < 19 && !recipe.geometry_projections.is_empty() {
            return Err(SketchError::Definition(format!(
                "sketch {:?} geometry projections in recipe version {version}: expected version 19",
                recipe.id
            )));
        }
        self.set_geometry_projections(recipe.id, recipe.geometry_projections.clone())
    }
}
