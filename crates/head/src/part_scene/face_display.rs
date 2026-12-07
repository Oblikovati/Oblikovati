// SPDX-License-Identifier: GPL-2.0-only
//! Cache derived face meshes by document generation for selection presentation (#4048).
use super::*;
use oblikovati_model::{feature::FeatureId, history::DocumentEditHistory, identity::DocumentGuid};

pub(super) type FaceSelection = (u64, u64, Vec<(FeatureId, Vec<u8>)>, [u8; 3]);
pub(crate) const THREAD_OVERLAY_COLOR: [f32; 4] = [0.22, 0.25, 0.30, 1.0];
pub(crate) const MARK_OVERLAY_COLOR: [f32; 4] = [0.51, 0.45, 0.98, 1.0];
type NamedFaces = Result<Vec<oblikovati_martensite::NamedFaceMesh>, String>;

fn push_body_overlays(out: &mut Vec<oblikovati_viewport::ViewportTriangle>, body: &NamedSolid) {
    for (triangles, color) in [
        (body.thread_overlay_triangles(), THREAD_OVERLAY_COLOR),
        (body.mark_overlay_triangles(), MARK_OVERLAY_COLOR),
    ] {
        for tri in triangles {
            out.push(oblikovati_viewport::ViewportTriangle {
                positions: tri.positions.map(|p| p.map(|c| c as f32)),
                normals: tri.normals.map(|ns| ns.map(|n| n.map(|c| c as f32))),
                color,
                face_index: None,
            });
        }
    }
}

pub(super) fn append_thread_overlays(scene: &mut ViewportScene, body: &NamedSolid) {
    push_body_overlays(&mut scene.triangles, body);
}

pub(crate) fn render_part_scene(
    evaluated: &oblikovati_model::feature::part::PartFeatureEvaluation<
        NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    source: (u64, u64),
    mut style: impl FnMut(&NamedSolid) -> Result<Option<[f32; 4]>, String>,
) -> Result<HeadSceneUpdate, String> {
    let mut overlay_tris = Vec::new();
    let mut presentation = ViewportScene::from_part_evaluation_styled(
        evaluated,
        DISPLAY_MESH,
        [0., 0., 1.],
        |body| {
            let color = style(body)?;
            if color.is_some() {
                push_body_overlays(&mut overlay_tris, body);
            }
            Ok(color)
        },
    )?;
    presentation.scene.triangles.extend(overlay_tris);
    Ok(HeadSceneUpdate {
        scene: presentation.scene,
        status: HeadSceneStatus {
            source: Some(source),
            cached_assembly: false,
            visible_bodies: presentation.visible_bodies,
            health: evaluated.health().to_vec(),
            presentation_declines: presentation.declines,
            scene_errors: Vec::new(),
        },
    })
}

pub(super) struct FaceMeshCache {
    pub source: (u64, u64),
    pub body_revision: Option<u64>,
    pub bodies: Vec<(FeatureId, NamedFaces)>,
}

