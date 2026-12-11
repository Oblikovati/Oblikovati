// SPDX-License-Identifier: GPL-2.0-only
//! Compose referenced component scenes in occurrence order.
use super::*;
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
pub(super) use oblikovati_viewport::assembly_presentation::MAX_ASSEMBLY_DEPTH;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AssemblyViewMode {
    Live,
    // This only removes transient view state; #3949 must qualify the source before saving.
    Persisted,
}

#[derive(PartialEq, Eq)]
pub(super) struct SceneSource {
    pub document: u64,
    pub is_assembly: bool,
    express: bool,
    revisions: Vec<(u64, u64, u64)>,
    failures: Vec<String>,
}

pub(super) fn active_scene_source<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Option<SceneSource>, String> {
    let Some(document) = files.workspace().active_document() else {
        return Ok(None);
    };
    let session = files
        .workspace()
        .session(document)
        .map_err(|error| error.to_string())?;
    let mut source = SceneSource {
        document,
        is_assembly: session.snapshot().assembly.is_some(),
        express: files
            .express_assembly_view(document)
            .map_err(|e| e.to_string())?
            .is_some(),
        revisions: Vec::new(),
        failures: Vec::new(),
    };
    collect_revisions(files, document, &mut source, 0)?;
    Ok(Some(source))
}

fn collect_revisions<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    document: u64,
    source: &mut SceneSource,
    depth: usize,
) -> Result<(), String> {
    if depth > MAX_ASSEMBLY_DEPTH {
        return Err(format!(
            "assembly document {document}: expected at most 128 nested levels"
        ));
    }
    let session = files
        .workspace()
        .session(document)
        .map_err(|error| error.to_string())?;
    source.revisions.push((
        document,
        session.generation(),
        session.body_visibility_revision(),
    ));
    if files
        .express_assembly_view(document)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Ok(());
    }
    if let Some(occurrences) = &session.snapshot().assembly {
        for occurrence in occurrences
            .iter()
            .filter(|item| !item.suppressed && !item.hidden && !item.virtual_)
        {
            match component_document(files, document, occurrence) {
                Ok(component) => collect_revisions(files, component, source, depth + 1)?,
                Err(error) => source.failures.push(error),
            }
        }
    }
    Ok(())
}

fn component_document<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    occurrence: &AssemblyOccurrenceRecipe,
) -> Result<u64, String> {
    let name = &occurrence.component;
    files.document_reference(owner, name).ok_or_else(|| {
        let cause = files
            .document_reference_error(owner, name)
            .unwrap_or("reference is not resolved");
        format!(
            "assembly {owner} occurrence {:?} component {name:?}: {cause}",
            occurrence.name
        )
    })
}

impl DesktopPartScenes {
    /// Build a transient component presentation without changing its assembly recipe.
    /// Example: `scenes.component_preview(files, source, &placement)?` before accepting placement.
    pub(crate) fn component_preview<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        component: u64,
        placement: &oblikovati_api::types::Matrix,
    ) -> Result<ViewportScene, String> {
        self.component_preview_tinted(files, component, placement, [1., 0.65, 0.1, 1.])
    }

    /// Build a transient component presentation with an explicit tint color.
    /// Example: `scenes.component_preview_tinted(files, source, &placement, [0.22, 0.24, 0.27, 1.])?`.
    pub(crate) fn component_preview_tinted<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        component: u64,
        placement: &oblikovati_api::types::Matrix,
        tint: [f32; 4],
    ) -> Result<ViewportScene, String> {
        let nested = files
            .workspace()
            .session(component)
            .map_err(|error| error.to_string())?
            .snapshot()
            .assembly
            .is_some();
        let result = if nested {
            self.evaluate_assembly(files, component)?
        } else {
            self.evaluate(files, component)?
        };
        if !result.status.scene_errors.is_empty()
            || !result.status.presentation_declines.is_empty()
            || result.status.unavailable_count() > 0
        {
            return Err(format!(
                "component {component}: expected a complete preview: {:?}",
                result.status
            ));
        }
        let mut scene = result.scene.placed(placement)?;
        for triangle in &mut scene.triangles {
            triangle.color = tint;
        }
        Ok(scene)
    }

    pub(super) fn failed_assembly_scene<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        error: String,
    ) -> Result<Option<HeadSceneUpdate>, String> {
        let document = files
            .workspace()
            .active_document()
            .ok_or_else(|| error.clone())?;
        let generation = files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let failure = (document, generation, error);
        if self.scene_failure.as_ref() == Some(&failure) && !self.presentation_invalidated {
            return Ok(None);
        }
        let mut scene = self.empty();
        scene.status.source = Some((document, generation));
        scene.status.scene_errors.push(failure.2.clone());
        self.source = None;
        self.scene_failure = Some(failure);
        self.presentation_invalidated = false;
        Ok(Some(scene))
    }

    pub(super) fn evaluate_assembly<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<HeadSceneUpdate, String> {
        self.evaluate_assembly_for_view(files, document, AssemblyViewMode::Live)
    }

    pub(super) fn evaluate_assembly_for_view<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        mode: AssemblyViewMode,
    ) -> Result<HeadSceneUpdate, String> {
        let generation = match files.workspace().session(document) {
            Ok(session) => session.generation(),
            Err(error) => {
                let _ = self.empty();
                return Err(error.to_string());
            }
        };
        if mode == AssemblyViewMode::Live
            && let Some(view) = files
                .express_assembly_view(document)
                .map_err(|e| e.to_string())?
        {
            let mut result = self.empty();
            result.scene.triangles = view
                .triangles
                .iter()
                .map(|triangle| oblikovati_viewport::ViewportTriangle {
                    positions: triangle.positions,
                    normals: None,
                    color: triangle.color,
                    face_index: triangle.face_index,
                })
                .collect();
            result.status.source = Some((document, generation));
            result.status.cached_assembly = true;
            return Ok(result);
        }
        let selection = match mode {
            AssemblyViewMode::Live => self.occurrence_selection.clone(),
            AssemblyViewMode::Persisted => None,
        };
        let mut source = AssemblySceneSource {
            scenes: self,
            files,
            mode,
        };
        let mut result = oblikovati_viewport::assembly_presentation::present_assembly(
            &mut source,
            document,
            selection.as_deref(),
        )?;
        result.status.source = Some((document, generation));
        Ok(result)
    }
}

