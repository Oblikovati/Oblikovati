// SPDX-License-Identifier: GPL-2.0-only
//! Populate Model Browser feature edit seeds for active Part documents.
use super::super::*;
use oblikovati_gui::GuiModelBrowser;
use oblikovati_model::history::DocumentSnapshot;
use oblikovati_session::DocumentSession;

impl_desktop_owner! {
    pub(super) fn populate_browser_edit_seeds(
        &self,
        document: u64,
        session: &DocumentSession<O>,
        snapshot: &DocumentSnapshot,
        browser: &mut GuiModelBrowser,
    ) -> Result<(), String> {
        let generation = session.generation();
        browser.fillet_v2_edits = owner_blend::owner_fillet_v2::edit_seeds(snapshot, generation);
        browser.chamfer_v2_edits = owner_blend::owner_chamfer_v2::edit_seeds(snapshot, generation);
        browser.shell_v2_edits = owner_blend::owner_shell_v2::edit_seeds(snapshot, generation);
        let current_eval = self.part_scenes.current(session).ok();
        let history = session.history();
        if let Ok(identity) = self.files.workspace().identity(document) {
            let name = identity.internal_name;
            browser.thread_edits =
                owner_blend::owner_thread::edit_seeds(snapshot, current_eval, history, name);
            browser.finish_edits =
                owner_blend::owner_finish::edit_seeds(snapshot, current_eval, history, name);
            browser.imate_edits =
                owner_blend::owner_imate::edit_seeds(snapshot, current_eval, history, name);
        }
        let name = self
            .files
            .workspace()
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        browser.boundary_patch_edits = owner_blend::owner_boundary_patch::edit_seeds(snapshot);
        browser.circular_pattern_edits = owner_blend::owner_circular_pattern::edit_seeds(snapshot);
        browser.mirror_edits =
            owner_blend::owner_mirror::edit_seeds(snapshot, current_eval, history, name);
        browser.sketch_driven_pattern_edits = owner_blend::owner_sketch_driven_pattern::edit_seeds(
            snapshot,
            current_eval,
            history,
            name,
        );
        browser.sketch_driven_pattern_auto_points =
            owner_blend::owner_sketch_driven_pattern::auto_point_sketch(snapshot);
        browser.fit_mesh_face_edits = owner_blend::owner_fit_mesh_face::edit_seeds(snapshot);
        browser.simplify_edits = owner_blend::owner_simplify::edit_seeds(snapshot);
        browser.bend_part_edits = owner_blend::owner_bend_part::edit_seeds(snapshot);
        browser.copy_object_edits = owner_blend::owner_copy_object::edit_seeds(snapshot);
        browser.move_body_edits =
            owner_blend::owner_move_body::edit_seeds(snapshot, current_eval, history, name);
        browser.freeform_features = owner_blend::owner_freeform::freeform_feature_ids(snapshot);
        browser.surfacing_edits = snapshot
            .work_geometry
            .features()
            .iter()
            .filter(|f| {
                matches!(
                    f.definition(),
                    oblikovati_model::feature::part::PartFeatureDefinition::Surfacing(_)
                )
            })
            .map(|f| f.id())
            .collect();
        browser.layers = browser_layers(&self.surfacing_studio.studio_shell.layers);
        browser.part_rectangular_pattern_edits =
            owner_blend::owner_rectangular_pattern::edit_seeds(snapshot);
        browser.split_edits =
            owner_blend::owner_split::edit_seeds(snapshot, current_eval, history, name);
        browser.circular_patterns = browser_circular_patterns(snapshot);
        Ok(())
    }
}

fn browser_circular_patterns(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
) -> Vec<oblikovati_gui::GuiBrowserCircularPattern> {
    let mut rows = Vec::new();
    for sketch in snapshot.sketches.sketches() {
        for (index, pattern) in sketch.geometry().circular_patterns().iter().enumerate() {
            rows.push(oblikovati_gui::GuiBrowserCircularPattern {
                sketch: sketch.id(),
                ordinal: index + 1,
                pattern: crate::runtime::gui_dto_bridge::circular_pattern_to_gui(pattern.clone()),
            });
        }
    }
    rows
}

pub(super) fn populate_blend_edit_seeds(
    browser: &mut GuiModelBrowser,
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    generation: u64,
) {
    use oblikovati_model::feature::{part::PartFeatureDefinition, work_geometry::DatumLength};
    for feature in snapshot.work_geometry.features() {
        let (length, edge_count, chamfer) = match feature.definition() {
            PartFeatureDefinition::Fillet(d) => (d.radius(), d.edges().len(), false),
            PartFeatureDefinition::Chamfer(d) => (d.distance(), d.edges().len(), true),
            _ => continue,
        };
        let radius = match length {
            DatumLength::Constant(value) => format!("{value} cm"),
            DatumLength::Parameter(id) => match snapshot.parameters.get(id) {
                Some(parameter) => parameter.name.clone(),
                None => continue,
            },
        };
        let seed = oblikovati_gui::GuiFilletEditSeed {
            generation,
            radius,
            edge_count,
        };
        if chamfer {
            browser.chamfer_edits.insert(feature.id(), seed);
        } else {
            browser.fillet_edits.insert(feature.id(), seed);
        }
    }
}

/// Attach runtime per-feature performance tooltip summaries from the current part evaluation.
pub(crate) fn populate_feature_perf<O: oblikovati_session::TransactionObserver>(
    browser: &mut oblikovati_gui::GuiModelBrowser,
    session: &oblikovati_session::DocumentSession<O>,
) {
    for feature in &mut browser.features {
        feature.perf_summary = session
            .current_feature_perf(feature.id)
            .map(|perf| perf.format_tooltip());
    }
}

fn browser_layers(
    manager: &oblikovati_model::surfacing::studio::DisplayLayerManager,
) -> Vec<oblikovati_gui::GuiBrowserLayer> {
    use oblikovati_model::surfacing::studio::LayerPickState;
    let active_id = manager.active_layer_id();
    manager
        .layers()
        .map(|layer| oblikovati_gui::GuiBrowserLayer {
            id: layer.id,
            name: layer.name.clone(),
            visible: layer.visible,
            pick_state_label: match layer.pick_state {
                LayerPickState::Pickable => "Pickable".into(),
                LayerPickState::Reference => "Reference".into(),
                LayerPickState::Inactive => "Locked".into(),
            },
            is_reference: layer.pick_state == LayerPickState::Reference,
            is_locked: layer.pick_state == LayerPickState::Inactive,
            active: layer.id == active_id,
            member_count: layer.members.len(),
        })
        .collect()
}
