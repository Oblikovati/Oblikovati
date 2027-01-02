// SPDX-License-Identifier: GPL-2.0-only
//! Move, copy, and scale the images of a sketch together with its geometry (#4430). An image is no
//! entity of the sketch, thus each tool gives its images to this module.

use crate::workspace_sketch_commit::{PanelValues, sketch_error};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{
    DocumentSketchId, DocumentSketches, PlacedSketch, SketchEntityId, SketchToolKind,
    SketchToolSlice,
};

/// The field of a tool with its picked geometry.
const ENTITIES: &str = "entities";

/// What a tool does with an image. All lengths are in centimeters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ImageChange {
    Move([f64; 2]),
    /// The factor is larger than zero, because an image always has a size.
    Scale {
        base: [f64; 2],
        factor: f64,
    },
}

/// The images of the sketch in `ids`, and the other ones.
pub(crate) fn split_images(
    placed: &PlacedSketch,
    ids: &[SketchEntityId],
) -> (Vec<SketchEntityId>, Vec<SketchEntityId>) {
    ids.iter().partition(|id| placed.image(**id).is_some())
}

/// The images of the sketch in a request of the contract, and the other numbers.
pub(crate) fn split_moved_images(
    placed: &PlacedSketch,
    ids: Option<&[u64]>,
) -> (Vec<SketchEntityId>, Vec<u64>) {
    let ids = ids.unwrap_or_default().iter().copied();
    let ids: Vec<_> = ids.map(SketchEntityId).collect();
    let (images, others) = split_images(placed, &ids);
    (images, others.into_iter().map(|id| id.0).collect())
}

/// Change the images, or new copies of them. Returns the changed or new images.
pub(crate) fn change_images(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    images: &[SketchEntityId],
    (change, copy): (ImageChange, bool),
) -> Result<Vec<u64>, DomainError> {
    if images.is_empty() {
        return Ok(Vec::new());
    }
    part.edit_sketches_and_parameters(|sketches, _, ids, _| {
        let changed = images.iter().map(|image| {
            let copies = copy.then_some(&mut *ids);
            change_image(sketches, sketch, (*image, copies), change)
        });
        changed.collect()
    })
}

/// Change the image, or a copy of it that gets its number from `copies`. Returns the changed one.
fn change_image(
    sketches: &mut DocumentSketches,
    sketch: DocumentSketchId,
    (image, copies): (SketchEntityId, Option<&mut RecipeIdAllocator>),
    change: ImageChange,
) -> Result<u64, DomainError> {
    let image = match copies {
        Some(ids) => copied_image(sketches, sketch, image, ids)?,
        None => image,
    };
    let changed = match change {
        ImageChange::Move(by) => sketches.translate_image(sketch, image, by),
        ImageChange::Scale { base, factor } => sketches.scale_image(sketch, image, base, factor),
    };
    changed.map_err(sketch_error)?;
    Ok(image.0)
}

/// A copy has the next free name, as a new image has.
fn copied_image(
    sketches: &mut DocumentSketches,
    sketch: DocumentSketchId,
    image: SketchEntityId,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, DomainError> {
    let placed = sketches.get(sketch).map_err(sketch_error)?;
    let source = placed.image(image).cloned();
    let mut copy = source.ok_or_else(|| DomainError::Validation {
        subject: format!("copy of the image {}", image.0),
        expected: "an image of the open sketch".into(),
    })?;
    copy.id = SketchEntityId(ids.allocate()?);
    (copy.name, copy.ordinal) = (String::new(), 0);
    let made = copy.id;
    sketches.add_image(sketch, copy).map_err(sketch_error)?;
    Ok(made)
}

/// Scale the picked images. Returns them, and the values without them; `None` for a tool that has
/// no picked image.
pub(crate) fn scale_picked_images(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<Option<(Vec<u64>, PanelValues)>, DomainError> {
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let (images, others) = picked_images(placed, values);
    if tool.kind() != SketchToolKind::Scale || images.is_empty() {
        return Ok(None);
    }
    let sheet = part.parameters();
    let (base, factor) = tool.scale_values(values, placed.geometry(), sheet)?;
    let copy = matches!(values.get("copy"), Some(PanelValue::Toggle(true)));
    let change = ImageChange::Scale { base, factor };
    let changed = change_images(part, sketch, &images, (change, copy))?;
    Ok(Some((changed, others)))
}

/// The picked images, and the values without them.
pub(crate) fn picked_images(
    placed: &PlacedSketch,
    values: &PanelValues,
) -> (Vec<SketchEntityId>, PanelValues) {
    let mut others = values.clone();
    let mut images = Vec::new();
    if let Some(PanelValue::Selection(picks)) = others.get_mut(ENTITIES) {
        picks.retain(|pick| match image_of_pick(placed, pick) {
            Some(image) => {
                images.push(image);
                false
            }
            None => true,
        });
    }
    (images, others)
}

/// The tool has a pick that is not an image.
pub(crate) fn has_picks(values: &PanelValues) -> bool {
    matches!(values.get(ENTITIES), Some(PanelValue::Selection(picks)) if !picks.is_empty())
}

/// Give the tool more picked entities.
pub(crate) fn add_picks(values: &mut PanelValues, entities: impl IntoIterator<Item = u64>) {
    let empty = || PanelValue::Selection(Vec::new());
    if let PanelValue::Selection(picks) = values.entry(ENTITIES.into()).or_insert_with(empty) {
        picks.extend(entities.into_iter().map(|id| id.to_string()));
    }
}

/// A pick is the number of the entity, and the place of the click can follow it.
fn image_of_pick(placed: &PlacedSketch, pick: &str) -> Option<SketchEntityId> {
    let id = pick.split('@').next()?.parse().ok()?;
    placed.image(SketchEntityId(id)).map(|image| image.id)
}

#[cfg(test)]
#[path = "workspace_sketch_image_change_tests.rs"]
mod tests;
