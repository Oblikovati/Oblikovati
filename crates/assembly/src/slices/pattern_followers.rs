// SPDX-License-Identifier: GPL-2.0-only
//! Component patterns that follow a pattern feature of a placed part: a bolt in each hole (#4378).

use super::{
    AssemblyCommandSlice, AssemblySources, PatternLayout,
    pattern_components::pose_of,
    pattern_layout::{pattern, placements},
    wire::wire_err,
    wire_occurrences::mul_mat4,
};
use crate::{
    document::AssemblyDocument,
    eval::{ComponentSnapshot, ComponentSnapshotRegistry},
    inverse_placement,
    positioning::Pose,
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

/// A smaller difference (cm) is a rounding error of the solver, and the component did not move.
const SAME_PLACE: f64 = 1.0e-9;

impl PatternLayout {
    /// The component whose part has the pattern, and the number of the pattern feature.
    pub(super) const fn followed(&self) -> Option<(u64, u64)> {
        match self {
            Self::Associative { component, feature } => Some((*component, *feature)),
            _ => None,
        }
    }
}

impl AssemblyDocument {
    /// Tell if a component pattern follows a pattern feature, thus a change of a part can change
    /// the components of this assembly.
    ///
    /// # Example
    /// ```
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(!oblikovati_assembly::AssemblyDocument::new(id, "Top").follows_part_patterns());
    /// ```
    pub fn follows_part_patterns(&self) -> bool {
        !followers(self).is_empty()
    }
}

impl AssemblyCommandSlice {
    /// The pattern feature that made or repeats the face `entity` of a component: its number and
    /// its name.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::part_pattern_at(&doc, &sources, 2, "0a").is_err());
    /// ```
    pub fn part_pattern_at(
        doc: &AssemblyDocument,
        sources: &AssemblySources,
        component: u64,
        entity: &str,
    ) -> Result<(u64, String), DomainError> {
        let part = part_of(doc, &sources.components, component)?;
        let feature = part.pattern_of_face(entity)?;
        Ok((feature, part.pattern_name(feature)?))
    }

    /// The name of a pattern feature of a component.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::part_pattern_name(&doc, &sources, (2, 7)).is_err());
    /// ```
    pub fn part_pattern_name(
        doc: &AssemblyDocument,
        sources: &AssemblySources,
        (component, feature): (u64, u64),
    ) -> Result<String, DomainError> {
        part_of(doc, &sources.components, component)?.pattern_name(feature)
    }
}

fn followers(doc: &AssemblyDocument) -> Vec<(u64, PatternLayout)> {
    let patterns = doc.wire_state().patterns.iter();
    let layouts = patterns.filter_map(|own| Some((own.info.id, own.layout.clone()?)));
    layouts
        .filter(|(_, layout)| layout.followed().is_some())
        .collect()
}

fn part_of<'a>(
    doc: &AssemblyDocument,
    components: &'a ComponentSnapshotRegistry,
    component: u64,
) -> Result<&'a EvaluatedPart, DomainError> {
    let row = doc.find_occurrence(component)?;
    let found = row
        .component_reference()
        .and_then(|name| components.get(name));
    let refused = |got: &str| {
        let expected = format!("component {component}: expected a part with a pattern, got {got}");
        Err(wire_err("feature pattern", expected))
    };
    match found {
        Some(ComponentSnapshot::Part(part)) => Ok(part),
        Some(ComponentSnapshot::SubAssembly(_)) => refused("an assembly"),
        None => refused("a component that is not loaded"),
    }
}

/// The places of the copies of a component at `base`, which is on the sources of the part pattern.
pub(super) fn followed_places(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    base: &Pose,
    (component, feature): (u64, u64),
) -> Result<Vec<Pose>, DomainError> {
    let part = part_of(doc, components, component)?;
    let world = pose_of(doc, component)?;
    let beside = mul_mat4(&inverse_placement(&world), base);
    let motions = part.pattern_motions(feature)?;
    let place = |motion: &Pose| mul_mat4(&mul_mat4(&world, motion), &beside);
    Ok(motions.iter().map(place).collect())
}

/// A component cannot follow a pattern on itself or on one of its copies.
pub(super) fn require_other(layout: &PatternLayout, own: &[u64]) -> Result<(), DomainError> {
    match layout.followed() {
        Some((component, _)) if own.contains(&component) => {
            let expected = "a part pattern of a component that this pattern does not repeat";
            let reason = format!("{expected}, got component {component}");
            Err(wire_err("feature pattern", reason))
        }
        _ => Ok(()),
    }
}

/// Give each follower the elements that its part pattern has now. A follower that lost its part
/// pattern keeps its components, and it tells the reason in the browser.
pub(super) fn follow_part_patterns(doc: &mut AssemblyDocument, sources: &AssemblySources) {
    for (id, layout) in followers(doc) {
        let lost = follow(doc, sources, id, &layout).err();
        let lost = lost.map(|cause| cause.to_string()).unwrap_or_default();
        let mut patterns = doc.wire_state().patterns.iter();
        if patterns.any(|own| own.info.id == id && own.lost != lost) {
            doc.mutate_wire_state(|state| {
                let mut patterns = state.patterns.iter_mut();
                if let Some(own) = patterns.find(|own| own.info.id == id) {
                    own.lost = lost;
                }
            });
        }
    }
}

fn follow(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    id: u64,
    layout: &PatternLayout,
) -> Result<(), DomainError> {
    let stored = pattern(doc, id)?;
    let own = &stored.element_occurrences;
    let places = placements(doc, &sources.components, own[0], layout)?;
    let mut copies = own[1..].iter().zip(&places);
    let is_there = copies.all(|(own, place)| {
        // An independent component has its own place, and the user can delete a component.
        let is_free = stored.independent.contains(own) || doc.find_occurrence(*own).is_err();
        is_free || has_place(doc, *own, place)
    });
    if is_there && own.len() == places.len() + 1 {
        return Ok(());
    }
    AssemblyCommandSlice::edit_pattern(doc, sources, id, layout)
}

fn has_place(doc: &AssemblyDocument, own: u64, place: &Pose) -> bool {
    pose_of(doc, own).is_ok_and(|now| {
        let mut cells = now.iter().zip(place);
        cells.all(|(now, place)| (now - place).abs() <= SAME_PLACE)
    })
}
