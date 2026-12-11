// SPDX-License-Identifier: GPL-2.0-only
//! Transient sketch selection state shared between GUI, command routing, and sketch presentation.

use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};

/// Transient authored identities selected by the active document owner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewportSketchSelection {
    pub sketches: Vec<DocumentSketchId>,
    pub entities: Vec<(DocumentSketchId, SketchLocalEntityId)>,
    /// Entities visually highlighted in selection color via a selected geometric constraint.
    pub related_entities: Vec<(DocumentSketchId, SketchLocalEntityId)>,
    pub spline_handles: Vec<(DocumentSketchId, SketchLocalEntityId, usize)>,
    pub spline_handles_hidden: bool,
    pub spline_polygon_segments: Vec<(DocumentSketchId, SketchLocalEntityId, usize)>,
    pub hidden_spline_polygons: Vec<(DocumentSketchId, SketchLocalEntityId)>,
    /// When true, Show Format is toggled off so entity color/type/weight overrides render as default.
    pub formats_hidden: bool,
}

impl ViewportSketchSelection {
    /// Return a canonically sorted and deduplicated copy for deterministic cache comparison.
    ///
    /// Example: `let normalized = selection.normalized();`
    pub fn normalized(&self) -> Self {
        let mut selection = self.clone();
        selection.sketches.sort_by_key(|id| id.0);
        selection.sketches.dedup();
        selection
            .entities
            .sort_by_key(|(sketch, entity)| (sketch.0, entity.0));
        selection.entities.dedup();
        selection
            .related_entities
            .sort_by_key(|(sketch, entity)| (sketch.0, entity.0));
        selection.related_entities.dedup();
        selection
            .spline_handles
            .sort_by_key(|(sketch, entity, index)| (sketch.0, entity.0, *index));
        selection.spline_handles.dedup();
        selection
            .spline_polygon_segments
            .sort_by_key(|(sketch, entity, index)| (sketch.0, entity.0, *index));
        selection.spline_polygon_segments.dedup();
        selection
            .hidden_spline_polygons
            .sort_by_key(|(sketch, entity)| (sketch.0, entity.0));
        selection.hidden_spline_polygons.dedup();
        selection
    }
}