impl FaceMeshCache {
    pub fn build(
        source: (u64, u64),
        body_revision: Option<u64>,
        evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
            NamedSolid,
            oblikovati_martensite::EvaluationFailure,
        >,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Self {
        let bodies = evaluation
            .ordered_body_outputs()
            .map(|(feature, body)| {
                (
                    feature,
                    body.named_face_meshes(history, document, DISPLAY_MESH),
                )
            })
            .collect();
        Self {
            source,
            body_revision,
            bodies,
        }
    }

    pub fn feature_boundary_segments(
        &self,
        feature: FeatureId,
        only: Option<&[u8]>,
    ) -> Option<Result<Vec<[[f64; 3]; 2]>, String>> {
        let mut matched = false;
        let mut segments = Vec::new();
        for (owner, meshes) in &self.bodies {
            if *owner != feature {
                continue;
            }
            let Ok(faces) = meshes else {
                return None;
            };
            if let Some(key) = only {
                if let Some(face) = faces.iter().find(|face| face.key == key) {
                    matched = true;
                    segments.extend(face.boundary_segments());
                }
            } else {
                matched = true;
                for face in faces {
                    segments.extend(face.boundary_segments());
                }
            }
        }
        matched.then_some(Ok(segments))
    }
}

pub(super) fn selected_face_scene(
    evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
        NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    cache: &FaceMeshCache,
    selection: &FaceSelection,
    mut style: impl FnMut(&NamedSolid) -> Result<Option<[f32; 4]>, String>,
) -> Result<HeadSceneUpdate, String> {
    let mut result = empty_named_scene(cache.source, evaluation.health())?;
    for (feature, key) in &selection.2 {
        if !has_selected_mesh(cache, *feature, key) {
            result.status.scene_errors.push(format!(
                "selected face {key:?} feature {feature:?}: expected one named face mesh"
            ));
        }
    }
    for ((feature, body), (cached_feature, meshes)) in
        evaluation.ordered_body_outputs().zip(&cache.bodies)
    {
        if feature != *cached_feature {
            return Err(format!(
                "display feature {feature:?}: expected its current cached output"
            ));
        }
        let part = style(body).and_then(|color| match color {
            Some(color) => {
                build_body_scene(meshes, selection, feature, body.finish_face_colors(), color).map(
                    |mut s| {
                        append_thread_overlays(&mut s, body);
                        Some(s)
                    },
                )
            }
            None => Ok(None),
        });
        append_named_body(&mut result, feature, part);
    }
    Ok(result)
}

fn empty_named_scene(
    source: (u64, u64),
    health: &[FeatureHealthRecord<PartFeatureFailure<oblikovati_martensite::EvaluationFailure>>],
) -> Result<HeadSceneUpdate, String> {
    Ok(HeadSceneUpdate {
        scene: ViewportScene::from_colored_triangles([0., 0., 1.], &[])?,
        status: HeadSceneStatus {
            source: Some(source),
            cached_assembly: false,
            visible_bodies: 0,
            health: health.to_vec(),
            presentation_declines: Vec::new(),
            scene_errors: Vec::new(),
        },
    })
}

fn append_named_body(
    result: &mut HeadSceneUpdate,
    feature: FeatureId,
    part: Result<Option<ViewportScene>, String>,
) {
    match part {
        Ok(Some(scene)) => {
            result.status.visible_bodies += 1;
            result.scene.append_triangles(scene);
        }
        Ok(None) => {}
        Err(cause) => result
            .status
            .presentation_declines
            .push(PartPresentationDecline { feature, cause }),
    }
}

fn build_body_scene(
    meshes: &NamedFaces,
    selection: &FaceSelection,
    feature: FeatureId,
    finish_colors: Option<&std::collections::BTreeMap<Vec<u8>, [f32; 4]>>,
    body_color: [f32; 4],
) -> Result<ViewportScene, String> {
    let meshes = meshes.as_ref().map_err(Clone::clone)?;
    let selected = selection.3.map(|channel| f32::from(channel) / 255.);
    let selected = [selected[0], selected[1], selected[2], 1.];
    let triangles = meshes.iter().enumerate().flat_map(|(index, face)| {
        let color = if selection
            .2
            .iter()
            .any(|(id, key)| *id == feature && *key == face.key)
        {
            selected
        } else if let Some(finish_color) = finish_colors.and_then(|map| map.get(&face.key)) {
            *finish_color
        } else {
            body_color
        };
        let has_normals = face.normals.len() == face.triangles.len();
        face.triangles
            .iter()
            .enumerate()
            .map(move |(tri_index, triangle)| {
                (
                    *triangle,
                    has_normals.then(|| face.normals[tri_index]),
                    color,
                    Some(index),
                )
            })
    });
    ViewportScene::from_shaded_triangles([0., 0., 1.], triangles)
}

fn has_selected_mesh(cache: &FaceMeshCache, feature: FeatureId, key: &[u8]) -> bool {
    cache.bodies.iter().any(|(owner, meshes)| {
        *owner == feature
            && meshes
                .as_ref()
                .is_ok_and(|meshes| meshes.iter().any(|face| face.key == key))
    })
}

impl DesktopPartScenes {
    #[cfg(all(any(test, feature = "test-support"), target_os = "linux"))]
    #[allow(dead_code)]
    pub fn face_mesh_builds(&self) -> usize {
        self.face_mesh_builds
    }

    pub(super) fn feature_edges_from_cache<O: TransactionObserver>(
        &self,
        session: &oblikovati_session::DocumentSession<O>,
        document: DocumentGuid,
        feature: FeatureId,
        only: Option<&[u8]>,
    ) -> Result<Vec<[[f64; 3]; 2]>, String> {
        let mut outline = match self.cached_feature_edges(session, feature, only) {
            Some(cached) => cached?,
            None => self.uncached_feature_edges(session, document, feature, only)?,
        };
        sort_edge_segments(&mut outline);
        Ok(outline)
    }

    fn cached_feature_edges<O: TransactionObserver>(
        &self,
        session: &oblikovati_session::DocumentSession<O>,
        feature: FeatureId,
        only: Option<&[u8]>,
    ) -> Option<Result<Vec<[[f64; 3]; 2]>, String>> {
        let cache = self.face_mesh_cache.as_ref()?;
        if cache.source != (session.document_id(), session.generation()) {
            return None;
        }
        cache.feature_boundary_segments(feature, only)
    }

    fn uncached_feature_edges<O: TransactionObserver>(
        &self,
        session: &oblikovati_session::DocumentSession<O>,
        document: DocumentGuid,
        feature: FeatureId,
        only: Option<&[u8]>,
    ) -> Result<Vec<[[f64; 3]; 2]>, String> {
        let evaluation = self.current(session)?;
        if let Some(key) = only {
            return evaluation.inspect_body_reference(feature, key, |body| {
                body.face_outlines(session.history(), document, Some(key), DISPLAY_MESH)
            });
        }
        let mut outline = Vec::new();
        for body in evaluation.bodies_for_feature(feature) {
            outline.extend(body.face_outlines(session.history(), document, None, DISPLAY_MESH)?);
        }
        Ok(outline)
    }

