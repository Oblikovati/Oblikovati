// SPDX-License-Identifier: GPL-2.0-only
use crate::*;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_LIST_ATTACHMENTS, METHOD_FEATURES_ADD, METHOD_FEATURES_LIST,
    METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY,
};
const FILE_METHOD_GROUPS: &[&[&str]] = &[
    &DRAWING_COMMAND_METHODS,
    &drawing_api::EXTENDED_DRAWING_VIEW_METHODS,
    &drawing_api::DRAWING_DIMENSION_METHODS,
    &drawing_api::EXTENDED_DRAWING_ANNOTATION_METHODS,
    &drawing_api::DRAWING_SKETCH_METHODS,
    &drawing_sheets::SHEET_METHODS,
    &drawing_styles::STYLE_METHODS,
    &drawing_annotations::ANNOTATION_METHODS,
    &ASSEMBLY_COMMAND_METHODS,
    &assembly_api::ASSEMBLY_API_METHODS,
    &assembly_api::ASSEMBLY_CONSTRAINT_METHODS,
    &assembly_api::ASSEMBLY_JOINT_METHODS,
    &assembly_reps_api::ASSEMBLY_FEATURE_METHODS,
    &assembly_reps_api::DESIGN_REP_METHODS,
    &assembly_reps_api::POSITIONAL_REP_METHODS,
    &assembly_reps_api::LOD_REP_METHODS,
    &assembly_reps_api::CONTACT_SET_METHODS,
    &assembly_reps_api::CONTACT_SOLVER_METHODS,
    &assembly_reps_api::DS_JOINT_METHODS,
    &assembly_reps_api::ASSEMBLY_DRIVE_METHODS,
    &DOCUMENT_UPDATE_METHODS,
    &WINDOW_CAPTURE_METHODS,
    &QUERY_METHODS,
    &ASSET_QUERY_METHODS,
    &ASSET_COMMAND_METHODS,
    &ASSET_ASSIGNMENT_METHODS,
    &BODY_QUERY_METHODS,
    &BODY_EXTENDED_QUERY_METHODS,
    &BODY_COMMAND_METHODS,
    &SURFACE_QUERY_METHODS,
    &BREP_METHODS,
    &[METHOD_MODEL_TREE],
    &[
        METHOD_FEATURES_ADD,
        METHOD_FEATURES_LIST,
        METHOD_FEATURES_PERF,
    ],
    &FEATURE_LIFECYCLE_METHODS,
    &FILE_QUERY_METHODS,
    &FILE_COMMAND_METHODS,
    &DOCUMENTS_EXT_METHODS,
    &FILES_METHODS,
    &WORK_SURFACE_METHODS,
    &BROWSER_METHODS,
    &APPLICATION_PREFERENCE_METHODS,
    &CLIENT_COMMAND_METHODS,
    &EDIT_METHODS,
    &TRANSACTION_METHODS,
    &SKETCH_COMMAND_METHODS,
    &SKETCH_QUERY_METHODS,
    &SKETCH3D_COMMAND_METHODS,
    &SKETCH3D_QUERY_METHODS,
    &DATUM_COMMAND_METHODS,
    &DATUM_QUERY_METHODS,
    &DERIVED_COMMAND_METHODS,
    &[METHOD_DOCUMENTS_LIST_ATTACHMENTS],
    &views_styles_api::STYLES_METHODS,
    &views_styles_api::LIGHTING_METHODS,
    &views_styles_api::VIEWS_METHODS,
    &views_styles_api::VIEW_METHODS,
    &views_styles_api::DISPLAY_METHODS,
    &views_styles_api::DOCUMENT_DISPLAY_METHODS,
    &views_styles_api::CLIENT_GRAPHICS_METHODS,
    &views_styles_api::FONTS_METHODS,
    &views_styles_api::MODEL_EXT_METHODS,
    &SKETCH_OPTION_METHODS,
    &shell_ui_api::messaging::ERROR_METHODS,
    &shell_ui_api::messaging::PROGRESS_METHODS,
    &shell_ui_api::messaging::BALLOON_TIP_METHODS,
    &shell_ui_api::messaging::STATUS_METHODS,
    &shell_ui_api::messaging::PROMPT_METHODS,
    &shell_ui_api::surfaces::DOCKABLE_WINDOW_METHODS,
    &shell_ui_api::surfaces::TASK_PANEL_METHODS,
    &shell_ui_api::surfaces::MINI_TOOLBAR_METHODS,
    &shell_ui_api::surfaces::DIALOG_METHODS,
    &shell_ui_api::ui_commands::UI_EXT_METHODS,
    &shell_ui_api::ui_commands::COMMAND_EXT_METHODS,
    &shell_ui_api::ui_commands::INTERACTION_METHODS,
    &shell_ui_api::scene_gizmos::ENVIRONMENT_METHODS,
    &shell_ui_api::scene_gizmos::TRIAD_METHODS,
    &shell_ui_api::scene_gizmos::MANIPULATOR_METHODS,
    &shell_ui_api::scene_gizmos::WINDOW_METHODS,
    &shell_ui_api::host_services::ADDIN_METHODS,
    &shell_ui_api::host_services::HELP_METHODS,
    &shell_ui_api::host_services::SHELL_MISC_METHODS,
    &w3a::SHEET_METAL_METHODS,
    &w3a::FLAT_PATTERN_METHODS,
    &w3a::POINT_CLOUD_METHODS,
    &w3a::FREEFORM_METHODS,
    &w3a::THREAD_API_METHODS,
    &w3a::IMPORT_EXCHANGE_METHODS,
    &w3a::EXPORT_EXCHANGE_METHODS,
    &w3a::INTERFERENCE_METHODS,
    &COLLECTIONS_METHODS,
    &SYMMETRY_METHODS,
    &INSPECT_METHODS,
    &[METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY],
];
/// Discover the ported file-owner routes in stable order; argument/owner preconditions still apply.
/// Example: `ScriptProgram { methods: file_host_methods(), ..program }` builds its Lua groups from these names.
pub fn file_host_methods() -> Vec<String> {
    let mut methods: Vec<String> = FILE_METHOD_GROUPS
        .iter()
        .copied()
        .flatten()
        .map(|method| (*method).into())
        .collect();
    methods.sort();
    methods.dedup();
    methods
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventories_include_every_group_once() {
        let methods = file_host_methods();
        assert!(methods.windows(2).all(|pair| pair[0] < pair[1]));
        assert_groups(&methods);
        assert!(
            SKETCH_OPTION_METHODS
                .iter()
                .all(|name| methods.iter().any(|method| method == name))
        );
    }
    fn assert_groups(methods: &[String]) {
        for group in [
            &DRAWING_COMMAND_METHODS[..],
            &drawing_api::EXTENDED_DRAWING_VIEW_METHODS,
            &drawing_api::DRAWING_DIMENSION_METHODS,
            &drawing_api::EXTENDED_DRAWING_ANNOTATION_METHODS,
            &drawing_api::DRAWING_SKETCH_METHODS,
            &drawing_sheets::SHEET_METHODS,
            &drawing_styles::STYLE_METHODS,
            &drawing_annotations::ANNOTATION_METHODS,
            &ASSEMBLY_COMMAND_METHODS,
            &assembly_api::ASSEMBLY_API_METHODS,
            &assembly_api::ASSEMBLY_CONSTRAINT_METHODS,
            &assembly_api::ASSEMBLY_JOINT_METHODS,
            &assembly_reps_api::ASSEMBLY_FEATURE_METHODS,
            &assembly_reps_api::DESIGN_REP_METHODS,
            &assembly_reps_api::POSITIONAL_REP_METHODS,
            &assembly_reps_api::LOD_REP_METHODS,
            &assembly_reps_api::CONTACT_SET_METHODS,
            &assembly_reps_api::CONTACT_SOLVER_METHODS,
            &assembly_reps_api::DS_JOINT_METHODS,
            &assembly_reps_api::ASSEMBLY_DRIVE_METHODS,
            &DOCUMENT_UPDATE_METHODS,
            &FILE_COMMAND_METHODS[..],
            &APPLICATION_PREFERENCE_METHODS,
            &ASSET_QUERY_METHODS,
            &ASSET_COMMAND_METHODS,
            &ASSET_ASSIGNMENT_METHODS,
            &BODY_QUERY_METHODS,
            &BODY_COMMAND_METHODS,
            &[METHOD_MODEL_TREE],
            &FEATURE_LIFECYCLE_METHODS,
            &SKETCH_COMMAND_METHODS,
            &EDIT_METHODS,
            &QUERY_METHODS,
            &views_styles_api::STYLES_METHODS,
            &views_styles_api::LIGHTING_METHODS,
            &views_styles_api::VIEWS_METHODS,
            &views_styles_api::VIEW_METHODS,
            &views_styles_api::DISPLAY_METHODS,
            &views_styles_api::DOCUMENT_DISPLAY_METHODS,
            &views_styles_api::CLIENT_GRAPHICS_METHODS,
            &views_styles_api::FONTS_METHODS,
            &views_styles_api::MODEL_EXT_METHODS,
        ] {
            assert!(
                group
                    .iter()
                    .all(|name| methods.iter().any(|method| method == name))
            );
        }
    }
}
