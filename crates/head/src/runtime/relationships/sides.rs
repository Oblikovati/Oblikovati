// SPDX-License-Identifier: GPL-2.0-only
//! The selected items as sides of a relationship.

use crate::runtime::{DesktopRuntime, assembly_panels_helpers::geometry_ref};
use oblikovati_api::wire::ConstraintGeomRef;
use oblikovati_command_core::{ComponentItem, GeometryKind, ModelItem, OriginItem, SelectorKind};
use oblikovati_gui::{GuiConstraintDraft, GuiConstraintKind, GuiRelationshipSide};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The side for an item of the browser or of the view, such as `occurrence/2/origin/plane/yz`.
    pub(in crate::runtime) fn relationship_side(
        &mut self,
        item: &str,
    ) -> Result<GuiRelationshipSide, String> {
        let row = self.work_feature_item(item)?;
        let item = row.as_str();
        let reference = item_reference(item)?;
        let label = self.side_label(&reference, item)?;
        Ok(GuiRelationshipSide {
            component: reference.occurrence,
            entity: reference.entity,
            label,
            item: item.to_owned(),
            ..GuiRelationshipSide::default()
        })
    }

    /// The browser names a work feature of the assembly `feature:4`, and a relationship `plane/4`
    /// or `ucs/4`.
    fn work_feature_item(&mut self, item: &str) -> Result<String, String> {
        let ModelItem::FeatureRow(id) = ModelItem::of(item) else {
            return Ok(item.to_owned());
        };
        if self
            .frame
            .projection
            .browser_features()
            .iter()
            .any(|row| row.id.0 == id && row.kind == "UCS")
        {
            return Ok(format!("ucs/{id}"));
        }
        let found = self.workspace.row_item(SelectorKind::AnyEntity, item);
        found.map_err(|cause| cause.to_string())
    }

    /// The side that a saved relationship has.
    pub(in crate::runtime) fn saved_side(
        &mut self,
        reference: &ConstraintGeomRef,
    ) -> Result<GuiRelationshipSide, String> {
        Ok(GuiRelationshipSide {
            component: reference.occurrence,
            entity: reference.entity.clone(),
            label: self.side_label(reference, "")?,
            ..GuiRelationshipSide::default()
        })
    }

    fn side_label(&mut self, side: &ConstraintGeomRef, item: &str) -> Result<String, String> {
        let shape = shape_word(&side.entity, item);
        if side.occurrence == 0 {
            return Ok(shape.to_owned());
        }
        let component = self.placed_component(side.occurrence)?.name;
        Ok(format!("{shape} ({component})"))
    }
}

/// The words for one side. A saved relationship has no item, thus its entity gives the words.
fn shape_word<'a>(entity: &'a str, item: &str) -> &'a str {
    if entity.starts_with("ucs/") {
        return "UCS";
    }
    if OriginItem::ALL.iter().any(|it| it.label() == entity) {
        return entity;
    }
    match ModelItem::of(item).geometry().map(|it| it.kind) {
        Some(GeometryKind::Edge) => return "Edge",
        Some(GeometryKind::Face) => return "Face",
        _ => {}
    }
    match ModelItem::of(entity) {
        ModelItem::WorkFeature(kind, _) => kind.label(),
        _ => "Geometry",
    }
}

/// An origin item belongs to the assembly, or to one of its components. A work feature without a
/// component belongs to the assembly.
fn item_reference(item: &str) -> Result<ConstraintGeomRef, String> {
    let of = |occurrence, entity: &str| ConstraintGeomRef {
        occurrence,
        entity: entity.to_owned(),
    };
    if let Some(ucs_ref) = ucs_item_reference(item) {
        return Ok(ucs_ref);
    }
    match ModelItem::of(item) {
        ModelItem::Origin(origin) => Ok(of(0, origin.label())),
        ModelItem::WorkFeature(..) => Ok(of(0, item)),
        ModelItem::Component(path, Some(ComponentItem::Origin(origin))) if path.len() == 1 => {
            Ok(of(path[0], origin.label()))
        }
        _ => geometry_ref(item),
    }
}

