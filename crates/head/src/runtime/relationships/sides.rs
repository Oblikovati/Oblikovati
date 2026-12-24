// SPDX-License-Identifier: GPL-2.0-only
//! The selected items as sides of a relationship.

use crate::runtime::{DesktopRuntime, assembly_panels_helpers::geometry_ref};
use oblikovati_api::{types::*, wire::ConstraintGeomRef};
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
    pub(super) fn relationship_side(&mut self, item: &str) -> Result<GuiRelationshipSide, String> {
        let reference = item_reference(item)?;
        let label = self.side_label(&reference, item)?;
        Ok(GuiRelationshipSide {
            component: reference.occurrence,
            entity: reference.entity,
            label,
            item: item.to_owned(),
        })
    }

    /// The side that a saved relationship has.
    pub(super) fn saved_side(
        &mut self,
        reference: &ConstraintGeomRef,
    ) -> Result<GuiRelationshipSide, String> {
        Ok(GuiRelationshipSide {
            component: reference.occurrence,
            entity: reference.entity.clone(),
            label: self.side_label(reference, "")?,
            item: String::new(),
        })
    }

    fn side_label(&mut self, side: &ConstraintGeomRef, item: &str) -> Result<String, String> {
        let is_origin = ORIGIN.iter().any(|(_, name)| *name == side.entity);
        let shape = match (is_origin, item.contains("/edge:"), item.contains("/face:")) {
            (true, ..) => side.entity.as_str(),
            (_, true, _) => "Edge",
            (_, _, true) => "Face",
            _ => "Geometry",
        };
        if side.occurrence == 0 {
            return Ok(shape.to_owned());
        }
        let component = self.placed_component(side.occurrence)?.name;
        Ok(format!("{shape} ({component})"))
    }
}

/// An origin item belongs to the assembly, or to one of its components.
fn item_reference(item: &str) -> Result<ConstraintGeomRef, String> {
    let entity = |row: &str| ORIGIN.iter().find(|(item, _)| *item == row);
    if let Some((_, name)) = entity(item) {
        return Ok(ConstraintGeomRef {
            occurrence: 0,
            entity: (*name).to_owned(),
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
