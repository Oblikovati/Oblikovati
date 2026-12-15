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
    crate::sketch::project_to_3d::forward_origin_plane_pick(state, plane, actions);
}

pub(super) fn record_work_feature_pick(
    state: &GuiCommandState,
    feature: &crate::GuiBrowserFeature,
    view: &mut super::browser_view::BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if feature.suppressed {
        return;
    }
    if feature.kind == "Work Plane" {
        let reference = state
            .browser
            .as_ref()
            .and_then(|browser| browser.document_guid)
            .and_then(|guid| {
                oblikovati_foundation::DatumReference::new(guid, feature.id)
                    .ok()
                    .map(|datum| datum.to_string())
            })
            .unwrap_or_else(|| format!("datum/v1/{}", feature.id.0));
        view.picked_plane_reference = Some(reference);
        forward_work_plane_picks(state, feature.id, actions);
    } else if feature.kind == "Work Axis" {
        view.picked_axis_reference = Some(oblikovati_foundation::WorkAxisReference::Feature(
            feature.id,
        ));
    }
}

pub(super) fn forward_work_plane_picks(
    state: &GuiCommandState,
    feature: oblikovati_foundation::DatumFeatureId,
    actions: &mut Vec<GuiShellAction>,
) {
    if state.section_view.awaiting_plane() {
        actions.push(GuiShellAction::SectionView(
            crate::GuiSectionViewAction::PickWorkPlane(feature),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction, GuiSectionViewMode,
        GuiSectionViewSession,
    };
    use oblikovati_foundation::DatumFeatureId as FeatureId;

    #[test]
    fn forward_work_plane_picks_routes_to_section_view_when_awaiting_plane() {
        let mut state = GuiCommandState::default();
        let mut actions = Vec::new();
        forward_work_plane_picks(&state, FeatureId(11), &mut actions);
        assert!(actions.is_empty());

        state.section_view.session = Some(GuiSectionViewSession {
            document: 1,
            mode: GuiSectionViewMode::Half,
            stage: GuiSectionStage::PickPlane1,
            active_plane: 0,
            manipulation: GuiSectionManipulationMode::Move,
            offset_mm: 0.0,
            angle_deg: 0.0,
            flipped: false,
            toolbar_anchor: None,
            rotate_ring: Vec::new(),
        });
        forward_work_plane_picks(&state, FeatureId(11), &mut actions);
        assert_eq!(
            actions,
            vec![GuiShellAction::SectionView(
                GuiSectionViewAction::PickWorkPlane(FeatureId(11))
            )]
        );
    }
}
