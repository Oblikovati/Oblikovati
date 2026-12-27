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
        sort_dedup(&mut selection.sketches, |id| id.0);
        sort_dedup(&mut selection.entities, |(s, e)| (s.0, e.0));
        sort_dedup(&mut selection.related_entities, |(s, e)| (s.0, e.0));
        sort_dedup(&mut selection.spline_handles, |(s, e, i)| (s.0, e.0, *i));
        sort_dedup(&mut selection.spline_polygon_segments, |(s, e, i)| {
            (s.0, e.0, *i)
        });
        sort_dedup(&mut selection.hidden_spline_polygons, |(s, e)| (s.0, e.0));
        selection
    }
}

fn sort_dedup<T: PartialEq, K: Ord>(items: &mut Vec<T>, key: impl Fn(&T) -> K) {
    items.sort_by_key(key);
    items.dedup();
}
