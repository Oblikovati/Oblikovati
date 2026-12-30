// SPDX-License-Identifier: GPL-2.0-only
//! The planes, the axes, and the center of a coordinate system as inputs of other features (#4432).
//!
//! A feature reads a work plane, a work axis, or a work point by its identity. Thus an item of a
//! coordinate system becomes a hidden work feature when something uses it the first time. It
//! follows the system, and each consumer of a work feature can use it.
use super::{PartDocument, validation_err};
use crate::feature::{
    FeatureId, FeatureReadKey,
    part::PartFeatureDefinition,
    ucs_member::UcsMember,
    work_axis::WorkAxisConstruction,
    work_plane::WorkPlaneExtendedDefinition,
    work_point::{WorkPointConstruction, WorkPointDefinition},
};
use oblikovati_foundation::DomainError;

const EXPECTED: &str = "ucs/<id>/plane/<xy|xz|yz>, ucs/<id>/axis/<x|y|z>, or ucs/<id>/point/center";

impl PartDocument {
    /// Give the work feature for an item of a coordinate system: `ucs/7/plane/xy` becomes, for
    /// example, `plane/9`. Any other text stays as it is.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(part.own_datum("origin/axis/x").unwrap(), "origin/axis/x");
    /// assert!(part.own_datum("ucs/7/plane/xy").is_err(), "the part has no feature 7");
    /// ```
    pub fn own_datum(&mut self, item: &str) -> Result<String, DomainError> {
        let Some(rest) = item.strip_prefix("ucs/") else {
            return Ok(item.to_owned());
        };
        let refused = || validation_err(format!("coordinate system item {item:?}"), EXPECTED);
        let (number, name) = rest.split_once('/').ok_or_else(refused)?;
        let ucs = FeatureId(number.parse().map_err(|_| refused())?);
        let member = UcsMember::parse(name).ok_or_else(refused)?;
        let id = match self.member_feature(ucs, member) {
            Some(id) => id,
            None => self.add_member(ucs, member)?,
        };
        let kind = match member {
            UcsMember::Plane(_) => "plane",
            UcsMember::Axis(_) => "axis",
            UcsMember::Center => "point",
        };
        Ok(format!("{kind}/{}", id.0))
    }

    fn member_feature(&self, ucs: FeatureId, member: UcsMember) -> Option<FeatureId> {
        let mut features = self.features.features().iter();
        let found = features.find(|it| it.definition().ucs_member() == Some((ucs, member)));
        found.map(|feature| feature.id())
    }

    /// The new feature goes directly after the system, thus each feature after the system can
    /// use it, also when the user edits an old one.
    fn add_member(&mut self, ucs: FeatureId, member: UcsMember) -> Result<FeatureId, DomainError> {
        let features = self.features.features();
        let is_system = |definition: &PartFeatureDefinition| definition.kind() == "ucs";
        let place = features
            .iter()
            .position(|it| it.id() == ucs && is_system(it.definition()));
        let place = place.ok_or_else(|| {
            let subject = format!("feature {} for {member:?}", ucs.0);
            validation_err(subject, "a coordinate system of this document")
        })?;
        let name = member_name(features[place].name(), member);
        let id = self.append_feature(&name, definition_of(ucs, member)?)?;
        self.reorder_feature(id, place + 1)?;
        self.set_datum_visible(id, false)?;
        Ok(id)
    }

    /// The items of the system `ucs` with their names after the system gets the name `system`. An
    /// item with a name from the user, or with a new name that another feature has, keeps its name.
    pub(super) fn members_to_rename(
        &self,
        ucs: FeatureId,
        system: &str,
    ) -> Vec<(FeatureId, String)> {
        let features = self.features.features();
        let old = features.iter().find(|it| it.id() == ucs);
        let Some(old) = old.map(|it| it.name()) else {
            return Vec::new();
        };
        let items = features.iter().filter_map(|it| {
            let (owner, member) = it.definition().ucs_member()?;
            let name = member_name(system, member);
            let is_own = owner == ucs && it.name() == member_name(old, member);
            let is_free = !features.iter().any(|other| other.name() == name);
            (is_own && is_free).then(|| (it.id(), name))
        });
        items.collect()
    }

    /// Delete the items of the system `ucs` that nothing uses. The browser does not show them,
    /// thus they must not prevent the deletion of the system.
    pub(super) fn delete_unused_members(&mut self, ucs: FeatureId) -> Result<(), DomainError> {
        let mut unused = self.unused_members(ucs).into_iter();
        unused.try_for_each(|member| self.delete_feature(member))
    }

    fn unused_members(&self, ucs: FeatureId) -> Vec<FeatureId> {
        let features = self.features.features();
        let is_read = |id: FeatureId| {
            let key = FeatureReadKey::Feature(id);
            let sketches = self.sketches.sketches();
            features.iter().any(|it| it.reads().keys().contains(&key))
                || (sketches.iter()).any(|it| it.read_footprint().keys().contains(&key))
        };
        let owned = features.iter().filter(|it| {
            let member = it.definition().ucs_member();
            member.is_some_and(|(system, _)| system == ucs)
        });
        let ids = owned.map(|it| it.id());
        ids.filter(|id| !is_read(*id)).collect()
    }
}

fn member_name(system: &str, member: UcsMember) -> String {
    format!("{system}: {}", member.label())
}

fn definition_of(ucs: FeatureId, member: UcsMember) -> Result<PartFeatureDefinition, DomainError> {
    Ok(match member {
        UcsMember::Plane(plane) => {
            let plane = WorkPlaneExtendedDefinition::OfUcs { ucs, plane };
            PartFeatureDefinition::WorkPlaneExtended(Box::new(plane))
        }
        UcsMember::Axis(axis) => {
            let axis = WorkAxisConstruction::OfUcs { ucs, axis };
            PartFeatureDefinition::WorkAxis(Box::new(axis))
        }
        UcsMember::Center => {
            let point = WorkPointDefinition::new(WorkPointConstruction::OfUcs(ucs));
            let point = point.map_err(|cause| validation_err("coordinate system center", cause))?;
            PartFeatureDefinition::WorkPoint(Box::new(point))
        }
    })
}

impl PartFeatureDefinition {
    /// True for a plane, an axis, or a center that belongs to a coordinate system.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut features = part.features().features().iter();
    /// assert!(!features.any(|feature| feature.definition().is_ucs_item()));
    /// ```
    pub fn is_ucs_item(&self) -> bool {
        self.ucs_member().is_some()
    }

    /// The coordinate system and its item, if this feature is only that item.
    fn ucs_member(&self) -> Option<(FeatureId, UcsMember)> {
        match self {
            Self::WorkPlaneExtended(plane) => match plane.as_ref() {
                WorkPlaneExtendedDefinition::OfUcs { ucs, plane } => {
                    Some((*ucs, UcsMember::Plane(*plane)))
                }
                _ => None,
            },
            Self::WorkAxis(axis) => match axis.as_ref() {
                WorkAxisConstruction::OfUcs { ucs, axis } => Some((*ucs, UcsMember::Axis(*axis))),
                _ => None,
            },
            Self::WorkPoint(point) => match point.construction() {
                WorkPointConstruction::OfUcs(ucs) => Some((*ucs, UcsMember::Center)),
                _ => None,
            },
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "ucs_inputs_tests.rs"]
mod tests;
