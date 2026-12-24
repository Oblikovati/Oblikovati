// SPDX-License-Identifier: GPL-2.0-only
//! A component pattern that keeps its layout, thus the user can edit it (#4433). The API makes a
//! pattern from numbers; this layout refers to the axes and edges that give its directions.

use crate::{
    document::AssemblyDocument,
    document_ops::StoredWirePattern,
    eval::ComponentSnapshotRegistry,
    positioning::{Pose, Primitive, placed_point, resolve, vector::Vec3},
    slices::{
        AssemblyCommandSlice, AssemblySources,
        wire::wire_err,
        wire_patterns::{compute_pattern_transforms, element_list, store_wire_pattern},
        wire_settle::Before,
    },
};
use oblikovati_api::types::Matrix;
use oblikovati_api::wire::{ConstraintGeomRef, CreatePatternArgs};
use oblikovati_foundation::{DomainError, Vec3 as Math};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

/// Where the elements of a pattern are. Lengths are in centimeters and angles in radians.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PatternLayout {
    /// Columns and then rows. A pattern with one row needs no second direction.
    Rectangular {
        along: [Option<ConstraintGeomRef>; 2],
        reversed: [bool; 2],
        counts: [i64; 2],
        spacings: [f64; 2],
    },
    /// Elements about an axis.
    Circular {
        axis: ConstraintGeomRef,
        reversed: bool,
        count: i64,
        angle: f64,
        /// The angle is the one of all elements together, and not between two of them.
        fitted: bool,
        /// Each element keeps the orientation of the seed, and this point of it goes on the circle.
        radius_point: Option<ConstraintGeomRef>,
    },
}

/// One element of a pattern in the order of the layout; the first one is the seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternElement {
    /// The number of the element in the wire requests; the seed is 0.
    pub index: usize,
    pub occurrence: u64,
    pub suppressed: bool,
    /// The user moves this component; the pattern no longer does.
    pub independent: bool,
}

/// A pattern as the browser and the editor show it.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternRecord {
    pub id: u64,
    pub name: String,
    /// None for a pattern that the API made from numbers; it has no axis to edit.
    pub layout: Option<PatternLayout>,
    pub elements: Vec<PatternElement>,
}

impl AssemblyDocument {
    /// The component patterns in the order of creation.
    ///
    /// # Example
    /// ```
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(oblikovati_assembly::AssemblyDocument::new(id, "Top").pattern_records().is_empty());
    /// ```
    pub fn pattern_records(&self) -> Vec<PatternRecord> {
        let patterns = self.wire_state().patterns.iter();
        patterns.map(|stored| record(self, stored)).collect()
    }
}

fn record(doc: &AssemblyDocument, stored: &StoredWirePattern) -> PatternRecord {
    let own = stored.element_occurrences.iter().enumerate();
    // The user can delete the component of an element.
    let present = own.filter_map(|(index, own)| Some((index, doc.find_occurrence(*own).ok()?)));
    let element = |(index, own): (usize, &crate::AssemblyOccurrenceRecipe)| PatternElement {
        index,
        occurrence: own.session_id,
        suppressed: own.suppressed,
        independent: stored.independent.contains(&own.session_id),
    };
    PatternRecord {
        id: stored.info.id,
        name: stored.info.name.clone(),
        layout: stored.layout.clone(),
        elements: present.map(element).collect(),
    }
}

impl AssemblyCommandSlice {
    /// Make a pattern of the component `seed`; returns its number.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let mut doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::add_pattern(&mut doc, &sources, 7, &layout).is_err());
    /// ```
    pub fn add_pattern(
        doc: &mut AssemblyDocument,
        sources: &AssemblySources,
        seed: u64,
        layout: &PatternLayout,
    ) -> Result<u64, DomainError> {
        let _ = placements(doc, &sources.components, seed, layout)?;
        let suppressed = doc.find_occurrence(seed)?.suppressed;
        let kind = match layout {
            PatternLayout::Rectangular { .. } => "rectangular",
            PatternLayout::Circular { .. } => "circular",
        };
        let elements = element_list(&[suppressed]);
        let id = store_wire_pattern(doc, kind.into(), elements, vec![seed]).id;
        Self::edit_pattern(doc, sources, id, layout)?;
        Ok(id)
    }

