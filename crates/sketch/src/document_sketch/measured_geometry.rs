// SPDX-License-Identifier: GPL-2.0-only
//! What Measure reads in a sketch: its own geometry and the curves of its placed blocks (#4430).

use super::{DocumentSketchId, DocumentSketches, SketchBlockDefinition, SketchBlockInstance};
use crate::{
    kernel::SketchMeasurePick,
    sketch::{Sketch2D, SketchCopyError, SketchEntityId, SketchError, SketchSelectionTransform},
};
use oblikovati_foundation::UnitsOfMeasure;
use std::{borrow::Cow, collections::BTreeMap};

/// One measured item. For a curve of a placed block, `pick` names the entity of the block
/// definition, and `instance` names the placed block. Thus the item stays correct after an edit.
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
    /// The placed block of the item; `None` for an entity of the sketch itself.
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

/// The placed block and its member that one copied entity shows.
type BlockMember = (SketchEntityId, SketchEntityId);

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
        let placed = self.get(sketch)?;
        let mut measured = SketchMeasureGeometry {
            geometry: Cow::Borrowed(placed.geometry()),
            members: BTreeMap::new(),
        };
        for instance in placed.block_instances() {
            measured.add_block(instance, self.definition_of(instance)?)?;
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

    /// The geometry, and the entities in it that show the placed blocks `instances`; the view
    /// draws them as selected.
    ///
    /// # Example
    /// `sketches.measure_geometry(id)?.with_blocks(&[12])` has each curve of the block 12.
    pub fn with_blocks(self, instances: &[u64]) -> (Sketch2D, Vec<u64>) {
        let members = self.members.iter();
        let shown = members.filter(|(_, (instance, _))| instances.contains(&instance.0));
        let copies = shown.map(|(copy, _)| copy.0).collect();
        (self.geometry.into_owned(), copies)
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
        let copied = self.copy_members(definition.geometry(), instance);
        let copied = copied.map_err(|cause| block_failure(instance, &cause))?;
        let members = copied.into_iter();
        self.members
            .extend(members.map(|(member, copy)| (copy, (instance.id(), member))));
        Ok(())
    }

    /// Each member with its copy, which has a number that the sketch does not use.
    fn copy_members(
        &mut self,
        source: &Sketch2D,
        instance: &SketchBlockInstance,
    ) -> Result<Vec<(SketchEntityId, SketchEntityId)>, SketchCopyError> {
        let entities = copied_entities(source);
        if entities.is_empty() {
            return Ok(Vec::new());
        }
        let used = self.geometry.owned_entity_ids().into_iter();
        let mut last = used.map(|id| id.0).max().unwrap_or_default();
        let mut reserve = || {
            last += 1;
            Ok(SketchEntityId(last))
        };
        let target = self.geometry.to_mut();
        let place = placement(instance);
        let copied = target.copy_transformed_selection(source, &entities, place, &mut reserve)?;
        Ok(copied.relations)
    }
}

/// The copy of a spline makes the copies of its offsets.
fn copied_entities(source: &Sketch2D) -> Vec<SketchEntityId> {
    let is_offset = |id: &SketchEntityId| source.offset_splines().iter().any(|it| it.id() == *id);
    let entities = source.entity_ids().iter().copied();
    entities.filter(|id| !is_offset(id)).collect()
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
