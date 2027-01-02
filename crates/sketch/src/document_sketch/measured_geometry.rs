// SPDX-License-Identifier: GPL-2.0-only
//! What Measure reads in a sketch: its own geometry, the curves of its placed blocks, and the sides
//! of its images (#4430).

use super::{
    DocumentSketchId, DocumentSketches, SketchBlockDefinition, SketchBlockInstance, SketchImage,
};
use crate::{
    kernel::SketchMeasurePick,
    sketch::{Sketch2D, SketchCopyError, SketchEntityId, SketchError, SketchSelectionTransform},
};
use oblikovati_foundation::UnitsOfMeasure;
use std::{borrow::Cow, collections::BTreeMap};

/// One measured item. For a curve of a placed block, `pick` names the entity of the block
/// definition, and `instance` names the placed block. Thus the item stays correct after an edit. A
/// side of an image is an item of the same type, and `instance` then names the image.
///
/// # Example
/// ```
/// use oblikovati_sketch::{DocumentSketches, Sketch2D, SketchEntityId, SketchPlane};
/// let (mut sketches, id) = (DocumentSketches::default(), oblikovati_sketch::DocumentSketchId(1));
/// let mut sketch = Sketch2D::default();
/// sketch.add_point(SketchEntityId(2), [2.0, 3.0]).unwrap();
/// sketches.add(id, "Sketch1", SketchPlane::xy(), sketch).unwrap();
/// let item = sketches.measure_geometry(id).unwrap().item_at([2.0, 3.1], 0.5).unwrap();
/// assert_eq!((item.entity(), item.block_instance()), (SketchEntityId(2), None));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchMeasureItem {
    instance: Option<SketchEntityId>,
    pick: SketchMeasurePick,
}

impl SketchMeasureItem {
    /// The placed block or the image of the item; `None` for an entity of the sketch itself.
    ///
    /// # Example
    /// ```no_run
    /// fn is_of_a_block(item: oblikovati_sketch::SketchMeasureItem) -> bool {
    ///     item.block_instance().is_some()
    /// }
    /// ```
    pub fn block_instance(self) -> Option<SketchEntityId> {
        self.instance
    }

    /// The entity of the sketch or of the block definition: for a middle point, its line.
    ///
    /// # Example
    /// ```no_run
    /// fn id_of(item: oblikovati_sketch::SketchMeasureItem) -> u64 {
    ///     item.entity().0
    /// }
    /// ```
    pub fn entity(self) -> SketchEntityId {
        self.pick.entity()
    }
}

/// The placed block or the image, and its member that one copied entity shows.
type BlockMember = (SketchEntityId, SketchEntityId);

/// The frame of an image already has the coordinates of the sketch.
const IN_PLACE: SketchSelectionTransform = SketchSelectionTransform::Move([0.0; 2]);

/// The geometry of one sketch with a copy of each placed block in the sketch coordinates.
pub struct SketchMeasureGeometry<'a> {
    geometry: Cow<'a, Sketch2D>,
    members: BTreeMap<SketchEntityId, BlockMember>,
}

