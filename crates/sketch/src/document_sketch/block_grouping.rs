// SPDX-License-Identifier: GPL-2.0-only
//! Group sketch geometry into a block: the geometry moves into a definition, and one instance takes
//! its place (#4430).
use super::{DocumentSketchId, DocumentSketches, SketchBlockInstance, SketchError};
use crate::sketch::{Sketch2D, SketchEntityId, SketchSelectionTransform};
use oblikovati_foundation::RecipeIdAllocator;

/// What the user gives to Create Block; example: `BlockGrouping { name: "Rib".into(), ..Default::default() }`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BlockGrouping {
    /// The user can leave the name empty.
    pub name: String,
    pub description: String,
    /// The view shows a mark at the insertion point.
    pub insertion_point_visible: bool,
    pub insertion_point: [f64; 2],
    pub entities: Vec<SketchEntityId>,
}

impl DocumentSketches {
    /// The name for the next block: the number of definitions plus one, or the first number after
    /// it that is free. Example: `Block3` in a document with the blocks `Block1` and `a`.
    pub(crate) fn next_block_name(&self) -> String {
        let is_free = |name: &String| self.block_definitions.iter().all(|it| it.name() != name);
        let names = (self.block_definitions.len() + 1..).map(|number| format!("Block{number}"));
        names.into_iter().find(is_free).unwrap_or_default()
    }

    /// Move the selected geometry into a new definition, and place one instance where it was.
    /// A refused grouping changes nothing.
    pub(crate) fn group_into_block(
        &mut self,
        sketch: DocumentSketchId,
        block: &BlockGrouping,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let mut candidate = self.clone();
        let mut source = candidate.get(sketch)?.geometry().clone();
        let (captured, _) = source.extract_block_geometry(&block.entities)?;
        let instance = SketchEntityId(ids.allocate().map_err(refused_identity)?);
        candidate.define_grouping(block, &captured)?;
        candidate.replace_geometry(sketch, source)?;
        let place = block.insertion_point;
        let placed = SketchBlockInstance::new(instance, &block.name, place, 0.0, 1.0)?;
        candidate.insert_block_instance(sketch, placed)?;
        *self = candidate;
        Ok(instance)
    }

    fn define_grouping(
        &mut self,
        block: &BlockGrouping,
        captured: &Sketch2D,
    ) -> Result<(), SketchError> {
        self.define_block_geometry_with_metadata(
            &block.name,
            block.description.clone(),
            block.insertion_point_visible,
            moved_to_origin(captured, block.insertion_point)?,
            true,
        )?;
        Ok(())
    }
}

impl DocumentSketches {
    /// Copy the geometry of a placed block into its sketch, where the sketch tools can change it.
    /// The new entities have identities above the returned one. The block itself stays until
    /// [`Self::replace_edited_block`], thus its definition is complete at each time.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchEntityId};
    /// let mut sketches = DocumentSketches::default();
    /// let (sketch, block) = (DocumentSketchId(1), SketchEntityId(2));
    /// assert!(sketches.open_block(sketch, block, &mut Default::default()).is_err());
    /// ```
    pub fn open_block(
        &mut self,
        sketch: DocumentSketchId,
        instance: SketchEntityId,
        ids: &mut RecipeIdAllocator,
    ) -> Result<u64, SketchError> {
        let block = self.placed_block(sketch, instance)?;
        let source = self.definition_geometry(block.definition())?;
        let mut target = self.get(sketch)?.geometry().clone();
        let mark = ids.high_water();
        let place = SketchSelectionTransform::Similarity {
            position: block.position(),
            radians: block.rotation(),
            scale: block.scale(),
        };
        copy_all(&source, &mut target, place, ids)?;
        self.replace_geometry(sketch, target)?;
        Ok(mark)
    }

