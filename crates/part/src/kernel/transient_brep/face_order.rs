// SPDX-License-Identifier: GPL-2.0-only
//! Which face of its definition each face of a built shape is.
//!
//! The sewing of the kernel puts the faces in its own order, and the name of a face has the number
//! from that order. The surface object of a face goes through the sewing without a change, thus it
//! tells from which face of the definition the shape face comes (#4405).
use crate::kernel::body_queries::collect_unique_shapes;
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Face, Shape},
};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::{geom::GeomSurface, top_abs::ShapeEnum};
use std::{collections::BTreeMap, sync::Arc};

/// The surface of a face, and the number of that face in the definition.
pub(super) type NumberedSurface = (usize, Handle<dyn GeomSurface>);

/// The number in the definition for each face of the shape. No list is the same order.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct FaceOrder(Option<Arc<[usize]>>);

impl FaceOrder {
    /// The order with `numbers[place]` as the definition number of the shape face at `place`.
    ///
    /// # Example
    /// `assert_eq!(FaceOrder::of(vec![1, 0]).number_at(0), Some(1));`
    pub(crate) fn of(numbers: Vec<usize>) -> Self {
        let is_same = (0..).zip(&numbers).all(|(place, number)| place == *number);
        Self((!is_same).then(|| numbers.into()))
    }

    /// The number in the definition of the shape face at `place`.
    ///
    /// # Example
    /// `let number = order.number_at(3);`
    pub(crate) fn number_at(&self, place: usize) -> Option<usize> {
        match &self.0 {
            Some(numbers) => numbers.get(place).copied(),
            None => Some(place),
        }
    }

    /// The place in the shape of the definition face `number`.
    ///
    /// # Example
    /// `let place = order.place_of(3);`
    pub(crate) fn place_of(&self, number: usize) -> Option<usize> {
        match &self.0 {
            Some(numbers) => numbers.iter().position(|one| *one == number),
            None => Some(number),
        }
    }

    /// Read the order from the surfaces of the faces of `shape`.
    ///
    /// # Example
    /// `let order = FaceOrder::read(&shape, &surfaces_of(&faces)?)?;`
    pub(super) fn read(shape: &Shape, surfaces: &[NumberedSurface]) -> Result<Self, String> {
        let numbers: BTreeMap<_, _> = surfaces
            .iter()
            .map(|(number, surface)| (surface.object_address(), *number))
            .collect();
        let number_of = |(place, face): (usize, &Shape)| {
            let surface = surface_of(face)?.object_address();
            let number = numbers.get(&surface).copied();
            number.ok_or_else(|| {
                let count = surfaces.len();
                format!(
                    "face {place} of the shape: expected a surface of the {count} definition faces"
                )
            })
        };
        let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        let order: Result<_, String> = faces.iter().enumerate().map(number_of).collect();
        Ok(Self::of(order?))
    }
}

/// The surfaces of the definition faces, before the sewing.
///
/// # Example
/// `let surfaces = surfaces_of(&faces)?;`
pub(super) fn surfaces_of(faces: &[Face]) -> Result<Vec<NumberedSurface>, String> {
    let numbered = faces.iter().enumerate();
    numbered
        .map(|(number, face)| Ok((number, surface_of(face)?)))
        .collect()
}

fn surface_of(face: &Shape) -> Result<Handle<dyn GeomSurface>, String> {
    let face = topods::face(face).map_err(|cause| cause.to_string())?;
    let (surface, _) = BRepTool::surface_with_location(&face).map_err(|cause| cause.to_string())?;
    Ok(surface)
}

#[cfg(test)]
#[path = "face_order_tests.rs"]
mod tests;
