// SPDX-License-Identifier: GPL-2.0-only
//! What only Place Joint selects: a corner as the origin, and the geometry that an origin turns to
//! (#4378).

use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::ConstraintGeomRef;
use oblikovati_command_core::SelectorKind;
use oblikovati_gui::{GuiConstraintDraft, GuiConstraintKind, GuiRelationshipSide};
use oblikovati_workspace::{DocumentFiles, RelationshipRecord};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The corner of a flat face at the cursor, when the window takes the origin of a joint. A
    /// closed edge has one vertex, where the kernel starts it; a click there means the edge.
    pub(super) fn joint_corner(
        &mut self,
        other: Option<u64>,
        position: [i32; 2],
    ) -> Result<Option<GuiRelationshipSide>, String> {
        if !self.relationship_draft().is_some_and(takes_origin) {
            return Ok(None);
        }
        let edge = self.item_beside(other, SelectorKind::Edge, position)?;
        if edge.is_some_and(|edge| self.is_closed_edge(&edge)) {
            return Ok(None);
        }
        self.pick_face_corner_side(other, position)
    }

    fn pick_face_corner_side(
        &mut self,
        other: Option<u64>,
        position: [i32; 2],
    ) -> Result<Option<GuiRelationshipSide>, String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        let line = [ray.origin, ray.direction];
        let corner = self
            .workspace
            .pick_face_corner(other, line, &spans, aperture);
        let Some((face, point)) = corner.map_err(|cause| cause.to_string())? else {
            return Ok(None);
        };
        Ok(Some(at_corner(self.relationship_side(&face)?, point)))
    }

    /// Give the selected geometry to the active Align button; false when no such button is active.
    pub(super) fn align_origin(&mut self, side: &GuiRelationshipSide) -> Result<bool, String> {
        let window = self.frame.relationship.as_mut();
        let Some(draft) = window.and_then(|window| window.draft.as_mut()) else {
            return Ok(false);
        };
        let Some(index) = draft.joint.aligning else {
            return Ok(false);
        };
        let origin = draft.sides[index].first();
        if origin.is_none_or(|origin| origin.component != side.component) {
            return Err(align_origin_error(index, origin, side));
        }
        draft.joint.alignment[index] = Some(side.clone());
        draft.joint.aligning = None;
        Ok(true)
    }

    /// The corners and the directions of a saved joint.
    pub(super) fn read_joint_frames(
        &mut self,
        record: &RelationshipRecord,
        draft: &mut GuiConstraintDraft,
    ) -> Result<(), String> {
        let RelationshipRecord::Joint {
            points,
            alignment,
            inverted,
            ..
        } = record
        else {
            return Ok(());
        };
        draft.joint.inverted = *inverted;
        for (index, (point, to)) in points.iter().zip(alignment).enumerate() {
            self.apply_joint_frame_side(draft, index, point.as_ref(), to.as_ref())?;
        }
        Ok(())
    }

    fn apply_joint_frame_side(
        &mut self,
        draft: &mut GuiConstraintDraft,
        index: usize,
        point: Option<&ConstraintGeomRef>,
        to: Option<&ConstraintGeomRef>,
    ) -> Result<(), String> {
        if let Some(point) = point {
            let sides = std::mem::take(&mut draft.sides[index]).into_iter();
            draft.sides[index] = sides
                .map(|side| at_corner(side, point.entity.clone()))
                .collect();
        }
        draft.joint.alignment[index] = to.map(|to| self.saved_side(to)).transpose()?;
        Ok(())
    }

    pub(super) fn relationship_draft(&self) -> Option<&GuiConstraintDraft> {
        let window = self.frame.relationship.as_ref();
        window.and_then(|window| window.draft.as_ref())
    }
}

const fn takes_origin(draft: &GuiConstraintDraft) -> bool {
    matches!(draft.kind, GuiConstraintKind::Joint(_)) && draft.joint.aligning.is_none()
}

fn align_origin_error(
    index: usize,
    origin: Option<&GuiRelationshipSide>,
    side: &GuiRelationshipSide,
) -> String {
    let expected = origin.map_or("a selected origin first", |origin| origin.label.as_str());
    format!(
        "Align {}: expected geometry of the component of its origin ({expected}), got {}",
        index + 1,
        side.label
    )
}

fn at_corner(side: GuiRelationshipSide, point: String) -> GuiRelationshipSide {
    let component = side.label.find(" (").map_or("", |at| &side.label[at..]);
    GuiRelationshipSide {
        label: format!("Corner{component}"),
        point,
        ..side
    }
}

pub(super) fn geometry(side: &GuiRelationshipSide) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence: side.component,
        entity: side.entity.clone(),
    }
}

/// The vertex of an origin that is on a corner.
pub(super) fn corner(side: &GuiRelationshipSide) -> Option<ConstraintGeomRef> {
    (!side.point.is_empty()).then(|| ConstraintGeomRef {
        occurrence: side.component,
        entity: side.point.clone(),
    })
}
