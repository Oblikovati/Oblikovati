// SPDX-License-Identifier: GPL-2.0-only
//! The selected items as sides of a relationship.

use crate::runtime::{
    DesktopRuntime,
    assembly_panels_helpers::geometry_ref,
    model_item::{ComponentItem, GeometryKind, ModelItem},
};
use oblikovati_api::wire::ConstraintGeomRef;
use oblikovati_command_core::{OriginItem, SelectorKind};
use oblikovati_gui::GuiRelationshipSide;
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

    /// The browser names a work feature of the assembly `feature:4`, and a relationship `plane/4`.
    fn work_feature_item(&mut self, item: &str) -> Result<String, String> {
        if !matches!(ModelItem::of(item), ModelItem::FeatureRow(_)) {
            return Ok(item.to_owned());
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
    match ModelItem::of(item) {
        ModelItem::Origin(origin) => Ok(of(0, origin.label())),
        ModelItem::WorkFeature(..) => Ok(of(0, item)),
        ModelItem::Component(path, Some(ComponentItem::Origin(origin))) if path.len() == 1 => {
            Ok(of(path[0], origin.label()))
        }
        _ => geometry_ref(item),
    }
}