impl DocumentSketches {
    /// Read the geometry that Measure can pick in `sketch`. The document does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::DocumentSketches;
    /// assert!(DocumentSketches::default().measure_geometry(DocumentSketchId(1)).is_err());
    /// ```
    pub fn measure_geometry(
        &self,
        sketch: DocumentSketchId,
    ) -> Result<SketchMeasureGeometry<'_>, SketchError> {
        self.geometry_with(sketch, |_, _| true, |image| image.visible)
    }

    /// The item of `sketch` at `query`, at most `radius` away. A click on a free place in a sketch
    /// with many blocks makes no copy of a block.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// assert!(sketches.measured_item_at(DocumentSketchId(1), [0.0, 0.0], 0.1).is_err());
    /// ```
    pub fn measured_item_at(
        &self,
        sketch: DocumentSketchId,
        query: [f64; 2],
        radius: f64,
    ) -> Result<Option<SketchMeasureItem>, SketchError> {
        let near = self.geometry_with(
            sketch,
            |instance, definition| is_near(instance, definition.geometry(), (query, radius)),
            |image| image.visible && image.frame_distance(query) <= radius,
        );
        Ok(near?.item_at(query, radius))
    }

    /// The geometry of `sketch` with a copy of the placed blocks and the frames of the images in
    /// `instances`, and the entities of the copies. The view draws them as selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::DocumentSketches;
    /// assert!(DocumentSketches::default().geometry_with_blocks(DocumentSketchId(1), &[2]).is_err());
    /// ```
    pub fn geometry_with_blocks(
        &self,
        sketch: DocumentSketchId,
        instances: &[u64],
    ) -> Result<(Sketch2D, Vec<u64>), SketchError> {
        let shown = self.geometry_with(
            sketch,
            |it, _| instances.contains(&it.id().0),
            |image| instances.contains(&image.id.0),
        )?;
        let copies = shown.members.keys().map(|copy| copy.0).collect();
        Ok((shown.geometry.into_owned(), copies))
    }

    fn geometry_with(
        &self,
        sketch: DocumentSketchId,
        takes: impl Fn(&SketchBlockInstance, &SketchBlockDefinition) -> bool,
        takes_image: impl Fn(&SketchImage) -> bool,
    ) -> Result<SketchMeasureGeometry<'_>, SketchError> {
        let placed = self.get(sketch)?;
        let mut measured = SketchMeasureGeometry::of(placed.geometry());
        for instance in placed.block_instances() {
            let definition = self.definition_of(instance)?;
            if takes(instance, definition) {
                measured.add_block(instance, definition)?;
            }
        }
        for image in placed.images().iter().filter(|image| takes_image(image)) {
            measured.add_image(image)?;
        }
        Ok(measured)
    }

    fn definition_of(
        &self,
        instance: &SketchBlockInstance,
    ) -> Result<&SketchBlockDefinition, SketchError> {
        let mut definitions = self.block_definitions().iter();
        let found = definitions.find(|item| item.name() == instance.definition());
        found.ok_or_else(|| {
            SketchError::Definition(format!(
                "block instance {:?}: expected the definition {:?} in the document",
                instance.id(),
                instance.definition()
            ))
        })
    }
}

impl<'a> SketchMeasureGeometry<'a> {
    fn of(geometry: &'a Sketch2D) -> Self {
        Self {
            geometry: Cow::Borrowed(geometry),
            members: BTreeMap::new(),
        }
    }
}