    /// Give a pattern another layout. An element that stays keeps its component.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let mut doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::edit_pattern(&mut doc, &sources, 1, &layout).is_err());
    /// ```
    pub fn edit_pattern(
        doc: &mut AssemblyDocument,
        sources: &AssemblySources,
        id: u64,
        layout: &PatternLayout,
    ) -> Result<(), DomainError> {
        let before = Before::read(doc);
        let mut stored = pattern(doc, id)?.clone();
        let seed = stored.element_occurrences[0];
        let places = placements(doc, &sources.components, seed, layout)?;
        let copies = &mut stored.element_occurrences;
        copies.retain(|own| doc.find_occurrence(*own).is_ok());
        fit_elements(doc, &mut stored, &places)?;
        stored.layout = Some(layout.clone());
        replace(doc, stored);
        before.settle(doc, &sources.components)?;
        Ok(())
    }

    /// The placement of each element after the seed, without a change of the assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::pattern_places(&doc, &sources, 1, &layout).is_err());
    /// ```
    pub fn pattern_places(
        doc: &AssemblyDocument,
        sources: &AssemblySources,
        seed: u64,
        layout: &PatternLayout,
    ) -> Result<Vec<Matrix>, DomainError> {
        let places = placements(doc, &sources.components, seed, layout)?;
        Ok(places.into_iter().map(|cells| Matrix { cells }).collect())
    }

    /// Take the component of an element out of the control of its pattern, or give it back.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let mut doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::free_element(&mut doc, &sources, (1, 2), true).is_err());
    /// ```
    pub fn free_element(
        doc: &mut AssemblyDocument,
        sources: &AssemblySources,
        (id, element): (u64, usize),
        independent: bool,
    ) -> Result<(), DomainError> {
        let mut stored = pattern(doc, id)?.clone();
        let copies = stored.element_occurrences.iter().skip(1);
        let occurrence = copies.copied().nth(element.wrapping_sub(1));
        let occurrence = occurrence.ok_or_else(|| {
            let last = stored.element_occurrences.len() - 1;
            wire_err(
                "pattern element",
                format!("a copy in 1..={last}, got {element}"),
            )
        })?;
        if independent {
            stored.independent.insert(occurrence);
        } else {
            stored.independent.remove(&occurrence);
        }
        let layout = stored.layout.clone();
        replace(doc, stored);
        match layout.filter(|_| !independent) {
            Some(layout) => Self::edit_pattern(doc, sources, id, &layout),
            None => Ok(()),
        }
    }
}

fn pattern(doc: &AssemblyDocument, id: u64) -> Result<&StoredWirePattern, DomainError> {
    let mut patterns = doc.wire_state().patterns.iter();
    let found = patterns.find(|stored| stored.info.id == id);
    found.ok_or_else(|| wire_err("pattern", format!("the number of a pattern, got {id}")))
}

fn replace(doc: &mut AssemblyDocument, stored: StoredWirePattern) {
    doc.mutate_wire_state(|state| {
        let mut patterns = state.patterns.iter_mut();
        if let Some(own) = patterns.find(|own| own.info.id == stored.info.id) {
            *own = stored;
        }
    });
}

/// Give each element after the seed one component at its place.
fn fit_elements(
    doc: &mut AssemblyDocument,
    stored: &mut StoredWirePattern,
    places: &[Pose],
) -> Result<(), DomainError> {
    let seed = stored.element_occurrences[0];
    let keeps = stored.element_occurrences.len().min(places.len() + 1);
    for extra in stored.element_occurrences.split_off(keeps) {
        if !stored.independent.remove(&extra) {
            doc.remove_occurrence(extra)?;
        }
    }
    for (index, place) in places.iter().enumerate() {
        match stored.element_occurrences.get(index + 1) {
            Some(own) if stored.independent.contains(own) => {}
            Some(own) => doc.set_occurrence_transform(*own, place.to_vec())?,
            None => {
                let made = doc.clone_occurrence_with_transform(seed, place.to_vec())?;
                stored.element_occurrences.push(made);
            }
        }
    }
    let own = stored.element_occurrences.iter();
    let suppressed = own.map(|own| Ok(doc.find_occurrence(*own)?.suppressed));
    let suppressed = suppressed.collect::<Result<Vec<bool>, DomainError>>()?;
    stored.info.elements = Some(element_list(&suppressed));
    Ok(())
}

