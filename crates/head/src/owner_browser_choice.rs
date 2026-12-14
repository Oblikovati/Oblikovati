// SPDX-License-Identifier: GPL-2.0-only
//! Apply model browser selections and representation commands.
#[path = "owner_browser/delete.rs"]
mod delete;
use oblikovati_session::selection::SelectionClickMode;
impl_desktop_owner! {
    pub(super) fn browser_choice(
        &mut self,
        document: u64,
        choice: &oblikovati_gui::GuiBrowserChoice,
    ) -> Result<bool, String> {
        use oblikovati_gui::GuiBrowserChoice::{
            ActivateIpartMember, ActivateModelState, ActivatePartView, AddRigidRelationship, Body,
            BodyVisible, CopyModelState, CopyPartView, CreateModelState, DatumVisible, DeleteItems,
            HoverDatumFeature, LockPartView, Nothing, Occurrence, OriginVisible,
            PartViewAnnotationScale,
            PartViewAutosave, PartViewBodyVisibility, PublishPartView, RenameModelState,
            RenamePartView, RestorePartViewCamera, Root, SavePartViewCamera,
            PartSelectOtherChoose, PartSelectOtherDismiss, SelectOtherChoose,
            SelectOtherOpen, SelectOtherToggleList, SetOccurrenceEnabled, SetOccurrenceGrounded,
            SetOccurrenceSuppressed, SetOccurrenceVisible, ShowFeatureDimensions,
            SketchDimensionsShown, ToggleFeatureSelection, ToggleModelStateEditScope,
        };
        self.require_browser_document(document)?;
        if let HoverDatumFeature(feature) = choice {
            let next = feature.map(|id| (document, id));
            if self.create_features.work_plane.hovered_browser_datum == next {
                return Ok(false);
            }
            self.create_features.work_plane.hovered_browser_datum = next;
            return Ok(true);
        }
        if let Body { key, feature, .. } = choice
            && let Some(changed) = self.handle_mirror_browser_body(document, *feature, key)?
        {
            return Ok(changed);
        }
        if let Body { key, .. } = choice
            && let Some(changed) = self.handle_sketch_driven_pattern_browser_body(document, key)?
        {
            return Ok(changed);
        }
        if let Body { key, .. } = choice {
            let _ = self.handle_move_body_browser_body(document, key)?;
        }
        if self.create_features.repair_bodies.dialog_active
            && let Body { feature, .. } = choice
        {
            return self.try_select_repair_body_feature(document, *feature);
        }
        if matches!(choice, Body { toggle: true, .. })
            && self.chosen_model_face(document).is_some()
            && self.current_face_appearance_picks(document).is_empty()
        {
            return Err(format!(
                "document {document}: expected a named face before extending the selection"
            ));
        }
        if let SetOccurrenceEnabled { path, enabled } = choice {
            self.document_host()
                .set_occurrence_enabled(document, path, *enabled)
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let SetOccurrenceGrounded { path, grounded } = choice {
            self.document_host()
                .set_occurrence_grounded(document, path, *grounded)
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let AddRigidRelationship { first, second } = choice {
            self.document_host()
                .add_occurrence_rigid_relationship(document, first, second)
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if matches!(choice, SelectOtherOpen) {
            return self.handle_select_other_open(document);
        }
        if matches!(choice, SelectOtherToggleList) {
            return self.handle_select_other_toggle_list(document);
        }
        if let SelectOtherChoose(path) = choice {
            return self.handle_select_other_choose(document, path);
        }
        if let PartSelectOtherChoose(index) = choice {
            let Some(chosen) = crate::runtime::part_select_other::choose_candidate(
                &mut self.create_features.assembly_selection.part_select_other,
                document,
                *index,
            ) else {
                return Ok(false);
            };
            return self.apply_resolved_part_hit(
                document,
                chosen.line,
                Some(chosen.candidate),
                chosen.toggle,
            );
        }
        if matches!(choice, PartSelectOtherDismiss) {
            return Ok(crate::runtime::part_select_other::dismiss_session(
                &mut self.create_features.assembly_selection.part_select_other,
                document,
            ));
        }
        if let SetOccurrenceVisible { path, visible } = choice {
            self.document_host()
                .set_occurrence_visible(document, path, *visible)
                .map_err(|cause| cause.to_string())?;
            if !visible && self.selected_occurrence.as_ref() == Some(&(document, path.clone())) {
                self.selected_occurrence = None;
                self.clear_assembly_selection_focus();
            }
            return Ok(true);
        }
        if let SetOccurrenceSuppressed { path, suppressed } = choice {
            self.document_host()
                .set_occurrence_suppressed(document, path, *suppressed)
                .map_err(|cause| cause.to_string())?;
            self.selected_occurrence = None;
            self.clear_assembly_selection_focus();
            self.model_face = None;
            self.model_edges.clear();
            self.face_appearance_picks.clear();
            return Ok(true);
        }
        if let Occurrence(path) = choice {
            if let Some(changed) = self.copy_components_select_occurrence(document, path)? {
                return Ok(changed);
            }
            let browser = self.gui_browser_snapshot(document)?;
            if !super::model_browser::occurrences::contains_occurrence(&browser.occurrences, path) {
                return Err(format!(
                    "occurrence path {path:?}: expected a current assembly occurrence"
                ));
            }
            let _ = self.handle_assembly_mirror_browser_occurrence(document, path)?;
            let _ = self.handle_assembly_pattern_browser_occurrence(document, path)?;
            self.files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .set_browser_sketch_selection(None, SelectionClickMode::Replace, false)
                .map_err(|cause| cause.to_string())?;
            self.selected_occurrence = Some((document, path.clone()));
            self.create_features.assembly_selection.focused_occurrence =
                Some((document, path.clone()));
            self.create_features.assembly_selection.viewport_picked = false;
            self.model_face = None;
            self.model_edges.clear();
            self.face_appearance_picks.clear();
            return Ok(true);
        }
        if let RenameModelState { id, name } = choice {
            return self.rename_model_state(*id, name);
        }
        if let RenamePartView { id, name } = choice {
            oblikovati_api::client::Client::new(self.document_host())
                .part_design_views()
                .rename(&oblikovati_api::wire::RenamePartDesignViewArgs {
                    id: *id,
                    name: name.clone(),
                })
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let LockPartView { id, locked } = choice {
            oblikovati_api::client::Client::new(self.document_host())
                .part_design_views()
                .set_options(&oblikovati_api::wire::SetPartDesignViewOptionsArgs {
                    id: *id,
                    locked: Some(std::boxed::Box::new(*locked)),
                    ..Default::default()
                })
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let PartViewAnnotationScale {
            id,
            numerator,
            denominator,
            custom,
        } = choice
        {
            let mode = if *numerator == 0 {
                oblikovati_api::types::PART_ANNOTATION_SCALE_AUTO
            } else if *custom {
                oblikovati_api::types::PART_ANNOTATION_SCALE_CUSTOM
            } else {
                oblikovati_api::types::PART_ANNOTATION_SCALE_FIXED
            };
            let scale = oblikovati_api::types::PartAnnotationScale {
                mode,
                numerator: *numerator,
                denominator: *denominator,
            };
            oblikovati_api::client::Client::new(self.document_host())
                .part_design_views()
                .set_options(&oblikovati_api::wire::SetPartDesignViewOptionsArgs {
                    id: *id,
                    annotation_scale: Some(Box::new(scale)),
                    ..Default::default()
                })
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let PartViewAutosave { id, enabled } = choice {
            oblikovati_api::client::Client::new(self.document_host())
                .part_design_views()
                .set_options(&oblikovati_api::wire::SetPartDesignViewOptionsArgs {
                    id: *id,
                    autosave_camera: Some(Box::new(*enabled)),
                    ..Default::default()
                })
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let PublishPartView { id, published } = choice {
            oblikovati_api::client::Client::new(self.document_host())
                .part_design_views()
                .set_options(&oblikovati_api::wire::SetPartDesignViewOptionsArgs {
                    id: *id,
                    published: Some(Box::new(*published)),
                    ..Default::default()
                })
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let PartViewBodyVisibility { id, visible } = choice {
            oblikovati_api::client::Client::new(self.document_host())
                .part_design_views()
                .set_body_visibility(&oblikovati_api::wire::SetPartDesignViewBodyVisibilityArgs {
                    id: *id,
                    body_keys: Some(Vec::new()),
                    visible: *visible,
                })
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if matches!(choice, CreateModelState) {
            return self.create_active_model_state(document);
        }
        if matches!(choice, ToggleModelStateEditScope) {
            return self.toggle_model_state_scope(document);
        }
        if let CopyModelState(id) = choice {
            return self.copy_model_state(*id);
        }
        if let ActivateModelState(id) = choice {
            oblikovati_api::client::Client::new(self.document_host())
                .model_states()
                .activate(&oblikovati_api::wire::RepRef { id: *id })
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        if let ActivateIpartMember(id) = choice {
            return self.activate_ipart_member(document, *id);
        }
        if let ShowFeatureDimensions(feature) = choice {
            self.shown_feature_dimensions = feature.map(|feature| (document, feature));
            return Ok(true);
        }
        if let SketchDimensionsShown { sketch, shown } = choice {
            return self.set_sketch_dimensions_shown(document, *sketch, *shown);
        }
        if let DatumVisible { feature, visible } = choice {
            return self.set_datum_visible(document, *feature, *visible);
        }
        if let OriginVisible { item, visible } = choice {
            return self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .set_origin_visibility(*item, *visible);
        }
        if let ToggleFeatureSelection(feature) = choice {
            return self.toggle_browser_feature(document, *feature);
        }
        if let DeleteItems { sketches, features } = choice {
            return self.delete_browser_items(document, sketches, features);
        }
        if let BodyVisible { key, visible } = choice {
            use oblikovati_api::contract::PartDesignView as _;
            let active = self.workspace_snapshot(document)?
                .part_design_views
                .as_ref()
                .and_then(|views| views.active())
                .map(|view| view.id());
            if let Some(id) = active
                && oblikovati_api::client::Client::new(self.document_host())
                    .part_design_views()
                    .set_body_visibility(
                        &oblikovati_api::wire::SetPartDesignViewBodyVisibilityArgs {
                            id,
                            body_keys: Some(vec![key.clone()]),
                            visible: *visible,
                        },
                    )
                    .is_ok()
            {
                return Ok(true);
            }
        }
        let mut commands = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?;
        match choice {
            CreateModelState
            | CopyPartView(_)
            | ActivatePartView(_)
            | LockPartView { .. }
            | PublishPartView { .. }
            | PartViewAutosave { .. }
            | PartViewAnnotationScale { .. }
            | SavePartViewCamera(_)
            | RestorePartViewCamera(_)
            | PartViewBodyVisibility { .. }
            | CopyModelState(_)
            | RenameModelState { .. }
            | RenamePartView { .. }
            | ActivateModelState(_)
            | ActivateIpartMember(_)
            | ToggleModelStateEditScope
            | ShowFeatureDimensions(_)
            | SketchDimensionsShown { .. }
            | DatumVisible { .. }
            | HoverDatumFeature(_)
            | DeleteItems { .. }
            | OriginVisible { .. }
            | ToggleFeatureSelection(_)
            | SetOccurrenceEnabled { .. }
            | SetOccurrenceGrounded { .. }
            | AddRigidRelationship { .. }
            | SelectOtherOpen
            | SelectOtherToggleList
            | SelectOtherChoose(_)
            | PartSelectOtherChoose(_)
            | PartSelectOtherDismiss
            | SetOccurrenceSuppressed { .. }
            | SetOccurrenceVisible { .. }
            | Occurrence(_) => {}
            Nothing => {
                commands
                    .set_browser_sketch_selection(None, SelectionClickMode::Replace, false)
                    .map_err(|cause| cause.to_string())?;
            }
            Root => commands.set_browser_root_selection(),
            Body {
                key,
                feature,
                toggle,
            } => commands.apply_browser_body_click(
                key,
                *feature,
                if *toggle {
                    SelectionClickMode::Toggle
                } else {
                    SelectionClickMode::Replace
                },
            ),
            BodyVisible { key, visible } => {
                commands.set_body_visible(key, *visible)?;
            }
        }
        if let Body { key, .. } = choice
            && self.pick_stitch_browser_body(document, key)?
        {
            return Ok(true);
        }
        if matches!(choice, Nothing | Root | Body { toggle: false, .. }) {
            self.model_face = None;
            self.model_edges.clear();
            self.face_appearance_picks.clear();
            self.selected_occurrence = None;
            if matches!(choice, Root | Body { toggle: false, .. }) {
                self.clear_assembly_selection_focus();
            } else {
                self.create_features.assembly_selection.viewport_picked = false;
                self.create_features.assembly_selection.select_other = None;
            }
        }
        Ok(true)
    }

    pub(in crate::owner) fn apply_resolved_part_hit(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        picked: Option<crate::part_scene::pick_candidates::PickCandidate>,
        toggle: bool,
    ) -> Result<bool, String> {
        let cue = if toggle {
            None
        } else {
            self.face_cue_from_hit(document, line, picked.as_ref())
                .unwrap_or(None)
        };
        match self.apply_part_candidate(document, picked.map(|hit| hit.target), toggle) {
            Ok(changed) => {
                self.model_pick_cue = cue;
                Ok(changed)
            }
            Err(cause) => {
                self.command_notice = Some(crate::DesktopCommandNotice::SelectionFailed { cause });
                Ok(true)
            }
        }
    }
}
