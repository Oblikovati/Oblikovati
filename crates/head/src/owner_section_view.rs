// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner state and actions for Section View (#4207).
#[path = "owner_section_view_pick.rs"]
mod pick;

use super::*;
use oblikovati_gui::{
    GuiOriginPlaneKind, GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction,
    GuiSectionViewMode, GuiSectionViewSession, GuiSectionViewState,
};
use oblikovati_model::{
    application_prompts::ApplicationPrompt,
    feature::FeatureId,
    part_design_view::{PartDesignViewSection, SectionPlaneSpec, SectionViewMode},
    sketch::SketchPlane,
};

#[derive(Clone, Debug)]
pub(super) struct EditableSectionPlane {
    pub(super) base: SectionPlaneSpec,
    pub(super) offset_cm: f64,
    pub(super) angle_rad: f64,
    pub(super) flipped: bool,
    pub(super) selected_face: Option<(FeatureId, Vec<u8>)>,
}

impl EditableSectionPlane {
    pub(super) fn from_spec(
        spec: SectionPlaneSpec,
        selected_face: Option<(FeatureId, Vec<u8>)>,
    ) -> Self {
        Self {
            base: spec,
            offset_cm: 0.0,
            angle_rad: 0.0,
            flipped: false,
            selected_face,
        }
    }

