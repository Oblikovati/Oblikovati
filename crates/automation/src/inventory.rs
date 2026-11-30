// SPDX-License-Identifier: GPL-2.0-only
use crate::*;
use oblikovati_api::wire::METHOD_DOCUMENTS_LIST_ATTACHMENTS;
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
    &BREP_METHODS,
    &[METHOD_MODEL_TREE],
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
    fn inventories_include_every_group_once_without_unconfigured_preferences() {
        let methods = file_host_methods();
        assert!(methods.windows(2).all(|pair| pair[0] < pair[1]));
        assert_groups(&methods);
        assert!(
            !methods
                .iter()
                .any(|name| SKETCH_OPTION_METHODS.contains(&name.as_str()))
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
        ] {
            assert!(
                group
                    .iter()
                    .all(|name| methods.iter().any(|method| method == name))
            );
        }
    }
}