    pub(crate) fn set_selected_faces(&mut self, selection: Option<FaceSelection>) {
        if self.face_selection != selection {
            self.face_selection = selection;
            self.invalidate_presentation();
        }
    }

    pub(super) fn prepare_face_mesh_cache<O: TransactionObserver>(
        &mut self,
        session: &oblikovati_session::DocumentSession<O>,
        document: u64,
        guid: DocumentGuid,
        mode: AssemblyViewMode,
        active: bool,
    ) -> Result<(), String> {
        let source = (document, session.generation());
        let body_revision = session.owned_part_body_revision(self.resolution);
        if let Some(cache) = self.face_mesh_cache.as_mut() {
            if cache.source.0 == document
                && body_revision.is_some()
                && cache.body_revision == body_revision
            {
                cache.source = source;
            } else if cache.source != source {
                self.face_mesh_cache = None;
            }
        }
        if mode != AssemblyViewMode::Live || !active {
            return Ok(());
        }
        if self
            .face_mesh_cache
            .as_ref()
            .is_some_and(|cache| cache.source == source)
        {
            return Ok(());
        }
        let cache = FaceMeshCache::build(
            source,
            body_revision,
            self.current(session)?,
            session.history(),
            guid,
        );
        self.face_mesh_cache = Some(cache);
        #[cfg(any(test, feature = "test-support"))]
        {
            self.face_mesh_builds += 1;
        }
        Ok(())
    }
}

fn sort_edge_segments(segments: &mut [[[f64; 3]; 2]]) {
    segments.sort_by(|a, b| {
        a.as_flattened()
            .iter()
            .zip(b.as_flattened().iter())
            .find_map(|(x, y)| match x.total_cmp(y) {
                std::cmp::Ordering::Equal => None,
                ord => Some(ord),
            })
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colors_only_exact_selected_face_and_refuses_unknown_key() {
        let feature = FeatureId(7);
        let triangle = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
        let face = |key| oblikovati_martensite::NamedFaceMesh {
            key: vec![key],
            triangles: vec![triangle],
            normals: Vec::new(),
        };
        let cache = FaceMeshCache {
            source: (1, 2),
            body_revision: Some(1),
            bodies: vec![(feature, Ok(vec![face(1)])), (feature, Ok(vec![face(2)]))],
        };
        let selection = (1, 2, vec![(feature, vec![2])], [0, 200, 160]);
        let body_color = [0.5, 0.5, 0.5, 1.];
        let primary =
            build_body_scene(&cache.bodies[0].1, &selection, feature, None, body_color).unwrap();
        let sibling =
            build_body_scene(&cache.bodies[1].1, &selection, feature, None, body_color).unwrap();
        assert_eq!(primary.triangles[0].color, body_color);
        assert_eq!(
            sibling.triangles[0].color,
            [0., 200. / 255., 160. / 255., 1.]
        );
        assert!(has_selected_mesh(&cache, feature, &[2]));
        assert!(!has_selected_mesh(&cache, feature, &[3]));
    }
    #[test]
    fn selection_changes_invalidate_once() {
        let mut scenes = DesktopPartScenes::default();
        let selection = Some((1, 2, vec![(FeatureId(3), vec![4])], [0, 200, 160]));
        scenes.set_selected_faces(selection.clone());
        assert!(scenes.presentation_invalidated);
        scenes.presentation_invalidated = false;
        scenes.set_selected_faces(selection);
        assert!(!scenes.presentation_invalidated);
        scenes.set_selected_faces(None);
        assert!(scenes.presentation_invalidated);
    }

    #[test]
    fn sort_edge_segments_orders_permutations_deterministically() {
        let mut left = vec![
            [[0.0, 3.0, 2.0], [0.0, 0.0, 2.0]],
            [[4.0, 0.0, 2.0], [4.0, 3.0, 2.0]],
            [[0.0, 0.0, 2.0], [4.0, 0.0, 2.0]],
            [[4.0, 3.0, 2.0], [0.0, 3.0, 2.0]],
        ];
        let mut right = vec![
            [[4.0, 0.0, 2.0], [4.0, 3.0, 2.0]],
            [[0.0, 0.0, 2.0], [4.0, 0.0, 2.0]],
            [[0.0, 3.0, 2.0], [0.0, 0.0, 2.0]],
            [[4.0, 3.0, 2.0], [0.0, 3.0, 2.0]],
        ];
        sort_edge_segments(&mut left);
        sort_edge_segments(&mut right);
        assert_eq!(left, right);
        assert_eq!(left[0], [[0.0, 0.0, 2.0], [4.0, 0.0, 2.0]]);
        assert_eq!(left[3], [[4.0, 3.0, 2.0], [0.0, 3.0, 2.0]]);
    }
}