impl SketchMeasureGeometry<'_> {
    /// The item at `query`, at most `radius` away: a point, then a middle, then a curve.
    ///
    /// # Example
    /// `sketches.measure_geometry(id)?.item_at([1.0, 0.0], 0.1)` finds a curve of a block.
    pub fn item_at(&self, query: [f64; 2], radius: f64) -> Option<SketchMeasureItem> {
        let pick = SketchMeasurePick::at(&self.geometry, query, radius)?;
        let member = self.members.get(&pick.entity());
        Some(match member {
            Some((instance, source)) => SketchMeasureItem {
                instance: Some(*instance),
                pick: pick.with_entity(*source),
            },
            None => SketchMeasureItem {
                instance: None,
                pick,
            },
        })
    }

    /// The item of a selected entity of the sketch itself; example: `Curve` for a line.
    pub fn item_of_entity(&self, entity: SketchEntityId) -> SketchMeasureItem {
        SketchMeasureItem {
            instance: None,
            pick: SketchMeasurePick::of_entity(&self.geometry, entity),
        }
    }

    /// The lines of the report: each item by itself, and then what two items measure together.
    ///
    /// # Example
    /// Two parallel lines give their lengths, `Angle 0.00 deg`, and the minimum distance.
    pub fn report(
        &self,
        items: &[SketchMeasureItem],
        output: (crate::sketch::SketchPlane, &UnitsOfMeasure),
    ) -> Result<Vec<String>, String> {
        let picks = items.iter().map(|item| self.pick_of(*item));
        let picks: Vec<_> = picks.collect::<Result<_, _>>()?;
        SketchMeasurePick::report(&picks, &self.geometry, output)
    }

    fn pick_of(&self, item: SketchMeasureItem) -> Result<SketchMeasurePick, String> {
        let Some(instance) = item.instance else {
            return Ok(item.pick);
        };
        let wanted = (instance, item.pick.entity());
        let mut members = self.members.iter();
        let copy = members.find(|(_, member)| **member == wanted);
        copy.map(|(id, _)| item.pick.with_entity(*id))
            .ok_or_else(|| format!("{item:?}: expected a member of a placed block"))
    }

    fn add_block(
        &mut self,
        instance: &SketchBlockInstance,
        definition: &SketchBlockDefinition,
    ) -> Result<(), SketchError> {
        let owner = (instance.id(), placement(instance));
        let copied = self.copy_members(definition.geometry(), owner);
        copied.map_err(|cause| block_failure(instance, &cause))
    }

    fn add_image(&mut self, image: &SketchImage) -> Result<(), SketchError> {
        let copied = self.copy_members(&image.frame()?, (image.id, IN_PLACE));
        copied.map_err(|cause| {
            let expected = "a frame that can be measured";
            SketchError::Definition(format!(
                "image {:?}: expected {expected}: {cause}",
                image.id
            ))
        })
    }

    fn last_number(&self) -> u64 {
        let used = self.geometry.owned_entity_ids().into_iter();
        used.map(|id| id.0).max().unwrap_or_default()
    }

    /// Add a copy of each member. Its number is one that the sketch does not use.
    fn copy_members(
        &mut self,
        source: &Sketch2D,
        (owner, place): (SketchEntityId, SketchSelectionTransform),
    ) -> Result<(), SketchCopyError> {
        let entities = copied_entities(source);
        if entities.is_empty() {
            return Ok(());
        }
        let mut last = self.last_number();
        let mut reserve = || {
            last += 1;
            Ok(SketchEntityId(last))
        };
        let target = self.geometry.to_mut();
        let copied = target.copy_transformed_selection(source, &entities, place, &mut reserve)?;
        let owned = |(member, copy)| (copy, (owner, member));
        self.members.extend(copied.relations.into_iter().map(owned));
        Ok(())
    }
}

/// The copy of a spline makes the copies of its offsets.
fn copied_entities(source: &Sketch2D) -> Vec<SketchEntityId> {
    let is_offset = |id: &SketchEntityId| source.offset_splines().iter().any(|it| it.id() == *id);
    let entities = source.entity_ids().iter().copied();
    entities.filter(|id| !is_offset(id)).collect()
}

/// A similarity keeps the order of the distances, thus the definition itself tells if the placed
/// block has an item at the place.
fn is_near(
    instance: &SketchBlockInstance,
    definition: &Sketch2D,
    (query, radius): ([f64; 2], f64),
) -> bool {
    let (sin, cos) = instance.rotation().sin_cos();
    let at = instance.position();
    let [x, y] = [query[0] - at[0], query[1] - at[1]];
    let scale = instance.scale();
    let local = [(x * cos + y * sin) / scale, (y * cos - x * sin) / scale];
    SketchMeasurePick::at(definition, local, radius / scale.abs()).is_some()
}

fn placement(instance: &SketchBlockInstance) -> SketchSelectionTransform {
    SketchSelectionTransform::Similarity {
        position: instance.position(),
        radians: instance.rotation(),
        scale: instance.scale(),
    }
}

fn block_failure(instance: &SketchBlockInstance, cause: &SketchCopyError) -> SketchError {
    SketchError::Definition(format!(
        "block instance {:?}: expected a definition that can be measured: {cause}",
        instance.id()
    ))
}

#[cfg(test)]
#[path = "measured_geometry_tests.rs"]
mod tests;