    /// Give the definition of a placed block the entities with an identity above `mark`, and take
    /// them out of the sketch. Each instance of the definition then shows the new geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchEntityId};
    /// let mut sketches = DocumentSketches::default();
    /// let (sketch, block) = (DocumentSketchId(1), SketchEntityId(2));
    /// assert!(sketches.replace_edited_block(sketch, block, 9).is_err());
    /// ```
    pub fn replace_edited_block(
        &mut self,
        sketch: DocumentSketchId,
        instance: SketchEntityId,
        mark: u64,
    ) -> Result<(), SketchError> {
        let block = self.placed_block(sketch, instance)?;
        let mut source = self.get(sketch)?.geometry().clone();
        let edited = edited_entities(&source, &block, mark)?;
        let (captured, _) = source.extract_block_geometry(&edited)?;
        let local = in_definition(&captured, &block)?;
        let mut candidate = self.clone();
        candidate.replace_block_definition_geometry(block.definition(), local)?;
        candidate.replace_geometry(sketch, source)?;
        *self = candidate;
        Ok(())
    }

    fn placed_block(
        &self,
        sketch: DocumentSketchId,
        instance: SketchEntityId,
    ) -> Result<SketchBlockInstance, SketchError> {
        let mut blocks = self.get(sketch)?.block_instances().iter();
        let block = blocks.find(|block| block.id() == instance).cloned();
        block.ok_or_else(|| {
            SketchError::Definition(format!(
                "block instance {} of sketch {}: expected a placed block",
                instance.0, sketch.0
            ))
        })
    }

    fn definition_geometry(&self, name: &str) -> Result<Sketch2D, SketchError> {
        let mut definitions = self.block_definitions.iter();
        let found = definitions.find(|it| it.name() == name);
        found.map(|it| it.geometry().clone()).ok_or_else(|| {
            SketchError::Definition(format!(
                "block definition {name:?}: expected an existing name"
            ))
        })
    }
}

/// The entities that the edit of the block made; a definition without geometry is refused.
fn edited_entities(
    source: &Sketch2D,
    block: &SketchBlockInstance,
    mark: u64,
) -> Result<Vec<SketchEntityId>, SketchError> {
    let all = source.entity_ids().iter().copied();
    let edited: Vec<_> = all.filter(|entity| entity.0 > mark).collect();
    if edited.is_empty() {
        return Err(SketchError::Definition(format!(
            "block {:?}: expected geometry with an identity above {mark}; the block has none",
            block.definition()
        )));
    }
    Ok(edited)
}

/// The geometry in the coordinates of the definition, thus the instance shows it at its place.
fn in_definition(
    captured: &Sketch2D,
    block: &SketchBlockInstance,
) -> Result<Sketch2D, SketchError> {
    let place = SketchSelectionTransform::Similarity {
        position: block.to_definition([0.0; 2])?,
        radians: -block.rotation(),
        scale: 1.0 / block.scale(),
    };
    new_copy(captured, place)
}

/// The insertion point is the origin of the definition.
fn moved_to_origin(captured: &Sketch2D, insertion: [f64; 2]) -> Result<Sketch2D, SketchError> {
    new_copy(
        captured,
        SketchSelectionTransform::Move(insertion.map(|at| -at)),
    )
}

fn new_copy(source: &Sketch2D, place: SketchSelectionTransform) -> Result<Sketch2D, SketchError> {
    let mut copy = Sketch2D::default();
    let mut ids = RecipeIdAllocator::default();
    copy_all(source, &mut copy, place, &mut ids)?;
    Ok(copy)
}

fn copy_all(
    source: &Sketch2D,
    target: &mut Sketch2D,
    place: SketchSelectionTransform,
    ids: &mut RecipeIdAllocator,
) -> Result<(), SketchError> {
    let mut reserve = || ids.allocate().map(SketchEntityId);
    let copied =
        target.copy_transformed_selection(source, source.entity_ids(), place, &mut reserve);
    copied.map_err(|cause| SketchError::Definition(format!("block geometry: {cause}")))?;
    Ok(())
}

fn refused_identity(cause: impl std::fmt::Display) -> SketchError {
    SketchError::Definition(format!("block instance: expected a new identity: {cause}"))
}
