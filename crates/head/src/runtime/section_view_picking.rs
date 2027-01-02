// SPDX-License-Identifier: GPL-2.0-only
//! Section-view plane picking from viewport faces or browser rows (#4429).

use super::DesktopRuntime;
use super::section_view_modals::advance_section_after_pick;
use super::section_view_planes::SectionPlaneDraft;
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

    /// Cut on the plane of the picked face; its `point` is on the axis of Rotate.
    pub(super) fn pick_section_plane_from_face(&mut self, face: &str, point: Option<[f64; 3]>) {
        match self.plane_of_item(face) {
            Ok(mut draft) => {
                draft.origin = point.unwrap_or(draft.origin);
                self.take_section_plane(draft);
            }
            Err(cause) => self.status_message = format!("Section View: {cause}"),
        }
    }

    pub(super) fn try_pick_section_plane_row(&mut self, row: &str) -> Option<Result<(), String>> {
        self.frame.section_view.session.as_ref()?;
        let draft = match origin_plane_kind_of_row(row) {
            Some(kind) => SectionPlaneDraft::on_origin_plane(kind),
            None => {
                let plane = self.resolve_work_plane_ref(row)?;
                self.plane_of_item(&plane).ok()?
            }
        };
        self.model_selection()
            .click(row.to_owned(), super::model_selection::ClickMode::Replace);
        self.report_model_selection();
        self.take_section_plane(draft);
        Some(Ok(()))
    }

    fn take_section_plane(&mut self, draft: SectionPlaneDraft) {
        let Some(session) = &mut self.frame.section_view.session else {
            return;
        };
        self.frame.section_planes[session.active_plane.min(1)] = draft;
        advance_section_after_pick(session);
        draft.load_into_session(session);
        self.refresh_section_display();
    }

    fn plane_of_item(&mut self, item: &str) -> Result<SectionPlaneDraft, String> {
        let axes = self.workspace.item_axes(item);
        let [origin, x_axis, y_axis] = axes.map_err(|cause| cause.to_string())?;
        let normal = Vec3::normalize(Vec3::cross(x_axis, y_axis), 0.0);
        let normal = normal.ok_or_else(|| format!("{item:?}: expected a plane with a normal"))?;
        Ok(SectionPlaneDraft::on_axes([origin, normal, x_axis]))
    }

    pub(super) fn resolve_work_plane_ref(&self, row: &str) -> Option<String> {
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

    /// An edit of the section stops when another document becomes active.
    pub(super) fn sync_section_view_for_active_document(&mut self) {
        let active_doc = self.active_doc_raw();
        let session = self.frame.section_view.session.as_ref();
        if session.is_some_and(|it| it.document != active_doc) {
            self.frame.section_view.session = None;
            self.frame.section_view.existing_prompt_mode = None;
        }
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

#[cfg(test)]
#[path = "section_view_picking_tests.rs"]
mod tests;