    pub(super) fn evaluated(&self) -> SectionPlaneSpec {
        let oriented = if self.flipped {
            self.base.flipped()
        } else {
            self.base
        };
        let rotated = if self.angle_rad.abs() > 1e-12 {
            oriented.rotated(self.angle_rad)
        } else {
            oriented
        };
        if self.offset_cm.abs() > 1e-12 {
            // Positive Move pushes the section plane inward into the solid (-normal).
            rotated.offset(-self.offset_cm)
        } else {
            rotated
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct ActiveSectionSession {
    pub(super) document: u64,
    pub(super) mode: GuiSectionViewMode,
    pub(super) stage: GuiSectionStage,
    pub(super) active_plane: usize,
    pub(super) manipulation: GuiSectionManipulationMode,
    pub(super) planes: Vec<EditableSectionPlane>,
}

#[derive(Default)]
pub(in crate::owner) struct SectionViewOwnerState {
    pub(super) existing_prompt: Option<(u64, GuiSectionViewMode)>,
    pub(super) session: Option<ActiveSectionSession>,
}

pub(super) fn to_model_mode(mode: GuiSectionViewMode) -> SectionViewMode {
    match mode {
        GuiSectionViewMode::Quarter => SectionViewMode::Quarter,
        GuiSectionViewMode::Half => SectionViewMode::Half,
        GuiSectionViewMode::ThreeQuarter => SectionViewMode::ThreeQuarter,
    }
}

pub(super) fn to_gui_mode(mode: SectionViewMode) -> GuiSectionViewMode {
    match mode {
        SectionViewMode::Quarter => GuiSectionViewMode::Quarter,
        SectionViewMode::Half => GuiSectionViewMode::Half,
        SectionViewMode::ThreeQuarter => GuiSectionViewMode::ThreeQuarter,
    }
}

pub(super) fn plane_spec_from_sketch_plane(plane: SketchPlane) -> Result<SectionPlaneSpec, String> {
    let recipe = plane.recipe();
    let normal = cross3(recipe.x_axis, recipe.y_axis);
    SectionPlaneSpec::from_origin_normal(recipe.origin, normal)
}

fn origin_plane_spec(kind: GuiOriginPlaneKind) -> Result<SectionPlaneSpec, String> {
    let plane = match kind {
        GuiOriginPlaneKind::Xy => SketchPlane::xy(),
        GuiOriginPlaneKind::Xz => SketchPlane::xz(),
        GuiOriginPlaneKind::Yz => SketchPlane::yz(),
    };
    plane_spec_from_sketch_plane(plane)
}

pub(super) fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn active_part_section(&self, document: u64) -> Option<PartDesignViewSection> {
        let session = self.files.workspace().session(document).ok()?;
        session
            .snapshot()
            .part_design_views
            .as_ref()?
            .active()?
            .section_view()
            .cloned()
    }

    pub(in crate::owner) fn gui_section_view_state(&self, document: u64) -> GuiSectionViewState {
        let state = &self.create_features.section_view;
        let active_section = self
            .active_part_section(document)
            .map(|section| to_gui_mode(section.mode));
        let existing_prompt_mode = state
            .existing_prompt
            .filter(|(doc, _)| *doc == document)
            .map(|(_, mode)| mode);
        let session = state
            .session
            .as_ref()
            .filter(|s| s.document == document)
            .map(|s| {
                let plane = s.planes.get(s.active_plane);
                GuiSectionViewSession {
                    document: s.document,
                    mode: s.mode,
                    stage: s.stage,
                    active_plane: s.active_plane,
                    manipulation: s.manipulation,
                    offset_mm: plane.map_or(0.0, |p| p.offset_cm * 10.0),
                    angle_deg: plane.map_or(0.0, |p| p.angle_rad.to_degrees()),
                    flipped: plane.is_some_and(|p| p.flipped),
                    toolbar_anchor: None,
                    rotate_ring: Vec::new(),
                }
            });
        GuiSectionViewState {
            active_section,
            existing_prompt_mode,
            session,
        }
    }

    pub(in crate::owner) fn section_view_action_from_gui(
        &mut self,
        action: GuiSectionViewAction,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        match action {
            GuiSectionViewAction::RequestMode(mode) => self.request_section_mode(document, mode),
            GuiSectionViewAction::Delete => self.delete_section_view(document),
            GuiSectionViewAction::PromptEditExisting => self.begin_edit_existing_section(document),
            GuiSectionViewAction::PromptReplaceExisting => self.replace_existing_section(document),
            GuiSectionViewAction::PromptCancel => {
                self.create_features.section_view.existing_prompt = None;
                Ok(true)
            }
            GuiSectionViewAction::PickOriginPlane(kind) => {
                let mut spec = origin_plane_spec(kind)?;
                if let Some([lo, hi]) = self.section_body_bounds(document) {
                    let corners = [lo, hi];
                    let max_d = corners
                        .iter()
                        .map(|p| {
                            (p[0] - spec.origin[0]) * spec.normal[0]
                                + (p[1] - spec.origin[1]) * spec.normal[1]
                                + (p[2] - spec.origin[2]) * spec.normal[2]
                        })
                        .fold(f64::NEG_INFINITY, f64::max);
                    let min_d = corners
                        .iter()
                        .map(|p| {
                            (p[0] - spec.origin[0]) * spec.normal[0]
                                + (p[1] - spec.origin[1]) * spec.normal[1]
                                + (p[2] - spec.origin[2]) * spec.normal[2]
                        })
                        .fold(f64::INFINITY, f64::min);
                    if min_d >= -1e-4 && max_d > 1e-3 {
                        spec = spec.flipped();
                    }
                }
                self.apply_picked_section_plane(document, spec, None)
            }
            GuiSectionViewAction::Flip => self.edit_active_section_plane(document, |p| {
                p.flipped = !p.flipped;
            }),
            GuiSectionViewAction::SetManipulationMode(mode) => {
                let Some(session) = self
                    .create_features
                    .section_view
                    .session
                    .as_mut()
                    .filter(|s| s.document == document)
                else {
                    return Ok(false);
                };
                session.manipulation = mode;
                Ok(true)
            }
            GuiSectionViewAction::SetOffsetMm(mm) => {
                if !mm.is_finite() {
                    return Ok(false);
                }
                self.edit_active_section_plane(document, |p| {
                    p.offset_cm = mm / 10.0;
                })
            }
            GuiSectionViewAction::SetAngleDeg(deg) => {
                if !deg.is_finite() {
                    return Ok(false);
                }
                self.edit_active_section_plane(document, |p| {
                    p.angle_rad = deg.to_radians();
                })
            }
            GuiSectionViewAction::NextPlane => self.advance_to_second_plane(document),
            GuiSectionViewAction::SelectPlane(idx) => {
                let Some(session) = self
                    .create_features
                    .section_view
                    .session
                    .as_mut()
                    .filter(|s| s.document == document && idx < s.planes.len())
                else {
                    return Ok(false);
                };
                session.active_plane = idx;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiSectionViewAction::SwitchTwoPlaneMode(mode) => {
                let Some(session) = self
                    .create_features
                    .section_view
                    .session
                    .as_mut()
                    .filter(|s| s.document == document && s.planes.len() == 2)
                else {
                    return Ok(false);
                };
                if mode.plane_count() != 2 {
                    return Ok(false);
                }
                session.mode = mode;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiSectionViewAction::Accept => self.accept_section_session(document),
            GuiSectionViewAction::Cancel => {
                self.create_features.section_view.session = None;
                self.create_features.section_view.existing_prompt = None;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
        }
    }

    fn request_section_mode(
        &mut self,
        document: u64,
        mode: GuiSectionViewMode,
    ) -> Result<bool, String> {
        if self.active_part_section(document).is_some() {
            if self
                .prompt_frequencies
                .frequency(ApplicationPrompt::ExistingSectionView)
                .suppressed()
            {
                return self.begin_edit_existing_section(document);
            }
            self.create_features.section_view.existing_prompt = Some((document, mode));
            return Ok(true);
        }
        self.create_features.section_view.existing_prompt = None;
        self.create_features.section_view.session = Some(ActiveSectionSession {
            document,
            mode,
            stage: GuiSectionStage::PickPlane1,
            active_plane: 0,
            manipulation: GuiSectionManipulationMode::Move,
            planes: Vec::new(),
        });
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn begin_edit_existing_section(&mut self, document: u64) -> Result<bool, String> {
        self.create_features.section_view.existing_prompt = None;
        let Some(existing) = self.active_part_section(document) else {
            return Ok(false);
        };
        let mode = to_gui_mode(existing.mode);
        let planes: Vec<_> = existing
            .planes
            .into_iter()
            .map(|spec| EditableSectionPlane::from_spec(spec, None))
            .collect();
        let stage = if planes.len() >= 2 {
            GuiSectionStage::EditTwoPlanes
        } else {
            GuiSectionStage::EditPlane1
        };
        self.create_features.section_view.session = Some(ActiveSectionSession {
            document,
            mode,
            stage,
            active_plane: 0,
            manipulation: GuiSectionManipulationMode::Move,
            planes,
        });
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn replace_existing_section(&mut self, document: u64) -> Result<bool, String> {
        let mode = self
            .create_features
            .section_view
            .existing_prompt
            .take()
            .map_or(GuiSectionViewMode::Half, |(_, mode)| mode);
        self.store_part_section(document, None)?;
        self.create_features.section_view.session = Some(ActiveSectionSession {
            document,
            mode,
            stage: GuiSectionStage::PickPlane1,
            active_plane: 0,
            manipulation: GuiSectionManipulationMode::Move,
            planes: Vec::new(),
        });
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn delete_section_view(&mut self, document: u64) -> Result<bool, String> {
        self.create_features.section_view.session = None;
        self.create_features.section_view.existing_prompt = None;
        self.store_part_section(document, None)?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn edit_active_section_plane(
        &mut self,
        document: u64,
        edit: impl FnOnce(&mut EditableSectionPlane),
    ) -> Result<bool, String> {
        let Some(session) = self
            .create_features
            .section_view
            .session
            .as_mut()
            .filter(|s| s.document == document)
        else {
            return Ok(false);
        };
        let Some(plane) = session.planes.get_mut(session.active_plane) else {
            return Ok(false);
        };
        edit(plane);
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn advance_to_second_plane(&mut self, document: u64) -> Result<bool, String> {
        let Some(session) = self
            .create_features
            .section_view
            .session
            .as_mut()
            .filter(|s| s.document == document)
        else {
            return Ok(false);
        };
        if session.mode.plane_count() < 2 {
            return Ok(false);
        }
        if session.planes.len() >= 2 {
            session.active_plane = 1;
            session.stage = GuiSectionStage::EditTwoPlanes;
        } else {
            session.stage = GuiSectionStage::PickPlane2;
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn accept_section_session(&mut self, document: u64) -> Result<bool, String> {
        let Some(session) = self.create_features.section_view.session.take() else {
            return Ok(false);
        };
        if session.document != document || session.planes.len() != session.mode.plane_count() {
            return Ok(false);
        }
        let baked = PartDesignViewSection {
            mode: to_model_mode(session.mode),
            planes: session.planes.iter().map(|p| p.evaluated()).collect(),
        };
        self.store_part_section(document, Some(baked))?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn store_part_section(
        &mut self,
        document: u64,
        section: Option<PartDesignViewSection>,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .set_active_part_section_view(section)
            .map_err(|cause| cause.to_string())
    }

    pub(super) fn apply_picked_section_plane(
        &mut self,
        document: u64,
        spec: SectionPlaneSpec,
        selected_face: Option<(FeatureId, Vec<u8>)>,
    ) -> Result<bool, String> {
        let Some(session) = self
            .create_features
            .section_view
            .session
            .as_mut()
            .filter(|s| s.document == document)
        else {
            return Ok(false);
        };
        match session.stage {
            GuiSectionStage::PickPlane1 => {
                session.planes.clear();
                session
                    .planes
                    .push(EditableSectionPlane::from_spec(spec, selected_face));
                session.active_plane = 0;
                session.stage = GuiSectionStage::EditPlane1;
            }
            GuiSectionStage::PickPlane2 => {
                if session.planes.len() >= 2 {
                    session.planes[1] = EditableSectionPlane::from_spec(spec, selected_face);
                } else {
                    session
                        .planes
                        .push(EditableSectionPlane::from_spec(spec, selected_face));
                }
                session.active_plane = 1;
                session.stage = GuiSectionStage::EditTwoPlanes;
            }
            _ => return Ok(false),
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}
