// SPDX-License-Identifier: GPL-2.0-only
//! Routing helper for Origin plane selections from the model browser.
use crate::{GuiCommandState, GuiOriginPlaneKind, GuiShellAction};

pub(super) fn forward_origin_plane_picks(
    state: &GuiCommandState,
    plane: GuiOriginPlaneKind,
    actions: &mut Vec<GuiShellAction>,
) {
    let routes: [(bool, GuiShellAction); 13] = [
        (
            state.freeform_box_active,
            GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::PickOriginPlane(plane)),
        ),
        (
            state.freeform_sphere_active,
            GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::PickOriginPlane(plane)),
        ),
        (
            state.freeform_cylinder_active,
            GuiShellAction::FreeformCylinder(crate::GuiFreeformCylinderAction::PickOriginPlane(
                plane,
            )),
        ),
        (
            state.freeform_torus_active,
            GuiShellAction::FreeformTorus(crate::GuiFreeformTorusAction::PickOriginPlane(plane)),
        ),
        (
            state.freeform_quadball_active,
            GuiShellAction::FreeformQuadball(crate::GuiFreeformQuadballAction::PickOriginPlane(
                plane,
            )),
        ),
        (
            state.freeform_plane_active,
            GuiShellAction::FreeformPlane(crate::GuiFreeformPlaneAction::PickOriginPlane(plane)),
        ),
        (
            state.freeform_add_distance_active,
            GuiShellAction::Freeform(crate::GuiFreeformAction::AddDistance(
                crate::GuiFreeformAddDistanceAction::PickOriginPlane(plane),
            )),
        ),
        (
            state.freeform_align.as_ref().is_some_and(|a| a.active),
            GuiShellAction::Freeform(crate::GuiFreeformAction::AlignForm(
                crate::GuiFreeformAlignAction::PickOriginPlane(plane),
            )),
        ),
        (
            state.freeform_mirror_active,
            GuiShellAction::Freeform(crate::GuiFreeformAction::Mirror(
                crate::GuiFreeformMirrorAction::PickOriginPlane(plane),
            )),
        ),
        (
            state.freeform_flatten.as_ref().is_some_and(|f| f.active),
            GuiShellAction::FreeformFlatten(crate::GuiFreeformFlattenAction::PickOriginPlane(
                plane,
            )),
        ),
        (
            state.section_view.awaiting_plane(),
            GuiShellAction::SectionView(crate::GuiSectionViewAction::PickOriginPlane(plane)),
        ),
        (
            state.spatial_line.as_ref().is_some_and(|l| l.mirror.active),
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::PickMirrorOriginPlane(
                plane,
            )),
        ),
        (
            state
                .spatial_line
                .as_ref()
                .is_some_and(|l| l.intersection_curve.active && !l.intersection_curve.error_open),
            GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::PickIntersectionOriginPlane(plane),
            ),
        ),
    ];
    for (active, action) in routes {
        if active {
            actions.push(action);
        }
    }
}
