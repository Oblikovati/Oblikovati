// SPDX-License-Identifier: GPL-2.0-only
//! Section-view plane picking from viewport faces or browser rows, plus live clipping sync (#4429).

use super::DesktopRuntime;
use super::section_view_modals::{
    advance_section_after_pick, apply_origin_plane_axes, load_draft_into_session,
};
use oblikovati_api::types::{Point, SectionPlane, Vector};
use oblikovati_api::wire::{METHOD_VIEW_SET_CLIPPING_PLANES, SetClippingPlanesArgs};
use oblikovati_gui::{GuiOriginPlaneKind, GuiSectionStage};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn section_view_awaits_plane(&self) -> bool {
        self.frame.section_view.session.as_ref().is_some_and(|s| {
            matches!(
                s.stage,
                GuiSectionStage::PickPlane1 | GuiSectionStage::PickPlane2
            )
        })
    }

    pub(super) fn pick_section_plane_from_face(&mut self, origin: Option<[f64; 3]>) {
        let Some(mut session) = self.frame.section_view.session.clone() else {
            return;
        };
        let idx = session.active_plane.min(1);
        if let Some(point) = origin {
            self.frame.section_planes[idx].origin = point;
        }
        advance_section_after_pick(&mut session);
        load_draft_into_session(&self.frame.section_planes[idx], &mut session);
        self.frame.section_view.session = Some(session);
        self.sync_section_preview_clipping();
    }

    pub(super) fn try_pick_section_plane_row(&mut self, row: &str) -> Option<Result<(), String>> {
        let kind = origin_plane_kind_of_row(row);
        if kind.is_none() && !row.to_ascii_lowercase().contains("plane") {
            return None;
        }
        let mut session = self.frame.section_view.session.clone()?;
        let slot = &mut self.frame.section_planes[session.active_plane.min(1)];
        if let Some(k) = kind {
            apply_origin_plane_axes(slot, k);
        }
        advance_section_after_pick(&mut session);
        load_draft_into_session(slot, &mut session);
        self.frame.section_view.session = Some(session);
        self.sync_section_preview_clipping();
        Some(Ok(()))
    }

    pub(super) fn sync_section_preview_clipping(&mut self) {
        let count = match self.frame.section_view.session.as_ref().map(|s| s.stage) {
            Some(GuiSectionStage::EditPlane1) => 1,
            Some(GuiSectionStage::EditTwoPlanes) => 2,
            _ => return,
        };
        let planes: Vec<_> = self.frame.section_planes[..count]
            .iter()
            .map(|draft| draft.to_transformed_axes())
            .collect();
        self.push_live_clipping_planes(&planes);
    }

    pub(super) fn sync_live_clipping_from_workspace(&mut self) {
        let planes = self
            .workspace
            .active_part_section_view()
            .map(|(_, planes)| planes)
            .unwrap_or_default();
        self.push_live_clipping_planes(&planes);
    }

    fn push_live_clipping_planes(&mut self, axes: &[[[f64; 3]; 3]]) {
        let planes: Vec<_> = axes.iter().map(to_section_plane).collect();
        let args = SetClippingPlanesArgs {
            planes: (!planes.is_empty()).then_some(planes),
            cap_visible: true,
        };
        let _ = self.run_wire_change(METHOD_VIEW_SET_CLIPPING_PLANES, &args);
    }
}

fn to_section_plane([o, n, _]: &[[f64; 3]; 3]) -> SectionPlane {
    SectionPlane {
        origin: Point {
            x: o[0],
            y: o[1],
            z: o[2],
        },
        normal: Vector {
            x: n[0],
            y: n[1],
            z: n[2],
        },
        ..Default::default()
    }
}

fn origin_plane_kind_of_row(row: &str) -> Option<GuiOriginPlaneKind> {
    let lower = row.to_ascii_lowercase();
    if lower.contains("yz") {
        Some(GuiOriginPlaneKind::Yz)
    } else if lower.contains("xz") {
        Some(GuiOriginPlaneKind::Xz)
    } else if lower.contains("xy") {
        Some(GuiOriginPlaneKind::Xy)
    } else {
        None
    }
}
