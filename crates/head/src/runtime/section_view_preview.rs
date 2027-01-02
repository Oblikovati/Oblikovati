// SPDX-License-Identifier: GPL-2.0-only
//! The cut that the view shows: the accepted Section View, or the one that the user edits (#4429).

use super::DesktopRuntime;
use oblikovati_foundation::{Defect, Vec3};
use oblikovati_gui::{
    GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewMode, GuiSectionViewSession,
    GuiSectionViewState,
};
use oblikovati_viewport::{
    ClippedScene, SectionClipMode, SectionClipPlane, ViewClip, ViewportScene,
    clip_scene_with_section,
};
use oblikovati_workspace::DocumentFiles;

type PlaneAxes = [[f64; 3]; 3];

/// The picture of the plane is larger than the model by this factor.
const OUTLINE_FACTOR: f64 = 0.55;
const RING_FACTOR: f64 = 0.25;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Apply the Section View, then the live clipping planes. Both can be active together.
    pub(super) fn clip_display_scene(&mut self, scene: ViewportScene) -> ViewportScene {
        let sectioned = match self.active_section_clip() {
            Some((mode, planes)) => clip_scene_with_section(&scene, mode, &planes),
            None => ClippedScene {
                scene,
                defects: Vec::new(),
            },
        };
        let viewed = self.clip_scene_for_design_view(sectioned);
        let clipped = self.clip_scene_for_live_planes(viewed);
        self.report_cap_defects(clipped.defects);
        self.view_mirror().scene(clipped.scene)
    }

    /// The same cut comes again with each refresh, thus the user reads its message one time.
    fn report_cap_defects(&mut self, defects: Vec<Defect>) {
        if defects == self.frame.cap_defects {
            return;
        }
        if let Some(first) = defects.first() {
            self.status_message = format!(
                "The section has {} cut(s) without a cap: {}. Expected {}.",
                defects.len(),
                first.offending,
                first.expected
            );
        }
        self.frame.cap_defects = defects;
    }

    /// The regions that the shown Section View keeps; one region without planes keeps all.
    pub(super) fn active_section_regions(&self) -> Vec<Vec<ViewClip>> {
        let Some((mode, planes)) = self.active_section_clip() else {
            return vec![Vec::new()];
        };
        let clips = planes.into_iter().map(|plane| ViewClip {
            plane,
            capped: true,
        });
        match mode {
            SectionClipMode::Half => vec![clips.take(1).collect()],
            SectionClipMode::Quarter => vec![clips.collect()],
            SectionClipMode::ThreeQuarter => clips.map(|clip| vec![clip]).collect(),
        }
    }

    fn active_section_clip(&self) -> Option<(SectionClipMode, Vec<SectionClipPlane>)> {
        let (mode, planes) = self.shown_section()?;
        let mode = match mode {
            GuiSectionViewMode::Quarter => SectionClipMode::Quarter,
            GuiSectionViewMode::ThreeQuarter => SectionClipMode::ThreeQuarter,
            GuiSectionViewMode::Half => SectionClipMode::Half,
        };
        let plane = |[origin, normal, u_axis]: PlaneAxes| SectionClipPlane {
            origin,
            normal,
            u_axis,
        };
        Some((mode, planes.into_iter().map(plane).collect()))
    }

    /// The section that the user accepted in the active design view.
    pub(super) fn saved_section(&self) -> Option<(GuiSectionViewMode, Vec<PlaneAxes>)> {
        let (mode, planes) = self.workspace.active_part_section_view()?;
        Some((mode_of_wire(&mode), planes))
    }

    /// The edited section is in the place of the saved one. With both, a flipped section removed
    /// the complete model.
    fn shown_section(&self) -> Option<(GuiSectionViewMode, Vec<PlaneAxes>)> {
        let active = self.active_doc_raw();
        let session = self.frame.section_view.session.as_ref();
        let Some(session) = session.filter(|it| it.document == active) else {
            return self.saved_section();
        };
        let mode = match session.stage {
            GuiSectionStage::PickPlane1 => return None,
            GuiSectionStage::EditPlane1 | GuiSectionStage::PickPlane2 => GuiSectionViewMode::Half,
            GuiSectionStage::EditTwoPlanes => session.mode,
        };
        let planes = self.frame.section_planes.iter().take(mode.plane_count());
        Some((mode, planes.map(|it| it.to_transformed_axes()).collect()))
    }

    /// Cut the model again after a change of the section.
    pub(super) fn refresh_section_display(&mut self) {
        self.frame.last_scene_stamp = None;
        if let Err(cause) = self.sync_display_from_workspace() {
            self.status_message = cause;
        }
    }

    /// The state for the window: with the pictures of the plane and of the turn axis.
    pub(super) fn shown_section_view(&self) -> GuiSectionViewState {
        let mut state = self.frame.section_view.clone();
        state.active_section = self.saved_section().map(|(mode, _)| mode);
        if let Some(session) = &mut state.session {
            self.draw_section_plane(session);
        }
        state
    }

    fn draw_section_plane(&self, session: &mut GuiSectionViewSession) {
        let editing = [GuiSectionStage::EditPlane1, GuiSectionStage::EditTwoPlanes];
        let Some([low, high]) = self.frame.scene_bounds else {
            return;
        };
        if !editing.contains(&session.stage) {
            return;
        }
        let draft = self.frame.section_planes[session.active_plane.min(1)];
        let center = Vec3::scale(Vec3::add(low, high), 0.5);
        let size = Vec3::norm(Vec3::sub(high, low));
        session.plane_outline = self.view_line(&draft.outline(center, size * OUTLINE_FACTOR));
        if session.manipulation == GuiSectionManipulationMode::Rotate {
            session.rotate_ring = self.view_line(&draft.turn_ring(size * RING_FACTOR));
        }
    }

    /// A line that goes behind the viewer has no correct picture.
    fn view_line(&self, points: &[[f64; 3]]) -> Vec<[i32; 2]> {
        let pixels: Option<Vec<_>> = points.iter().map(|at| self.view_pixel(*at)).collect();
        pixels.unwrap_or_default()
    }
}

fn mode_of_wire(mode: &str) -> GuiSectionViewMode {
    match mode {
        "quarter" => GuiSectionViewMode::Quarter,
        "three_quarter" => GuiSectionViewMode::ThreeQuarter,
        _ => GuiSectionViewMode::Half,
    }
}
