// SPDX-License-Identifier: GPL-2.0-only
//! Integrate shared part replay and B-rep display conversion with the desktop presentation owner.
use super::*;
use oblikovati_api::wire::FeatureError;
use oblikovati_automation::PartUpdateAccess;
use oblikovati_martensite::{BodyPresentationSource, PrismMeshOptions, PrismPresentation};
use oblikovati_model::feature::{FeatureId, part::PartFeatureEvaluation};

/// A local display decline never changes the retained analytic body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartPresentationDecline {
    pub feature: FeatureId,
    pub cause: String,
}

/// Derived display geometry and all local conversion declines.
pub(crate) struct PartPresentation {
    pub scene: ViewportScene,
    pub visible_bodies: usize,
    pub declines: Vec<PartPresentationDecline>,
}

/// Convert owned kernel mesh coordinates to display precision; construction roles are not pick keys.
pub(crate) fn scene_from_prism(
    presentation: &PrismPresentation,
    background: [f64; 3],
    color: [f32; 4],
) -> Result<ViewportScene, String> {
    ViewportScene::from_shaded_triangles(
        background,
        presentation
            .faces
            .iter()
            .enumerate()
            .flat_map(|(index, face)| {
                let has_normals = face.normals.len() == face.triangles.len();
                face.triangles
                    .iter()
                    .enumerate()
                    .map(move |(tri_index, &points)| {
                        (
                            points,
                            has_normals.then(|| face.normals[tri_index]),
                            color,
                            Some(index),
                        )
                    })
            }),
    )
}

/// Convert evaluated bodies with per-body styling, retaining local display failures.
pub(crate) fn scene_from_part_evaluation_styled<Failure, Body: BodyPresentationSource>(
    evaluation: &PartFeatureEvaluation<Body, Failure>,
    options: PrismMeshOptions,
    background: [f64; 3],
    mut style: impl FnMut(&Body) -> Result<Option<[f32; 4]>, String>,
) -> Result<PartPresentation, String> {
    let mut result = PartPresentation {
        scene: ViewportScene::from_colored_triangles(background, &[])?,
        visible_bodies: 0,
        declines: Vec::new(),
    };
    for record in evaluation.health() {
        let Some(body) = evaluation.body(record.feature) else {
            continue;
        };
        match style(body) {
            Ok(Some(color)) => result.append_body(record.feature, body, options, color),
            Ok(None) => {}
            Err(cause) => result.declines.push(PartPresentationDecline {
                feature: record.feature,
                cause,
            }),
        }
    }
    Ok(result)
}

impl PartPresentation {
    fn append_body<Body: BodyPresentationSource>(
        &mut self,
        feature: FeatureId,
        body: &Body,
        options: PrismMeshOptions,
        color: [f32; 4],
    ) {
        let scene = body.body_face_display_triangles(options).and_then(|faces| {
            ViewportScene::from_shaded_triangles(
                self.scene.background,
                faces.into_iter().enumerate().flat_map(|(index, face)| {
                    face.into_iter()
                        .map(move |tri| (tri.positions, tri.normals, color, Some(index)))
                }),
            )
        });
        match scene {
            Ok(scene) => {
                self.scene.append_triangles(scene);
                self.visible_bodies += 1;
            }
            Err(cause) => self
                .declines
                .push(PartPresentationDecline { feature, cause }),
        }
    }
}

impl DesktopPartScenes {
    pub(super) fn requires_update_for_api<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<bool, String> {
        self.replay.part_requires_update(files, document)
    }
    pub(super) fn recompute_for_api<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<Vec<FeatureError>, String> {
        let errors = self.replay.update_part(files, document)?;
        self.active_replay = Some(document);
        self.invalidate_presentation();
        Ok(errors)
    }
}
