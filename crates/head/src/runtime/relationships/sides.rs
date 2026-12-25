// SPDX-License-Identifier: GPL-2.0-only
//! The selected items as sides of a relationship.

use crate::runtime::{DesktopRuntime, assembly_panels_helpers::geometry_ref};
use oblikovati_api::{types::*, wire::ConstraintGeomRef};
use oblikovati_command_core::SelectorKind;
use oblikovati_gui::GuiRelationshipSide;
use oblikovati_workspace::DocumentFiles;

const ORIGIN: [(&str, &str); 7] = [
    (WORK_REF_YZ_PLANE, "YZ Plane"),
    (WORK_REF_XZ_PLANE, "XZ Plane"),
    (WORK_REF_XY_PLANE, "XY Plane"),
    (WORK_REF_X_AXIS, "X Axis"),
    (WORK_REF_Y_AXIS, "Y Axis"),
    (WORK_REF_Z_AXIS, "Z Axis"),
    (WORK_REF_CENTER, "Center Point"),
];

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
        if !item.starts_with("feature:") {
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
        let is_origin = ORIGIN.iter().any(|(_, name)| *name == side.entity);
        let shape = match (is_origin, item.contains("/edge:"), item.contains("/face:")) {
            (true, ..) => side.entity.as_str(),
            (_, true, _) => "Edge",
            (_, _, true) => "Face",
            _ if is_work_feature(&side.entity) => work_feature_word(&side.entity),
            _ => "Geometry",
        };
        if side.occurrence == 0 {
            return Ok(shape.to_owned());
        }
        let component = self.placed_component(side.occurrence)?.name;
        Ok(format!("{shape} ({component})"))
    }
}

fn is_work_feature(entity: &str) -> bool {
    let kind = entity.split_once('/');
    kind.is_some_and(|(kind, _)| ["plane", "axis", "point"].contains(&kind))
}

fn work_feature_word(entity: &str) -> &'static str {
    match entity.split_once('/') {
        Some(("axis", _)) => "Work Axis",
        Some(("point", _)) => "Work Point",
        _ => "Work Plane",
    }
}

/// An origin item belongs to the assembly, or to one of its components. A work feature without a
/// component belongs to the assembly.
fn item_reference(item: &str) -> Result<ConstraintGeomRef, String> {
    let entity = |row: &str| ORIGIN.iter().find(|(item, _)| *item == row);
    if let Some((_, name)) = entity(item) {
        return Ok(ConstraintGeomRef {
            occurrence: 0,
            entity: (*name).to_owned(),
        });
    }
    if is_work_feature(item) {
        return Ok(ConstraintGeomRef {
            occurrence: 0,
            entity: item.to_owned(),
        });
    }
    let place = item.strip_prefix("occurrence/");
    let origin = place.and_then(|place| place.split_once('/'));
    let origin = origin.and_then(|(component, row)| Some((component.parse().ok()?, entity(row)?)));
    match origin {
        Some((occurrence, (_, name))) => Ok(ConstraintGeomRef {
            occurrence,
            entity: (*name).to_owned(),
        }),
        None => geometry_ref(item),
    }
}
