// SPDX-License-Identifier: GPL-2.0-only
//! Part Author Export Objects state, viewport highlighting, and transactional commits (#3918).
use super::*;
use oblikovati_gui::{
    GuiBrowserChoice, GuiExportObjectCategory, GuiExportObjectItem, GuiExportObjectsAction,
    GuiExportObjectsState,
};
use oblikovati_model::feature::{FeatureId, part::PartFeatureDefinition};
use std::collections::BTreeMap;

#[derive(Default)]
pub(in crate::owner) struct ExportObjectsOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) selected_key: Option<String>,
    pub(in crate::owner) highlighted_body: Option<(FeatureId, String)>,
    pub(in crate::owner) highlighted_imate: Option<FeatureId>,
    pub(in crate::owner) highlighted_faces: Vec<(FeatureId, Vec<u8>)>,
    pub(in crate::owner) draft_overrides: BTreeMap<String, bool>,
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
    pub(in crate::owner) fn gui_export_objects_state(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiExportObjectsState> {
        let state = &self.create_features.export_objects;
        if !state.active {
            return None;
        }
        let session = self.files.workspace().session(document).ok()?;
        let snapshot = session.snapshot();
        let (bodies, surface_bodies) = self.gui_browser_bodies(document);
        let mut items = Vec::new();
        for body in &bodies {
            let key = format!("solid:{}", body.key);
            push_item(
                &mut items,
                key,
                body.name.clone(),
                GuiExportObjectCategory::SolidBodies,
                &snapshot.export_objects,
                &state.draft_overrides,
            );
        }
        for surface in &surface_bodies {
            let key = format!("surface:{}", surface.key);
            push_item(
                &mut items,
                key,
                surface.name.clone(),
                GuiExportObjectCategory::SurfaceBodies,
                &snapshot.export_objects,
                &state.draft_overrides,
            );
        }
        for block in snapshot.sketches.block_definitions() {
            let key = format!("block:{}", block.name());
            push_item(
                &mut items,
                key,
                block.name().to_owned(),
                GuiExportObjectCategory::Blocks,
                &snapshot.export_objects,
                &state.draft_overrides,
            );
        }
        for sketch in snapshot.sketches.sketches() {
            let key = format!("sketch:{}", sketch.id().0);
            push_item(
                &mut items,
                key,
                sketch.name().to_owned(),
                GuiExportObjectCategory::Sketches,
                &snapshot.export_objects,
                &state.draft_overrides,
            );
        }
        for feature in snapshot.work_geometry.features() {
            let Some((prefix, category)) = feature_export_category(feature.definition()) else {
                continue;
            };
            let key = format!("{prefix}:{}", feature.id().0);
            push_item(
                &mut items,
                key,
                feature.name().to_owned(),
                category,
                &snapshot.export_objects,
                &state.draft_overrides,
            );
        }
        for &id in snapshot.parameters.ids() {
            let Some(param) = snapshot.parameters.get(id) else {
                continue;
            };
            let key = format!("parameter:{id}");
            push_item(
                &mut items,
                key,
                param.name.clone(),
                GuiExportObjectCategory::Parameters,
                &snapshot.export_objects,
                &state.draft_overrides,
            );
        }
        Some(GuiExportObjectsState {
            document,
            generation,
            active: state.active,
            items,
            selected_key: state.selected_key.clone(),
            highlighted_body: state.highlighted_body.as_ref().map(|(_, hex)| hex.clone()),
            highlighted_imate: state.highlighted_imate,
        })
    }

    pub(in crate::owner) fn export_objects_command(
        &mut self,
        action: GuiExportObjectsAction,
    ) -> Result<bool, String> {
        match action {
            GuiExportObjectsAction::Open => {
                self.clear_export_objects_highlight();
                let state = &mut self.create_features.export_objects;
                state.active = true;
                state.selected_key = None;
                state.draft_overrides.clear();
                Ok(false)
            }
            GuiExportObjectsAction::Select(key) => {
                self.select_export_object(key)?;
                Ok(false)
            }
            GuiExportObjectsAction::SetStatus { key, exported } => {
                self.create_features
                    .export_objects
                    .draft_overrides
                    .insert(key, exported);
                Ok(false)
            }
            GuiExportObjectsAction::Cancel => {
                self.clear_export_objects_highlight();
                let state = &mut self.create_features.export_objects;
                state.active = false;
                state.selected_key = None;
                state.draft_overrides.clear();
                Ok(false)
            }
            GuiExportObjectsAction::Commit {
                document,
                generation,
            } => self.commit_export_objects(document, generation),
        }
    }

    fn select_export_object(&mut self, key: Option<String>) -> Result<(), String> {
        self.clear_export_objects_highlight();
        self.create_features.export_objects.selected_key = key.clone();
        let Some(key) = key else {
            return Ok(());
        };
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(());
        };
        if let Some(hex) = key
            .strip_prefix("solid:")
            .or_else(|| key.strip_prefix("surface:"))
        {
            self.highlight_export_body(document, hex);
            return Ok(());
        }
        if let Some(id_str) = key.strip_prefix("imate:")
            && let Ok(raw_id) = id_str.parse::<u64>()
        {
            self.highlight_export_imate(document, FeatureId(raw_id));
        }
        Ok(())
    }

    fn highlight_export_body(&mut self, document: u64, hex: &str) {
        let (bodies, surfaces) = self.gui_browser_bodies(document);
        let found = bodies
            .into_iter()
            .chain(surfaces)
            .find(|body| body.key == hex);
        let Some(body) = found else {
            return;
        };
        self.model_face = None;
        self.face_appearance_picks.clear();
        let _ = self.browser_choice(
            document,
            &GuiBrowserChoice::Body {
                feature: body.feature,
                key: body.key.clone(),
                toggle: false,
            },
        );
        self.browser_outline = None;
        self.create_features.export_objects.highlighted_body = Some((body.feature, body.key));
    }

    fn highlight_export_imate(&mut self, document: u64, id: FeatureId) {
        let entity = {
            let Ok(session) = self.files.workspace().session(document) else {
                return;
            };
            session
                .snapshot()
                .work_geometry
                .get(id)
                .ok()
                .and_then(|feature| match feature.definition() {
                    PartFeatureDefinition::IMate(def) => Some(def.recipe().entity),
                    _ => None,
                })
        };
        let Some(entity) = entity else {
            return;
        };
        if let Ok((body_feature, _)) = self.resolve_imate_face_owner(document, &entity) {
            self.create_features.export_objects.highlighted_faces = vec![(body_feature, entity)];
        }
        self.create_features.export_objects.highlighted_imate = Some(id);
    }

    fn clear_export_objects_highlight(&mut self) {
        let had_body = self
            .create_features
            .export_objects
            .highlighted_body
            .take()
            .is_some();
        self.create_features.export_objects.highlighted_imate = None;
        self.create_features
            .export_objects
            .highlighted_faces
            .clear();
        if had_body && let Some(doc) = self.files.workspace().active_document() {
            let _ = self.browser_choice(doc, &GuiBrowserChoice::Nothing);
            self.browser_outline = None;
        }
    }

    fn commit_export_objects(&mut self, document: u64, generation: u64) -> Result<bool, String> {
        let current_generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        if current_generation != generation {
            return Err(format!(
                "Export Objects generation {generation}: expected current generation {current_generation}"
            ));
        }
        self.clear_export_objects_highlight();
        let overrides = std::mem::take(&mut self.create_features.export_objects.draft_overrides);
        self.create_features.export_objects.active = false;
        self.create_features.export_objects.selected_key = None;
        if overrides.is_empty() {
            return Ok(false);
        }
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Export Objects", |snapshot, _| {
                for (key, exported) in &overrides {
                    snapshot.export_objects.insert(key.clone(), *exported);
                }
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

fn push_item(
    items: &mut Vec<GuiExportObjectItem>,
    key: String,
    name: String,
    category: GuiExportObjectCategory,
    saved: &BTreeMap<String, bool>,
    draft: &BTreeMap<String, bool>,
) {
    let exported = draft
        .get(&key)
        .copied()
        .or_else(|| saved.get(&key).copied())
        .unwrap_or_else(|| category.default_exported());
    items.push(GuiExportObjectItem {
        key,
        name,
        category,
        exported,
    });
}

fn feature_export_category(
    definition: &PartFeatureDefinition,
) -> Option<(&'static str, GuiExportObjectCategory)> {
    match definition {
        PartFeatureDefinition::CopyObject(_) => {
            Some(("composite", GuiExportObjectCategory::CompositeFeatures))
        }
        PartFeatureDefinition::Fixed(_)
        | PartFeatureDefinition::Offset { .. }
        | PartFeatureDefinition::ParallelThroughPoint(_)
        | PartFeatureDefinition::ThroughThreePoints(_)
        | PartFeatureDefinition::LineThroughPoint(_)
        | PartFeatureDefinition::NormalToAxis(_)
        | PartFeatureDefinition::AtAngleAboutAxis(_)
        | PartFeatureDefinition::ThroughTwoAxes(_)
        | PartFeatureDefinition::Axis(_)
        | PartFeatureDefinition::AxisThroughPoints(_)
        | PartFeatureDefinition::Point(_)
        | PartFeatureDefinition::PointAtReference(_)
        | PartFeatureDefinition::WorkPoint(_)
        | PartFeatureDefinition::WorkPlaneExtended(_)
        | PartFeatureDefinition::Ucs(_) => Some(("work", GuiExportObjectCategory::WorkGeometry)),
        PartFeatureDefinition::IMate(_) => Some(("imate", GuiExportObjectCategory::IMates)),
        PartFeatureDefinition::Finish(_) => Some(("finish", GuiExportObjectCategory::Finishes)),
        _ => None,
    }
}