/// Parses `ucs/<id>` (assembly UCS) or `occurrence/<occ>/ucs/<id>` (component UCS).
fn ucs_item_reference(item: &str) -> Option<ConstraintGeomRef> {
    if let Some(entity) = ucs_entity(item) {
        return Some(ConstraintGeomRef {
            occurrence: 0,
            entity,
        });
    }
    let (occ_str, tail) = item.strip_prefix("occurrence/")?.split_once('/')?;
    Some(ConstraintGeomRef {
        occurrence: occ_str.parse().ok()?,
        entity: ucs_entity(tail)?,
    })
}

fn ucs_entity(text: &str) -> Option<String> {
    let id = text.strip_prefix("ucs/")?.split('/').next()?;
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_digit())).then(|| format!("ucs/{id}"))
}

/// A type that connects edges cannot keep selected faces, and the other way around.
pub(super) fn without_unusable(draft: &GuiConstraintDraft) -> GuiConstraintDraft {
    let mut draft = draft.clone();
    let check = draft.clone();
    let mut is_changed = false;
    for sides in &mut draft.sides {
        let before = sides.len();
        sides.retain(|side| !refuses_side(&check, side));
        is_changed |= sides.len() != before;
    }
    if is_changed && let Some(first) = draft.sides.iter().position(Vec::is_empty) {
        draft.active = first;
    }
    draft
}

/// Reject geometry that the active constraint type cannot accept, keeping the active selector.
pub(super) fn refuses_side(draft: &GuiConstraintDraft, side: &GuiRelationshipSide) -> bool {
    let is_origin_plane = matches!(side.entity.as_str(), "XY Plane" | "XZ Plane" | "YZ Plane");
    let is_origin_axis = matches!(side.entity.as_str(), "X Axis" | "Y Axis" | "Z Axis");
    let is_center_point = side.entity == "Center Point";
    match draft.kind {
        GuiConstraintKind::ConstraintSet => !side.entity.starts_with("ucs/"),
        GuiConstraintKind::Transitional => is_origin_plane || is_origin_axis || is_center_point,
        GuiConstraintKind::Insert => {
            is_origin_plane || is_center_point || side.item.contains("/face:")
        }
        GuiConstraintKind::Rotation | GuiConstraintKind::RotationTranslation => {
            is_origin_plane || is_center_point
        }
        _ => false,
    }
}

/// The component of the opposite side, when the active button takes one of the first two sides.
pub(super) fn other_component(draft: &GuiConstraintDraft) -> Option<u64> {
    let takes_side = draft.active < 2 && draft.joint.aligning.is_none();
    let opposite = draft.sides[1 - draft.active.min(1)].first();
    let component = opposite.filter(|_| takes_side)?.component;
    (component != 0).then_some(component)
}

/// Put a selection into the active button, and go to the next button that needs one.
pub(super) fn take_side(draft: &mut GuiConstraintDraft, side: GuiRelationshipSide) {
    draft.joint.replaces_origin = false;
    let active = draft.active;
    if let Some(to) = draft.joint.alignment.get_mut(active) {
        let _ = to.take_if(|to| to.component != side.component);
    }
    let sides = &mut draft.sides[active];
    let known = sides.iter().position(|own| {
        (own.component, own.entity.as_str()) == (side.component, side.entity.as_str())
    });
    match (draft.multiselect && active == 1, known) {
        (true, Some(index)) => drop(sides.remove(index)),
        (true, None) => sides.push(side),
        (false, _) => *sides = vec![side],
    }
    advance_active_side(draft, active);
}

fn advance_active_side(draft: &mut GuiConstraintDraft, active: usize) {
    let needed = draft.kind.needed(draft.solution);
    let next = (0..needed).find(|index| draft.sides[*index].is_empty());
    if let Some(next) = next.filter(|_| !(draft.multiselect && active == 1)) {
        draft.active = next;
    }
}
