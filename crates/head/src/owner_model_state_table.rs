// SPDX-License-Identifier: GPL-2.0-only
//! Cache the property table projection by document generation for frame snapshots.
use super::*;
use oblikovati_api::wire::ModelStateTableView;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct ModelStateTableCache(Option<(u64, u64, Arc<ModelStateTableView>)>);
impl ModelStateTableCache {
    pub(super) fn get(
        &mut self,
        document: u64,
        generation: u64,
        load: impl FnOnce() -> Result<ModelStateTableView, String>,
    ) -> Result<Arc<ModelStateTableView>, String> {
        if let Some((owner, revision, view)) = &self.0
            && (*owner, *revision) == (document, generation)
        {
            return Ok(Arc::clone(view));
        }
        let view = Arc::new(load()?);
        self.0 = Some((document, generation, Arc::clone(&view)));
        Ok(view)
    }
}
impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> crate::ScriptDocumentOwner for DesktopOwner<O, W, F, G, R, S>
{
    type Host<'a>
        = FileHost<'a, O, W, F>
    where
        Self: 'a;
    fn script_host(&mut self) -> Self::Host<'_> {
        self.document_host()
    }
    fn create_wrapped_cylinder_sketch(
        &mut self,
        face_key: Vec<u8>,
        seam_angle: f64,
    ) -> Result<Option<(i64, String)>, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "wrapped cylinder sketch: no active document".to_string())?;
        let face_ref = oblikovati_model::feature::work_plane::WorkPlaneFaceReference::new(face_key)
            .map_err(|cause| cause.to_string())?;
        let sketch_id =
            self.start_wrapped_cylinder_sketch_on_face(document, face_ref, seam_angle)?;
        let snapshot = self.workspace_snapshot(document)?;
        let index = snapshot
            .sketches
            .sketches()
            .iter()
            .position(|s| s.id() == sketch_id)
            .ok_or_else(|| "wrapped cylinder sketch: created sketch not found".to_string())?;
        Ok(Some((index as i64, "wrapped-cylinder".into())))
    }
    fn certified_sketch_drag(
        &mut self,
        sketch_index: i64,
        entities: &[u64],
        delta_user: [f64; 2],
        commit: bool,
    ) -> Result<Option<()>, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "sketch.transform: no active document".to_string())?;
        #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
        {
            let snapshot = self.workspace_snapshot(document)?;
            let (sketch_id, certified, changed) =
                crate::runtime::sketch_drag_wire::compute_certified_sketch_drag(
                    snapshot,
                    sketch_index,
                    entities,
                    delta_user,
                )?;
            if commit && changed {
                let mut commands = self
                    .files
                    .commands(document)
                    .map_err(|cause| cause.to_string())?;
                commands
                    .run("Drag Sketch Point", |snap, _| {
                        snap.sketches
                            .replace_geometry(sketch_id, certified.clone())
                            .map_err(|e| e.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                self.part_scenes.invalidate_presentation();
            }
            Ok(Some(()))
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        {
            let _ = (document, sketch_index, entities, delta_user, commit);
            Ok(None)
        }
    }

    fn add_surfacing_operation(
        &mut self,
        requested_name: Option<String>,
        def: oblikovati_model::feature::surfacing_feature::SurfacingFeatureDefinition,
    ) -> Result<Option<(u64, String, String)>, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "features.add: no active document".to_string())?;
        let prefix = def.recipe().operation.default_feature_prefix();
        let kind = def.recipe().operation.browser_kind_name().to_owned();
        let existing = self
            .workspace_snapshot(document)?
            .work_geometry
            .features()
            .len();
        let name = requested_name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("{prefix}{}", existing + 1));
        let mut commands = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?;
        let fid = commands
            .run(&format!("Add {kind}"), |snap, ids| {
                snap.create_surfacing_feature(&name, def.clone(), ids)
                    .map_err(|e| e.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(Some((fid.0, name, kind)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_reuses_only_the_matching_document_and_generation() {
        let mut cache = ModelStateTableCache::default();
        let first = cache
            .get(1, 3, || Ok(ModelStateTableView::default()))
            .unwrap();
        let again = cache
            .get(1, 3, || panic!("unchanged state should reuse its view"))
            .unwrap();
        assert!(Arc::ptr_eq(&first, &again));
        let changed = cache
            .get(1, 4, || Ok(ModelStateTableView::default()))
            .unwrap();
        assert!(!Arc::ptr_eq(&first, &changed));
        let other = cache
            .get(2, 4, || Ok(ModelStateTableView::default()))
            .unwrap();
        assert!(!Arc::ptr_eq(&changed, &other));
    }
}
