// SPDX-License-Identifier: GPL-2.0-only
//! A component pattern that keeps its layout, thus the user can edit it (#4433). The API makes a
//! pattern from numbers; this layout refers to the axes and edges that give its directions.

use crate::{
    document::AssemblyDocument,
    document_ops::StoredWirePattern,
    eval::ComponentSnapshotRegistry,
    positioning::{GeometrySource, Pose, Primitive, placed_point, vector::Vec3},
    slices::{
        AssemblyCommandSlice, AssemblySources,
        pattern_components::{fit_elements, places_beside, pose_of, require_seeds},
        pattern_followers::{followed_places, require_other},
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
    /// One element on each element of a pattern feature of a placed part. The first element is on
    /// the source of that pattern (#4378).
    Associative { component: u64, feature: u64 },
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternElement {
    /// The number of the element in the wire requests; the seed is 0.
    pub index: usize,
    /// One component for each one that the pattern repeats.
    pub occurrences: Vec<u64>,
    pub suppressed: bool,
    /// The user moves the components; the pattern no longer does.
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
    /// Why the pattern cannot follow its part pattern; empty when it can.
    pub lost: String,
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
    let elements = (0..stored.element_occurrences.len())
        .filter_map(|index| pattern_element(doc, stored, index))
        .collect();
    PatternRecord {
        id: stored.info.id,
        name: stored.info.name.clone(),
        layout: stored.layout.clone(),
        lost: stored.lost.clone(),
        elements,
    }
}

fn pattern_element(
    doc: &AssemblyDocument,
    stored: &StoredWirePattern,
    index: usize,
) -> Option<PatternElement> {
    // The user can delete a component of an element.
    let rows: Vec<_> = stored
        .components(index)
        .into_iter()
        .filter_map(|own| doc.find_occurrence(own).ok())
        .collect();
    let first = rows.first()?;
    Some(PatternElement {
        index,
        occurrences: rows.iter().map(|row| row.session_id).collect(),
        suppressed: first.suppressed,
        independent: stored.independent.contains(&first.session_id),
    })
}

impl AssemblyCommandSlice {
    /// Make a pattern of the components `seeds`; returns its number. The layout is the one of the
    /// first component, and the others keep their places beside it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let mut doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::add_pattern(&mut doc, &sources, &[7], &layout).is_err());
    /// ```
    pub fn add_pattern(
        doc: &mut AssemblyDocument,
        sources: &AssemblySources,
        seeds: &[u64],
        layout: &PatternLayout,
    ) -> Result<u64, DomainError> {
        let seed = require_seeds(seeds)?;
        require_other(layout, seeds)?;
        for &other in seeds {
            doc.find_occurrence(other)?;
        }
        placements(doc, &sources.components, seed, layout)?;
        let elements = element_list(&[doc.find_occurrence(seed)?.suppressed]);
        let id = store_wire_pattern(doc, layout_kind_name(layout).into(), elements, vec![seed]).id;
        let mut stored = pattern(doc, id)?.clone();
        stored.others = seeds[1..].iter().map(|&other| vec![other]).collect();
        replace(doc, stored);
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
        require_other(layout, &[stored.components(0), stored.copies()].concat())?;
        let places = placements(doc, &sources.components, seed, layout)?;
        stored.drop_deleted(doc);
        fit_elements(doc, &mut stored, &places)?;
        stored.layout = Some(layout.clone());
        replace(doc, stored);
        before.settle(doc, &sources.components)?;
        Ok(())
    }

    /// The placements of the copies of each component, without a change of the assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::pattern_places(&doc, &sources, &[1], &layout).is_err());
    /// ```
    pub fn pattern_places(
        doc: &AssemblyDocument,
        sources: &AssemblySources,
        seeds: &[u64],
        layout: &PatternLayout,
    ) -> Result<Vec<Vec<Matrix>>, DomainError> {
        let first = require_seeds(seeds)?;
        require_other(layout, seeds)?;
        let places = placements(doc, &sources.components, first, layout)?;
        let beside = |seed: &u64| {
            let own = places_beside(doc, first, *seed, &places)?;
            Ok(own.into_iter().map(|cells| Matrix { cells }).collect())
        };
        seeds.iter().map(beside).collect()
    }

    /// Take the components of an element out of the control of its pattern, or give it back.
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
        toggle_independent(&mut stored, element, independent)?;
        let layout = stored.layout.clone();
        replace(doc, stored);
        match layout.filter(|_| !independent) {
            Some(layout) => Self::edit_pattern(doc, sources, id, &layout),
            None => Ok(()),
        }
    }
}

pub(super) fn pattern(doc: &AssemblyDocument, id: u64) -> Result<&StoredWirePattern, DomainError> {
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

/// The placement of each element after the seed.
pub(super) fn placements(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    seed: u64,
    layout: &PatternLayout,
) -> Result<Vec<Pose>, DomainError> {
    let base = pose_of(doc, seed)?;
    if let Some(followed) = layout.followed() {
        return followed_places(doc, components, &base, followed);
    }
    let source = GeometrySource::new(doc, components);
    let shape = |r: &ConstraintGeomRef| placed_shape(&source, r);
    let turned = compute_pattern_transforms(&pattern_args(layout, &shape)?, &base)?;
    adjust_circular_upright(layout, &base, turned, &shape)
}

fn adjust_circular_upright(
    layout: &PatternLayout,
    base: &Pose,
    turned: Vec<Pose>,
    shape: &dyn Fn(&ConstraintGeomRef) -> Result<Primitive, DomainError>,
) -> Result<Vec<Pose>, DomainError> {
    let PatternLayout::Circular {
        radius_point: Some(point),
        ..
    } = layout
    else {
        return Ok(turned);
    };
    let pt = point_of(&shape(point)?)?;
    Ok(turned.iter().map(|t| kept_upright(base, t, pt)).collect())
}

fn toggle_independent(
    stored: &mut StoredWirePattern,
    element: usize,
    independent: bool,
) -> Result<(), DomainError> {
    let last = stored.element_occurrences.len() - 1;
    if !(1..=last).contains(&element) {
        return Err(wire_err(
            "pattern element",
            format!("a copy in 1..={last}, got {element}"),
        ));
    }
    let own = stored.components(element);
    if independent {
        stored.independent.extend(own);
    } else {
        stored.independent.retain(|other| !own.contains(other));
    }
    Ok(())
}

fn layout_kind_name(layout: &PatternLayout) -> &'static str {
    match layout {
        PatternLayout::Rectangular { .. } => "rectangular",
        PatternLayout::Circular { .. } => "circular",
        PatternLayout::Associative { .. } => "associative",
    }
}

/// The numbers of the API for a layout; `shape` reads the geometry of a reference.
fn pattern_args(
    layout: &PatternLayout,
    shape: &dyn Fn(&ConstraintGeomRef) -> Result<Primitive, DomainError>,
) -> Result<CreatePatternArgs, DomainError> {
    match layout {
        PatternLayout::Associative { feature, .. } => Err(wire_err(
            "pattern layout",
            format!("a layout with an axis, got the part pattern {feature}"),
        )),
        PatternLayout::Rectangular { .. } => rect_pattern_args(layout, shape),
        PatternLayout::Circular { .. } => circ_pattern_args(layout, shape),
    }
}

fn rect_pattern_args(
    layout: &PatternLayout,
    shape: &dyn Fn(&ConstraintGeomRef) -> Result<Primitive, DomainError>,
) -> Result<CreatePatternArgs, DomainError> {
    let PatternLayout::Rectangular {
        along,
        reversed,
        counts,
        spacings,
    } = layout
    else {
        unreachable!("checked by caller")
    };
    Ok(rectangular_args(
        side_directions(along, *reversed, shape)?,
        *counts,
        *spacings,
    ))
}

fn circ_pattern_args(
    layout: &PatternLayout,
    shape: &dyn Fn(&ConstraintGeomRef) -> Result<Primitive, DomainError>,
) -> Result<CreatePatternArgs, DomainError> {
    let PatternLayout::Circular {
        axis,
        reversed: r,
        count: c,
        angle: a,
        fitted: f,
        ..
    } = layout
    else {
        unreachable!("checked by caller")
    };
    circular_args(&shape(axis)?, *r, *c, step_angle(*a, *c, *f))
}

/// A side without a reference has no direction.
fn side_directions(
    along: &[Option<ConstraintGeomRef>; 2],
    reversed: [bool; 2],
    shape: &dyn Fn(&ConstraintGeomRef) -> Result<Primitive, DomainError>,
) -> Result<[[f64; 3]; 2], DomainError> {
    let mut sides = [[0.0; 3]; 2];
    for (index, reference) in along.iter().enumerate() {
        if let Some(reference) = reference {
            sides[index] = direction(&shape(reference)?, reversed[index])?;
        }
    }
    Ok(sides)
}

fn rectangular_args(
    [direction1, direction2]: [[f64; 3]; 2],
    [count1, count2]: [i64; 2],
    [spacing1, spacing2]: [f64; 2],
) -> CreatePatternArgs {
    CreatePatternArgs {
        kind: "rectangular".into(),
        direction1,
        direction2,
        spacing1,
        spacing2,
        count1,
        count2,
        ..CreatePatternArgs::default()
    }
}

fn circular_args(
    axis: &Primitive,
    reversed: bool,
    count: i64,
    step: f64,
) -> Result<CreatePatternArgs, DomainError> {
    Ok(CreatePatternArgs {
        kind: "circular".into(),
        origin: axis.at,
        axis: direction(axis, reversed)?,
        angle: step,
        count,
        ..CreatePatternArgs::default()
    })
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

/// The geometry of a reference in the assembly.
fn placed_shape(
    source: &GeometrySource<'_>,
    reference: &ConstraintGeomRef,
) -> Result<Primitive, DomainError> {
    let anchor = source.anchor(reference)?;
    if anchor.body == 0 {
        return Ok(anchor.primitive);
    }
    Ok(anchor.primitive.placed(&pose_of(source.doc, anchor.body)?))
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
