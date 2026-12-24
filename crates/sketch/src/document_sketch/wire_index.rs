// SPDX-License-Identifier: GPL-2.0-only
//! The only translation between the identity of a sketch and its index in the API (#4437).
//!
//! An API index is a position in a list. An identity is a number that all entities and features of
//! the document share, thus the two agree only for the first sketch of a new part.
use super::{
    DocumentSketchId, DocumentSketchReferenceIndex, DocumentSketches, PlacedSketch, SketchError,
    missing_sketch,
};
use crate::spatial_sketch::SpatialSketch;
use oblikovati_foundation::DocumentGuid;

impl DocumentSketches {
    /// Find a 2D sketch by a wire `sketchIndex`, which is its position in the list of sketches.
    /// An identity is never accepted here, because one number could then name two sketches (#4437).
    /// Example: `document.at_wire_index(0)?` is the first sketch.
    pub fn at_wire_index(&self, index: i64) -> Result<&PlacedSketch, SketchError> {
        let position = usize::try_from(index).ok();
        let sketch = position.and_then(|position| self.sketches.get(position));
        sketch.ok_or_else(|| wrong_index(index, self.sketches.len()))
    }

    /// The wire `sketchIndex` of a 2D sketch. Example: `document.wire_index(id)? == 0`.
    pub fn wire_index(&self, id: DocumentSketchId) -> Result<i64, SketchError> {
        let position = self.sketches.iter().position(|sketch| sketch.id == id);
        let position = position.and_then(|position| i64::try_from(position).ok());
        position.ok_or_else(|| missing_sketch(id))
    }

    /// The identities of the sketches in the order of a path index: 2D sketches, then 3D sketches.
    fn path_order(&self) -> impl Iterator<Item = DocumentSketchId> + '_ {
        let planar = self.sketches.iter().map(PlacedSketch::id);
        planar.chain(self.spatial_sketches().iter().map(SpatialSketch::id))
    }

    /// Find a 2D or 3D sketch by the index of a path or a curve; the 3D sketches come last.
    /// Example: `document.at_path_index(0)?` is the first 2D sketch.
    pub fn at_path_index(&self, index: i64) -> Result<DocumentSketchId, SketchError> {
        let position = usize::try_from(index).ok();
        let id = position.and_then(|position| self.path_order().nth(position));
        id.ok_or_else(|| wrong_index(index, self.path_order().count()))
    }

    /// The path index of a 2D or 3D sketch. Example: `document.path_index(id)? == 0`.
    pub fn path_index(&self, id: DocumentSketchId) -> Result<i64, SketchError> {
        let position = self.path_order().position(|known| known == id);
        let position = position.and_then(|position| i64::try_from(position).ok());
        position.ok_or_else(|| missing_sketch(id))
    }

    /// Change each API reference key of a sketch or an entity into the text that a selection uses,
    /// such as `sketch:4/entity/9`. Other texts stay as they are.
    /// Example: `document.selection_items(guid, refs)?`.
    pub fn selection_items(
        &self,
        guid: DocumentGuid,
        references: Vec<String>,
    ) -> Result<Vec<String>, SketchError> {
        // A pick in the window sends item texts; only an API key costs an index of the document.
        let is_key = |text: &String| text.parse::<DocumentGuid>().is_ok();
        if !references.iter().any(is_key) {
            return Ok(references);
        }
        let index = DocumentSketchReferenceIndex::new(self, guid)?;
        let item = |key: String| match index.resolve(&key) {
            None => key,
            Some(target) => match target.entity {
                None => format!("sketch:{}", target.sketch.0),
                Some(entity) => format!("sketch:{}/entity/{}", target.sketch.0, entity.0),
            },
        };
        Ok(references.into_iter().map(item).collect())
    }
}

fn wrong_index(index: i64, count: usize) -> SketchError {
    SketchError::Definition(format!(
        "sketchIndex {index}: expected a position below {count}"
    ))
}
