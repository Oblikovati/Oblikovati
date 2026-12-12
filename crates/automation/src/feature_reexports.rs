// SPDX-License-Identifier: GPL-2.0-only
//! Public part-feature automation helper re-exports.
pub use super::asset_assignments::ASSET_ASSIGNMENT_METHODS;
pub use super::asset_commands::ASSET_COMMAND_METHODS;
pub use super::assets::ASSET_QUERY_METHODS;
pub use super::bend_part::{
    BendPartInputs, PreparedBendPart, build_bend_part_definition, prepare_bend_part_definition,
    replace_bend_part,
};
pub use super::body_commands::BODY_COMMAND_METHODS;
pub use super::body_queries::{
    BODY_EXTENDED_QUERY_METHODS, METHOD_BODY_EDGE_EVALUATE, METHOD_BODY_EDGE_GEOMETRY,
    METHOD_BODY_FACE_GEOMETRY, METHOD_BREP_TO_DEFINITION,
};
pub use super::boundary_patch::{
    BoundaryPatchInputs, PreparedBoundaryPatch, build_boundary_patch_definition,
    prepare_boundary_patch_definition, replace_boundary_patch,
};
pub use super::brep_host::BREP_METHODS;
pub use super::chamfer::{PreparedChamfer, prepare_chamfer};
pub use super::chamfer_v2::{
    ChamferV2Inputs, build_chamfer_v2_definition, prepare_chamfer_v2, replace_chamfer,
};
pub use super::circular_pattern::{
    CircularPatternInputs, PreparedCircularPattern, build_circular_pattern_definition,
    prepare_circular_pattern_definition, replace_circular_pattern,
};
pub use super::coil::{CoilInputs, PreparedCoil, build_coil_definition, prepare_coil_definition};
pub const COLOR_SCHEME_METHODS: [&str; 3] =
    oblikovati_assets::AssetWireService::COLOR_SCHEME_METHODS;