/// The placement of each element after the seed.
fn placements(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    seed: u64,
    layout: &PatternLayout,
) -> Result<Vec<Pose>, DomainError> {
    let base = pose_of(doc, seed)?;
    let shape = |reference: &ConstraintGeomRef| placed_shape(doc, components, reference);
    let args = pattern_args(layout, &shape)?;
    let turned = compute_pattern_transforms(&args, &base)?;
    let PatternLayout::Circular {
        radius_point: Some(point),
        ..
    } = layout
    else {
        return Ok(turned);
    };
    let point = point_of(&shape(point)?)?;
    let upright = turned.iter().map(|turn| kept_upright(&base, turn, point));
    Ok(upright.collect())
}

/// The numbers of the API for a layout; `shape` reads the geometry of a reference.
fn pattern_args(
    layout: &PatternLayout,
    shape: &dyn Fn(&ConstraintGeomRef) -> Result<Primitive, DomainError>,
) -> Result<CreatePatternArgs, DomainError> {
    let side = |along: &Option<ConstraintGeomRef>, reversed: bool| match along {
        Some(reference) => direction(&shape(reference)?, reversed),
        None => Ok([0.0; 3]),
    };
    match layout {
        PatternLayout::Rectangular {
            along,
            reversed,
            counts,
            spacings,
        } => Ok(CreatePatternArgs {
            kind: "rectangular".into(),
            direction1: side(&along[0], reversed[0])?,
            direction2: side(&along[1], reversed[1])?,
            spacing1: spacings[0],
            spacing2: spacings[1],
            count1: counts[0],
            count2: counts[1],
            ..CreatePatternArgs::default()
        }),
        PatternLayout::Circular {
            axis,
            reversed,
            count,
            angle,
            fitted,
            ..
        } => Ok(CreatePatternArgs {
            kind: "circular".into(),
            origin: shape(axis)?.at,
            axis: direction(&shape(axis)?, *reversed)?,
            angle: step_angle(*angle, *count, *fitted),
            count: *count,
            ..CreatePatternArgs::default()
        }),
    }
}

/// The angle between two elements. A full turn has no last element, because it is the seed.
fn step_angle(angle: f64, count: i64, fitted: bool) -> f64 {
    if !fitted || count < 2 {
        return angle;
    }
    let is_full = (angle.abs() - TAU).abs() < TAU * f64::EPSILON;
    let gaps = if is_full { count } else { count - 1 };
    angle / gaps as f64
}

/// The seed moved without a turn, so that `point` of it goes where the turn takes it.
fn kept_upright(base: &Pose, turned: &Pose, point: Vec3) -> Pose {
    let own = crate::positioning::point_in_component(base, point);
    let shift = Math::sub(placed_point(turned, own), point);
    let mut kept = *base;
    for (row, part) in shift.into_iter().enumerate() {
        kept[4 * row + 3] += part;
    }
    kept
}

fn pose_of(doc: &AssemblyDocument, occurrence: u64) -> Result<Pose, DomainError> {
    let row = doc.find_occurrence(occurrence)?;
    let placement = row
        .placement()
        .map_err(|cause| wire_err("pattern", cause))?;
    Ok(placement.cells)
}

/// The geometry of a reference in the assembly.
fn placed_shape(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    reference: &ConstraintGeomRef,
) -> Result<Primitive, DomainError> {
    let anchor = resolve(doc, components, reference)?;
    if anchor.body == 0 {
        return Ok(anchor.primitive);
    }
    Ok(anchor.primitive.placed(&pose_of(doc, anchor.body)?))
}

fn direction(shape: &Primitive, reversed: bool) -> Result<Vec3, DomainError> {
    if !shape.has_axis() {
        let expected = format!(
            "an axis, a straight edge, or a round face, got {}",
            shape.word()
        );
        return Err(wire_err("pattern direction", expected));
    }
    Ok(Math::scale(shape.along, if reversed { -1.0 } else { 1.0 }))
}

fn point_of(shape: &Primitive) -> Result<Vec3, DomainError> {
    if !shape.is_point() {
        let expected = format!("a point or a vertex, got {}", shape.word());
        return Err(wire_err("radius point", expected));
    }
    Ok(shape.at)
}
