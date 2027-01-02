// SPDX-License-Identifier: GPL-2.0-only
//! Copies of components, with the relationships between them, and opposite-hand components (#4428).

use crate::{
    document::AssemblyDocument,
    document_ops::{AssemblyWireState, free_instance_name, instance_stem},
    positioning::extras::{ConstraintExtras, JointExtras},
    slices::{
        AssemblyCommandSlice,
        wire::{encode_json, wire_err},
        wire_occurrences::{created_rows, mul_mat4, normalize_vec3, reflection_mat4},
    },
};
use oblikovati_api::wire::{
    AssemblyConstraintInfo, ConstraintGeomRef, METHOD_ASSEMBLY_COPY,
    METHOD_ASSEMBLY_MIRROR_INTO_PART, NewOccurrencesResult,
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

/// The mirror of a part in its own YZ plane. After it, the placement of the part is a pure rotation.
const MIRROR_X: [f64; 16] = [
    -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

impl AssemblyCommandSlice {
    /// Place opposite-hand parts. Each pair has a source occurrence and the reference of its
    /// component mirrored in the own YZ plane; `plane` has the origin and the normal of the mirror.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let mut doc = AssemblyDocument::new(id, "A");
    /// let at = vec![1., 0., 0., 5., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
    /// let left = doc.place_occurrence("Left:1", "left.opd", at).unwrap();
    /// let pairs = [(left, "right.opd".to_owned())];
    /// let plane = [[0.0; 3], [1.0, 0.0, 0.0]];
    /// AssemblyCommandSlice::place_opposite_hands(&mut doc, &pairs, plane).unwrap();
    /// assert_eq!(doc.occurrences()[1].transform[..4], [1.0, 0.0, 0.0, -5.0]);
    /// ```
    pub fn place_opposite_hands(
        doc: &mut AssemblyDocument,
        pairs: &[(u64, String)],
        plane: [[f64; 3]; 2],
    ) -> Result<String, DomainError> {
        let mut placed = Vec::with_capacity(pairs.len());
        for (source, reference) in pairs {
            placed.push(place_opposite_hand(doc, *source, reference, plane)?);
        }
        let created = Some(created_rows(doc, &placed)?);
        encode_json(&NewOccurrencesResult { created })
    }
}

/// Copy each source at its own position, with the relationships between them on request.
pub(super) fn copy_components(
    doc: &mut AssemblyDocument,
    sources: &[u64],
    with_relationships: bool,
) -> Result<Vec<u64>, DomainError> {
    let mut copies = BTreeMap::new();
    let mut created = Vec::with_capacity(sources.len());
    for &source in sources {
        let row = doc.find_occurrence(source)?;
        let placement = row.placement();
        let placement = placement.map_err(|cause| wire_err(METHOD_ASSEMBLY_COPY, cause))?;
        let copy = doc.clone_occurrence_with_transform(source, placement.cells.to_vec())?;
        let _ = copies.insert(source, copy);
        created.push(copy);
    }
    if with_relationships {
        doc.mutate_wire_state(|state| copy_relationships(state, &copies));
    }
    Ok(created)
}

/// Put `suffix` between the name of each source and its instance number: "Bolt:1" with "_CPY"
/// gives "Bolt_CPY:1", or the next number that is free.
pub(super) fn add_suffix(
    doc: &mut AssemblyDocument,
    sources: &[u64],
    copies: &[u64],
    suffix: &str,
) -> Result<(), DomainError> {
    if suffix.trim().is_empty() {
        return Ok(());
    }
    for (source, copy) in sources.iter().zip(copies) {
        let source = &doc.find_occurrence(*source)?.name;
        let stem = instance_stem(source);
        let number = source[stem.len()..].trim_start_matches(':');
        let number = number.parse().unwrap_or(1);
        let name = free_instance_name(doc.occurrences(), &format!("{stem}{suffix}"), number);
        doc.edit_occurrence_by_id(*copy, |row| row.name = name)?;
    }
    Ok(())
}

/// A relationship to a component outside of the copies stays with the originals only: on the copy
/// it would put the copy at the place of its original.
fn copy_relationships(state: &mut AssemblyWireState, copies: &BTreeMap<u64, u64>) {
    copy_constraints(state, copies);
    copy_joints(state, copies);
}

fn copy_constraints(state: &mut AssemblyWireState, copies: &BTreeMap<u64, u64>) {
    for original in state.constraints.clone() {
        copy_one_constraint(state, &original, copies);
    }
}

fn copy_one_constraint(
    state: &mut AssemblyWireState,
    original: &AssemblyConstraintInfo,
    copies: &BTreeMap<u64, u64>,
) {
    let mut extras = state
        .constraint_extras
        .get(&original.id)
        .cloned()
        .unwrap_or_default();
    let third = extras.third.take();
    let Some([Some(a), Some(b), third]) = moved_sides(
        [Some(&original.a), Some(&original.b), third.as_ref()],
        copies,
    ) else {
        return;
    };
    push_copied_constraint(state, original, extras, (a, b, third));
}

fn push_copied_constraint(
    state: &mut AssemblyWireState,
    original: &AssemblyConstraintInfo,
    mut extras: ConstraintExtras,
    (a, b, third): (
        ConstraintGeomRef,
        ConstraintGeomRef,
        Option<ConstraintGeomRef>,
    ),
) {
    let mut copy = original.clone();
    copy.id = take_next(&mut state.next_constraint_id);
    copy.name = next_name(&original.name, |n| {
        state.constraints.iter().any(|r| r.name == n)
    });
    (copy.a, copy.b, extras.third) = (a, b, third);
    extras.sequence = take_next(&mut state.next_sequence);
    state.constraint_extras.insert(copy.id, extras);
    state.constraints.push(copy);
}

fn copy_joints(state: &mut AssemblyWireState, copies: &BTreeMap<u64, u64>) {
    for original in state.joints.clone() {
        let sides = [Some(&original.a), Some(&original.b), None];
        let Some([Some(a), Some(b), _]) = moved_sides(sides, copies) else {
            continue;
        };
        let mut extras = moved_extras(state, original.id, copies);
        let mut copy = original.clone();
        copy.id = take_next(&mut state.next_joint_id);
        copy.name = next_name(&original.name, |name| {
            state.joints.iter().any(|row| row.name == name)
        });
        (copy.a, copy.b) = (a, b);
        extras.sequence = take_next(&mut state.next_sequence);
        let _ = state.joint_extras.insert(copy.id, extras);
        state.joints.push(copy);
    }
}

/// The other references of a joint. One to a component that has no copy stays as it is.
fn moved_extras(state: &AssemblyWireState, joint: u64, copies: &BTreeMap<u64, u64>) -> JointExtras {
    let extras = state.joint_extras.get(&joint);
    let mut extras = extras.cloned().unwrap_or_default();
    let faces = extras.origin_faces.iter_mut().flatten().flatten();
    let points = extras.origin_points.iter_mut().flatten();
    let turned = extras.alignment.iter_mut().flatten();
    for side in faces.chain(points).chain(turned) {
        side.occurrence = *copies.get(&side.occurrence).unwrap_or(&side.occurrence);
    }
    extras
}

/// The same sides on the copies, or `None` when one side is not on a copied component.
fn moved_sides(
    sides: [Option<&ConstraintGeomRef>; 3],
    copies: &BTreeMap<u64, u64>,
) -> Option<[Option<ConstraintGeomRef>; 3]> {
    let mut moved = [None, None, None];
    for (slot, side) in moved.iter_mut().zip(sides) {
        let Some(side) = side else { continue };
        *slot = Some(ConstraintGeomRef {
            occurrence: *copies.get(&side.occurrence)?,
            entity: side.entity.clone(),
        });
    }
    Some(moved)
}

fn take_next(counter: &mut u64) -> u64 {
    let id = *counter;
    *counter = id.saturating_add(1);
    id
}

fn next_name(name: &str, is_used: impl Fn(&str) -> bool) -> String {
    let stem = instance_stem(name);
    let mut names = (1_u64..).map(|number| format!("{stem}:{number}"));
    names.find(|name| !is_used(name)).unwrap_or_default()
}

/// Place `reference`, the mirror of the component of `source` in its YZ plane, as the mirror image
/// of `source` in the plane through `origin`.
pub(super) fn place_opposite_hand(
    doc: &mut AssemblyDocument,
    source: u64,
    reference: &str,
    [origin, normal]: [[f64; 3]; 2],
) -> Result<u64, DomainError> {
    let normal = normalize_vec3(normal, "mirrorIntoPart normal")?;
    let row = doc.find_occurrence(source)?;
    let placement = row.placement();
    let placement = placement.map_err(|cause| wire_err(METHOD_ASSEMBLY_MIRROR_INTO_PART, cause))?;
    let mirrored = mul_mat4(&reflection_mat4(origin, normal), &placement.cells);
    let cells = mul_mat4(&mirrored, &MIRROR_X);
    let stem = format!("{}_MIR", instance_stem(&row.name));
    let name = free_instance_name(doc.occurrences(), &stem, 1);
    doc.place_occurrence(name, reference, cells.to_vec())
}
