// SPDX-License-Identifier: GPL-2.0-only
//! Build a temporary certified extrusion without changing the document.
use super::*;
use oblikovati_martensite::PrismPresentationSource;
pub(super) struct ComponentPreview {
    assembly: u64,
    generations: Vec<(u64, u64)>,
    scene: oblikovati_viewport::ViewportScene,
    owned_source: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PreviewKind {
    Additive,
    Replacement,
    BlendInput,
}
pub(super) type ScenePreview = (u64, u64, oblikovati_viewport::ViewportScene, PreviewKind);
impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn set_component_preview(
        &mut self,
        request: Option<(u64, u64)>,
    ) -> Result<bool, String> {
        let changed = self.clear_component_preview()?;
        self.part_scenes.invalidate_presentation();
        let Some((assembly, source)) = request else {
            return Ok(changed);
        };
        if self.files.workspace().active_document() != Some(assembly) || assembly == source {
            return Err(format!(
                "assembly {assembly} component {source}: expected an active assembly and a different component"
            ));
        }
        let root = self
            .files
            .workspace()
            .session(assembly)
            .map_err(|error| error.to_string())?;
        if root.snapshot().assembly.is_none() {
            return Err(format!("document {assembly}: expected an assembly"));
        }
        let generations = self.component_preview_generations();
        let identity = oblikovati_api::types::Matrix {
            cells: [
                1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
            ],
        };
        let scene = self
            .part_scenes
            .component_preview(&mut self.files, source, &identity)?;
        self.component_preview = Some(ComponentPreview {
            assembly,
            generations,
            scene,
            owned_source: None,
        });
        Ok(true)
    }
    pub(super) fn set_component_file_preview(
        &mut self,
        assembly: u64,
        path: &str,
    ) -> Result<bool, String> {
        self.clear_component_preview()?;
        self.part_scenes.invalidate_presentation();
        if self.files.workspace().active_document() != Some(assembly) {
            return Err(format!("assembly {assembly}: expected the active assembly"));
        }
        let (source, opened) = self
            .document_host()
            .open_component_preview(std::path::Path::new(path))
            .map_err(|error| error.to_string())?;
        if let Err(error) = self.set_component_preview(Some((assembly, source))) {
            if opened {
                self.files
                    .close_discarding_changes(source)
                    .map_err(|cleanup| {
                        format!(
                            "preview failed: {error}; component {source} cleanup failed: {cleanup}"
                        )
                    })?;
            }
            return Err(error);
        }
        if opened && let Some(preview) = &mut self.component_preview {
            preview.owned_source = Some(source);
        }
        Ok(true)
    }
    fn clear_component_preview(&mut self) -> Result<bool, String> {
        let Some(preview) = self.component_preview.take() else {
            return Ok(false);
        };
        if let Some(source) = preview.owned_source {
            let visible = self
                .files
                .document_info(source)
                .map_err(|error| error.to_string())?
                .visible;
            if !visible && self.files.has_reference_dependents(source) {
                self.files
                    .keep_referenced_background_model(source)
                    .map_err(|error| error.to_string())?;
            } else if !visible {
                self.files
                    .close_discarding_changes(source)
                    .map_err(|error| error.to_string())?;
            }
        }
        Ok(true)
    }
    fn component_preview_generations(&self) -> Vec<(u64, u64)> {
        self.files
            .workspace()
            .documents()
            .iter()
            .filter_map(|&id| {
                self.files
                    .workspace()
                    .session(id)
                    .ok()
                    .map(|session| (id, session.generation()))
            })
            .collect()
    }
    pub(super) fn set_extrusion_preview(
        &mut self,
        preview: &oblikovati_gui::GuiExtrudePreview,
    ) -> Result<bool, String> {
        self.clear_extrusion_preview();
        let document = preview.document;
        let request = self.extrusion_draft_request(preview)?;
        if !preview.additional_profiles.is_empty() {
            return self.set_grouped_extrusion_preview(preview, &request);
        }
        if preview.operation.is_some() {
            let backend = self.extrusion_access.as_ref().ok_or_else(|| {
                "extrusion preview: expected a certified geometry service".to_string()
            })?;
            let prepared = oblikovati_automation::prepare_owned_extrusion(
                &mut self.files,
                document,
                backend,
                &request,
                Some(&mut self.part_scenes),
            )
            .map_err(|cause| cause.to_string())?;
            self.preview_added_replacement(document, PreviewKind::Replacement, |snapshot, ids| {
                prepared.create(snapshot, ids)
            })?;
            self.extrusion_draft_preview = Some(preview.clone());
            return Ok(true);
        }
        let presentation = self.preview_extrusion_from_gui(document, &request)?;
        let handle_axis = if matches!(
            preview.reference_extent,
            None | Some(oblikovati_gui::GuiExtrudeReferenceExtent::DistanceFromPlane { .. })
        ) {
            let snapshot = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?
                .snapshot();
            handle_axis(&presentation, snapshot, preview)
        } else {
            None
        };
        let scene = oblikovati_viewport::ViewportScene::from_prism(
            &presentation,
            [0., 0., 1.],
            crate::part_scene::NEW_SOLID_PREVIEW,
        )?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.extrusion_preview = Some((document, generation, scene, PreviewKind::Additive));
        self.extrusion_handle_axis = handle_axis;
        self.extrusion_draft_preview = Some(preview.clone());
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
    pub(super) fn clear_extrusion_preview(&mut self) -> bool {
        self.extrusion_draft_preview = None;
        self.extrusion_handle_axis = None;
        let sweep_changed = self.sweep_preview.take().is_some()
            | self.revolve_preview.take().is_some()
            | self.coil_preview.take().is_some()
            | self.emboss_preview.take().is_some()
            | self.create_features.derive.preview.take().is_some();
        if self.extrusion_preview.take().is_none() {
            return sweep_changed;
        }
        self.part_scenes.invalidate_presentation();
        true
    }
    pub(super) fn preview_edited_extrusion(
        &mut self,
        document: u64,
        feature: u64,
        distance: &str,
        second_distance: Option<&str>,
        taper: Option<&str>,
    ) -> Result<bool, String> {
        self.clear_extrusion_preview();
        let scene =
            self.edited_extrusion_scene(document, feature, distance, second_distance, taper)?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.extrusion_preview = Some((document, generation, scene, PreviewKind::Replacement));
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
    fn edited_extrusion_scene(
        &self,
        document: u64,
        feature: u64,
        distance: &str,
        second_distance: Option<&str>,
        taper: Option<&str>,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        self.require_browser_document(document)?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let request = feature_distances_request(feature, distance, second_distance);
        session
            .preview_projected(
                |candidate, _| {
                    oblikovati_automation::apply_feature_extrusion_edit(candidate, &request, taper)
                },
                |candidate, ()| self.project_edited_scene(document, feature, candidate),
            )
            .map_err(|cause| cause.to_string())
    }
    fn project_edited_scene(
        &self,
        document: u64,
        feature: u64,
        candidate: &oblikovati_model::history::DocumentSnapshot,
    ) -> Result<oblikovati_viewport::ViewportScene, oblikovati_api::Error> {
        self.part_scenes
            .preview_feature_edit(
                &self.files,
                document,
                candidate,
                oblikovati_model::feature::FeatureId(feature),
            )
            .map_err(oblikovati_api::Error)
    }
    pub(super) fn feature_edit_is_current(
        &self,
        request: &oblikovati_gui::GuiExtrudeEditRequest,
    ) -> Result<bool, String> {
        let actual = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?
            .generation();
        Ok(request.generation.is_none_or(|expected| expected == actual))
    }
    pub(super) fn commit_edited_extrusion(
        &mut self,
        request: &oblikovati_gui::GuiExtrudeEditRequest,
    ) -> Result<bool, String> {
        if !self.feature_edit_is_current(request)? {
            return Err(format!(
                "extrusion edit generation {:?}: expected the current generation",
                request.generation
            ));
        }
        let second_distance = request.second_distance.as_deref();
        let taper = request.taper.as_deref();
        self.edited_extrusion_scene(
            request.document,
            request.feature.0,
            &request.distance,
            second_distance,
            taper,
        )?;
        let edit = feature_distances_request(request.feature.0, &request.distance, second_distance);
        if let Some(taper) = taper {
            oblikovati_automation::edit_part_with_checkpoints(
                &mut self.files,
                &mut self.part_scenes,
                request.document,
                "Edit Extrusion",
                |snapshot, _| {
                    oblikovati_automation::apply_feature_extrusion_edit(
                        snapshot,
                        &edit,
                        Some(taper),
                    )?;
                    Ok(request.feature)
                },
            )
            .map_err(|cause| cause.to_string())?;
        } else {
            oblikovati_api::client::Client::new(self.document_host())
                .features()
                .edit(&edit)
                .map_err(|cause| cause.to_string())?;
        }
        self.clear_extrusion_preview();
        Ok(true)
    }
    pub(super) fn take_scene_with_extrusion_preview(
        &mut self,
    ) -> Result<Option<crate::HeadSceneUpdate>, String> {
        let current = self
            .files
            .workspace()
            .active_document()
            .and_then(|document| {
                self.files
                    .workspace()
                    .session(document)
                    .ok()
                    .map(|session| (document, session.generation()))
            });
        if self
            .extrusion_preview
            .as_ref()
            .is_some_and(|(document, generation, _, _)| Some((*document, *generation)) != current)
        {
            self.clear_extrusion_preview();
        }
        if self
            .extrusion_profile_hover
            .as_ref()
            .is_some_and(|hover| Some((hover.document, hover.generation)) != current)
        {
            self.clear_extrude_profile_hover();
        }
        let stale = self.component_preview.as_ref().is_some_and(|preview| {
            current.map(|(document, _)| document) != Some(preview.assembly)
                || preview.generations != self.component_preview_generations()
        });
        if stale {
            self.set_component_preview(None)?;
        }
        let selected = self
            .selected_occurrence
            .as_ref()
            .and_then(|(document, path)| {
                current
                    .filter(|(active, _)| active == document)
                    .map(|_| path.clone())
            });
        self.part_scenes.set_occurrence_selection(selected);
        let highlights = current
            .map(|(doc, _)| self.copy_components_occurrence_highlights(doc))
            .unwrap_or_default();
        self.part_scenes.set_occurrence_highlights(highlights);
        let selected_faces = current
            .and_then(|(document, generation)| self.active_face_selection(document, generation));
        self.part_scenes.set_selected_faces(selected_faces);
        let Some(mut update) = self.part_scenes.refresh(&mut self.files)? else {
            return Ok(None);
        };
        if let Some((_, _, preview, kind)) = &self.extrusion_preview {
            if *kind != PreviewKind::Additive {
                update.scene = preview.clone();
            } else {
                update
                    .scene
                    .triangles
                    .extend(preview.triangles.iter().copied());
            }
        }
        if let Some(hover) = &self.extrusion_profile_hover {
            update
                .scene
                .triangles
                .extend(hover.scene.triangles.iter().copied());
        }
        if let Some(preview) = &self.component_preview {
            update
                .scene
                .triangles
                .extend(preview.scene.triangles.iter().copied());
        }
        if let Some(preview) = &self.create_features.copy_components.placement_preview {
            update
                .scene
                .triangles
                .extend(preview.triangles.iter().copied());
        }
        if let Some((document, _)) = current {
            self.append_finished_freeform_bridges(document, &mut update.scene.triangles)?;
            if let Some((mode, planes)) = self.active_section_for_scene(document) {
                update.scene =
                    oblikovati_viewport::clip_scene_with_section(&update.scene, mode, &planes);
            }
        }
        Ok(Some(update))
    }
    pub(super) fn preview_extrusion_from_gui(
        &self,
        document: u64,
        request: &oblikovati_api::wire::featureargs::Extrude,
    ) -> Result<oblikovati_martensite::PrismPresentation, String> {
        let backend = self.extrusion_access.as_ref().ok_or_else(|| {
            "extrusion preview: expected a certified geometry service".to_string()
        })?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let prepared =
            oblikovati_automation::prepare_extrusion(session.snapshot(), backend, request)
                .map_err(|cause| cause.to_string())?;
        session
            .preview_projected(
                |snapshot, ids| prepared.create(snapshot, ids),
                |candidate, id| {
                    let (presentation, reused) = self
                        .files
                        .workspace()
                        .inspect_owned_append(document, Some(backend.0), candidate, id, |body| {
                            extrusion_preview_presentation(body, id)
                        })
                        .map_err(|error| oblikovati_api::Error(error.to_string()))?;
                    #[cfg(test)]
                    if reused {
                        self.part_scenes.note_extrusion_prefix_preview();
                    }
                    #[cfg(not(test))]
                    let _ = reused;
                    presentation
                },
            )
            .map_err(|cause| cause.to_string())
    }
}
#[path = "owner_extrusion_group_preview.rs"]
mod group_preview;
#[path = "owner_extrusion_handle.rs"]
mod handle;
use handle::handle_axis;

fn extrusion_preview_presentation(
    body: &oblikovati_martensite::NamedSolid,
    id: oblikovati_model::feature::FeatureId,
) -> Result<oblikovati_martensite::PrismPresentation, oblikovati_api::Error> {
    body.as_prism()
        .ok_or_else(|| {
            oblikovati_api::Error(format!("preview feature {id:?}: expected a prism result"))
        })?
        .presentation(crate::part_scene::DISPLAY_MESH)
        .map_err(oblikovati_api::Error)
}
pub(super) fn feature_distance_request(
    feature: u64,
    distance: &str,
) -> oblikovati_api::wire::EditFeatureArgs {
    feature_distances_request(feature, distance, None)
}
fn feature_distances_request(
    feature: u64,
    distance: &str,
    second_distance: Option<&str>,
) -> oblikovati_api::wire::EditFeatureArgs {
    let mut scalars = vec![oblikovati_api::wire::ScalarEdit {
        index: 0,
        value: distance.into(),
    }];
    if let Some(second) = second_distance {
        scalars.push(oblikovati_api::wire::ScalarEdit {
            index: 1,
            value: second.into(),
        });
    }
    oblikovati_api::wire::EditFeatureArgs {
        id: feature,
        scalars: Some(scalars),
        ..Default::default()
    }
}
