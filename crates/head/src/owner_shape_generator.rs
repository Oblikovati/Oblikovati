// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, overlay rendering, solver, report, and STL promotion for Shape Generator (#3918).
#[path = "owner_shape_generator_mesh.rs"]
pub(super) mod mesh;
#[path = "owner_shape_generator_pick.rs"]
mod pick;
use mesh::{build_overlay_triangles, build_result_stl_triangles};
use oblikovati_gui::{
    GuiConstraintDraft, GuiLoadDraft, GuiPreserveRegionDraft, GuiShapeGeneratorAction,
    GuiShapeGeneratorEdgePick, GuiShapeGeneratorFacePick, GuiShapeGeneratorPickMode,
    GuiShapeGeneratorState, GuiSymmetryPlaneDraft,
};
use oblikovati_model::shape_generator::{
    PreserveRegionEntry, PromoteDestination, ReportOptions, ShapeGeneratorStudy, StudyConstraint,
    StudyLoad, StudyRunOutcome, SymmetryPlaneEntry, evaluate_readiness, render_html_report,
    run_study, write_ascii_stl,
};
use oblikovati_viewport::ViewportScene;
use pick::compute_glyphs;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Default)]
pub(in crate::owner) struct ShapeGeneratorOwnerState {
    pub(in crate::owner) active_document: Option<u64>,
    pub(in crate::owner) intro_document: Option<u64>,
    pub(in crate::owner) studies: BTreeMap<u64, ShapeGeneratorStudy>,
    pub(in crate::owner) mesh_visible: bool,
    pub(in crate::owner) last_run: Option<StudyRunOutcome>,
    pub(in crate::owner) notice: Option<String>,
    pub(in crate::owner) pick_mode: GuiShapeGeneratorPickMode,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) picked_face: Option<GuiShapeGeneratorFacePick>,
    pub(in crate::owner) picked_edge: Option<GuiShapeGeneratorEdgePick>,
    pub(in crate::owner) preserve_preview: Option<GuiPreserveRegionDraft>,
    pub(in crate::owner) symmetry_preview: Option<GuiSymmetryPlaneDraft>,
    pub(in crate::owner) constraint_preview: Option<GuiConstraintDraft>,
    pub(in crate::owner) load_preview: Option<GuiLoadDraft>,
}

