// SPDX-License-Identifier: GPL-2.0-only
//! What a user draws on a view: a sketch that belongs to the view, and a crop with the shape of
//! such a sketch (#4399, #4434).

use super::{
    DrawingCommandSlice,
    wire::{find_view, wire_err},
};
use crate::model::{
    DEFAULT_CROP_NAME, DrawingBaseViewDefinition, DrawingCropBoundary, DrawingCropSpec,
    DrawingDocument, DrawingViewSketchEntity as Entity, DrawingViewSketchSpec,
};
use oblikovati_foundation::{DomainError, SheetSketchShape};

impl DrawingCommandSlice {
    /// Start an empty sketch on a view of the active sheet. The result is the name of the sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let refused = DrawingCommandSlice::start_sketch(&mut DrawingDocument::new(), "Front");
    /// assert!(refused.is_err(), "the sheet has no view");
    /// ```
    pub fn start_sketch(doc: &mut DrawingDocument, view: &str) -> Result<String, DomainError> {
        let sketch = DrawingViewSketchSpec {
            name: String::new(),
            entities: Vec::new(),
        };
        let added = doc.add_view_sketch(doc.active_sheet(), view, sketch);
        added.map_err(|cause| wire_err("sketch", cause))
    }

    /// Add a shape to a sketch of a view. The two points are positions on the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// use oblikovati_foundation::SheetSketchShape;
    /// let mut drawing = DrawingDocument::new();
    /// let points = [[10.0, 10.0], [20.0, 10.0]];
    /// let place = ("Front", "Sketch1");
    /// let refused =
    ///     DrawingCommandSlice::draw_in_sketch(&mut drawing, place, SheetSketchShape::Line, points);
    /// assert!(refused.is_err(), "the sheet has no view");
    /// ```
    pub fn draw_in_sketch(
        doc: &mut DrawingDocument,
        (view, sketch): (&str, &str),
        shape: SheetSketchShape,
        points: [[f64; 2]; 2],
    ) -> Result<(), DomainError> {
        let sheet = doc.active_sheet();
        let owner = find_view(doc, sheet, view)?;
        let mut entities = sketch_of(owner, sketch)?.entities.clone();
        let center = [owner.center_x_mm, owner.center_y_mm];
        entities.push(entity(
            shape,
            points.map(|at| [0, 1].map(|k| at[k] - center[k])),
        )?);
        let drawn = doc.update_view_sketch(sheet, view, sketch, entities);
        drawn.map_err(|cause| wire_err("sketch", cause))
    }

    /// Crop a view of the active sheet with the closed profile of one of its sketches.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut drawing = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::crop_with_sketch(&mut drawing, "Front", "Sketch1").is_err());
    /// ```
    pub fn crop_with_sketch(
        doc: &mut DrawingDocument,
        view: &str,
        sketch: &str,
    ) -> Result<(), DomainError> {
        let sheet = doc.active_sheet();
        let boundary = closed_profile(find_view(doc, sheet, view)?, sketch)?;
        let crop = DrawingCropSpec {
            name: DEFAULT_CROP_NAME.into(),
            boundary,
            source_sketch: Some(sketch.to_owned()),
            display_cut_lines: true,
        };
        let cropped = doc.set_view_crop(sheet, view, crop);
        cropped.map_err(|cause| wire_err("crop", cause))
    }
}

pub(super) fn sketch_of<'a>(
    view: &'a DrawingBaseViewDefinition,
    name: &str,
) -> Result<&'a DrawingViewSketchSpec, DomainError> {
    let found = view.sketches.iter().find(|sketch| sketch.name == name);
    found.ok_or_else(|| {
        let names: Vec<_> = view.sketches.iter().map(|it| it.name.as_str()).collect();
        let owner = &view.name;
        wire_err(
            "sketch",
            format!("one of {names:?} of view {owner:?}, got {name:?}"),
        )
    })
}

pub(super) fn closed_profile(
    view: &DrawingBaseViewDefinition,
    name: &str,
) -> Result<DrawingCropBoundary, DomainError> {
    let sketch = sketch_of(view, name)?;
    let count = sketch.entities.len();
    let expected = || format!("a closed profile in {name:?}, got {count} open curves");
    let profile = sketch.closed_crop_boundary();
    profile.ok_or_else(|| wire_err("sketch", expected()))
}

fn entity(shape: SheetSketchShape, [a, b]: [[f64; 2]; 2]) -> Result<Entity, DomainError> {
    let size = [0, 1].map(|k| (b[k] - a[k]).abs());
    let has_size = match shape {
        SheetSketchShape::Rectangle => size[0].min(size[1]) > 0.0,
        SheetSketchShape::Line | SheetSketchShape::Circle => size[0].hypot(size[1]) > 0.0,
    };
    if !has_size {
        return Err(wire_err(
            "sketch",
            format!("two different points, got {a:?} and {b:?}"),
        ));
    }
    Ok(build_sketch_entity(shape, [a, b], size))
}

fn build_sketch_entity(shape: SheetSketchShape, [a, b]: [[f64; 2]; 2], size: [f64; 2]) -> Entity {
    match shape {
        SheetSketchShape::Line => Entity::Line {
            start_mm: a,
            end_mm: b,
        },
        SheetSketchShape::Circle => Entity::Circle {
            center_mm: a,
            radius_mm: size[0].hypot(size[1]),
        },
        SheetSketchShape::Rectangle => Entity::Rectangle {
            min_mm: [0, 1].map(|k| a[k].min(b[k])),
            max_mm: [0, 1].map(|k| a[k].max(b[k])),
        },
    }
}