struct AssemblySceneSource<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> {
    scenes: &'a mut DesktopPartScenes,
    files: &'a mut FileWorkspace<O, W, F>,
    mode: AssemblyViewMode,
}
impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>
    oblikovati_viewport::assembly_presentation::AssemblyPresentationSource
    for AssemblySceneSource<'_, O, W, F>
{
    type Output = HeadSceneUpdate;
    type Occurrence = AssemblyOccurrenceRecipe;
    fn empty(&mut self) -> Self::Output {
        self.scenes.empty()
    }
    fn occurrences(&self, owner: u64) -> Result<(u64, Vec<AssemblyOccurrenceRecipe>), String> {
        let session = self
            .files
            .workspace()
            .session(owner)
            .map_err(|error| error.to_string())?;
        let occurrences = session
            .snapshot()
            .assembly
            .clone()
            .ok_or_else(|| format!("document {owner}: expected an assembly"))?;
        Ok((session.generation(), occurrences))
    }
    fn is_occurrence_visible(&self, occurrence: &AssemblyOccurrenceRecipe) -> bool {
        !occurrence.suppressed && !occurrence.hidden && !occurrence.virtual_
    }
    fn occurrence_name<'a>(&self, occurrence: &'a AssemblyOccurrenceRecipe) -> &'a str {
        &occurrence.name
    }
    fn component(&self, owner: u64, occurrence: &AssemblyOccurrenceRecipe) -> Result<u64, String> {
        component_document(self.files, owner, occurrence)
    }
    fn is_assembly(&self, component: u64) -> Result<bool, String> {
        Ok(self
            .files
            .workspace()
            .session(component)
            .map_err(|error| error.to_string())?
            .snapshot()
            .assembly
            .is_some())
    }
    fn part(&mut self, component: u64) -> Result<Self::Output, String> {
        self.scenes.ensure_current(self.files, component)?;
        self.scenes
            .present_current(self.files, component, self.mode)
    }
    fn place(
        &self,
        scene: &mut Self::Output,
        occurrence: &AssemblyOccurrenceRecipe,
    ) -> Result<(), String> {
        scene.scene = scene.scene.placed(&occurrence.placement()?)?;
        if occurrence.disabled {
            for triangle in &mut scene.scene.triangles {
                triangle.color = [
                    triangle.color[0] * 0.55 + 0.18,
                    triangle.color[1] * 0.55 + 0.18,
                    triangle.color[2] * 0.55 + 0.18,
                    triangle.color[3] * 0.45,
                ];
            }
        }
        Ok(())
    }
    fn select(&self, scene: &mut Self::Output) {
        for triangle in &mut scene.scene.triangles {
            triangle.color = CHOSEN_BODY_COLOR;
        }
    }
    fn style_occurrence(&self, path: &[(u64, u64, usize)], scene: &mut Self::Output) {
        if self.mode != AssemblyViewMode::Live {
            return;
        }
        if let Some(&color) = self.scenes.occurrence_highlights.get(path) {
            const HIGHLIGHT_NUDGE: f32 = 5e-5;
            for triangle in &mut scene.scene.triangles {
                triangle.color = color;
                let normal = triangle_normal(triangle);
                for vertex in &mut triangle.positions {
                    for axis in 0..3 {
                        vertex[axis] += normal[axis] * HIGHLIGHT_NUDGE;
                    }
                }
            }
        }
    }
    fn append(&self, result: &mut Self::Output, scene: Self::Output) {
        result.scene.append_triangles(scene.scene);
        result.status.visible_bodies += scene.status.visible_bodies;
        result.status.health.extend(scene.status.health);
        result.status.scene_errors.extend(scene.status.scene_errors);
        result
            .status
            .presentation_declines
            .extend(scene.status.presentation_declines);
    }
    fn fail(&self, result: &mut Self::Output, message: String) {
        result.status.scene_errors.push(message);
    }
}

fn triangle_normal(triangle: &oblikovati_viewport::ViewportTriangle) -> [f32; 3] {
    if let Some(normals) = triangle.normals {
        let sum = [
            normals[0][0] + normals[1][0] + normals[2][0],
            normals[0][1] + normals[1][1] + normals[2][1],
            normals[0][2] + normals[1][2] + normals[2][2],
        ];
        let len = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt();
        if len > 1e-6 {
            return [sum[0] / len, sum[1] / len, sum[2] / len];
        }
    }
    let [a, b, c] = triangle.positions;
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    let len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    if len > 1e-6 {
        [cross[0] / len, cross[1] / len, cross[2] / len]
    } else {
        [0.0, 0.0, 0.0]
    }
}
