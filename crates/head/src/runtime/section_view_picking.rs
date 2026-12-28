// SPDX-License-Identifier: GPL-2.0-only
//! Section-view plane picking from viewport faces or browser rows, plus live clipping sync (#4429).

use super::DesktopRuntime;
use super::section_view_modals::{
    advance_section_after_pick, apply_origin_plane_axes, load_draft_into_session,
};
use oblikovati_api::types::{Point, SectionPlane, Vector};
use oblikovati_api::wire::{METHOD_VIEW_SET_CLIPPING_PLANES, SetClippingPlanesArgs};
use oblikovati_foundation::Vec3;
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
        let mut session = self.frame.section_view.session.clone()?;
        let idx = session.active_plane.min(1);
        self.apply_picked_row_axes(idx, row)?;
        self.model_selection()
            .click(row.to_owned(), super::model_selection::ClickMode::Replace);
        self.report_model_selection();
        advance_section_after_pick(&mut session);
        load_draft_into_session(&self.frame.section_planes[idx], &mut session);
        self.frame.section_view.session = Some(session);
        self.sync_section_preview_clipping();
        Some(Ok(()))
    }

    fn apply_picked_row_axes(&mut self, idx: usize, row: &str) -> Option<()> {
        if let Some(kind) = origin_plane_kind_of_row(row) {
            let slot = &mut self.frame.section_planes[idx];
            slot.origin = [0.0, 0.0, 0.0];
            apply_origin_plane_axes(slot, kind);
            return Some(());
        }
        let (origin, normal, u_axis) = self.resolve_custom_work_plane_axes(row)?;
        let slot = &mut self.frame.section_planes[idx];
        slot.origin = origin;
        slot.normal = normal;
        slot.u_axis = u_axis;
        Some(())
    }

    fn resolve_custom_work_plane_axes(
        &mut self,
        row: &str,
    ) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
        let plane_ref = self.resolve_work_plane_ref(row)?;
        let [origin, x_axis, y_axis] = self.workspace.item_axes(&plane_ref).ok()?;
        let normal = normalize3(Vec3::cross(x_axis, y_axis))?;
        let u_axis = normalize3(x_axis)?;
        Some((origin, normal, u_axis))
    }

    fn resolve_work_plane_ref(&self, row: &str) -> Option<String> {
        let trimmed = row.trim();
        if let Some(id) = parse_prefixed_work_plane_id(trimmed) {
            return Some(format!("plane/{id}"));
        }
        let part = self.workspace.active_document()?.as_part()?;
        part.document()
            .features()
            .features()
            .iter()
            .find(|f| {
                f.definition().kind() == "work-plane" && f.name().eq_ignore_ascii_case(trimmed)
            })
            .map(|f| format!("plane/{}", f.id().0))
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

    pub(super) fn sync_section_view_for_active_document(&mut self) {
        let active_doc = self.active_doc_raw();
        if self
            .frame
            .section_view
            .session
            .as_ref()
            .is_some_and(|s| s.document != active_doc)
        {
            self.frame.section_view.session = None;
            self.frame.section_view.existing_prompt_mode = None;
        }
        let saved = self.workspace.active_part_section_view();
        self.frame.section_view.active_section =
            saved.as_ref().map(|(mode, _)| wire_mode_to_gui(mode));
        if self.frame.section_view.session.is_none() {
            let planes = saved.map(|(_, planes)| planes).unwrap_or_default();
            self.push_live_clipping_planes(&planes);
        }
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
    match row.trim().to_ascii_lowercase().as_str() {
        "yz plane" | "yz" | "origin/plane/yz" | "plane/yz" => Some(GuiOriginPlaneKind::Yz),
        "xz plane" | "xz" | "origin/plane/xz" | "plane/xz" => Some(GuiOriginPlaneKind::Xz),
        "xy plane" | "xy" | "origin/plane/xy" | "plane/xy" => Some(GuiOriginPlaneKind::Xy),
        _ => None,
    }
}

fn parse_prefixed_work_plane_id(trimmed: &str) -> Option<u64> {
    let lower = trimmed.to_ascii_lowercase();
    ["plane/", "plane:", "workplane/", "workplane:", "feature:"]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))
        .and_then(|raw| raw.parse::<u64>().ok())
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len > 1e-12 && len.is_finite()).then(|| v.map(|c| c / len))
}

fn wire_mode_to_gui(mode: &str) -> oblikovati_gui::GuiSectionViewMode {
    match mode {
        "quarter" => oblikovati_gui::GuiSectionViewMode::Quarter,
        "three_quarter" => oblikovati_gui::GuiSectionViewMode::ThreeQuarter,
        _ => oblikovati_gui::GuiSectionViewMode::Half,
    }
}

#[cfg(test)]
#[path = "section_view_picking_tests.rs"]
mod tests;