pub use super::combine::{
    CombineInputs, PreparedCombine, build_combine_definition, prepare_combine_definition,
    replace_combine,
};
pub use super::copy_object::{
    CopyObjectInputs, PreparedCopyObject, build_copy_object_definition,
    prepare_copy_object_definition, replace_copy_object,
};
pub use super::decal::{
    DecalInputs, PreparedDecal, build_decal_definition, prepare_decal_definition, replace_decal,
};
pub use super::delete_face::{
    DeleteFaceFeatureInputs, PreparedDeleteFace, build_delete_face_definition,
    prepare_delete_face_definition, replace_delete_face,
};
pub use super::derive::{
    DeriveInputs, PreparedDerivedPart, build_derived_part_definition,
    prepare_derived_part_definition, replace_derived_part,
};
pub use super::direct_edit::{
    DirectEditFeatureInputs, PreparedDirectEdit, build_direct_edit_definition,
    prepare_direct_edit_definition, replace_direct_edit,
};
pub use super::draft::{
    DraftFeatureInputs, PreparedDraft, build_draft_definition, prepare_draft_definition,
    replace_draft,
};
pub use super::emboss::{
    EmbossInputs, PreparedEmboss, build_emboss_definition, prepare_emboss_definition,
};
pub use super::extend_surface::{
    ExtendSurfaceInputs, PreparedExtendSurface, build_extend_surface_definition,
    prepare_extend_surface_definition, replace_extend_surface,
};
pub use super::extract_ifeature::{
    ExtractedFeatureNode, ExtractedFeatureParameter, ExtractedPositionGeometry,
    ExtractedSizeParameter, IFeaturePackage, IFeatureType, PunchSketchEligibility,
    inspect_extractable_feature, write_ifeature_file,
};
pub use super::extrusion::{
    CapturedExtrudeCandidate, ExtrudeArgs, ExtrudePrefixReplay, ExtrudeRegionAccess,
    ExtrudeReplayPrefix, PreparedExtrusion, commit_prepared_extrusion, evaluated_extrude_distance,
    prepare_extrusion, prepare_extrusion_for_document, prepare_owned_extrusion,
    prepare_owned_extrusion_args, prepare_owned_extrusion_profiles, validate_extrude_distance,
};
pub use super::feature_lifecycle::{
    FEATURE_LIFECYCLE_METHODS, METHOD_FEATURES_DEPENDENCIES, apply_chamfer_distance_edit,
    apply_feature_distance_edit, apply_feature_extrusion_edit, apply_fillet_radius_edit,
};
pub use super::file_host::{
    BROWSER_METHODS, DOCUMENTS_EXT_METHODS, FILES_METHODS, WORK_SURFACE_METHODS,
};
pub use super::fillet::{
    CertifiedFilletAccess, CertifiedFilletValidation, FilletAccess, FilletValidation,
    PreparedFillet, prepare_fillet,
};
pub use super::fillet_v2::{
    FilletCornerSetbackInput, FilletEdgeSetInput, FilletV2Inputs, FilletVariablePointInput,
    build_fillet_v2_definition, evaluate_positive_cm, prepare_fillet_v2, replace_fillet,
};
pub use super::finish::{
    FinishFeatureInputs, PreparedFinish, build_finish_definition, prepare_finish_definition,
    replace_finish,
};
pub use super::fit_mesh_face::{
    FitMeshFaceInputs, PreparedFitMeshFace, build_fit_mesh_face_definition,
    prepare_fit_mesh_face_definition, replace_fit_mesh_face,
};
pub use super::freeform::{
    PreparedFreeform, append_freeform_primitive, append_freeform_thicken, prepare_freeform_box,
    prepare_freeform_cylinder, prepare_freeform_plane, prepare_freeform_quadball,
    prepare_freeform_sphere, prepare_freeform_torus, replace_freeform,
};
pub use super::imate::{
    IMateFeatureInputs, PreparedIMate, build_imate_definition, next_imate_name,
    prepare_imate_definition, replace_imate,
};
pub use super::insert_ifeature::{
    IFeatureFilePreview, IFeaturePlacementError, IFeaturePlacementPlan, boss_round_package,
    catalog_ifeature_package, inspect_ifeature_preview, parse_ifeature_angle_deg,
    parse_ifeature_length_cm, pocket_rectangular_2_fillets_package, read_ifeature_file,
    refresh_ifeature_placement, validate_ifeature_placement,
};
pub use super::inventory::file_host_methods;
pub use super::mirror::{
    MirrorInputs, PreparedMirror, build_mirror_definition, prepare_mirror_definition,
    replace_mirror,
};
pub use super::part_sketch_continuity::PartSketchContinuity;
pub use super::part_topology::{BODY_QUERY_METHODS, PartTopologyAccess, TopologyEntityKind};
pub use super::part_update::{
    CertifiedCheckpointCandidate, CertifiedCheckpointPrefix, CertifiedPartCandidate,
    CertifiedPartPrefix, PartReplayService, PartUpdateAccess, part_feature_errors,
    part_replay_is_stale, preview_part_datums, refresh_part_sketches, resolve_slot_face,
    slot_datums_for_face,
};
pub use super::simplify::{
    PreparedSimplify, SimplifyInputs, build_simplify_definition, prepare_simplify_definition,
    replace_simplify,
};
pub use super::sketch_driven_pattern::{
    PreparedSketchDrivenPattern, SketchDrivenPatternInputs, build_sketch_driven_pattern_definition,
    prepare_sketch_driven_pattern_definition, replace_sketch_driven_pattern,
};
pub use super::sketch3d::{SKETCH3D_COMMAND_METHODS, SKETCH3D_QUERY_METHODS};
pub use super::surface_queries::{
    METHOD_ANALYSIS_CONTINUITY, METHOD_SURFACE_CONTINUITY, METHOD_SURFACE_WORLD_TO_UV,
    SURFACE_QUERY_METHODS,
};
pub use super::themes::{THEME_QUERY_METHODS, ThemeQueryHost};
pub use super::unified_ux::{
    COLLECTIONS_METHODS, INSPECT_METHODS, SYMMETRY_METHODS, UnifiedUxState,
};
pub use super::wire_json::{decode_wire_arguments, encode_wire_reply};