impl_desktop_owner! {
    pub(in crate::owner) fn active_shape_generator_for(&self, document: u64) -> bool {
        self.create_features.shape_generator.active_document == Some(document)
    }

    pub(in crate::owner) fn gui_shape_generator_state(
        &self,
        document: u64,
    ) -> Result<Option<GuiShapeGeneratorState>, String> {
        let sg = &self.create_features.shape_generator;
        let active = sg.active_document == Some(document);
        let intro_open = sg.intro_document == Some(document);
        let has_study = sg.studies.contains_key(&document);
        if !active && !intro_open && !has_study && sg.notice.is_none() {
            return Ok(None);
        }
        let study = sg.studies.get(&document).cloned().unwrap_or_default();
        let (solid_body_count, bbox_center, bbox_extent) =
            self.shape_generator_geometry_info(document);
        let readiness = evaluate_readiness(&study, solid_body_count);
        let glyphs = compute_glyphs(sg, &study);
        Ok(Some(GuiShapeGeneratorState {
            active,
            intro_open,
            solid_body_count,
            study: crate::runtime::gui_dto_bridge::sg_study_to_gui(&study),
            mesh_visible: sg.mesh_visible,
            readiness: crate::runtime::gui_dto_bridge::sg_readiness_to_gui(readiness),
            last_run: sg
                .last_run
                .as_ref()
                .map(crate::runtime::gui_dto_bridge::sg_run_outcome_to_gui),
            notice: sg.notice.clone(),
            pick_seq: sg.pick_seq,
            picked_face: sg.picked_face.clone(),
            picked_edge: sg.picked_edge.clone(),
            bbox_center,
            bbox_extent,
            glyphs,
        }))
    }

    pub(in crate::owner) fn shape_generator_command(
        &mut self,
        action: GuiShapeGeneratorAction,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "shape generator: expected an active document".to_string())?;
        match action {
            GuiShapeGeneratorAction::EnterEnvironment => {
                let sg = &mut self.create_features.shape_generator;
                if sg.active_document == Some(document) {
                    return Ok(false);
                }
                sg.intro_document = Some(document);
                sg.studies.entry(document).or_default();
                Ok(true)
            }
            GuiShapeGeneratorAction::AcknowledgeIntro => {
                let sg = &mut self.create_features.shape_generator;
                sg.intro_document = None;
                sg.active_document = Some(document);
                sg.studies.entry(document).or_default();
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::CancelIntro => {
                self.create_features.shape_generator.intro_document = None;
                Ok(true)
            }
            GuiShapeGeneratorAction::FinishAnalysis => {
                let sg = &mut self.create_features.shape_generator;
                sg.active_document = None;
                sg.pick_mode = GuiShapeGeneratorPickMode::None;
                sg.preserve_preview = None;
                sg.symmetry_preview = None;
                sg.constraint_preview = None;
                sg.load_preview = None;
                sg.mesh_visible = false;
                self.clear_extrusion_preview();
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiShapeGeneratorAction::ApplySettings(settings) => {
                let study = self
                    .create_features
                    .shape_generator
                    .studies
                    .entry(document)
                    .or_default();
                study.settings = crate::runtime::gui_dto_bridge::sg_settings_from_gui(settings);
                Ok(true)
            }
            GuiShapeGeneratorAction::PreviewPreserveRegion(draft) => {
                self.create_features.shape_generator.preserve_preview = draft;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::CommitPreserveRegion(draft) => {
                let sg = &mut self.create_features.shape_generator;
                let study = sg.studies.entry(document).or_default();
                let id = study.allocate_id();
                study.preserve_regions.push(PreserveRegionEntry {
                    id,
                    name: draft.name,
                    shape: crate::runtime::gui_dto_bridge::sg_preserve_shape_from_gui(draft.shape),
                    face_ref: draft.face_ref,
                    center: draft.center,
                    normal: draft.normal,
                    radius_mm: draft.radius_mm,
                    length_mm: draft.length_mm,
                    width_mm: draft.width_mm,
                    height_mm: draft.height_mm,
                    display_glyph: draft.display_glyph,
                });
                sg.preserve_preview = None;
                sg.pick_mode = GuiShapeGeneratorPickMode::None;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::PreviewSymmetryPlane(draft) => {
                self.create_features.shape_generator.symmetry_preview = draft;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::CommitSymmetryPlane(draft) => {
                let sg = &mut self.create_features.shape_generator;
                let study = sg.studies.entry(document).or_default();
                let id = study.allocate_id();
                study.symmetry_planes.push(SymmetryPlaneEntry {
                    id,
                    name: draft.name,
                    origin: draft.origin,
                    active_planes: draft.active_planes,
                    display_glyph: draft.display_glyph,
                });
                sg.symmetry_preview = None;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::ToggleMeshView => {
                let sg = &mut self.create_features.shape_generator;
                sg.mesh_visible = !sg.mesh_visible;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::ApplyMeshSettings(settings) => {
                let study = self
                    .create_features
                    .shape_generator
                    .studies
                    .entry(document)
                    .or_default();
                study.mesh_settings =
                    crate::runtime::gui_dto_bridge::sg_mesh_settings_from_gui(settings);
                Ok(true)
            }
            GuiShapeGeneratorAction::PreviewConstraint(draft) => {
                self.create_features.shape_generator.constraint_preview = draft;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::CommitConstraint(draft) => {
                let sg = &mut self.create_features.shape_generator;
                let study = sg.studies.entry(document).or_default();
                let id = draft.edit_id.unwrap_or_else(|| study.allocate_id());
                study.constraints.push(StudyConstraint {
                    id,
                    name: draft.name,
                    kind: crate::runtime::gui_dto_bridge::sg_constraint_kind_from_gui(draft.kind),
                });
                sg.constraint_preview = None;
                sg.pick_mode = GuiShapeGeneratorPickMode::None;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::PreviewLoad(draft) => {
                self.create_features.shape_generator.load_preview = draft;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::CommitLoad(draft) => {
                let sg = &mut self.create_features.shape_generator;
                let study = sg.studies.entry(document).or_default();
                if let Some(edit_id) = draft.edit_id
                    && let Some(existing) = study.loads.iter_mut().find(|l| l.id == edit_id)
                {
                    existing.name = draft.name;
                    existing.kind = crate::runtime::gui_dto_bridge::sg_load_kind_from_gui(draft.kind);
                } else {
                    let id = study.allocate_id();
                    study.loads.push(StudyLoad {
                        id,
                        name: draft.name,
                        kind: crate::runtime::gui_dto_bridge::sg_load_kind_from_gui(draft.kind),
                    });
                }
                sg.load_preview = None;
                sg.pick_mode = GuiShapeGeneratorPickMode::None;
                self.refresh_shape_generator_overlay(document)?;
                Ok(true)
            }
            GuiShapeGeneratorAction::RunGenerateShape => self.run_shape_generator_study(document),
            GuiShapeGeneratorAction::CommitPromoteShape {
                destination,
                stl_path,
            } => self.promote_shape_generator_result(
                document,
                crate::runtime::gui_dto_bridge::sg_promote_dest_from_gui(destination),
                &stl_path,
            ),
            GuiShapeGeneratorAction::GenerateReport(options) => {
                let options = crate::runtime::gui_dto_bridge::sg_report_options_from_gui(options);
                self.generate_shape_generator_report(document, &options)
            }
            GuiShapeGeneratorAction::SetPickMode(mode) => {
                self.create_features.shape_generator.pick_mode = mode;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiShapeGeneratorAction::DismissNotice => {
                self.create_features.shape_generator.notice = None;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn run_shape_generator_study(&mut self, document: u64) -> Result<bool, String> {
        let (solid_body_count, center, extent) = self.shape_generator_geometry_info(document);
        let volume_cm3 = (extent[0] * extent[1] * extent[2]).max(1.0);
        // Steel default density 7.85 g/cm^3 -> kg.
        let original_mass_kg = (volume_cm3 * 7.85) / 1000.0;
        let stl_tris = build_result_stl_triangles(center, extent);
        let outcome = {
            let study = self
                .create_features
                .shape_generator
                .studies
                .entry(document)
                .or_default();
            let result = run_study(
                study,
                solid_body_count,
                original_mass_kg,
                stl_tris.len() * 3,
                stl_tris.len(),
            );
            if let StudyRunOutcome::Solved(ref solved) = result {
                study.result = Some(solved.clone());
            }
            result
        };
        self.create_features.shape_generator.last_run = Some(outcome);
        self.refresh_shape_generator_overlay(document)?;
        Ok(true)
    }

    fn promote_shape_generator_result(
        &mut self,
        document: u64,
        destination: PromoteDestination,
        stl_path: &str,
    ) -> Result<bool, String> {
        let (_, center, extent) = self.shape_generator_geometry_info(document);
        match destination {
            PromoteDestination::CurrentPartFile => {
                let sg = &mut self.create_features.shape_generator;
                if let Some(study) = sg.studies.get_mut(&document)
                    && let Some(result) = study.result.as_mut()
                {
                    result.promoted_to_part = true;
                    result.promoted_name = Some("Shape Generator Result".into());
                }
                sg.active_document = None;
                sg.pick_mode = GuiShapeGeneratorPickMode::None;
                sg.mesh_visible = false;
                sg.notice = Some("The generated shape was added to the part browser.".into());
                self.clear_extrusion_preview();
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            PromoteDestination::StlFile => {
                let target = Path::new(stl_path.trim());
                if let Some(parent) = target.parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent).map_err(|e| format!("create STL dir: {e}"))?;
                }
                let tris = build_result_stl_triangles(center, extent);
                let stl_text = write_ascii_stl("ShapeGeneratorResult", &tris);
                std::fs::write(target, stl_text)
                    .map_err(|e| format!("write STL {}: {e}", target.display()))?;
                self.create_features.shape_generator.notice = Some(format!(
                    "Shape promoted successfully to {}",
                    target.display()
                ));
                Ok(true)
            }
        }
    }

    fn generate_shape_generator_report(
        &mut self,
        document: u64,
        options: &ReportOptions,
    ) -> Result<bool, String> {
        let out_dir = Path::new(options.output_dir.trim());
        if out_dir.as_os_str().is_empty() {
            return Err("report output directory is empty: expected a valid folder".into());
        }
        std::fs::create_dir_all(out_dir).map_err(|e| format!("create report dir: {e}"))?;
        let study = self
            .create_features
            .shape_generator
            .studies
            .get(&document)
            .cloned()
            .unwrap_or_default();
        let html = render_html_report(&study, options, "Part");
        let file_path = out_dir.join("ShapeGeneratorReport.html");
        std::fs::write(&file_path, html)
            .map_err(|e| format!("write HTML report {}: {e}", file_path.display()))?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn refresh_shape_generator_overlay(&mut self, document: u64) -> Result<(), String> {
        let generation = self.workspace_session(document)?
            .generation();
        let (_, center, extent) = self.shape_generator_geometry_info(document);
        let sg = &self.create_features.shape_generator;
        let study = sg.studies.get(&document).cloned().unwrap_or_default();
        let triangles = build_overlay_triangles(
            &study,
            (center, extent),
            sg.mesh_visible,
            mesh::OverlayDrafts {
                preserve: sg.preserve_preview.as_ref(),
                symmetry: sg.symmetry_preview.as_ref(),
                constraint: sg.constraint_preview.as_ref(),
                load: sg.load_preview.as_ref(),
            },
        );
        if triangles.is_empty() {
            self.clear_extrusion_preview();
        } else {
            let scene = ViewportScene {
                background: [0.16, 0.17, 0.19],
                triangles,
            };
            let kind = super::super::owner_extrusion_preview::PreviewKind::Additive;
            self.extrusion_preview = Some((document, generation, scene, kind));
            self.part_scenes.invalidate_presentation();
        }
        Ok(())
    }

    fn shape_generator_geometry_info(&self, document: u64) -> (usize, [f64; 3], [f64; 3]) {
        let solid_count = self
            .part_scenes
            .body_rows(&self.files, document)
            .map(|rows| rows.into_iter().filter(|r| !r.surface).count())
            .unwrap_or(0);
        let center = [-2.0, -1.25, 1.0];
        let extent = [4.0, 2.5, 2.0];
        (solid_count, center, extent)
    }
}
